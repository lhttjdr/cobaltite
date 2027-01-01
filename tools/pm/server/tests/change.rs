//! The addresses with which the board is written (DESIGN.md, 7.1, slice B-3), as the page sends them.

use actix_web::http::Method;
use actix_web::{App, test};
use pm_server::{Paths, Service, routes, server};
use serde_json::{Value, json};
use std::path::Path;
use std::process::Command;

const PAGE: &str = "http://127.0.0.1:8766";
const MIRROR: &str = "现在以台账文件为准，切换后可用";

struct Page {
    service: Service,
    folder: tempfile::TempDir,
}

fn git(at: &Path, words: &[&str]) {
    let mut git = Command::new("git");
    git.arg("-C").arg(at);
    git.args(["-c", "user.name=t", "-c", "user.email=t@example.com"]);
    assert!(
        git.args(words).output().unwrap().status.success(),
        "{words:?}"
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

impl Page {
    fn new() -> Page {
        let folder = tempfile::tempdir().unwrap();
        let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let repository = folder.path().join("repository");
        let tools = repository.join("tools/pm");
        std::fs::create_dir_all(tools.join("templates")).unwrap();
        std::fs::create_dir_all(repository.join(".claude/ledger/tasks/done")).unwrap();
        for file in std::fs::read_dir(own.join("templates")).unwrap().flatten() {
            std::fs::copy(file.path(), tools.join("templates").join(file.file_name())).unwrap();
        }
        for file in ["roles.toml", "private-words.txt", "workflow.toml"] {
            std::fs::copy(own.join(file), tools.join(file)).unwrap();
        }
        let people = include_str!("../../core/tests/support/people.toml");
        std::fs::write(tools.join("people.toml"), people).unwrap();
        copy_agents(&own, &repository);
        git(folder.path(), &["init", "-q", "-b", "main", "repository"]);
        git(&repository, &["add", "."]);
        git(&repository, &["commit", "-qm", "a"]);
        let service = Page::start(&folder);
        let service = service.unwrap();
        service.load(&server()).unwrap();
        Page { service, folder }
    }

    fn start(folder: &tempfile::TempDir) -> Result<Service, pm_api::Refusal> {
        Service::start(Paths {
            database: folder.path().join("pm.db"),
            repository: folder.path().join("repository"),
            transcripts: folder.path().join("projects"),
            spool: folder.path().join("spool"),
            revision: "main".into(),
            pool: folder.path().join("pool"),
            chat: folder.path().join("chat"),
        })
    }

    async fn ask(&self, method: Method, path: &str, key: &str, body: Value) -> (u16, Value) {
        let app = test::init_service(App::new().configure(routes(self.service.clone()))).await;
        let mut request = test::TestRequest::with_uri(path)
            .method(method)
            .insert_header(("Host", "127.0.0.1:8766"))
            .insert_header(("Origin", PAGE))
            .insert_header(("X-PM-Request", "1"))
            .set_payload(body.to_string());
        if !key.is_empty() {
            request = request.insert_header(("Idempotency-Key", key));
        }
        let answer = test::call_service(&app, request.to_request()).await;
        let status = answer.status().as_u16();
        (status, test::read_body_json(answer).await)
    }

    async fn post(&self, path: &str, body: Value) -> (u16, Value) {
        self.ask(Method::POST, path, "", body).await
    }
}

/// Each address with a body which is well formed.
fn all(day: &str) -> Vec<(Method, String, Value)> {
    let post = |path: String, body: Value| (Method::POST, path, body);
    vec![
        post(
            "/api/tasks/T0001-1/move".into(),
            json!({ "transition": "leave_out", "why": "a" }),
        ),
        post(
            "/api/items/T0001/flag".into(),
            json!({ "why": "a", "for": "pm" }),
        ),
        post("/api/items/T0001/unflag".into(), json!({})),
        post(
            "/api/items/T0001/comments".into(),
            json!({ "text": "手册也要改" }),
        ),
        (
            Method::PATCH,
            format!("/api/sprints/{day}"),
            json!({ "goal": "推送" }),
        ),
        post(
            format!("/api/sprints/{day}/choose"),
            json!({ "issue": "T0001", "why": "a" }),
        ),
        post(
            format!("/api/sprints/{day}/remove"),
            json!({ "issue": "T0001", "why": "a" }),
        ),
        post(
            format!("/api/sprints/{day}/choose"),
            json!({ "issue": "T0001", "version": null }),
        ),
        post(format!("/api/sprints/{day}/start"), json!({})),
        post(
            format!("/api/sprints/{day}/end"),
            json!({ "reached": false, "why": "a" }),
        ),
    ]
}

/// The day which began at 09:00 by the clock of this machine.
fn today() -> String {
    let words = ["-d", "9 hours ago", "+%F"];
    let out = Command::new("date").args(words).output().unwrap();
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

#[actix_web::test]
async fn what_the_page_writes_is_done_and_done_once() {
    let page = Page::new();
    let made = page
        .post(
            "/api/items",
            json!({ "title": "A", "template": "software" }),
        )
        .await;
    assert_eq!(made.0, 201, "{}", made.1);
    for (n, (method, path, body)) in all(&today()).into_iter().enumerate() {
        let key = format!("key-{n}");
        let first = page.ask(method.clone(), &path, &key, body.clone()).await;
        assert!(matches!(first.0, 200 | 201), "{path}: {}", first.1);
        assert!(first.1["change"].is_i64(), "{path}: {}", first.1);
        let again = page.ask(method, &path, &key, body).await;
        assert_eq!(first, again, "{path}: the same key is the same change");
    }
}

#[actix_web::test]
async fn while_the_files_rule_each_is_refused_with_the_reason() {
    let page = Page::new();
    let file = "repository/.claude/ledger/tasks/T0001-a.md";
    let words = "---\nid: T0001\ntitle: A\nstate: todo\npriority: low\nsize: S\nestimate_h: 1\ndepends: []\n---\n\n## Brief\n\nx\n";
    std::fs::write(page.folder.path().join(file), words).unwrap();
    page.service.follow_the_files(true).unwrap().unwrap();
    for (method, path, body) in all(&today()) {
        let (status, refused) = page.ask(method, &path, "", body).await;
        assert_eq!(
            (status, &refused["error"], &refused["message"]),
            (423, &json!("mirror"), &json!(MIRROR)),
            "{path}"
        );
    }
}

#[actix_web::test]
async fn a_body_with_another_word_is_refused_and_a_refusal_has_its_status() {
    let page = Page::new();
    page.post(
        "/api/items",
        json!({ "title": "A", "template": "software" }),
    )
    .await;
    let day = today();
    for (path, body, status, error) in [
        (
            "/api/tasks/T0001-1/move".to_owned(),
            json!({}),
            400,
            "bad_request",
        ),
        (
            "/api/tasks/T0001-1/move".into(),
            json!({ "transition": "start", "who": "a" }),
            400,
            "bad_request",
        ),
        (
            "/api/tasks/T0001-1/move".into(),
            json!({ "transition": "leave_out" }),
            422,
            "reason_missing",
        ),
        (
            "/api/tasks/T0001-1/move".into(),
            json!({ "transition": "pass" }),
            409,
            "bad_transition",
        ),
        (
            "/api/tasks/T0009-1/move".into(),
            json!({ "transition": "start" }),
            404,
            "not_found",
        ),
        (
            "/api/items/T0001/flag".into(),
            json!({}),
            422,
            "reason_missing",
        ),
        (
            format!("/api/sprints/{day}/end"),
            json!({}),
            400,
            "bad_request",
        ),
        (
            format!("/api/sprints/{day}/start"),
            json!({}),
            422,
            "sprint_scope",
        ),
    ] {
        let (got, refused) = page.post(&path, body.clone()).await;
        assert_eq!(
            (got, &refused["error"]),
            (status, &json!(error)),
            "{path} {body}: {refused}"
        );
    }
    // Another page has neither the header nor the origin.
    let app = test::init_service(App::new().configure(routes(page.service.clone()))).await;
    let foreign = test::TestRequest::post()
        .uri("/api/tasks/T0001-1/move")
        .insert_header(("Host", "127.0.0.1:8766"))
        .set_payload(r#"{"transition":"leave_out","why":"a"}"#);
    let answer = test::call_service(&app, foreign.to_request()).await;
    assert_eq!(answer.status().as_u16(), 401);
}

/// `main` has still the types of the program before: the database of before is not moved.
#[actix_web::test]
async fn without_the_types_the_old_database_stays() {
    let page = Page::new();
    let folder = page.folder;
    drop(page.service);
    let database = folder.path().join("pm.db");
    for end in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{end}", database.display()));
    }
    let old = rusqlite::Connection::open(&database).unwrap();
    let tables = include_str!("../../core/tests/old/0001.sql");
    old.execute_batch(tables).unwrap();
    old.pragma_update(None, "user_version", 1).unwrap();
    drop(old);
    let before = std::fs::read(&database).unwrap();
    let repository = folder.path().join("repository");
    let types = repository.join("tools/pm/templates");
    let new = std::fs::read_to_string(types.join("software.toml")).unwrap();
    std::fs::write(types.join("software.toml"), new.replace("[[task", "[[step")).unwrap();
    std::fs::remove_file(types.join("sprint.toml")).unwrap();
    git(&repository, &["commit", "-qam", "b"]);
    let refused = Page::start(&folder).err().unwrap().message;
    assert!(
        refused.starts_with(
            "The types of main cannot be read by this program, so the database stays as it is"
        ),
        "{refused}"
    );
    assert!(refused.ends_with("missing: software, sprint"), "{refused}");
    assert_eq!(std::fs::read(&database).unwrap(), before);
    assert!(!folder.path().join("pm-steps.db").exists());
    git(&repository, &["revert", "--no-edit", "HEAD"]);
    Page::start(&folder).unwrap();
    assert!(folder.path().join("pm-steps.db").exists());
}
