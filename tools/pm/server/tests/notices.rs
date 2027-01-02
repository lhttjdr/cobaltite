//! Public-surface notices over HTTP (DESIGN.md, 18.5, 18.6, 18.8): /api/notices, /api/brief, /api/dispatch,
//! /api/issues, /api/items?with=notices, submit and try, Move, catalog reload and the SURFACES line.

use actix_web::http::Method;
use actix_web::{App, test};
use pm_server::{Paths, Service, routes, server};
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const HOST: &str = "127.0.0.1:8766";

struct Client {
    service: Service,
    folder: tempfile::TempDir,
}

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

impl Client {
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
        copy_agents(&own, &repository);
        let people = include_str!("../../core/tests/support/people.toml");
        std::fs::write(tools.join("people.toml"), people).unwrap();
        std::fs::create_dir_all(repository.join(".claude/ledger/selfcheck")).unwrap();
        std::fs::create_dir_all(repository.join(".claude/ledger/it")).unwrap();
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
        service.copies_go_away();
        Client { folder, service }
    }

    async fn ask(
        &self,
        token: Option<&str>,
        human: bool,
        method: Method,
        path: &str,
        body: Value,
    ) -> (u16, Value) {
        let app = test::init_service(App::new().configure(routes(self.service.clone()))).await;
        let is_get = method == Method::GET;
        let mut request = test::TestRequest::with_uri(path)
            .method(method)
            .insert_header(("Host", HOST));
        let bearer = token.map(|t| format!("Bearer {t}"));
        if let Some(b) = &bearer {
            request = request.insert_header(("Authorization", b.as_str()));
        }
        if human {
            request = request
                .insert_header(("X-PM-Request", "1"))
                .insert_header(("Origin", format!("http://{HOST}")));
        }
        if !is_get {
            let text = if body.is_null() {
                String::new()
            } else {
                body.to_string()
            };
            request = request.set_payload(text);
        }
        let (status, bytes) = match test::try_call_service(&app, request.to_request()).await {
            Ok(answer) => (answer.status(), test::read_body(answer).await),
            Err(error) => {
                let answer = error.error_response();
                (
                    answer.status(),
                    actix_web::body::to_bytes(answer.into_body()).await.unwrap(),
                )
            }
        };
        (
            status.as_u16(),
            serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("{path}: {e}: {bytes:?}")),
        )
    }

    async fn human(&self, method: Method, path: &str, body: Value) -> (u16, Value) {
        self.ask(None, true, method, path, body).await
    }

    async fn get(&self, path: &str) -> (u16, Value) {
        self.ask(None, false, Method::GET, path, Value::Null).await
    }

    async fn with(&self, token: &str, method: Method, path: &str, body: Value) -> (u16, Value) {
        self.ask(Some(token), false, method, path, body).await
    }

    async fn pm(&self) -> String {
        let (_, answer) = self
            .ask(None, false, Method::POST, "/api/hello", json!({}))
            .await;
        answer["token"].as_str().unwrap().to_owned()
    }

    /// A tool issue T#### with estimate and a claim; returns its id.
    async fn make_issue(&self, pm: &str, title: &str, claim: &str) -> String {
        let (_, answer) = self
            .with(
                pm,
                Method::POST,
                "/api/items",
                json!({ "title": title, "template": "tool" }),
            )
            .await;
        let id = answer["id"].as_str().unwrap().to_owned();
        assert_eq!(
            self.with(
                pm,
                Method::PATCH,
                &format!("/api/items/{id}"),
                json!({ "version": 1, "estimate_h": 4 }),
            )
            .await
            .0,
            200
        );
        assert_eq!(
            self.with(
                pm,
                Method::POST,
                &format!("/api/items/{id}/claims"),
                json!({ "pattern": claim }),
            )
            .await
            .0,
            201
        );
        id
    }

    /// Brings the design of the issue through and starts the code task; gives the author's token.
    async fn code_author(&self, pm: &str, issue: &str) -> String {
        let design = format!("{issue}-1");
        let (_, a) = self
            .with(
                pm,
                Method::POST,
                "/api/dispatch",
                json!({ "task": design, "role": "internal-designer" }),
            )
            .await;
        let a = a["token"].as_str().unwrap().to_owned();
        self.with(
            &a,
            Method::POST,
            &format!("/api/tasks/{design}/start"),
            json!({}),
        )
        .await;
        self.with(
            &a,
            Method::POST,
            &format!("/api/tasks/{design}/submit"),
            json!({ "what": "design", "commits": ["a1"] }),
        )
        .await;
        let (_, r) = self
            .with(pm, Method::POST, "/api/dispatch", json!({ "task": design }))
            .await;
        let r = r["token"].as_str().unwrap().to_owned();
        assert_eq!(
            self.with(
                &r,
                Method::POST,
                &format!("/api/tasks/{design}/pass"),
                json!({ "what": "ok" })
            )
            .await
            .0,
            200
        );
        let code = format!("{issue}-2");
        let (_, a) = self
            .with(
                pm,
                Method::POST,
                "/api/dispatch",
                json!({ "task": code, "role": "runtime-engineer" }),
            )
            .await;
        let a = a["token"].as_str().unwrap().to_owned();
        self.with(
            &a,
            Method::POST,
            &format!("/api/tasks/{code}/start"),
            json!({}),
        )
        .await;
        a
    }

    async fn put_result(&self, issue: &str, text: &str) {
        let (_, item) = self.get(&format!("/api/items/{issue}?with=sections")).await;
        let version = item["sections"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|s| s["name"] == "Result")
            .and_then(|s| s["version"].as_i64());
        let body = match version {
            Some(v) => json!({ "text": text, "version": v }),
            None => json!({ "text": text }),
        };
        let (status, refused) = self
            .human(
                Method::PUT,
                &format!("/api/items/{issue}/sections/Result"),
                body,
            )
            .await;
        assert_eq!(status, 200, "{refused}");
    }
}

#[actix_web::test]
async fn try_submit_and_submit_lines() {
    let client = Client::new();
    let pm = client.pm().await;
    let issue = client.make_issue(&pm, "A", "tools/pm/**").await;
    let author = client.code_author(&pm, &issue).await;
    let task = format!("{issue}-2");
    client.put_result(&issue, "Done without a block.\n").await;
    // The try names the missing block and writes nothing.
    let (status, answer) = client
        .with(
            &author,
            Method::POST,
            &format!("/api/tasks/{task}/submit/try"),
            json!({ "what": "x" }),
        )
        .await;
    assert_eq!(status, 200);
    assert_eq!(
        answer["missing"],
        json!([
            "The Result has no Public surface block: write \"Public surface: none\", or one \"- \" line for each changed surface."
        ])
    );
    let before = client.get("/api/health").await.1["change"].clone();
    // The submit is refused with the same lines and changes nothing.
    let (status, refused) = client
        .with(
            &author,
            Method::POST,
            &format!("/api/tasks/{task}/submit"),
            json!({ "what": "x", "commits": ["1a2b3c4d5e"] }),
        )
        .await;
    assert_eq!(status, 422);
    assert_eq!(refused["error"], "surface_invalid");
    assert_eq!(refused["message"], format!("{task} is not handed over:"));
    assert_eq!(
        refused["details"][0],
        "The Result has no Public surface block: write \"Public surface: none\", or one \"- \" line for each changed surface."
    );
    assert_eq!(client.get("/api/health").await.1["change"], before);
    // A valid block: the try finds nothing; the submit makes one notice.
    client
        .put_result(
            &issue,
            "Done.\nPublic surface:\n- files: tools/pm/core/a.rs | codes: UCA040 | fronts: run, java | dialects: MF, IBM\n",
        )
        .await;
    let (_, answer) = client
        .with(
            &author,
            Method::POST,
            &format!("/api/tasks/{task}/submit/try"),
            json!({ "what": "x" }),
        )
        .await;
    assert_eq!(answer["missing"], json!([]));
    let (_, answer) = client
        .with(
            &author,
            Method::POST,
            &format!("/api/tasks/{task}/submit"),
            json!({ "what": "x", "commits": ["1a2b3c4d5e"] }),
        )
        .await;
    assert_eq!(answer["notices"], 1);
    // The pending notice is in /api/notices with state=pending, and hidden by default.
    assert_eq!(client.get("/api/notices").await.1["notices"], json!([]));
    let (status, pending) = client.get("/api/notices?state=pending").await;
    assert_eq!(status, 200);
    let n = &pending["notices"][0];
    assert_eq!(n["task"], task.as_str());
    assert_eq!(n["state"], "pending");
    assert_eq!(n["user"]["id"], "runtime-a");
    assert_eq!(
        n["text"],
        "- files: tools/pm/core/a.rs | codes: UCA040 | fronts: run, java | dialects: MF, IBM"
    );
    assert_eq!(n["fronts"], json!(["run", "java"]));
    assert_eq!(n["dialects"], json!(["MF", "IBM"]));
    assert_eq!(n["codes"], json!(["UCA040"]));
    assert_eq!(pending["head"]["mode"], "service");
}

#[actix_web::test]
async fn try_invalid() {
    let client = Client::new();
    let pm = client.pm().await;
    let issue = client.make_issue(&pm, "Try invalid", "tools/pm/**").await;
    let author = client.code_author(&pm, &issue).await;
    let task = format!("{issue}-2");
    client
        .put_result(
            &issue,
            "Public surface:\n- files: tools/pm/core/a.rs | fronts: analysis | dialects: MF\n- files: crates/x | fronts: run\n",
        )
        .await;
    let before = client.get("/api/health").await.1["change"].clone();
    let (status, answer) = client
        .with(
            &author,
            Method::POST,
            &format!("/api/tasks/{task}/submit/try"),
            json!({ "what": "x" }),
        )
        .await;
    assert_eq!(status, 200, "{answer}");
    let faults = json!([
        "Public surface, item 1: fronts has \"analysis\": write run, compiled, java, check, lint, graph, format, all or none.",
        "Public surface, item 2: dialects is missing: write all, none, or the dialects the change touches."
    ]);
    assert_eq!(answer["missing"], faults);
    assert_eq!(client.get("/api/health").await.1["change"], before);
    let (status, refused) = client
        .with(
            &author,
            Method::POST,
            &format!("/api/tasks/{task}/submit"),
            json!({ "what": "x", "commits": ["1a2b3c4d5e"] }),
        )
        .await;
    assert_eq!(status, 422);
    assert_eq!(refused["error"], "surface_invalid");
    assert_eq!(refused["message"], format!("{task} is not handed over:"));
    assert_eq!(refused["details"], faults);
    assert_eq!(client.get("/api/health").await.1["change"], before);
}

#[actix_web::test]
async fn move_submit_refused_and_pass() {
    let client = Client::new();
    let pm = client.pm().await;
    let issue = client.make_issue(&pm, "Move", "tools/pm/**").await;
    let author = client.code_author(&pm, &issue).await;
    let task = format!("{issue}-2");
    // Move doing->review with a missing block: refused 422, nothing written.
    let before = client.get("/api/health").await.1["change"].clone();
    let (status, refused) = client
        .human(
            Method::POST,
            &format!("/api/tasks/{task}/move"),
            json!({ "transition": "submit", "what": "done" }),
        )
        .await;
    assert_eq!(status, 422);
    assert_eq!(refused["error"], "surface_invalid");
    assert_eq!(refused["message"], format!("{task} is not handed over:"));
    assert_eq!(client.get("/api/health").await.1["change"], before);
    let _ = author;
    // A valid block through Move: pending, commits [], user the open author.
    client.put_result(&issue, "Public surface: none\n").await;
    // The author of code is runtime-a; human moves the card.
    let (status, moved) = client
        .human(
            Method::POST,
            &format!("/api/tasks/{task}/move"),
            json!({ "transition": "submit", "what": "done" }),
        )
        .await;
    assert_eq!(status, 200, "{moved}");
    assert_eq!(moved["state"], "review");
    assert_eq!(moved["notices"], 0);
    // Move pass: accepts the pending submit before done.
    let (_, pending) = client.get("/api/notices?state=pending&task=").await;
    let _ = pending;
    let (status, passed) = client
        .human(
            Method::POST,
            &format!("/api/tasks/{task}/move"),
            json!({ "transition": "pass", "what": "read" }),
        )
        .await;
    assert_eq!(status, 200, "{passed}");
    assert_eq!(passed["state"], "done");
    assert_eq!(passed["notices"], 0);
    // A second issue with a notice, then Move put_back: pending superseded, notices 0.
    let second = client.make_issue(&pm, "Move 2", "tools/other/**").await;
    let author2 = client.code_author(&pm, &second).await;
    client
        .with(
            &pm,
            Method::POST,
            &format!("/api/items/{second}/waivers"),
            json!({ "rule": "claim_overlap", "why": "test" }),
        )
        .await;
    let _ = author2;
    let t2 = format!("{second}-2");
    client
        .put_result(
            &second,
            "Public surface:\n- files: tools/other/a.rs | fronts: run | dialects: MF\n",
        )
        .await;
    let (_, moved) = client
        .human(
            Method::POST,
            &format!("/api/tasks/{t2}/move"),
            json!({ "transition": "submit", "what": "done" }),
        )
        .await;
    assert_eq!(moved["notices"], 1);
    let (_, back) = client
        .human(
            Method::POST,
            &format!("/api/tasks/{t2}/move"),
            json!({ "transition": "return", "why": "again" }),
        )
        .await;
    assert_eq!(back["notices"], 0);
    assert_eq!(
        client.get(&format!("/api/items/{t2}")).await.1["state"],
        "returned"
    );
    let (_, answer) = client.get("/api/notices?state=superseded").await;
    assert_eq!(answer["notices"].as_array().unwrap().len(), 1);
}

#[actix_web::test]
async fn notices_query_filters_and_errors() {
    let client = Client::new();
    let pm = client.pm().await;
    let issue = client.make_issue(&pm, "Query", "tools/pm/**").await;
    let author = client.code_author(&pm, &issue).await;
    let task = format!("{issue}-2");
    client
        .put_result(
            &issue,
            "Public surface:\n- files: tools/pm/core/a.rs | codes: UCA040 | fronts: run | dialects: MF\n\
- files: tools/pm/server/b.rs | fronts: check | dialects: all\n",
        )
        .await;
    let (_, answer) = client
        .with(
            &author,
            Method::POST,
            &format!("/api/tasks/{task}/submit"),
            json!({ "what": "x", "commits": ["1a2b3c4d5e"] }),
        )
        .await;
    assert_eq!(answer["notices"], 2);
    // Pending only; state=all; task and issue filters.
    let (_, all) = client
        .get(&format!("/api/notices?state=all&task={task}"))
        .await;
    assert_eq!(all["notices"].as_array().unwrap().len(), 2);
    assert_eq!(all["notices"][0]["number"], 2);
    assert_eq!(all["notices"][1]["number"], 1);
    let (_, by_issue) = client
        .get(&format!("/api/notices?state=pending&issue={issue}"))
        .await;
    assert_eq!(by_issue["notices"].as_array().unwrap().len(), 2);
    // q repeatable, AND; path/glob/folder/code; case.
    for (query, count) in [
        ("q=tools/pm/core/a.rs", 1),
        ("q=tools/pm", 2),
        ("q=tools/pm/*", 2),
        ("q=tools/pm/**&q=UCA040", 1),
        ("q=uca040", 1),
        ("q=nope", 0),
    ] {
        let (_, found) = client.get(&format!("/api/notices?state=all&{query}")).await;
        assert_eq!(found["notices"].as_array().unwrap().len(), count, "{query}");
    }
    // Limit and paging.
    let (_, page) = client.get("/api/notices?state=pending&limit=1").await;
    assert_eq!(page["notices"].as_array().unwrap().len(), 1);
    assert_eq!(page["notices"][0]["number"], 2);
    assert_eq!(page["next"], 2);
    let (_, next) = client
        .get("/api/notices?state=pending&limit=1&after=2")
        .await;
    assert_eq!(next["notices"][0]["number"], 1);
    assert!(next["next"].is_null());
    // The bad requests of 18.5.
    for (path, message) in [
        (
            "/api/notices?state=foo",
            "state is accepted, pending, superseded or all.",
        ),
        ("/api/notices?limit=0", "limit is a number of 1 to 200."),
        ("/api/notices?limit=201", "limit is a number of 1 to 200."),
        ("/api/notices?limit=x", "limit is a number of 1 to 200."),
        ("/api/notices?after=x", "after is a number."),
        (
            "/api/notices?colour=1",
            "colour is not known: q, task, issue, state, after, limit.",
        ),
    ] {
        let (status, refused) = client.get(path).await;
        assert_eq!(
            (status, refused["error"].as_str()),
            (400, Some("bad_request")),
            "{path}"
        );
        assert_eq!(refused["message"], message, "{path}");
    }
    // Items with=notices and issue page blocks.
    let (_, item) = client.get(&format!("/api/items/{task}?with=notices")).await;
    assert_eq!(item["notices"].as_array().unwrap().len(), 2);
    let (_, issue_answer) = client
        .get(&format!("/api/items/{issue}?with=notices"))
        .await;
    assert_eq!(issue_answer["notices"].as_array().unwrap().len(), 2);
    let (status, refused) = client.get(&format!("/api/items/{task}?with=cost")).await;
    assert_eq!(status, 400);
    assert!(refused["message"].as_str().unwrap().contains("notices"));
    let (_, page) = client.get(&format!("/api/issues/{issue}")).await;
    assert_eq!(page["surface_notices"].as_array().unwrap().len(), 2);
    assert!(
        page["notices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|n| n["code"] == "no_epic"),
        "the board warnings stay"
    );
    assert!(page["relevant_notices"].is_array());
}

#[actix_web::test]
async fn brief_dispatch_and_relevance() {
    let client = Client::new();
    let pm = client.pm().await;
    // A brief without a task has no notices keys (SN-093).
    let (status, no_task) = client
        .ask(Some(&pm), false, Method::GET, "/api/brief", Value::Null)
        .await;
    assert_eq!(status, 200, "{no_task}");
    for key in ["notices", "notices_more", "notices_term"] {
        assert!(no_task.get(key).is_none(), "{key} in {no_task}");
    }
    // Issue T0001 with a notice about tools/pm/core/changed.rs, accepted by a pass through Move.
    let first = client.make_issue(&pm, "First", "tools/pm/core/**").await;
    let a1 = client.code_author(&pm, &first).await;
    client
        .put_result(
            &first,
            "Public surface:\n- files: tools/pm/core/changed.rs | codes: UCA040 | fronts: run, java | dialects: MF, IBM\n",
        )
        .await;
    client
        .with(
            &a1,
            Method::POST,
            &format!("/api/tasks/{first}-2/submit"),
            json!({ "what": "x", "commits": ["1a2b3c4d5e"] }),
        )
        .await;
    let (_, passed) = client
        .human(
            Method::POST,
            &format!("/api/tasks/{first}-2/move"),
            json!({ "transition": "pass", "what": "read" }),
        )
        .await;
    assert_eq!(passed["notices"], 1);
    // T0002 claims tools/pm/**; dispatch its design after a waiver of claim_overlap.
    let second = client.make_issue(&pm, "Second", "tools/pm/**").await;
    client
        .with(
            &pm,
            Method::POST,
            &format!("/api/items/{second}/waivers"),
            json!({ "rule": "claim_overlap", "why": "test" }),
        )
        .await;
    let (_, dispatch) = client
        .with(
            &pm,
            Method::POST,
            "/api/dispatch",
            json!({ "task": format!("{second}-1"), "role": "internal-designer" }),
        )
        .await;
    assert_eq!(dispatch["notices"].as_array().unwrap().len(), 1);
    assert_eq!(dispatch["notices_more"], 0);
    assert_eq!(dispatch["notices_term"], "tools/pm/**");
    let n = &dispatch["notices"][0];
    assert_eq!(n["task"], format!("{first}-2"));
    assert_eq!(n["state"], "accepted");
    assert_eq!(n["surface"], "");
    assert_eq!(n["files"], json!(["tools/pm/core/changed.rs"]));
    // The brief carries the same at its top.
    let token = dispatch["token"].as_str().unwrap();
    let (_, brief) = client
        .ask(Some(token), false, Method::GET, "/api/brief", Value::Null)
        .await;
    assert_eq!(brief["notices"].as_array().unwrap().len(), 1);
    assert_eq!(brief["notices_more"], 0);
    assert_eq!(brief["notices_term"], "tools/pm/**");
    // The issue page lists the other issue's notice as relevant.
    let (_, page) = client.get(&format!("/api/issues/{second}")).await;
    assert_eq!(page["relevant_notices"].as_array().unwrap().len(), 1);
    // A refused dispatch has no notices keys.
    let (status, refused) = client
        .with(
            &pm,
            Method::POST,
            "/api/dispatch",
            json!({ "task": format!("{second}-1") }),
        )
        .await;
    assert_ne!(status, 201);
    assert!(refused.get("notices").is_none());
    assert!(refused.get("notices_more").is_none());
    assert!(refused.get("notices_term").is_none());
}

#[actix_web::test]
async fn catalog_rides_main_and_surfaces_line() {
    let client = Client::new();
    let repository = client.folder.path().join("repository");
    client.service.look_at_main().unwrap();
    // Commit only design/interfaces.tsv: look_at_main reloads the catalog.
    let good = "surface\tpaths\tcontract\tconsumers\trequired\tevidence\n\
grammar.cobol\tcrates/a; crates/b\tx\tparser; semantics\t\t\n";
    std::fs::create_dir_all(repository.join("design")).unwrap();
    std::fs::write(repository.join("design/interfaces.tsv"), good).unwrap();
    git(&repository, &["add", "."]);
    git(&repository, &["commit", "-qm", "interfaces"]);
    client.service.look_at_main().unwrap();
    // A faulty file is told as SURFACES and the one before stays.
    std::fs::write(
        repository.join("design/interfaces.tsv"),
        "surface\tpaths\tcontract\tconsumers\nA/b\tx\tc\td\n",
    )
    .unwrap();
    git(&repository, &["add", "."]);
    git(&repository, &["commit", "-qm", "bad interfaces"]);
    assert!(client.service.look_at_main().is_err());
    let (_, wake) = client.get("/api/wake").await;
    let surface: Vec<_> = wake["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| l["kind"] == "SURFACES")
        .collect();
    assert_eq!(surface.len(), 1);
    assert_eq!(
        surface[0]["text"],
        "design/interfaces.tsv:2: surface \"A/b\" is not an id (small letters, digits, . and _, as grammar.cobol). The one before stays in force"
    );
    assert!(surface[0]["item"].as_str().unwrap().is_empty());
    assert!(surface[0]["since"].is_null());
    // Removing the file sends no request and keeps the old catalog, with no SURFACES line.
    std::fs::remove_file(repository.join("design/interfaces.tsv")).unwrap();
    git(&repository, &["add", "."]);
    git(&repository, &["commit", "-qm", "remove interfaces"]);
    client.service.look_at_main().unwrap();
    let (_, wake) = client.get("/api/wake").await;
    let surface: Vec<_> = wake["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| l["kind"] == "SURFACES")
        .collect();
    assert!(surface.is_empty());
    // The catalog in force is still the good one: grammar.cobol is known, an unknown surface is refused.
    let pm = client.pm().await;
    let issue = client.make_issue(&pm, "Cat", "tools/pm/**").await;
    let author = client.code_author(&pm, &issue).await;
    let task = format!("{issue}-2");
    client
        .put_result(
            &issue,
            "Public surface:\n- surface: unknown.thing | fronts: run | dialects: MF\n",
        )
        .await;
    let (status, refused) = client
        .with(
            &author,
            Method::POST,
            &format!("/api/tasks/{task}/submit"),
            json!({ "what": "x" }),
        )
        .await;
    assert_eq!(status, 422);
    assert_eq!(
        refused["details"][0],
        "Public surface, item 1: surface \"unknown.thing\" is not in design/interfaces.tsv: see design/interfaces.md."
    );
    client
        .put_result(
            &issue,
            "Public surface:\n- surface: grammar.cobol | fronts: check | dialects: MF\n",
        )
        .await;
    let (status, done) = client
        .with(
            &author,
            Method::POST,
            &format!("/api/tasks/{task}/submit"),
            json!({ "what": "x" }),
        )
        .await;
    assert_eq!(status, 200, "{done}");
    let (_, pending) = client.get("/api/notices?state=pending").await;
    assert_eq!(
        pending["notices"][0]["files"],
        json!(["crates/a", "crates/b"])
    );
    assert_eq!(
        pending["notices"][0]["consumers"],
        json!(["parser", "semantics"])
    );
}

/// An issue with one accepted notice: its code task is written, submitted and passed.
async fn accepted_notice(
    client: &Client,
    pm: &str,
    title: &str,
    claim: &str,
    file: &str,
) -> String {
    let issue = client.make_issue(pm, title, claim).await;
    let author = client.code_author(pm, &issue).await;
    let task = format!("{issue}-2");
    client
        .put_result(
            &issue,
            &format!("Public surface:\n- files: {file} | fronts: run | dialects: MF\n"),
        )
        .await;
    let (status, done) = client
        .with(
            &author,
            Method::POST,
            &format!("/api/tasks/{task}/submit"),
            json!({ "what": "x", "commits": ["1a2b3c4d5e"] }),
        )
        .await;
    assert_eq!(status, 200, "{done}");
    let (_, reviewer) = client
        .with(pm, Method::POST, "/api/dispatch", json!({ "task": task }))
        .await;
    let reviewer = reviewer["token"].as_str().unwrap().to_owned();
    let (status, passed) = client
        .with(
            &reviewer,
            Method::POST,
            &format!("/api/tasks/{task}/pass"),
            json!({ "what": "ok" }),
        )
        .await;
    assert_eq!(status, 200, "{passed}");
    assert_eq!(passed["notices"], 1);
    issue
}

#[actix_web::test]
async fn item_notices_kinds() {
    let client = Client::new();
    let pm = client.pm().await;
    let carried =
        accepted_notice(&client, &pm, "Carried", "tools/pm/**", "tools/pm/core/a.rs").await;
    let planned = accepted_notice(&client, &pm, "Planned", "docs/**", "docs/a.md").await;
    // A sprint: the notices of the tasks of its issues (SN-160).
    let day = "2100-01-01";
    assert_eq!(
        client
            .with(
                &pm,
                Method::PATCH,
                &format!("/api/sprints/{day}"),
                json!({ "goal": "a" }),
            )
            .await
            .0,
        200
    );
    assert_eq!(
        client
            .with(
                &pm,
                Method::POST,
                &format!("/api/sprints/{day}/choose"),
                json!({ "issue": carried }),
            )
            .await
            .0,
        200
    );
    let (_, sprint) = client.get(&format!("/api/items/{day}?with=notices")).await;
    let carried_task = format!("{carried}-2");
    let tasks: Vec<&str> = sprint["notices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["task"].as_str().unwrap())
        .collect();
    assert_eq!(tasks, [carried_task.as_str()], "{sprint}");
    // An issue finished in the sprint though nobody chose it (chosen = 'not') counts in it (DESIGN 18.5).
    let db = rusqlite::Connection::open(client.folder.path().join("pm.db")).unwrap();
    db.execute(
        "INSERT INTO sprint_issue (sprint, issue, chosen, outcome) VALUES (?1, ?2, 'not', 'done')",
        rusqlite::params![day, planned],
    )
    .unwrap();
    drop(db);
    let (_, sprint) = client.get(&format!("/api/items/{day}?with=notices")).await;
    let planned_task = format!("{planned}-2");
    let tasks: Vec<&str> = sprint["notices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["task"].as_str().unwrap())
        .collect();
    assert_eq!(
        tasks,
        [planned_task.as_str(), carried_task.as_str()],
        "{sprint}"
    );
    // A delivery: its carried issues (planned links count for nothing) and its own tasks (SN-159).
    let db = rusqlite::Connection::open(client.folder.path().join("pm.db")).unwrap();
    db.execute(
        "INSERT INTO item (id, kind, position, title, state) VALUES ('B001', 'delivery', 1, 'Delivery 1', 'open')",
        [],
    )
    .unwrap();
    db.execute(
        "INSERT INTO delivery (item, opened, stop_at, template_version) VALUES ('B001', 0, 0, 1)",
        [],
    )
    .unwrap();
    for (issue, planned) in [(&carried, 0), (&planned, 1)] {
        db.execute(
            "INSERT INTO issue_link (\"from\", \"to\", kind, planned, since) VALUES ('B001', ?1, 'contains', ?2, 0)",
            rusqlite::params![issue, planned],
        )
        .unwrap();
    }
    drop(db);
    let (_, item) = client.get("/api/items/B001?with=notices").await;
    let tasks: Vec<&str> = item["notices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["task"].as_str().unwrap())
        .collect();
    assert_eq!(tasks, [carried_task.as_str()], "{item}");
    let (status, delivery) = client.get("/api/deliveries/B001").await;
    assert_eq!(status, 200, "{delivery}");
    assert_eq!(delivery["notices"], item["notices"]);
}

#[actix_web::test]
async fn test_data_serves_health() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut child = Command::new(env!("CARGO_BIN_EXE_pm-server"))
        .args(["--test-data", "--port", &port.to_string()])
        .current_dir(&root)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let address = format!("127.0.0.1:{port}");
    let mut answer = String::new();
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        if let Ok(mut stream) = TcpStream::connect(&address) {
            let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
            let request =
                format!("GET /api/health HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n");
            stream.write_all(request.as_bytes()).unwrap();
            stream.read_to_string(&mut answer).unwrap();
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let _ = child.kill();
    let done = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&done.stdout);
    if let Some(line) = stdout
        .lines()
        .find(|l| l.starts_with("pm-server --test-data: "))
        && let Some(db) = line
            .trim_start_matches("pm-server --test-data: ")
            .split(" at ")
            .next()
        && let Some(base) = Path::new(db).parent()
    {
        let _ = std::fs::remove_dir_all(base);
    }
    let stderr = String::from_utf8_lossy(&done.stderr);
    assert!(
        answer.lines().next().is_some_and(|l| l.contains(" 200")),
        "answer: {answer:?}\nstdout: {stdout}\nstderr: {stderr}"
    );
}
