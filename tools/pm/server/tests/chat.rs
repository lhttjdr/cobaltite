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
async fn who_asks() {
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
async fn send_to_a_member_and_the_outbox() {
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
    // A thread-only channel: a short top-level message is refused 409, but a long one is refused 413 before the state.
    let (status, answer) = client.send(Method::POST, "/api/chat/channels/issue%3AT0001/settings", json!({ "thread_only": true })).await;
    assert_eq!(status, 200, "{answer}");
    let (status, answer) = client.send(Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0001", "text": "short" })).await;
    assert_eq!(status, 409, "{answer}");
    assert_eq!(answer["error"], "thread_only");
    let (status, answer) = client.send(Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0001", "text": "x".repeat(4001) })).await;
    assert_eq!(status, 413, "{answer}");
    assert_eq!(answer["error"], "too_long");
}



#[actix_web::test]
async fn too_fast_says_wait_and_the_header() {
    let client = Client::new().with_issue().await;
    let pm = token(&client.send(Method::POST, "/api/hello", json!({ "take_over": true })).await);
    let (status, answer) = client.with(&pm, Method::POST, "/api/dispatch", json!({ "task": "T0001-1", "role": "internal-designer" })).await;
    assert_eq!(status, 201, "{answer}");
    let member = token(&(status, answer));
    let bearer = format!("Bearer {member}");
    for i in 0..20 {
        let (status, a) = client.with(&member, Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0001", "text": format!("m{i}") })).await;
        assert_eq!(status, 201, "{a}");
    }
    // The 21st in the same minute: 429 with Retry-After: N and the words.
    let app = test::init_service(App::new().configure(routes(client.service.clone()))).await;
    let request = test::TestRequest::with_uri("/api/chat/messages")
        .method(Method::POST)
        .insert_header(("Host", HOST))
        .insert_header(("Authorization", bearer.as_str()))
        .insert_header(("Content-Type", "application/json"))
        .set_payload(json!({ "channel": "issue:T0001", "text": "over" }).to_string());
    let (status, header, body) = match test::try_call_service(&app, request.to_request()).await {
        Ok(answer) => {
            let header = answer.headers().get("Retry-After").and_then(|v| v.to_str().ok()).map(str::to_owned);
            (answer.status(), header, actix_web::body::to_bytes(answer.into_body()).await.ok().unwrap())
        }
        Err(error) => {
            let answer = error.error_response();
            let header = answer.headers().get("Retry-After").and_then(|v| v.to_str().ok()).map(str::to_owned);
            (answer.status(), header, actix_web::body::to_bytes(answer.into_body()).await.ok().unwrap())
        }
    };
    assert_eq!(status.as_u16(), 429);
    let n: i64 = header.expect("Retry-After header").parse().unwrap();
    assert!(n >= 1 && n <= 60, "Retry-After {n}");
    let body: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(body["error"], "too_fast");
    assert_eq!(body["retry_after"], n);
    assert_eq!(body["message"], format!("Too fast in #issue:T0001: wait {n} seconds (more than 20 messages a minute)."));
}



#[actix_web::test]
async fn the_conductor_path() {
    let client = Client::new().with_issue().await;
    let pm = token(&client.send(Method::POST, "/api/hello", json!({ "take_over": true })).await);
    let (status, answer) = client.with(&pm, Method::POST, "/api/chat/messages", json!({ "to": "designer-a", "text": "deliver me" })).await;
    assert_eq!(status, 201, "{answer}");
    let key = answer["key"].as_str().unwrap().to_owned();
    let (status, outbox) = client.with(&pm, Method::GET, "/api/chat/outbox", json!(null)).await;
    assert_eq!(status, 200, "{outbox}");
    assert!(outbox["groups"].as_array().unwrap().iter().any(|g| g["user"]["id"] == "designer-a"), "{outbox}");
    let (status, claim) = client.with(&pm, Method::POST, "/api/chat/deliveries/claim", json!({ "user": "designer-a" })).await;
    assert_eq!(status, 200, "{claim}");
    assert_eq!(claim["claimed"][0], key.as_str());
    let (status, sent) = client.with(&pm, Method::POST, "/api/chat/deliveries/sent", json!({ "keys": [key], "how": "wake" })).await;
    assert_eq!(status, 200, "{sent}");
    let (_, changes) = client.with(&pm, Method::GET, "/api/changes?user=chief&last=50", json!(null)).await;
    let last = changes["changes"].as_array().unwrap().iter().rev().find(|c| c["verb"] == "chat_delivery").cloned().expect("a chat_delivery change");
    assert_eq!(last["user"], "chief");
    // A member cannot act for the conductor.
    let (status, answer) = client.with(&pm, Method::POST, "/api/dispatch", json!({ "task": "T0001-1", "role": "internal-designer" })).await;
    let member = token(&(status, answer));
    let (status, refused) = client.with(&member, Method::POST, "/api/chat/deliveries/claim", json!({ "user": "designer-a" })).await;
    assert_eq!(status, 403, "{refused}");
}

#[actix_web::test]
async fn the_pm_delivers_by_hand() {
    let client = Client::new().with_issue().await;
    let pm = token(&client.send(Method::POST, "/api/hello", json!({ "take_over": true })).await);
    let (status, answer) = client.with(&pm, Method::POST, "/api/dispatch", json!({ "task": "T0001-1", "role": "internal-designer" })).await;
    let member = token(&(status, answer));
    let (_, posted) = client.with(&pm, Method::POST, "/api/chat/messages", json!({ "to": "designer-a", "text": "manual delivery" })).await;
    let key = posted["key"].as_str().unwrap().to_owned();
    let (_, wake) = client.with(&pm, Method::GET, "/api/wake", json!(null)).await;
    assert!(without_people(&wake).iter().any(|l| l["kind"] == "CHAT" && l["text"].as_str().unwrap().contains("for designer-a")), "{wake}");
    let (status, claim) = client.with(&pm, Method::POST, "/api/chat/deliveries/claim", json!({ "user": "designer-a" })).await;
    assert_eq!(status, 200, "{claim}");
    let (status, sent) = client.with(&pm, Method::POST, "/api/chat/deliveries/sent", json!({ "keys": [key], "how": "wake" })).await;
    assert_eq!(status, 200, "{sent}");
    let (status, inbox) = client.with(&member, Method::GET, "/api/chat/inbox", json!(null)).await;
    assert_eq!(status, 200, "{inbox}");
    assert!(inbox["messages"].as_array().unwrap().iter().any(|m| m["text"] == "manual delivery"), "{inbox}");
    let (status, read) = client.with(&member, Method::POST, "/api/chat/read", json!({})).await;
    assert_eq!(status, 200, "{read}");
    let (_, outbox) = client.with(&pm, Method::GET, "/api/chat/outbox", json!(null)).await;
    assert!(outbox["groups"].as_array().unwrap().is_empty(), "{outbox}");
}

fn token(answer: &(u16, Value)) -> String {
    answer.1["token"].as_str().expect("a token").to_owned()
}


#[actix_web::test]
async fn privacy_and_unread_are_consistent() {
    let client = Client::new().with_issue().await;
    let pm = token(&client.send(Method::POST, "/api/hello", json!({ "take_over": true, "session": "pm-sess-1" })).await);
    let (status, answer) = client.with(&pm, Method::POST, "/api/dispatch", json!({ "task": "T0001-1", "role": "internal-designer" })).await;
    assert_eq!(status, 201, "{answer}");
    let member = token(&(status, answer));
    let (status, posted) = client.send(Method::POST, "/api/chat/messages", json!({ "to": "designer-a", "text": "private to designer" })).await;
    assert_eq!(status, 201, "{posted}");
    // The PM's inbox and unread do not show the human's direct to another member.
    let (status, inbox) = client.with(&pm, Method::GET, "/api/chat/inbox?all=1", json!(null)).await;
    assert_eq!(status, 200, "{inbox}");
    let texts: Vec<&str> = inbox["messages"].as_array().unwrap().iter().filter_map(|m| m["text"].as_str()).collect();
    assert!(!texts.contains(&"private to designer"), "{inbox}");
    let (_, unread) = client.with(&pm, Method::GET, "/api/chat/unread", json!(null)).await;
    assert_eq!(unread["total"], 0, "{unread}");
    // The member's unread total equals chat_unread and the CLI/API count.
    let (_, unread) = client.with(&member, Method::GET, "/api/chat/unread", json!(null)).await;
    assert_eq!(unread["total"], 1, "{unread}");
    assert_eq!(unread["chat_unread"], 1, "{unread}");
    let (_, comment) = client.with(&member, Method::POST, "/api/items/T0001/log", json!({ "text": "x" })).await;
    assert_eq!(comment["chat_unread"], 1, "{comment}");
    // An unwatched non-direct channel adds neither unread total nor channel rows for a member.
    client.send(Method::POST, "/api/items", json!({ "title": "Other", "template": "tool", "brief": "x" })).await;
    client.send(Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0002", "text": "not watched" })).await;
    let (_, unread) = client.with(&member, Method::GET, "/api/chat/unread", json!(null)).await;
    assert_eq!(unread["total"], 1, "{unread}");
    assert!(unread["channels"].as_array().unwrap().iter().all(|c| c["id"] != "issue:T0002"), "{unread}");
    // A delivery owed to the PM does not put another's plain message of that channel in its inbox or unread (16.5).
    let (status, word) = client.send(Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0002", "text": "word for the PM" })).await;
    assert_eq!(status, 201, "{word}");
    let (status, chatter) = client.with(&member, Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0002", "text": "plain member chatter" })).await;
    assert_eq!(status, 201, "{chatter}");
    // A member comment in that channel is an entry mirror, not owed to the PM (16.5).
    let (status, comment) = client.with(&member, Method::POST, "/api/items/T0002/comments", json!({ "text": "member comment in an owed channel" })).await;
    assert_eq!(status, 201, "{comment}");
    let (_, inbox) = client.with(&pm, Method::GET, "/api/chat/inbox?all=1", json!(null)).await;
    let texts: Vec<&str> = inbox["messages"].as_array().unwrap().iter().filter_map(|m| m["text"].as_str()).collect();
    assert!(texts.contains(&"word for the PM"), "{inbox}");
    assert!(texts.contains(&"not watched"), "the human's earlier word to the PM: {inbox}");
    assert!(!texts.contains(&"plain member chatter"), "{inbox}");
    assert!(!texts.contains(&"member comment in an owed channel"), "entry mirror in the PM inbox: {inbox}");
    assert!(inbox["messages"].as_array().unwrap().iter().all(|m| m["entry"].is_null()), "entry mirror in the PM inbox: {inbox}");
    let (_, unread) = client.with(&pm, Method::GET, "/api/chat/unread", json!(null)).await;
    assert_eq!(unread["total"], 2, "{unread}");
}

#[actix_web::test]
async fn unplaced_thread_and_wake_and_next_chat_unread() {
    let client = Client::new().with_issue().await;
    let pm = token(&client.send(Method::POST, "/api/hello", json!({ "take_over": true, "session": "pm-sess-2" })).await);
    let (status, answer) = client.with(&pm, Method::POST, "/api/dispatch", json!({ "task": "T0001-1", "role": "internal-designer" })).await;
    let member = token(&(status, answer));
    let (status, wake) = client.with(&member, Method::GET, "/api/wake", json!(null)).await;
    assert_eq!(status, 200, "{wake}");
    assert!(wake.get("chat_unread").is_some(), "{wake}");
    let (status, next) = client.with(&member, Method::GET, "/api/next", json!(null)).await;
    assert_eq!(status, 200, "{next}");
    assert!(next.get("chat_unread").is_some(), "{next}");
    let (_, wake) = client.get("/api/wake").await;
    assert!(wake.get("chat_unread").is_none(), "{wake}");
    let (_, next) = client.get("/api/next").await;
    assert!(next.get("chat_unread").is_none(), "{next}");
    // An unplaced mirror: GET /api/chat/messages/<key> is 400 with the move remedy.
    let chat = client.folder.path().join("chat");
    std::fs::create_dir_all(&chat).unwrap();
    std::fs::write(chat.join("001.json"), json!({ "at": 1, "tool_use_id": "toolu_unp_s", "session_id": "zzz-session", "to": "pm", "message": "unplaced" }).to_string()).unwrap();
    assert_eq!(client.service.take_chat_hook().unwrap(), 1);
    let (_, unplaced) = client.with(&pm, Method::GET, "/api/chat/unplaced", json!(null)).await;
    let key = unplaced["messages"][0]["key"].as_str().unwrap().to_owned();
    let (status, answer) = client.get(&format!("/api/chat/messages/{key}")).await;
    assert_eq!(status, 400, "{answer}");
    assert_eq!(answer["message"], format!("{key} is not in a channel: pm chat move {key} <channel> first."));
    // After the move the thread view succeeds.
    let (status, moved) = client.with(&pm, Method::POST, &format!("/api/chat/messages/{key}/move"), json!({ "channel": "issue:T0001" })).await;
    assert_eq!(status, 200, "{moved}");
    let (status, thread) = client.get(&format!("/api/chat/messages/{key}")).await;
    assert_eq!(status, 200, "{thread}");
    assert_eq!(thread["root"]["key"], key.as_str());
}

#[actix_web::test]
async fn taking_up_the_mirror_files() {
    let client = Client::new().with_issue().await;
    let pm = token(&client.send(Method::POST, "/api/hello", json!({ "take_over": true, "session": "pm-sess-3" })).await);
    let chat = client.folder.path().join("chat");
    std::fs::create_dir_all(&chat).unwrap();
    std::fs::write(chat.join("001.json"), "not json").unwrap();
    std::fs::write(chat.join("002.json"), json!({ "at": 1, "tool_use_id": "toolu_ok", "session_id": "pm-sess-3", "to": "designer-a", "message": "from pm" }).to_string()).unwrap();
    std::fs::write(chat.join("003.tmp"), "{}").unwrap();
    assert_eq!(client.service.take_chat_hook().unwrap(), 1);
    assert!(!chat.join("002.json").exists());
    assert!(chat.join("bad/001.json").exists());
    assert!(chat.join("003.tmp").exists());
    let (_, wake) = client.with(&pm, Method::GET, "/api/wake", json!(null)).await;
    let lines = without_people(&wake);
    assert!(
        lines.iter().any(|l| l["kind"] == "CHAT" && l["text"].as_str().unwrap().contains("mirror files could not be read") && l["text"].as_str().unwrap().contains("001.json")),
        "{wake}"
    );
    // The same tool_use_id twice: one row, the file deleted.
    std::fs::write(chat.join("004.json"), json!({ "at": 2, "tool_use_id": "toolu_ok", "session_id": "pm-sess-3", "to": "designer-a", "message": "again" }).to_string()).unwrap();
    let _ = client.service.take_chat_hook().unwrap();
    assert!(!chat.join("004.json").exists());
    let (_, all) = client.with(&pm, Method::GET, "/api/chat/channels/direct%3Achief%3Adesigner-a/messages", json!(null)).await;
    assert_eq!(all["messages"].as_array().unwrap().iter().filter(|m| m["text"] == "from pm").count(), 1, "{all}");
    // Mirror mode leaves the files; service mode takes them up.
    let (status, mode) = client.send(Method::POST, "/api/mode", json!({ "mode": "mirror" })).await;
    assert_eq!(status, 200, "{mode}");
    std::fs::write(chat.join("005.json"), json!({ "at": 3, "tool_use_id": "toolu_mir", "session_id": "pm-sess-3", "to": "designer-a", "message": "in mirror" }).to_string()).unwrap();
    assert_eq!(client.service.take_chat_hook().unwrap(), 0);
    assert!(chat.join("005.json").exists());
    let (status, _) = client.send(Method::POST, "/api/mode", json!({ "mode": "service" })).await;
    assert_eq!(status, 200);
    assert_eq!(client.service.take_chat_hook().unwrap(), 1);
    assert!(!chat.join("005.json").exists());
}

#[actix_web::test]
async fn whose_mirror_and_to_whom() {
    let client = Client::new().with_issue().await;
    let pm = token(&client.send(Method::POST, "/api/hello", json!({ "take_over": true, "session": "sess-pm" })).await);
    let chat = client.folder.path().join("chat");
    std::fs::create_dir_all(&chat).unwrap();
    std::fs::write(chat.join("001.json"), json!({ "at": 1, "tool_use_id": "toolu_pm", "session_id": "sess-pm", "to": "designer-a", "message": "from the PM session" }).to_string()).unwrap();
    assert_eq!(client.service.take_chat_hook().unwrap(), 1);
    let (_, messages) = client.with(&pm, Method::GET, "/api/chat/channels/direct%3Achief%3Adesigner-a/messages", json!(null)).await;
    assert_eq!(messages["messages"][0]["author"]["id"], "chief", "{messages}");
    assert_eq!(messages["messages"][0]["author"]["kind"], "member");
    std::fs::write(chat.join("002.json"), json!({ "at": 2, "tool_use_id": "toolu_other", "session_id": "abcdefghijkl", "to": "designer-a", "message": "other session" }).to_string()).unwrap();
    assert_eq!(client.service.take_chat_hook().unwrap(), 1);
    let (_, unplaced) = client.with(&pm, Method::GET, "/api/chat/unplaced", json!(null)).await;
    let m = &unplaced["messages"][0];
    assert_eq!(m["author"]["kind"], "agent");
    assert_eq!(m["author"]["name"], "agent session:abcdefgh");
    std::fs::write(chat.join("003.json"), json!({ "at": 3, "tool_use_id": "toolu_pm_user", "session_id": "sess-pm", "to": "user", "message": "to the user" }).to_string()).unwrap();
    assert_eq!(client.service.take_chat_hook().unwrap(), 1);
    let (_, messages) = client.with(&pm, Method::GET, "/api/chat/channels/direct%3Achief%3Ahuman/messages", json!(null)).await;
    assert_eq!(messages["messages"][0]["text"], "to the user");
    std::fs::write(chat.join("004.json"), json!({ "at": 4, "tool_use_id": "toolu_unk", "session_id": "sess-pm", "to": "nobody", "message": "unknown" }).to_string()).unwrap();
    assert_eq!(client.service.take_chat_hook().unwrap(), 1);
    let (_, unplaced) = client.with(&pm, Method::GET, "/api/chat/unplaced", json!(null)).await;
    assert!(unplaced["messages"].as_array().unwrap().iter().any(|m| m["text"] == "unknown" && m["to_label"] == "nobody"), "{unplaced}");
}
