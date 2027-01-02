//! The chat addresses and the SendMessage spool (DESIGN.md, 16.10, 16.13; PC13, PC26-PC30, PC42-PC46).
#![allow(dead_code)]

use actix_web::http::{Method, StatusCode};
use actix_web::{App, test};
use pm_api::chat::{DeliveryAct, How, PostMessage};
use pm_api::{Actor, Code, Request};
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
    const NO_USER: &str = "No user: give your token (pm -t …). Without it you can only read. The token of an ended run is void; ask the PM.";
    let client = Client::new().with_issue().await;
    // No token, and an empty token, on a post: 401 no_user with the words of NO_USER.
    let (status, body) = client.with("", Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0001", "text": "x" })).await;
    assert_eq!((status, body["error"].as_str()), (401, Some("no_user")), "{body}");
    assert_eq!(body["message"], NO_USER);
    let (status2, body2) = client.ask(&NOBODY, Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0001", "text": "x" }).to_string()).await;
    assert_eq!((status2.as_u16(), body2["error"].as_str()), (401, Some("no_user")), "{body2}");
    assert_eq!(body2["message"], NO_USER);
    // GET without a token reads as the human: all channels, directs included.
    let (status, list) = client.get("/api/chat/channels").await;
    assert_eq!(status, 200, "{list}");
    assert!(list["head"].is_object());
    let (status, dir) = client.send(Method::POST, "/api/chat/messages", json!({ "to": "designer-a", "text": "human to designer" })).await;
    assert_eq!(status, 201, "{dir}");
    let (status, dir2) = client.send(Method::POST, "/api/chat/messages", json!({ "to": "study-a", "text": "human to study" })).await;
    assert_eq!(status, 201, "{dir2}");
    let (status, all) = client.get("/api/chat/channels").await;
    assert_eq!(status, 200, "{all}");
    let directs: Vec<&str> = all["direct"].as_array().unwrap().iter().filter_map(|c| c["id"].as_str()).collect();
    assert!(directs.contains(&"direct:designer-a:human"), "{directs:?}");
    assert!(directs.contains(&"direct:human:study-a"), "{directs:?}");
    let (status, one) = client.get("/api/chat/channels/direct%3Adesigner-a%3Ahuman").await;
    assert_eq!(status, 200, "{one}");
    // A member token reads as itself: only its own directs.
    let pm = token(&client.send(Method::POST, "/api/hello", json!({ "take_over": true })).await);
    let (status, answer) = client.with(&pm, Method::POST, "/api/dispatch", json!({ "task": "T0001-1", "role": "internal-designer" })).await;
    assert_eq!(status, 201, "{answer}");
    let designer = token(&(status, answer));
    let (status, list) = client.with(&designer, Method::GET, "/api/chat/channels", json!(null)).await;
    assert_eq!(status, 200, "{list}");
    let directs: Vec<&str> = list["direct"].as_array().unwrap().iter().filter_map(|c| c["id"].as_str()).collect();
    assert!(directs.contains(&"direct:designer-a:human"), "{directs:?}");
    assert!(!directs.contains(&"direct:human:study-a"), "another's direct in the member list: {directs:?}");
    let (status, me) = client.with(&designer, Method::GET, "/api/me", json!(null)).await;
    assert_eq!(status, 200);
    assert!(me.get("chat_unread").is_some(), "{me}");
    // A token of an ended run is 401 on a read and on a write.
    let run = designer.split('.').next().unwrap().to_owned();
    let (status, stopped) = client.with(&pm, Method::POST, "/api/users/designer-a/resume", json!({ "new": true })).await;
    assert_eq!(status, 200, "{stopped}");
    let (status, answer) = client.with(&designer, Method::GET, "/api/chat/channels", json!(null)).await;
    assert_eq!((status, answer["error"].as_str()), (401, Some("no_user")), "{answer}");
    assert_eq!(answer["message"], NO_USER);
    let (status, answer) = client.with(&designer, Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0001", "text": "ended" })).await;
    assert_eq!((status, answer["error"].as_str()), (401, Some("no_user")), "{answer}");
    assert_eq!(answer["message"], format!("The run {run} of designer-a is not open; ask the PM."));
    // Hook has no HTTP route.
    let (status, answer) = client.send(Method::POST, "/api/chat/hook", json!({})).await;
    assert_eq!(status, 404, "{answer}");
    assert_eq!(answer["error"], "not_found");
    assert_eq!(answer["message"], "There is no POST /api/chat/hook.");
}

#[actix_web::test]
async fn send_to_a_member_and_the_outbox() {
    let client = Client::new().with_issue().await;
    let pm = token(&client.send(Method::POST, "/api/hello", json!({ "take_over": true })).await);
    // study-a works at T0001-1, with a linked agent: the outbox shows the run and the agent.
    let (status, dispatched) = client.with(&pm, Method::POST, "/api/dispatch", json!({ "task": "T0001-1", "user": "designer-a" })).await;
    assert_eq!(status, 201, "{dispatched}");
    let run = dispatched["run"].as_str().unwrap().to_owned();
    let member = dispatched["token"].as_str().unwrap().to_owned();
    let (status, linked) = client.with(&pm, Method::POST, &format!("/api/runs/{run}/link"), json!({ "agent": "agent-design" })).await;
    assert_eq!(status, 200, "{linked}");
    let (status, answer) = client.with(&pm, Method::POST, "/api/chat/messages", json!({ "to": "designer-a", "text": "hello member" })).await;
    assert_eq!(status, 201, "{answer}");
    let key = answer["key"].as_str().unwrap().to_owned();
    assert_eq!(answer["channel"], "direct:chief:designer-a");
    let (status, messages) = client.with(&pm, Method::GET, "/api/chat/channels/direct%3Achief%3Adesigner-a/messages", json!(null)).await;
    assert_eq!(status, 200, "{messages}");
    assert_eq!(messages["messages"][0]["source"], "chat", "{messages}");
    let (status, outbox) = client.with(&pm, Method::GET, "/api/chat/outbox", json!(null)).await;
    assert_eq!(status, 200, "{outbox}");
    let groups = outbox["groups"].as_array().unwrap();
    let group = groups.iter().find(|g| g["user"]["id"] == "designer-a").expect("study-a group");
    assert_eq!((group["ready"].clone(), group["why_not"].clone(), group["run_open"].clone(), group["task"].clone()), (json!(true), Value::Null, json!(true), json!("T0001-1")), "{outbox}");
    assert_eq!(group["agent"], "agent-design", "{outbox}");
    assert_eq!(group["count"], 1);
    assert_eq!(group["messages"][0]["key"], key.as_str());
    assert_eq!(group["messages"][0]["reason"], "direct");
    let (status, claim) = client.with(&pm, Method::POST, "/api/chat/deliveries/claim", json!({ "user": "designer-a" })).await;
    assert_eq!(status, 200, "{claim}");
    assert_eq!(claim["claimed"][0], key.as_str());
    let (status, sent) = client.with(&pm, Method::POST, "/api/chat/deliveries/sent", json!({ "keys": [key], "how": "wake" })).await;
    assert_eq!(status, 200, "{sent}");
    assert_eq!(sent["changed"], 1);
    // The member's inbox shows it whole; read marks it seen and says marked N.
    let (status, inbox) = client.with(&member, Method::GET, "/api/chat/inbox", json!(null)).await;
    assert_eq!(status, 200, "{inbox}");
    assert_eq!(inbox["count"], 1, "{inbox}");
    assert_eq!(inbox["more"], false);
    assert!(inbox["messages"].as_array().unwrap().iter().any(|m| m["text"] == "hello member"), "{inbox}");
    let (status, read) = client.with(&member, Method::POST, "/api/chat/read", json!({})).await;
    assert_eq!(status, 200, "{read}");
    assert_eq!((read["unread"].clone(), read["marked"].clone()), (json!(0), json!(1)), "{read}");
    {
        let db = rusqlite::Connection::open(client.folder.path().join("pm.db")).unwrap();
        let state: String = db.query_row("SELECT state FROM chat_delivery WHERE message = (SELECT number FROM chat_message WHERE text = 'hello member') AND to_user = 'designer-a'", [], |x| x.get(0)).unwrap();
        assert_eq!(state, "seen");
    }
    // Short forms relative to the caller.
    for (token_opt, body, channel) in [
        (None, json!({ "channel": "pm", "text": "human short pm" }), "direct:chief:human"),
        (None, json!({ "channel": "study-a", "text": "human short member" }), "direct:human:study-a"),
        (None, json!({ "to": "pm", "text": "human to pm" }), "direct:chief:human"),
        (Some(member.as_str()), json!({ "channel": "pm", "text": "member short pm" }), "direct:chief:designer-a"),
        (Some(member.as_str()), json!({ "channel": "study-a", "text": "member short study" }), "direct:designer-a:study-a"),
        (Some(member.as_str()), json!({ "to": "pm", "text": "member to pm" }), "direct:chief:designer-a"),
        (Some(member.as_str()), json!({ "to": "chief", "text": "member to chief" }), "direct:chief:designer-a"),
    ] {
        let (status, answer) = match token_opt {
            Some(t) => client.with(t, Method::POST, "/api/chat/messages", body).await,
            None => client.send(Method::POST, "/api/chat/messages", body).await,
        };
        assert_eq!(status, 201, "{channel}: {answer}");
        assert_eq!(answer["channel"], channel, "{answer}");
    }
    // A member to the user is refused with the words.
    let (status, refused) = client.with(&member, Method::POST, "/api/chat/messages", json!({ "to": "user", "text": "member to user" })).await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["message"], "Only the PM writes to the user directly: ask the PM to pass it on.");
    // A member cannot use the admin routes.
    let (status, refused) = client.with(&member, Method::GET, "/api/chat/outbox", json!(null)).await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["message"], "designer-a (internal-designer) may not do \"chat_outbox\": the PM does.");
}

#[actix_web::test]
async fn the_addresses_and_the_order() {
    let client = Client::new().with_issue().await;
    let pm = token(&client.send(Method::POST, "/api/hello", json!({ "take_over": true })).await);
    let (status, dispatched) = client.with(&pm, Method::POST, "/api/dispatch", json!({ "task": "T0001-1", "user": "designer-a" })).await;
    assert_eq!(status, 201, "{dispatched}");
    let designer = token(&(status, dispatched));
    // Read forms refused in prepare.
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
    // Unknown channel by a member without right: 404 before 403.
    let (status, answer) = client.with(&designer, Method::POST, "/api/chat/read", json!({ "channel": "nope:1" })).await;
    assert_eq!(status, 404, "{answer}");
    assert_eq!(answer["message"], "There is no chat channel #nope:1.");
    let (status, answer) = client.get("/api/chat/channels/nope%3A1").await;
    assert_eq!(status, 404, "{answer}");
    assert_eq!(answer["message"], "There is no chat channel #nope:1.");
    // Settings JSON: absent, null, value, negative, unknown field.
    let (status, answer) = client.send(Method::POST, "/api/chat/channels/issue%3AT0001/settings", json!({ "slow_seconds": -1 })).await;
    assert_eq!(status, 400, "{answer}");
    assert_eq!(answer["message"], "slow_seconds is a number, 0 or more.");
    let (status, answer) = client.send(Method::POST, "/api/chat/channels/issue%3AT0001/settings", json!({ "thread_only": true, "for": 1 })).await;
    assert_eq!(status, 400, "{answer}");
    assert_eq!(answer["error"], "bad_request");
    // Messages of T0001: a root, a second root, a reply.
    let (status, a1) = client.send(Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0001", "text": "one" })).await;
    assert_eq!(status, 201, "{a1}");
    let m1 = a1["key"].as_str().unwrap().to_owned();
    assert_eq!(a1["channel"], "issue:T0001");
    assert!(a1["number"].is_i64() && a1["at"].is_i64() && a1["change"].is_i64(), "{a1}");
    let (status, a2) = client.send(Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0001", "text": "two" })).await;
    assert_eq!(status, 201, "{a2}");
    assert_ne!(a1["key"], a2["key"]);
    let (status, rep) = client.send(Method::POST, "/api/chat/messages", json!({ "thread": m1, "text": "reply" })).await;
    assert_eq!(status, 201, "{rep}");
    assert_eq!(rep["thread"], m1.as_str());
    // The API shapes and a head on every read.
    let heads = |v: &Value, keys: &[&str]| {
        assert!(v["head"].is_object(), "head missing: {v}");
        assert!(v["head"]["mode"].is_string() && v["head"]["change"].is_i64() && v["head"]["read_at"].is_i64(), "head fields: {v}");
        for k in keys {
            assert!(v.get(k).is_some(), "missing {k}: {v}");
        }
    };
    let (status, v) = client.get("/api/chat/channels").await;
    assert_eq!(status, 200, "{v}");
    heads(&v, &["me", "unread_total", "more", "direct", "sprint", "delivery", "issues"]);
    let (status, v) = client.get("/api/chat/channels/issue%3AT0001").await;
    assert_eq!(status, 200, "{v}");
    heads(&v, &["channel"]);
    assert_eq!((v["channel"]["id"].as_str(), v["channel"]["kind"].as_str()), (Some("issue:T0001"), Some("issue")));
    let (status, v) = client.get("/api/chat/channels/issue%3AT0001/messages?limit=50").await;
    assert_eq!(status, 200, "{v}");
    heads(&v, &["channel", "messages", "cursor", "more"]);
    assert!(v["cursor"]["chat"].is_i64() && v["cursor"]["entry"].is_i64());
    let (status, v) = client.get(&format!("/api/chat/messages/{m1}")).await;
    assert_eq!(status, 200, "{v}");
    heads(&v, &["channel", "root", "replies", "cursor"]);
    assert_eq!(v["root"]["key"], m1.as_str());
    assert_eq!(v["replies"].as_array().unwrap().len(), 1);
    let (status, v) = client.get("/api/chat/unread").await;
    assert_eq!(status, 200, "{v}");
    heads(&v, &["total", "mentions", "channels"]);
    let (status, v) = client.with(&pm, Method::GET, "/api/chat/inbox?all=1", json!(null)).await;
    assert_eq!(status, 200, "{v}");
    heads(&v, &["messages", "count", "more"]);
    let (status, v) = client.with(&pm, Method::GET, "/api/chat/outbox", json!(null)).await;
    assert_eq!(status, 200, "{v}");
    heads(&v, &["groups"]);
    let (status, v) = client.with(&pm, Method::GET, "/api/chat/unplaced", json!(null)).await;
    assert_eq!(status, 200, "{v}");
    heads(&v, &["messages"]);
    // Cursors, pages and merge order (a fresh issue with three chat messages).
    let (status, page_issue) = client.send(Method::POST, "/api/items", json!({ "title": "Pages", "template": "tool", "brief": "x" })).await;
    assert_eq!(status, 201, "{page_issue}");
    let mut nums = Vec::new();
    for t in ["p1", "p2", "p3"] {
        let (status, a) = client.send(Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0002", "text": t })).await;
        assert_eq!(status, 201, "{a}");
        nums.push(a["number"].as_i64().unwrap());
    }
    let (status, page) = client.get("/api/chat/channels/issue%3AT0002/messages?limit=2").await;
    assert_eq!(status, 200, "{page}");
    assert_eq!(page["messages"].as_array().unwrap().len(), 2);
    assert_eq!(page["messages"][0]["text"], "p2");
    assert_eq!(page["messages"][1]["text"], "p3");
    assert_eq!((page["more"].clone(), page["cursor"]["chat"].as_i64()), (json!(true), Some(nums[2])));
    let (status, older) = client.get(&format!("/api/chat/channels/issue%3AT0002/messages?before_chat={}", nums[1])).await;
    assert_eq!(status, 200, "{older}");
    assert_eq!(older["messages"].as_array().unwrap().len(), 1);
    assert_eq!(older["messages"][0]["text"], "p1");
    assert_eq!(older["more"], false);
    let (status, after) = client.get(&format!("/api/chat/channels/issue%3AT0002/messages?after_chat={}", nums[0])).await;
    assert_eq!(status, 200, "{after}");
    assert_eq!(after["messages"].as_array().unwrap().len(), 2);
    assert_eq!(after["messages"][0]["text"], "p2");
    assert_eq!(after["more"], false);
    let (status, poll) = client.get(&format!("/api/chat/channels/issue%3AT0002/messages?after_chat=0&limit=2")).await;
    assert_eq!(status, 200, "{poll}");
    assert_eq!(poll["messages"].as_array().unwrap().len(), 2);
    assert_eq!(poll["messages"][0]["text"], "p1");
    assert_eq!((poll["more"].clone(), poll["cursor"]["chat"].as_i64()), (json!(true), Some(nums[1])));
    // Entries and chat messages merged by time; the same answer twice; usable cursors.
    let (status, comment) = client.send(Method::POST, "/api/items/T0001/comments", json!({ "text": "a comment" })).await;
    assert_eq!(status, 201, "{comment}");
    let (_, merged1) = client.get("/api/chat/channels/issue%3AT0001/messages?limit=50").await;
    let (_, merged2) = client.get("/api/chat/channels/issue%3AT0001/messages?limit=50").await;
    assert_eq!(merged1["messages"], merged2["messages"], "the merge order is not stable");
    let msgs = merged1["messages"].as_array().unwrap();
    let times: Vec<i64> = msgs.iter().map(|m| m["at"].as_i64().unwrap()).collect();
    assert!(times.windows(2).all(|w| w[0] <= w[1]), "{times:?}");
    assert!(msgs.iter().any(|m| m["source"] == "entry" && m["kind"] == "comment"), "{merged1}");
    assert!(msgs.iter().any(|m| m["key"] == m1.as_str()), "{merged1}");
    assert!(merged1["cursor"]["entry"].as_i64().unwrap() >= 1);
    // A closed channel: short top-level 409, long 413 before it.
    let (status, answer) = client.send(Method::POST, "/api/chat/channels/issue%3AT0001/settings", json!({ "thread_only": true })).await;
    assert_eq!(status, 200, "{answer}");
    let (status, answer) = client.send(Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0001", "text": "short" })).await;
    assert_eq!(status, 409, "{answer}");
    assert_eq!(answer["error"], "thread_only");
    let (status, answer) = client.send(Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0001", "text": "x".repeat(4001) })).await;
    assert_eq!(status, 413, "{answer}");
    assert_eq!(answer["error"], "too_long");
    let (status, _) = client.send(Method::POST, "/api/chat/channels/issue%3AT0001/settings", json!({ "thread_only": false })).await;
    assert_eq!(status, 200);
    // A private word before a bad version: 422 before 409.
    let (status, answer) = client.send(Method::POST, &format!("/api/chat/messages/{m1}/edit"), json!({ "text": "production", "version": 99 })).await;
    assert_eq!(status, 422, "{answer}");
    assert_eq!(answer["error"], "private_text");
    let (status, answer) = client.send(Method::POST, &format!("/api/chat/messages/{m1}/edit"), json!({ "text": "clean", "version": 99 })).await;
    assert_eq!(status, 409, "{answer}");
    assert_eq!(answer["error"], "version_conflict");
    // A direct of the human and a member: the member reads it, another member does not.
    let (status, hd) = client.send(Method::POST, "/api/chat/messages", json!({ "to": "designer-a", "text": "human to designer" })).await;
    assert_eq!(status, 201, "{hd}");
    let hd_key = hd["key"].as_str().unwrap().to_owned();
    let hd_num = hd["number"].as_i64().unwrap();
    let (status, answer) = client.with(&designer, Method::POST, "/api/chat/read", json!({ "channel": "direct:designer-a:human" })).await;
    assert_eq!(status, 200, "{answer}");
    let (status, answer) = client.with(&designer, Method::POST, "/api/chat/read", json!({ "channel": "issue:T0001" })).await;
    assert_eq!(status, 200, "{answer}");
    // Mirror mode: private word 422 before mirror 423; prepare and permission refusals stand before mirror.
    let (status, answer) = client.send(Method::POST, "/api/mode", json!({ "mode": "mirror" })).await;
    assert_eq!(status, 200, "{answer}");
    let (status, answer) = client.send(Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0002", "text": "production" })).await;
    assert_eq!(status, 422, "{answer}");
    assert_eq!(answer["error"], "private_text");
    let (status, answer) = client.send(Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0002", "text": "clean" })).await;
    assert_eq!(status, 423, "{answer}");
    assert_eq!(answer["error"], "mirror");
    let (status, answer) = client.send(Method::POST, &format!("/api/chat/messages/{hd_key}/decide"), json!({ "option": 0 })).await;
    assert_eq!(status, 423, "{answer}");
    assert_eq!(answer["error"], "mirror");
    let (status, answer) = client.with(&designer, Method::POST, &format!("/api/chat/messages/{hd_key}/decide"), json!({ "option": 0 })).await;
    assert_eq!(status, 403, "{answer}");
    assert_eq!(answer["message"], "Only the user answers a question to him.");
    let (status, answer) = client.with(&pm, Method::POST, "/api/chat/read", json!({ "keys": [hd_key] })).await;
    assert_eq!(status, 403, "{answer}");
    assert_eq!(answer["message"], "#direct:designer-a:human is between designer-a and human.");
    let (status, answer) = client.send(Method::POST, "/api/chat/read", json!({ "keys": [hd_key] })).await;
    assert_eq!(status, 423, "{answer}");
    let (status, answer) = client.send(Method::POST, "/api/chat/channels/issue%3AT0002/settings", json!({ "thread_only": true })).await;
    assert_eq!(status, 423, "{answer}");
    let (status, answer) = client.send(Method::POST, "/api/mode", json!({ "mode": "service" })).await;
    assert_eq!(status, 200, "{answer}");
    // Permission before words: the conductor posting a private word is 403, not 422.
    let conductor = Actor { user: "conductor".into(), run: None };
    let refused = client.service.request(&conductor, &Request::ChatMessage { post: PostMessage { channel: Some("issue:T0001".into()), to: None, thread: None, text: "production".into(), ask: None } }).unwrap_err();
    assert_eq!((refused.error, refused.message.as_str()), (Code::NotAllowed, "conductor may not comment: ask the PM."));
    // Resolve before permission: a member quoting an unknown key gets 404, not 403.
    let (status, answer) = client.with(&designer, Method::PATCH, "/api/items/T0001", json!({ "version": 1, "priority": "high", "told_from": "m999" })).await;
    assert_eq!(status, 404, "{answer}");
    assert_eq!(answer["message"], "There is no message m999.");
    // Read by keys refused in prepare: unplaced, group entry, with another field, missing; 403 another's direct before mirror.
    let chat = client.folder.path().join("chat");
    std::fs::create_dir_all(&chat).unwrap();
    std::fs::write(chat.join("101.json"), json!({ "at": 1, "tool_use_id": "toolu_ord", "session_id": "zzzzzzzz", "to": "pm", "message": "unplaced for order" }).to_string()).unwrap();
    assert_eq!(client.service.take_chat_hook().unwrap(), 1);
    let (_, unp) = client.with(&pm, Method::GET, "/api/chat/unplaced", json!(null)).await;
    let unp_key = unp["messages"][0]["key"].as_str().unwrap().to_owned();
    let remedy = format!("{unp_key} is not in a channel: pm chat move {unp_key} <channel> first.");
    let (status, answer) = client.send(Method::POST, "/api/chat/read", json!({ "keys": [unp_key] })).await;
    assert_eq!((status, answer["message"].as_str()), (400, Some(remedy.as_str())), "{answer}");
    let (status, answer) = client.send(Method::POST, "/api/chat/read", json!({ "thread": unp_key })).await;
    assert_eq!((status, answer["message"].as_str()), (400, Some(remedy.as_str())), "{answer}");
    let (status, answer) = client.get(&format!("/api/chat/messages/{unp_key}")).await;
    assert_eq!((status, answer["message"].as_str()), (400, Some(remedy.as_str())), "{answer}");
    let gkey = {
        let db = rusqlite::Connection::open(client.folder.path().join("pm.db")).unwrap();
        let next: i64 = db.query_row("SELECT coalesce(max(number), 0) + 1 FROM entry", [], |x| x.get(0)).unwrap();
        db.execute_batch("INSERT INTO item (id, kind, position, title, state) VALUES ('G0001', 'group', 99, 'A group', 'todo')").unwrap();
        db.execute("INSERT INTO entry (number, item, at, user, kind, text, version) VALUES (?1, 'G0001', 1, 'human', 'comment', 'group note', 1)", [next]).unwrap();
        format!("e{next}")
    };
    let no_channel = format!("{gkey} is not in a channel.");
    for body in [json!({ "keys": [gkey] }), json!({ "thread": gkey })] {
        let (status, answer) = client.send(Method::POST, "/api/chat/read", body).await;
        assert_eq!((status, answer["message"].as_str()), (400, Some(no_channel.as_str())), "{answer}");
    }
    let (status, answer) = client.get(&format!("/api/chat/messages/{gkey}")).await;
    assert_eq!((status, answer["message"].as_str()), (400, Some(no_channel.as_str())), "{answer}");
    let (status, answer) = client.send(Method::POST, "/api/chat/messages", json!({ "thread": gkey, "text": "reply" })).await;
    assert_eq!((status, answer["message"].as_str()), (400, Some(no_channel.as_str())), "{answer}");
    let (status, answer) = client.send(Method::POST, "/api/chat/read", json!({ "keys": [m1], "channel": "issue:T0001" })).await;
    assert_eq!((status, answer["message"].as_str()), (400, Some("Give keys, or a channel or a thread, not both.")), "{answer}");
    let (status, answer) = client.send(Method::POST, "/api/chat/read", json!({ "keys": ["m999"] })).await;
    assert_eq!((status, answer["message"].as_str()), (404, Some("There is no message m999.")), "{answer}");
    let (status, answer) = client.send(Method::POST, "/api/chat/read", json!({ "thread": m1, "up_to_chat": 3 })).await;
    assert_eq!((status, answer["message"].as_str()), (400, Some("A thread read knows only following.")), "{answer}");
    let (status, answer) = client.send(Method::POST, "/api/chat/read", json!({ "channel": "issue:T0001", "thread": m1 })).await;
    assert_eq!((status, answer["message"].as_str()), (400, Some("Give a channel or a thread, not both.")), "{answer}");
    let (status, answer) = client.send(Method::POST, "/api/chat/read", json!({ "channel": "issue:T0001", "following": true })).await;
    assert_eq!((status, answer["message"].as_str()), (400, Some("Following is of a thread.")), "{answer}");
    // Closed channel before too fast (409 before 429): 20 replies in a thread-only channel, then a top-level message.
    let (status, _) = client.send(Method::POST, "/api/items", json!({ "title": "Closed", "template": "tool", "brief": "x" })).await;
    assert_eq!(status, 201);
    let (status, _) = client.send(Method::PATCH, "/api/items/T0003", json!({ "version": 1, "estimate_h": 4 })).await;
    assert_eq!(status, 200);
    let (status, disp) = client.with(&pm, Method::POST, "/api/dispatch", json!({ "task": "T0003-1", "user": "designer-b" })).await;
    assert_eq!(status, 201, "{disp}");
    let java = token(&(status, disp));
    let (status, root) = client.send(Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0003", "text": "root" })).await;
    assert_eq!(status, 201, "{root}");
    let root_key = root["key"].as_str().unwrap().to_owned();
    let (status, _) = client.send(Method::POST, "/api/chat/channels/issue%3AT0003/settings", json!({ "thread_only": true })).await;
    assert_eq!(status, 200);
    for i in 0..20 {
        let (status, a) = client.with(&java, Method::POST, "/api/chat/messages", json!({ "thread": root_key, "text": format!("r{i}") })).await;
        assert_eq!(status, 201, "{a}");
    }
    let (status, answer) = client.with(&java, Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0003", "text": "top" })).await;
    assert_eq!((status, answer["error"].as_str()), (409, Some("thread_only")), "{answer}");
    // Too fast before an unknown mention (429 before 404).
    let (status, _) = client.send(Method::POST, "/api/items", json!({ "title": "Flood", "template": "tool", "brief": "x" })).await;
    assert_eq!(status, 201);
    let (status, _) = client.send(Method::PATCH, "/api/items/T0004", json!({ "version": 1, "estimate_h": 4 })).await;
    assert_eq!(status, 200);
    let (status, disp) = client.with(&pm, Method::POST, "/api/dispatch", json!({ "task": "T0004-1", "user": "designer-c" })).await;
    assert_eq!(status, 201, "{disp}");
    let runtime = token(&(status, disp));
    for i in 0..20 {
        let (status, a) = client.with(&runtime, Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0004", "text": format!("f{i}") })).await;
        assert_eq!(status, 201, "{a}");
    }
    let (status, answer) = client.with(&runtime, Method::POST, "/api/chat/messages", json!({ "channel": "issue:T0004", "text": "@nobody" })).await;
    assert_eq!((status, answer["error"].as_str()), (429, Some("too_fast")), "{answer}");
    let words = answer["message"].as_str().unwrap();
    let wait = words
        .strip_prefix("Too fast in #issue:T0004: wait ")
        .and_then(|rest| rest.strip_suffix(" seconds (more than 20 messages a minute)."))
        .and_then(|n| n.parse::<i64>().ok());
    assert!(wait.is_some_and(|n| (1..=60).contains(&n)), "{answer}");
    // A how on claim is ignored: the claim records no way of delivery.
    let (status, claim) = client.with(&pm, Method::POST, "/api/chat/deliveries/claim", json!({ "user": "designer-a", "how": "wake" })).await;
    assert_eq!(status, 200, "{claim}");
    assert!(claim["claimed"].as_array().unwrap().iter().any(|k| k.as_str() == Some(hd_key.as_str())), "{claim}");
    {
        let db = rusqlite::Connection::open(client.folder.path().join("pm.db")).unwrap();
        let how: Option<String> = db.query_row("SELECT how FROM chat_delivery WHERE message = ?1 AND to_user = 'designer-a'", [hd_num], |x| x.get(0)).unwrap();
        assert_eq!(how, None, "claim recorded how");
    }
    // A how on failed, retry or drop is ignored too: only sent records the way of delivery.
    let (status, failed) = client.with(&pm, Method::POST, "/api/chat/deliveries/failed", json!({ "keys": [hd_key], "how": "wake", "why": "no answer" })).await;
    assert_eq!(status, 200, "{failed}");
    {
        let db = rusqlite::Connection::open(client.folder.path().join("pm.db")).unwrap();
        let row: (String, Option<String>) = db.query_row("SELECT state, how FROM chat_delivery WHERE message = ?1 AND to_user = 'designer-a'", [hd_num], |x| Ok((x.get(0)?, x.get(1)?))).unwrap();
        assert_eq!((row.0.as_str(), row.1.as_deref()), ("failed", None), "failed recorded how");
    }
    let (status, retry) = client.with(&pm, Method::POST, "/api/chat/deliveries/retry", json!({ "keys": [hd_key], "how": "manual" })).await;
    assert_eq!(status, 200, "{retry}");
    {
        let db = rusqlite::Connection::open(client.folder.path().join("pm.db")).unwrap();
        let row: (String, Option<String>) = db.query_row("SELECT state, how FROM chat_delivery WHERE message = ?1 AND to_user = 'designer-a'", [hd_num], |x| Ok((x.get(0)?, x.get(1)?))).unwrap();
        assert_eq!((row.0.as_str(), row.1.as_deref()), ("pending", None), "retry recorded how");
    }
    let (status, claim) = client.with(&pm, Method::POST, "/api/chat/deliveries/claim", json!({ "user": "designer-a" })).await;
    assert_eq!(status, 200, "{claim}");
    let (status, drop) = client.with(&pm, Method::POST, "/api/chat/deliveries/drop", json!({ "keys": [hd_key], "how": "wake", "why": "not needed" })).await;
    assert_eq!(status, 200, "{drop}");
    {
        let db = rusqlite::Connection::open(client.folder.path().join("pm.db")).unwrap();
        let row: (String, Option<String>) = db.query_row("SELECT state, how FROM chat_delivery WHERE message = ?1 AND to_user = 'designer-a'", [hd_num], |x| Ok((x.get(0)?, x.get(1)?))).unwrap();
        assert_eq!((row.0.as_str(), row.1.as_deref()), ("dropped", None), "drop recorded how");
    }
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
    // Nothing was written by the refused message.
    let (_, messages) = client.get("/api/chat/channels/issue%3AT0001/messages?limit=200").await;
    assert_eq!(messages["messages"].as_array().unwrap().len(), 20, "{messages}");
}



#[actix_web::test]
async fn the_conductor_path() {
    let client = Client::new().with_issue().await;
    let pm = token(&client.send(Method::POST, "/api/hello", json!({ "take_over": true })).await);
    // HTTP with a PM token: outbox, claim, sent.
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
    // HTTP with a PM token: failed, retry, failed, drop.
    let (status, answer) = client.with(&pm, Method::POST, "/api/chat/messages", json!({ "to": "designer-a", "text": "fail me" })).await;
    assert_eq!(status, 201, "{answer}");
    let key2 = answer["key"].as_str().unwrap().to_owned();
    let (status, claim) = client.with(&pm, Method::POST, "/api/chat/deliveries/claim", json!({ "user": "designer-a" })).await;
    assert_eq!(status, 200, "{claim}");
    assert_eq!(claim["claimed"][0], key2.as_str());
    let (status, failed) = client.with(&pm, Method::POST, "/api/chat/deliveries/failed", json!({ "keys": [key2], "why": "no answer" })).await;
    assert_eq!(status, 200, "{failed}");
    assert_eq!(failed["changed"], 1);
    let (status, retry) = client.with(&pm, Method::POST, "/api/chat/deliveries/retry", json!({ "keys": [key2] })).await;
    assert_eq!(status, 200, "{retry}");
    let (status, claim) = client.with(&pm, Method::POST, "/api/chat/deliveries/claim", json!({ "user": "designer-a" })).await;
    assert_eq!(status, 200, "{claim}");
    let (status, _) = client.with(&pm, Method::POST, "/api/chat/deliveries/failed", json!({ "keys": [key2], "why": "still no" })).await;
    assert_eq!(status, 200);
    let (status, dropped) = client.with(&pm, Method::POST, "/api/chat/deliveries/drop", json!({ "keys": [key2], "why": "not needed" })).await;
    assert_eq!(status, 200, "{dropped}");
    assert_eq!(dropped["changed"], 1);
    let (_, changes) = client.with(&pm, Method::GET, "/api/changes?user=chief&last=50", json!(null)).await;
    let deliveries: Vec<&Value> = changes["changes"].as_array().unwrap().iter().filter(|c| c["verb"] == "chat_delivery").collect();
    assert_eq!(deliveries.len(), 8, "{changes}");
    assert!(deliveries.iter().all(|c| c["user"] == "chief"), "{changes}");
    // The conductor in process: the same answers through store::send, with change rows of the conductor user.
    let conductor = Actor { user: "conductor".into(), run: None };
    let (status, answer) = client.with(&pm, Method::POST, "/api/chat/messages", json!({ "to": "study-a", "text": "cond one" })).await;
    assert_eq!(status, 201, "{answer}");
    let c1 = answer["key"].as_str().unwrap().to_owned();
    let claimed = client.service.request(&conductor, &Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: Some("study-a".into()), keys: None, how: None, why: None } }).unwrap();
    assert_eq!(claimed.more["claimed"], json!([c1.clone()]));
    let sent = client.service.request(&conductor, &Request::ChatDelivery { delivery: DeliveryAct { act: "sent".into(), user: None, keys: Some(vec![c1.clone()]), how: Some(How::Manual), why: None } }).unwrap();
    assert_eq!(sent.more["changed"], 1);
    let (status, answer) = client.with(&pm, Method::POST, "/api/chat/messages", json!({ "to": "study-a", "text": "cond two" })).await;
    assert_eq!(status, 201, "{answer}");
    let c2 = answer["key"].as_str().unwrap().to_owned();
    let claim = client.service.request(&conductor, &Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: Some("study-a".into()), keys: None, how: None, why: None } }).unwrap();
    assert_eq!(claim.more["claimed"], json!([c2.clone()]));
    let failed = client.service.request(&conductor, &Request::ChatDelivery { delivery: DeliveryAct { act: "failed".into(), user: None, keys: Some(vec![c2.clone()]), how: None, why: Some("no answer".into()) } }).unwrap();
    assert_eq!(failed.more["changed"], 1);
    let retry = client.service.request(&conductor, &Request::ChatDelivery { delivery: DeliveryAct { act: "retry".into(), user: None, keys: Some(vec![c2.clone()]), how: None, why: None } }).unwrap();
    assert_eq!(retry.more["changed"], 1);
    let claim = client.service.request(&conductor, &Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: Some("study-a".into()), keys: None, how: None, why: None } }).unwrap();
    assert_eq!(claim.more["claimed"], json!([c2.clone()]));
    let _ = client.service.request(&conductor, &Request::ChatDelivery { delivery: DeliveryAct { act: "failed".into(), user: None, keys: Some(vec![c2.clone()]), how: None, why: Some("still no".into()) } }).unwrap();
    let drop = client.service.request(&conductor, &Request::ChatDelivery { delivery: DeliveryAct { act: "drop".into(), user: None, keys: Some(vec![c2.clone()]), how: None, why: Some("done".into()) } }).unwrap();
    assert_eq!(drop.more["changed"], 1);
    let (_, changes) = client.with(&pm, Method::GET, "/api/changes?user=conductor&last=50", json!(null)).await;
    let deliveries: Vec<&Value> = changes["changes"].as_array().unwrap().iter().filter(|c| c["verb"] == "chat_delivery").collect();
    assert_eq!(deliveries.len(), 8, "{changes}");
    assert!(deliveries.iter().all(|c| c["user"] == "conductor"), "{changes}");
    {
        let db = rusqlite::Connection::open(client.folder.path().join("pm.db")).unwrap();
        let (runs, kind, name, role): (i64, String, String, Option<String>) = db
            .query_row(
                "SELECT (SELECT count(*) FROM run WHERE user = 'conductor'), kind, name, role FROM user WHERE id = 'conductor'",
                [],
                |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?, x.get(3)?)),
            )
            .unwrap();
        assert_eq!((runs, kind.as_str(), name.as_str(), role), (0, "system", "调度器", None), "the conductor wrote a token or is no system user");
    }
    // A member and the human cannot act for the conductor.
    let (status, answer) = client.with(&pm, Method::POST, "/api/dispatch", json!({ "task": "T0001-1", "role": "internal-designer" })).await;
    assert_eq!(status, 201, "{answer}");
    let member = token(&(status, answer));
    let (status, refused) = client.with(&member, Method::POST, "/api/chat/deliveries/claim", json!({ "user": "designer-a" })).await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["message"], "designer-a (internal-designer) may not do \"chat_delivery\": the PM does.");
    let (status, refused) = client.send(Method::POST, "/api/chat/deliveries/claim", json!({ "user": "designer-a" })).await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["message"], "human may not do \"chat_delivery\": the PM does.");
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
