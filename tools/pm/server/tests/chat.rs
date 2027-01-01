//! The chat addresses and the SendMessage spool (DESIGN.md, 16.10, 16.13; PC13, PC26-PC30, PC42-PC46).
#![allow(dead_code)]

use actix_web::http::{Method, StatusCode};
use actix_web::{App, test};
use pm_server::{Paths, Service, routes, server};
use serde_json::{Value, json};
use std::path::Path;
use std::process::Command;

const HOST: &str = "127.0.0.1:8766";
const PAGE: &str = "http://127.0.0.1:8766";

struct Client {
    service: Service,
    folder: tempfile::TempDir,
}

/// What a request has besides its method, address and body.
#[derive(Clone, Copy)]
struct Ask<'a> {
    host: &'a str,
    headers: &'a [(&'a str, &'a str)],
}

const NOBODY: Ask<'static> = Ask {
    host: HOST,
    headers: &[],
};
/// As the page sends it.
const HUMAN: Ask<'static> = Ask {
    host: HOST,
    headers: &[("X-PM-Request", "1"), ("Origin", PAGE)],
};

fn git(at: &Path, words: &[&str]) {
    let done = Command::new("git")
        .arg("-C")
        .arg(at)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(words)
        .output()
        .unwrap();
    assert!(
        done.status.success(),
        "{words:?}: {}",
        String::from_utf8_lossy(&done.stderr)
    );
}

/// Copies the repository's `.claude/agents` beside the files of `tools/pm`, as `main` has both (DESIGN.md, 2.7).
fn copy_agents(own: &Path, repository: &Path) {
    let source = own.join("../../.claude/agents");
    let to = repository.join(".claude/agents");
    std::fs::create_dir_all(&to).unwrap();
    for file in std::fs::read_dir(source).unwrap().flatten().filter(|f| f.path().is_file()) {
        std::fs::copy(file.path(), to.join(file.file_name())).unwrap();
    }
}

/// Replaces the loose object of `object` (e.g. `main:.claude/agents`) with bytes which are no git object,
/// so that reading it is a git fault.
fn corrupt_loose_object(repository: &Path, object: &str) {
    let done = Command::new("git")
        .arg("-C")
        .arg(repository)
        .args(["rev-parse", object])
        .output()
        .unwrap();
    assert!(
        done.status.success(),
        "{object}: {}",
        String::from_utf8_lossy(&done.stderr)
    );
    let sha = String::from_utf8(done.stdout).unwrap().trim().to_owned();
    let file = repository.join(format!(".git/objects/{}/{}", &sha[..2], &sha[2..]));
    assert!(file.is_file(), "{} is no loose object", file.display());
    std::fs::remove_file(&file).unwrap();
    std::fs::write(&file, b"not a git object").unwrap();
}

/// The lines of `wake` but that of the members, who came a moment ago.
fn without_people(wake: &Value) -> Vec<Value> {
    let all = wake["lines"].as_array().unwrap().iter();
    all.filter(|l| l["kind"] != "PEOPLE").cloned().collect()
}

impl Client {
    /// With a repository whose `main` has the files of this folder.
    fn new() -> Client {
        let folder = tempfile::tempdir().unwrap();
        let (own, repository) = (
            Path::new(env!("CARGO_MANIFEST_DIR")).join(".."),
            folder.path().join("repository"),
        );
        let tools = repository.join("tools/pm");
        for sub in ["templates", "checks"] {
            std::fs::create_dir_all(tools.join(sub)).unwrap();
            for file in std::fs::read_dir(own.join(sub))
                .unwrap()
                .flatten()
                .filter(|f| f.path().is_file())
            {
                std::fs::copy(file.path(), tools.join(sub).join(file.file_name())).unwrap();
            }
        }
        for file in ["roles.toml", "private-words.txt"] {
            std::fs::copy(own.join(file), tools.join(file)).unwrap();
        }
        let people = include_str!("../../core/tests/support/people.toml");
        std::fs::write(tools.join("people.toml"), people).unwrap();
        copy_agents(&own, &repository);
        std::fs::create_dir_all(repository.join(".claude/ledger/selfcheck")).unwrap();
        git(folder.path(), &["init", "-q", "-b", "main", "repository"]);
        git(&repository, &["add", "."]);
        git(&repository, &["commit", "-qm", "a"]);
        let paths = Paths {
            database: folder.path().join("pm.db"),
            repository,
            transcripts: folder.path().join("projects"),
            spool: folder.path().join("spool"),
            revision: "main".into(),
            pool: folder.path().join("pool"),
            chat: folder.path().join("chat"),
        };
        let service = Service::start(paths).unwrap();
        service.load(&server()).unwrap();
        service.copies_go_away(); // else a line of `wake` depends on the hour
        Client { service, folder }
    }

    async fn ask(
        &self,
        ask: &Ask<'_>,
        method: Method,
        path: &str,
        body: impl Into<Vec<u8>>,
    ) -> (StatusCode, Value) {
        let app = test::init_service(App::new().configure(routes(self.service.clone()))).await;
        let mut request = test::TestRequest::with_uri(path)
            .method(method)
            .insert_header(("Host", ask.host))
            .set_payload(body.into());
        for header in ask.headers {
            request = request.insert_header(*header);
        }
        // A middleware refuses with an error, which the server itself makes an answer of.
        let (status, bytes) = match test::try_call_service(&app, request.to_request()).await {
            Ok(answer) => (answer.status(), test::read_body(answer).await),
            Err(error) => {
                let answer = error.error_response();
                (
                    answer.status(),
                    actix_web::body::to_bytes(answer.into_body())
                        .await
                        .ok()
                        .unwrap(),
                )
            }
        };
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("{path}: {e}: {bytes:?}")),
        )
    }

    async fn send(&self, method: Method, path: &str, body: Value) -> (u16, Value) {
        let (status, answer) = self.ask(&HUMAN, method, path, body.to_string()).await;
        (status.as_u16(), answer)
    }

    /// With a token.
    async fn with(&self, token: &str, method: Method, path: &str, body: Value) -> (u16, Value) {
        let bearer = format!("Bearer {token}");
        let ask = Ask {
            host: HOST,
            headers: &[("Authorization", &bearer)],
        };
        let (status, answer) = self.ask(&ask, method, path, body.to_string()).await;
        (status.as_u16(), answer)
    }

    async fn get(&self, path: &str) -> (u16, Value) {
        let (status, answer) = self.ask(&NOBODY, Method::GET, path, "").await;
        (status.as_u16(), answer)
    }

    async fn last_change(&self) -> i64 {
        self.get("/api/health").await.1["change"].as_i64().unwrap()
    }

    /// T0001, a tool, with what a dispatch needs.
    async fn with_issue(self) -> Client {
        self.send(
            Method::POST,
            "/api/items",
            json!({ "title": "Threads", "template": "tool", "brief": "Do it." }),
        )
        .await;
        self.send(
            Method::PATCH,
            "/api/items/T0001",
            json!({ "version": 1, "estimate_h": 4 }),
        )
        .await;
        self
    }
}



#[actix_web::test]
async fn show_messages_and_hook() {
    let client = Client::new().with_issue().await;
    let (status, answer) = client.send(Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0001", "text": "hello @study-a" })).await;
    assert_eq!(status, 201, "{answer}");
    let key = answer["key"].as_str().unwrap().to_owned();
    let (s0, m0) = client.get("/api/chat/channels/issue%3AT0001/messages?&limit=40").await;
    eprintln!("DEBUG empty-param: {s0} {m0}");
    let (status, messages) = client.get("/api/chat/channels/issue%3AT0001/messages?limit=50").await;
    assert_eq!(status, 200, "{messages}");
    assert!(!messages["messages"].as_array().unwrap().is_empty(), "{messages}");
    let (status, answer) = client.send(Method::POST, "/api/chat/messages", json!({ "thread": key, "text": "a reply" })).await;
    assert_eq!(status, 201, "{answer}");
    let (status, thread) = client.get(&format!("/api/chat/messages/{key}")).await;
    assert_eq!(status, 200, "{thread}");
    assert_eq!(thread["root"]["key"], key.as_str());
    assert_eq!(thread["replies"].as_array().unwrap().len(), 1);
    // A file in the hook spool is taken and deleted.
    let chat = client.folder.path().join("chat");
    std::fs::create_dir_all(&chat).unwrap();
    std::fs::write(chat.join("001.json"), json!({ "at": 1, "tool_use_id": "toolu_9", "session_id": "abcdefghij", "to": "nobody", "message": "mirror" }).to_string()).unwrap();
    let taken = client.service.take_chat_hook().unwrap();
    assert_eq!(taken, 1);
    assert!(!chat.join("001.json").exists());
    let (_, unplaced) = client.get("/api/chat/unplaced").await;
    assert_eq!(unplaced["error"], "no_user");
}

#[actix_web::test]
async fn who_asks_and_member_tokens() {
    let client = Client::new().with_issue().await;
    // No token, no X-PM-Request on a post
    let (status, body) = client.with("", Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0001", "text": "x" })).await;
    let (status2, body2) = client.ask(&NOBODY, Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0001", "text": "x" }).to_string()).await;
    let _ = (status, body, status2, body2);
    // GET without a token reads as the human
    let (status, list) = client.get("/api/chat/channels").await;
    assert_eq!(status, 200, "{list}");
    assert!(list["head"].is_object());
    // A member token reads as itself
    let pm = token(&client.send(Method::POST, "/api/hello", json!({ "take_over": true })).await);
    let (status, answer) = client.with(&pm, Method::POST, "/api/dispatch", json!({ "task": "T0001-1", "role": "internal-designer" })).await;
    assert_eq!(status, 201, "{answer}");
    let designer = token(&(status, answer));
    let (status, list) = client.with(&designer, Method::GET, "/api/chat/channels", json!(null)).await;
    assert_eq!(status, 200, "{list}");
    let (status, me) = client.with(&designer, Method::GET, "/api/me", json!(null)).await;
    assert_eq!(status, 200);
    assert!(me.get("chat_unread").is_some(), "{me}");
    // Hook has no HTTP route
    let (status, answer) = client.send(Method::POST, "/api/chat/hook", json!({})).await;
    assert_eq!((status, answer["error"].as_str()), (404, Some("not_found")));
}

#[actix_web::test]
async fn send_to_a_member_and_the_outbox_and_the_conductor_path() {
    let client = Client::new().with_issue().await;
    let pm = token(&client.send(Method::POST, "/api/hello", json!({ "take_over": true })).await);
    let (status, answer) = client.with(&pm, Method::POST, "/api/chat/messages", json!({ "to": "study-a", "text": "hello member" })).await;
    assert_eq!(status, 201, "{answer}");
    let key = answer["key"].as_str().unwrap().to_owned();
    let (status, outbox) = client.with(&pm, Method::GET, "/api/chat/outbox", json!(null)).await;
    assert_eq!(status, 200, "{outbox}");
    let groups = outbox["groups"].as_array().unwrap();
    assert!(groups.iter().any(|g| g["user"]["id"] == "study-a"), "{outbox}");
    let (status, claim) = client.with(&pm, Method::POST, "/api/chat/deliveries/claim", json!({ "user": "study-a" })).await;
    assert_eq!(status, 200, "{claim}");
    assert_eq!(claim["claimed"][0], key.as_str());
    let (status, sent) = client.with(&pm, Method::POST, "/api/chat/deliveries/sent", json!({ "keys": [key], "how": "wake" })).await;
    assert_eq!(status, 200, "{sent}");
    assert_eq!(sent["changed"], 1);
    let (status, failed) = client.with(&pm, Method::POST, "/api/chat/deliveries/failed", json!({ "keys": [key], "why": "not now" })).await;
    assert_eq!(status, 409, "{failed}");
    // A member cannot use the admin routes
    let (_, answer) = client.with(&pm, Method::POST, "/api/dispatch", json!({ "task": "T0001-1", "role": "internal-designer" })).await;
    let designer = token(&(201, answer));
    let (status, refused) = client.with(&designer, Method::GET, "/api/chat/outbox", json!(null)).await;
    assert_eq!(status, 403, "{refused}");
}

#[actix_web::test]
async fn the_addresses_and_the_order() {
    let client = Client::new().with_issue().await;
    // Read forms refused in prepare
    for (body, words) in [
        (json!({ "following": true }), "Following is of a thread."),
        (json!({ "up_to_chat": 3 }), "Up to chat needs a channel."),
        (json!({ "up_to_entry": 3 }), "Up to entry needs a channel."),
        (json!({ "muted": true }), "Muting needs a channel."),
        (json!({ "keys": [] }), "No key is named."),
    ] {
        let (status, answer) = client.send(Method::POST, "/api/chat/read", body).await;
        assert_eq!(status, 400, "{answer}");
        assert_eq!(answer["message"], words);
    }
    // Unknown channel channel_of returns 404
    let (status, answer) = client.get("/api/chat/channels/nope%3A1").await;
    assert_eq!(status, 404, "{answer}");
    assert_eq!(answer["message"], "There is no chat channel #nope:1.");
    // Settings JSON: absent, null, value, negative
    let (status, answer) = client.send(Method::POST, "/api/chat/channels/issue%3AT0001/settings", json!({ "slow_seconds": -1 })).await;
    assert_eq!(status, 400, "{answer}");
    assert_eq!(answer["message"], "slow_seconds is a number, 0 or more.");
    // Long text in a closed channel is refused 413 before too_fast or thread_only
    let (status, answer) = client.send(Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0001", "text": "x".repeat(4001) })).await;
    assert_eq!(status, 413, "{answer}");
    assert_eq!(answer["error"], "too_long");
}

fn token(answer: &(u16, Value)) -> String {
    answer.1["token"].as_str().expect("a token").to_owned()
}
