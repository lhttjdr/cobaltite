//! The code screen's addresses on the server (DESIGN.md 7.9, 9.14): status, exact words, order of checks, graph.

use actix_web::http::{Method, StatusCode};
use actix_web::{App, test};
use pm_server::{Paths, Service, Tools, routes, server};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;

const HOST: &str = "127.0.0.1:8766";
const PAGE: &str = "http://127.0.0.1:8766";

#[derive(Clone, Copy)]
struct Ask<'a> {
    host: &'a str,
    headers: &'a [(&'a str, &'a str)],
}

const NOBODY: Ask<'static> = Ask {
    host: HOST,
    headers: &[],
};

fn git(at: &Path, words: &[&str]) -> String {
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
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

fn write(at: &Path, content: impl AsRef<[u8]>) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, content).unwrap();
}

struct Repo {
    folder: tempfile::TempDir,
    repository: PathBuf,
    scripts: PathBuf,
    a: String,
    b: String,
    many: String,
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

impl Repo {
    fn new() -> Repo {
        let folder = tempfile::tempdir().unwrap();
        let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let repository = folder.path().join("koopa-rs");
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
        let mut words = std::fs::read_to_string(tools.join("private-words.txt")).unwrap();
        words.push_str("bunny hill\n");
        std::fs::write(tools.join("private-words.txt"), words).unwrap();
        std::fs::create_dir_all(repository.join(".claude/ledger/selfcheck")).unwrap();
        write(&repository.join("tools/pm/DESIGN.md"), "# design\n");
        write(&repository.join("tools/pm/core/lib.rs"), "pub fn x() {}\n");
        write(&repository.join("src/a.cbl"), "       DISPLAY 1\n");
        write(&repository.join("src/changed.txt"), "old line\n");
        write(&repository.join("src/deleted.txt"), "gone\n");
        write(&repository.join("src/rename.txt"), "rename me\nsecond line of the rename\n");
        write(&repository.join("src/private.cbl"), "       MOVE 1 TO A *> the Bunny Hill\n");
        write(&repository.join(".env"), "SECRET=1\n");
        write(&repository.join(".gitignore"), "reference/*\n");
        git(&repository, &["init", "-q", "-b", "main"]);
        git(&repository, &["add", "-A"]);
        git(&repository, &["commit", "-qm", "initial"]);
        let a = git(&repository, &["rev-parse", "HEAD"]);
        // Branch t0001 and a worktree.
        git(&repository, &["checkout", "-q", "-b", "t0001"]);
        write(&repository.join("src/wt.cbl"), "       DISPLAY 2\n");
        write(&repository.join("src/wt-deleted.cbl"), "gone in the worktree\n");
        git(&repository, &["add", "-A"]);
        git(&repository, &["commit", "-qm", "work of t0001"]);
        git(&repository, &["checkout", "-q", "main"]);
        let worktree = folder.path().join("koopa-rs-t0001");
        git(&repository, &["worktree", "add", "-q", worktree.to_str().unwrap(), "t0001"]);
        // Worktree disk: modified tracked, untracked, deleted on disk, private word.
        write(&worktree.join("src/a.cbl"), "       DISPLAY 9\n");
        write(&worktree.join("src/new-untracked.cbl"), "       DISPLAY 3\n");
        std::fs::remove_file(worktree.join("src/wt-deleted.cbl")).unwrap();
        write(&worktree.join("src/private.cbl"), "       MOVE 2 TO A *> the Bunny Hill\n");
        // Commit B on main.
        write(&repository.join("src/changed.txt"), "new line\n");
        std::fs::remove_file(repository.join("src/deleted.txt")).unwrap();
        write(&repository.join("src/rename.txt"), "rename me, now renamed\nsecond line of the rename\n");
        git(&repository, &["mv", "src/rename.txt", "src/renamed.txt"]);
        write(&repository.join("src/added.txt"), "added\n");
        write(&repository.join(".env"), "SECRET=2\n");
        write(&repository.join("src/private.cbl"), "       MOVE 9 TO A *> the Bunny Hill\n");
        git(&repository, &["add", "-A"]);
        git(&repository, &["commit", "-qm", "words of the Bunny Hill"]);
        let b = git(&repository, &["rev-parse", "HEAD"]);
        // 501 changed files on a branch which is deleted afterwards: a000.txt .. a499.txt and z.cbl.
        git(&repository, &["checkout", "-q", "-b", "many", &a]);
        for n in 0..500 {
            write(&repository.join(format!("many/a{n:03}.txt")), format!("{n}\n"));
        }
        write(&repository.join("many/z.cbl"), "       DISPLAY 501\n");
        git(&repository, &["add", "-A"]);
        git(&repository, &["commit", "-qm", "many files"]);
        let many = git(&repository, &["rev-parse", "HEAD"]);
        git(&repository, &["checkout", "-q", "main"]);
        git(&repository, &["branch", "-D", "many"]);
        // Untracked file in main, and a tracked file changed on disk.
        write(&repository.join("src/untracked.txt"), "untracked\n");
        write(&repository.join("src/changed.txt"), "on disk now\n");
        let scripts = folder.path().join("scripts");
        std::fs::create_dir_all(&scripts).unwrap();
        let _ = worktree;
        Repo {
            folder,
            repository,
            scripts,
            a,
            b,
            many,
        }
    }

    fn service(&self, cobaltite: Option<PathBuf>) -> Service {
        let paths = Paths {
            database: self.folder.path().join("pm.db"),
            repository: self.repository.clone(),
            transcripts: self.folder.path().join("projects"),
            spool: self.folder.path().join("spool"),
            revision: "main".into(),
            pool: self.folder.path().join("pool"),
            chat: self.folder.path().join("chat"),
        };
        let mut tools = Tools::default();
        if let Some(program) = cobaltite {
            tools.cobaltite = program;
        }
        let service = Service::start_with(paths, tools).unwrap();
        service.load(&server()).unwrap();
        service.copies_go_away();
        service
    }

    fn script(&self, name: &str, body: &str) -> PathBuf {
        let file = self.scripts.join(name);
        std::fs::write(&file, format!("#!/bin/sh\n{body}\n")).unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
        file
    }
}

async fn ask(service: &Service, ask: &Ask<'_>, method: Method, path: &str) -> (StatusCode, Value) {
    let app = test::init_service(App::new().configure(routes(service.clone()))).await;
    let mut request = test::TestRequest::with_uri(path)
        .method(method)
        .insert_header(("Host", ask.host))
        .set_payload("");
    for header in ask.headers {
        request = request.insert_header(*header);
    }
    let (status, bytes) = match test::try_call_service(&app, request.to_request()).await {
        Ok(answer) => (answer.status(), test::read_body(answer).await),
        Err(error) => {
            let answer = error.error_response();
            (
                answer.status(),
                actix_web::body::to_bytes(answer.into_body()).await.ok().unwrap(),
            )
        }
    };
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("{path}: {e}: {bytes:?}")),
    )
}

async fn get(service: &Service, path: &str) -> (StatusCode, Value) {
    ask(service, &NOBODY, Method::GET, path).await
}

fn ok(status: StatusCode, answer: &Value, path: &str) {
    assert_eq!(status, StatusCode::OK, "{path}: {answer}");
}

#[actix_web::test]
async fn places() {
    let repo = Repo::new();
    let service = repo.service(None);
    let (status, answer) = get(&service, "/api/code/places").await;
    ok(status, &answer, "/api/code/places");
    let places = answer["places"].as_array().unwrap();
    assert_eq!(places[0]["id"], "main");
    assert_eq!(places[0]["kind"], "main");
    assert_eq!(places[0]["root"], repo.repository.display().to_string());
    assert_eq!(places[0]["commit"], repo.b);
    assert!(places.iter().any(|p| p["id"] == "koopa-rs-t0001" && p["kind"] == "worktree"));
}

#[actix_web::test]
async fn places_refusals() {
    let repo = Repo::new();
    let service = repo.service(None);
    let (status, answer) = get(&service, "/api/code/places?x=1").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(answer["error"], "bad_request");
    assert!(answer["message"].as_str().unwrap().starts_with("The request is not well formed: "));
    let (status, answer) = ask(&service, &NOBODY, Method::POST, "/api/code/places").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(answer["error"], "not_found");
    assert_eq!(answer["message"], "There is no POST /api/code/places.");
}

#[actix_web::test]
async fn tree() {
    let repo = Repo::new();
    let service = repo.service(None);
    let (status, answer) = get(&service, "/api/code/tree?place=main").await;
    ok(status, &answer, "tree root");
    assert_eq!(answer["place"], "main");
    let entries = answer["entries"].as_array().unwrap();
    assert!(entries.iter().any(|e| e["name"] == "src" && e["kind"] == "dir"));
    assert!(entries.iter().any(|e| e["name"] == ".gitignore" && e["kind"] == "file"));
    let (status, answer) = get(&service, "/api/code/tree?place=main&dir=tools/pm").await;
    ok(status, &answer, "tree tools/pm");
    let entries = answer["entries"].as_array().unwrap();
    assert!(entries.iter().any(|e| e["path"] == "tools/pm/DESIGN.md" && e["kind"] == "file"));
    assert!(entries.iter().any(|e| e["path"] == "tools/pm/core" && e["kind"] == "dir"));
    let (status, answer) = get(&service, "/api/code/tree?place=koopa-rs-t0001&dir=src").await;
    ok(status, &answer, "tree worktree");
    let entries = answer["entries"].as_array().unwrap();
    assert!(entries.iter().any(|e| e["path"] == "src/new-untracked.cbl"));
    assert!(entries.iter().any(|e| e["path"] == "src/a.cbl"));
    assert!(!entries.iter().any(|e| e["path"] == "src/wt-deleted.cbl"));
}

#[actix_web::test]
async fn tree_refusals() {
    let repo = Repo::new();
    let service = repo.service(None);
    let (status, answer) = get(&service, "/api/code/tree?place=nope").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(answer["error"], "not_found");
    assert_eq!(answer["message"], "没有这个位置：nope。");
    for dir in ["..", "tools/../x", "/tools", "tools//pm", "tools/pm/", "a%00b"] {
        let path = format!("/api/code/tree?place=main&dir={dir}");
        let (status, answer) = get(&service, &path).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{dir}");
        assert_eq!(answer["error"], "bad_request", "{dir}");
        assert_eq!(answer["message"], "dir 只能是位置里的路径。", "{dir}");
    }
    for dir in ["tools/pm/DESIGN.md", "no/such/dir"] {
        let path = format!("/api/code/tree?place=main&dir={dir}");
        let (status, answer) = get(&service, &path).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{dir}");
        assert_eq!(answer["error"], "not_found", "{dir}");
        assert_eq!(answer["message"], "没有这个目录。", "{dir}");
    }
}

#[actix_web::test]
async fn tree_refusals_order() {
    let repo = Repo::new();
    let service = repo.service(None);
    // Place is checked before dir syntax.
    let (status, answer) = get(&service, "/api/code/tree?place=nope&dir=../x").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(answer["message"], "没有这个位置：nope。");
    // A valid dir with an unknown place still gives the place refusal.
    let (status, answer) = get(&service, "/api/code/tree?place=nope&dir=src").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(answer["message"], "没有这个位置：nope。");
    // Unknown query field.
    let (status, answer) = get(&service, "/api/code/tree?place=main&x=1").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(answer["message"].as_str().unwrap().starts_with("The request is not well formed: "));
    // Wrong Host, before the handler.
    let wrong = Ask {
        host: "evil.example:8766",
        headers: &[],
    };
    let (status, answer) = ask(&service, &wrong, Method::GET, "/api/code/tree?place=main").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(answer["message"], "The service answers only to 127.0.0.1 and localhost.");
}

#[actix_web::test]
async fn file_in_place() {
    let repo = Repo::new();
    let service = repo.service(None);
    let (status, answer) = get(&service, "/api/file?path=tools/pm/DESIGN.md&tree=main").await;
    ok(status, &answer, "file working");
    assert_eq!(answer["where"], "working");
    assert_eq!(answer["text"], "# design");
    assert_eq!(answer["masked"], false);
    assert_eq!(answer["from"], 1);
    assert_eq!(answer["lines"], 1);
    assert!(answer["change"]["commit"].as_str().is_some());
    // Modified on disk: the disk content is shown, not the commit version.
    let (status, answer) = get(&service, "/api/file?path=src/changed.txt&tree=main").await;
    ok(status, &answer, "file modified");
    assert_eq!(answer["where"], "working");
    assert_eq!(answer["text"], "on disk now");
    // Tracked unchanged file in a worktree: the widened case.
    let (status, answer) = get(&service, "/api/file?path=src/wt.cbl&tree=koopa-rs-t0001").await;
    ok(status, &answer, "file worktree");
    assert_eq!(answer["where"], "worktree");
    assert_eq!(answer["text"], "       DISPLAY 2");
    // Main checkout folder name is an alias of main.
    let (status, answer) = get(&service, "/api/file?path=tools/pm/DESIGN.md&tree=koopa-rs").await;
    ok(status, &answer, "file alias");
    assert_eq!(answer["where"], "working");
}

#[actix_web::test]
async fn file_masked() {
    let repo = Repo::new();
    let service = repo.service(None);
    for tree in ["main", "koopa-rs-t0001"] {
        let path = format!("/api/file?path=src/private.cbl&tree={tree}");
        let (status, answer) = get(&service, &path).await;
        ok(status, &answer, &path);
        assert_eq!(answer["masked"], true, "{tree}");
        assert!(answer["text"].as_str().unwrap().contains("▇▇▇"));
        assert!(!answer.to_string().contains("Bunny"), "{tree}: {answer}");
    }
    // Manual answer carries masked false.
    let (status, _) = get(&service, "/api/file?path=reference/manual.pdf").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // Binary answer carries masked false.
    write(&repo.repository.join("bin.dat"), b"a\0b");
    let (status, answer) = get(&service, "/api/file?path=bin.dat&tree=main").await;
    ok(status, &answer, "binary");
    assert_eq!(answer["binary"], true);
    assert_eq!(answer["masked"], false);
}

#[actix_web::test]
async fn file_refusals() {
    let repo = Repo::new();
    let service = repo.service(None);
    let (status, answer) = get(&service, "/api/file?x=1").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(answer["message"].as_str().unwrap().starts_with("The request is not well formed: "));
    let (status, _) = get(&service, "/api/file?path=tools/pm/DESIGN.md&x=1").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, answer) = get(&service, "/api/file?path=tools/pm/DESIGN.md&tree=nope").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(answer["message"], "没有这个位置：nope。");
    let (status, answer) = get(&service, "/api/file?path=src/none.cbl&tree=main").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(answer["message"], "没有这个文件。");
    let (status, answer) = get(&service, "/api/file?path=../x&tree=nope").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(answer["message"], "没有这个文件。");
    let (status, answer) = get(&service, "/api/file?path=.env&tree=main").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(answer["message"], "没有这个文件。");
}

#[actix_web::test]
async fn missing_fields() {
    let repo = Repo::new();
    let service = repo.service(None);
    for path in [
        "/api/code/tree",
        "/api/code/graph?tree=main&program=PAYROLL",
        "/api/code/graph?path=src/a.cbl&program=PAYROLL",
        "/api/code/graph?path=src/a.cbl&tree=main",
        "/api/code/graph",
        "/api/code/diff?to=bbbb",
        "/api/code/diff?from=aaaa",
        "/api/file",
    ] {
        let (status, answer) = get(&service, path).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{path}");
        assert_eq!(answer["error"], "bad_request", "{path}");
        let words = answer["message"].as_str().unwrap();
        assert!(words.starts_with("The request is not well formed: "), "{path}: {words}");
        assert!(words.contains("missing field"), "{path}: {words}");
    }
    // Missing fields before place, path or commit checks.
    let (status, answer) = get(&service, "/api/code/graph?tree=nope&program=-bad").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(answer["message"].as_str().unwrap().contains("missing field `path`"));
    let (status, answer) = get(&service, "/api/code/graph?tree=nope&path=src/a.cbl").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(answer["message"].as_str().unwrap().contains("missing field `program`"));
    let (status, answer) = get(&service, "/api/code/diff?to=zzzz").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(answer["message"].as_str().unwrap().contains("missing field `from`"));
    let (status, answer) = get(&service, "/api/code/diff?from=main").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(answer["message"].as_str().unwrap().contains("missing field `to`"));
    // Unknown query fields on every /api/code address: 400 before any place, commit or path check (C85, F8).
    for path in [
        "/api/code/tree?place=main&x=1",
        "/api/code/refs?x=1",
        "/api/code/diff?from=main&to=zzzz&x=1",
        "/api/code/diff?from=aaaa&to=bbbb&path=../x&x=1",
        "/api/code/graph?path=../x&tree=nope&program=-bad&x=1",
    ] {
        let (status, answer) = get(&service, path).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{path}");
        assert_eq!(answer["error"], "bad_request", "{path}");
        let words = answer["message"].as_str().unwrap();
        assert!(words.starts_with("The request is not well formed: "), "{path}: {words}");
        assert!(words.contains("unknown field"), "{path}: {words}");
    }
}

#[actix_web::test]
async fn refs_and_diff() {
    let repo = Repo::new();
    let service = repo.service(None);
    let (status, answer) = get(&service, "/api/code/refs").await;
    ok(status, &answer, "refs");
    let refs = answer["refs"].as_array().unwrap();
    assert!(refs.iter().any(|r| r["name"] == "main" && r["commit"] == repo.b));
    let (status, answer) = get(&service, &format!("/api/code/diff?from={}&to={}", repo.b, repo.b)).await;
    ok(status, &answer, "diff same");
    assert_eq!(answer["files"], json!([]));
    assert_eq!(answer["more"], false);
    let (status, answer) = get(&service, &format!("/api/code/diff?from={}&to={}", repo.a, repo.b)).await;
    ok(status, &answer, "diff list");
    assert_eq!(answer["from"]["id"], repo.a);
    assert_eq!(answer["to"]["id"], repo.b);
    assert_eq!(answer["to"]["subject"], "words of the ▇▇▇");
    let files = answer["files"].as_array().unwrap();
    assert!(files.iter().any(|f| f["path"] == "src/added.txt" && f["change"] == "added"));
    assert!(files.iter().any(|f| f["path"] == "src/deleted.txt" && f["change"] == "deleted"));
    let renamed = files.iter().find(|f| f["path"] == "src/renamed.txt").unwrap();
    assert_eq!([renamed["change"].as_str(), renamed["was"].as_str()], [Some("renamed"), Some("src/rename.txt")]);
    assert!(!files.iter().any(|f| f["path"] == ".env"));
    assert!(answer.get("path").is_none() && answer.get("diff").is_none());
    let (status, answer) = get(&service, &format!("/api/code/diff?from={}&to={}&path=src/changed.txt", repo.a, repo.b)).await;
    ok(status, &answer, "diff text");
    assert_eq!(answer["path"], "src/changed.txt");
    assert!(answer["diff"].as_str().unwrap().contains("+new line"));
    assert_eq!(answer["more"], false);
    // Rename matched by old or new name, answer path = new name.
    for asked in ["src/rename.txt", "src/renamed.txt"] {
        let (status, answer) = get(&service, &format!("/api/code/diff?from={}&to={}&path={asked}", repo.a, repo.b)).await;
        ok(status, &answer, asked);
        assert_eq!(answer["path"], "src/renamed.txt", "{asked}");
    }
    let (status, answer) = get(&service, &format!("/api/code/diff?from={}&to={}&path=src/a.cbl", repo.a, repo.b)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(answer["message"], "这两个提交之间没有改这个文件。");
}

#[actix_web::test]
async fn diff_refusals() {
    let repo = Repo::new();
    let service = repo.service(None);
    let (status, answer) = get(&service, "/api/code/diff?from=main&to=zzzz").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(answer["error"], "bad_request");
    assert_eq!(answer["message"], "from is the number of a commit.");
    let (status, answer) = get(&service, &format!("/api/code/diff?from={}&to=zzzz", repo.a)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(answer["message"], "to is the number of a commit.");
    let (status, answer) = get(&service, &format!("/api/code/diff?from=abcdef1&to={}", repo.b)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(answer["message"], "没有这个提交。");
    let (status, answer) = get(&service, &format!("/api/code/diff?from=main&to={}&path=../x", repo.b)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(answer["message"], "from is the number of a commit.");
    for bad in ["../x", "/etc/passwd", "a%00b", ".env"] {
        let path = format!("/api/code/diff?from={}&to={}&path={bad}", repo.a, repo.b);
        let (status, answer) = get(&service, &path).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{bad}");
        assert_eq!(answer["message"], "没有这个文件。", "{bad}");
    }
    // 4..40 hex resolves a short commit.
    let short = &repo.a[..7];
    let (status, answer) = get(&service, &format!("/api/code/diff?from={short}&to={}", repo.b)).await;
    ok(status, &answer, "short from");
    assert_eq!(answer["from"]["id"], repo.a);
}

fn graph_script(repo: &Repo, name: &str, lines: &str) -> PathBuf {
    let data = repo.scripts.join(format!("{name}.ndjson"));
    std::fs::write(&data, lines).unwrap();
    repo.script(
        name,
        &format!(
            "out=''\nprev=''\nfor a in \"$@\"; do if [ \"$prev\" = '-o' ]; then out=\"$a\"; fi; prev=\"$a\"; done\nmkdir -p \"$out\"\ncp '{}' \"$out/graph.ndjson\"\n",
            data.display()
        ),
    )
}

const GRAPH: &str = "{\"type\":\"node\",\"id\":\"s1\",\"labels\":[\"Statement\"],\"properties\":{\"verb\":\"MOVE\",\"text\":\"MOVE 'Bunny Hill' TO A\",\"line\":1}}\n{\"type\":\"node\",\"id\":\"b1\",\"labels\":[\"BasicBlock\"],\"properties\":{\"statements\":[\"s1\"]}}\n{\"type\":\"relationship\",\"id\":\"e1\",\"label\":\"FLOWS_TO\",\"start\":{\"id\":\"b1\"},\"end\":{\"id\":\"b1\"},\"properties\":{\"case\":\"next\"}}\n";

#[actix_web::test]
async fn graph() {
    let repo = Repo::new();
    let script = graph_script(&repo, "good", GRAPH);
    let service = repo.service(Some(script));
    let (status, answer) = get(&service, "/api/code/graph?path=src/a.cbl&tree=main&program=PAYROLL").await;
    ok(status, &answer, "graph");
    assert_eq!(answer["path"], "src/a.cbl");
    assert_eq!(answer["place"], "main");
    assert_eq!(answer["program"], "PAYROLL");
    assert_eq!(answer["project"], repo.repository.join("src").display().to_string());
    assert_eq!(answer["nodes"].as_array().unwrap().len(), 2);
    assert_eq!(answer["edges"].as_array().unwrap().len(), 1);
    assert_eq!(answer["counts"], json!({"nodes": 2, "edges": 1}));
    assert_eq!(answer["more"], false);
    assert!(answer["notice"].is_null());
    assert!(!answer.to_string().contains("Bunny"), "{answer}");
    assert_eq!(answer["nodes"][0]["properties"]["text"], "MOVE '▇▇▇' TO A");
    let (status, answer) = get(&service, "/api/code/graph?path=src/a.cbl&tree=koopa-rs-t0001&program=PAYROLL").await;
    ok(status, &answer, "graph worktree");
    assert_eq!(answer["place"], "koopa-rs-t0001");
    // Missing tool.
    drop(service);
    let missing = repo.scripts.join("no-such-cobaltite");
    let service = repo.service(Some(missing.clone()));
    let (status, answer) = get(&service, "/api/code/graph?path=src/a.cbl&tree=main&program=PAYROLL").await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(answer["error"], "internal");
    assert_eq!(
        answer["message"],
        format!(
            "没有运行 cobaltite：找不到 {}（启动 pm-server 时用 --cobaltite 指定路径）。",
            missing.display()
        )
    );
    // Refusal from the tool: its first stderr line masked and at most 300 characters.
    drop(service);
    let refuse = repo.script("refuse", "echo 'a unit has PROGRAM-ID X in two files' >&2\nexit 1");
    let service = repo.service(Some(refuse));
    let (status, answer) = get(&service, "/api/code/graph?path=src/a.cbl&tree=main&program=PAYROLL").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(answer["error"], "bad_request");
    assert_eq!(answer["message"], "cobaltite analyze 失败：a unit has PROGRAM-ID X in two files");
    drop(service);
    let silent = repo.script("silent", "exit 1");
    let service = repo.service(Some(silent));
    let (status, answer) = get(&service, "/api/code/graph?path=src/a.cbl&tree=main&program=PAYROLL").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(answer["message"], "cobaltite analyze 失败（退出码 1）。");
    drop(service);
    let none = repo.script("none", "exit 0");
    let service = repo.service(Some(none));
    let (status, answer) = get(&service, "/api/code/graph?path=src/a.cbl&tree=main&program=PAYROLL").await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(answer["message"], "cobaltite analyze 没有给出图。");
}

#[actix_web::test]
async fn diff_beyond_cap() {
    let repo = Repo::new();
    let service = repo.service(None);
    let (status, answer) = get(&service, &format!("/api/code/diff?from={}&to={}", repo.a, repo.many)).await;
    ok(status, &answer, "diff many");
    let files = answer["files"].as_array().unwrap();
    assert_eq!(files.len(), 500);
    assert_eq!(answer["more"], true);
    assert!(!files.iter().any(|f| f["path"] == "many/z.cbl"));
    let (status, answer) = get(&service, &format!("/api/code/diff?from={}&to={}&path=many/z.cbl", repo.a, repo.many)).await;
    ok(status, &answer, "diff beyond cap");
    assert_eq!(answer["path"], "many/z.cbl");
    assert!(answer["diff"].as_str().unwrap().contains("DISPLAY 501"));
    let (status, answer) = get(&service, &format!("/api/code/diff?from={}&to={}&path=src/a.cbl", repo.a, repo.many)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(answer["message"], "这两个提交之间没有改这个文件。");
}

#[actix_web::test]
async fn graph_program() {
    let repo = Repo::new();
    let script = graph_script(&repo, "good", GRAPH);
    let service = repo.service(Some(script));
    for name in ["PAYROLL", "OUTER/INNER", "name@unit", "a b", "A-B_C#D$E%F.G@H~I/J", "a;b", "A(B)C'D\"E", "プログラム"] {
        let encoded: String = name
            .bytes()
            .map(|b| {
                if b.is_ascii_alphanumeric() || b"-_.~/".contains(&b) {
                    char::from(b).to_string()
                } else {
                    format!("%{b:02X}")
                }
            })
            .collect();
        let path = format!("/api/code/graph?path=src/a.cbl&tree=main&program={encoded}");
        let (status, answer) = get(&service, &path).await;
        ok(status, &answer, name);
        assert_eq!(answer["program"], name);
    }
    let too_long = "a".repeat(201);
    for program in ["", "-bad", "a%0Ab", "a%09b", "a%00b", "a%7Fb", &too_long] {
        let path = format!("/api/code/graph?path=src/a.cbl&tree=main&program={program}");
        let (status, answer) = get(&service, &path).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{program:?}");
        assert_eq!(answer["error"], "bad_request");
        assert_eq!(answer["message"], "program 只能是 PROGRAM-ID。", "{program:?}");
    }
}

#[actix_web::test]
async fn graph_order() {
    let repo = Repo::new();
    let marker = repo.scripts.join("graph-spawned");
    let script = repo.script("marked", &format!("touch '{}'\nexit 0\n", marker.display()));
    let service = repo.service(Some(script));
    let (status, answer) = get(&service, "/api/code/graph?path=src/a.cbl&tree=nope&program=-bad").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(answer["message"], "没有这个位置：nope。");
    let (status, answer) = get(&service, "/api/code/graph?path=../x&tree=main&program=-bad").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(answer["message"], "没有这个文件。");
    let (status, answer) = get(&service, "/api/code/graph?path=.env&tree=main&program=-bad").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(answer["message"], "没有这个文件。");
    let (status, answer) = get(&service, "/api/code/graph?path=src/a.cbl&tree=main&program=-bad").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(answer["message"], "program 只能是 PROGRAM-ID。");
    // An unknown query field is refused before anything is spawned.
    let (status, answer) = get(&service, "/api/code/graph?path=src/a.cbl&tree=main&program=PAYROLL&x=1").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(answer["message"].as_str().unwrap().contains("unknown field `x`"));
    assert!(!marker.exists(), "no spawn before the checks of the request pass");
}

#[actix_web::test]
async fn graph_two_at_once() {
    let repo = Repo::new();
    let data = repo.scripts.join("slow.ndjson");
    std::fs::write(&data, GRAPH).unwrap();
    let starts = repo.scripts.join("starts.log");
    let ends = repo.scripts.join("ends.log");
    let slow = repo.script(
        "slow",
        &format!(
            "out=''\nprev=''\nfor a in \"$@\"; do if [ \"$prev\" = '-o' ]; then out=\"$a\"; fi; prev=\"$a\"; done\ndate +%s%N >> '{}'\nsleep 0.6\nmkdir -p \"$out\"\ncp '{}' \"$out/graph.ndjson\"\ndate +%s%N >> '{}'\n",
            starts.display(),
            data.display(),
            ends.display()
        ),
    );
    let service = repo.service(Some(slow));
    let path = "/api/code/graph?path=src/a.cbl&tree=main&program=PAYROLL";
    let begun = std::time::Instant::now();
    let one = {
        let service = service.clone();
        async move { get(&service, path).await }
    };
    let two = {
        let service = service.clone();
        async move { get(&service, path).await }
    };
    let three = {
        let service = service.clone();
        async move { get(&service, path).await }
    };
    let answers = futures_util::future::join3(one, two, three).await;
    for (status, answer) in [answers.0, answers.1, answers.2] {
        ok(status, &answer, path);
        assert_eq!(answer["program"], "PAYROLL");
    }
    assert!(begun.elapsed().as_secs_f64() >= 1.1, "the third waited for a slot");
    // At most two runs at once: sort starts and ends and count active.
    let mut starts: Vec<i64> = std::fs::read_to_string(&starts)
        .unwrap()
        .lines()
        .map(|l| l.parse().unwrap())
        .collect();
    let mut ends: Vec<i64> = std::fs::read_to_string(&ends)
        .unwrap()
        .lines()
        .map(|l| l.parse().unwrap())
        .collect();
    assert_eq!(starts.len(), 3);
    assert_eq!(ends.len(), 3);
    ends.sort();
    let mut active = 0;
    let mut most = 0;
    let mut ends = ends.into_iter().peekable();
    starts.sort();
    for start in starts {
        while ends.peek().is_some_and(|end| *end < start) {
            ends.next();
            active -= 1;
        }
        active += 1;
        most = most.max(active);
    }
    assert!(most <= 2, "at most 2 at once, saw {most}");
}

#[actix_web::test]
async fn methods() {
    let repo = Repo::new();
    let service = repo.service(None);
    for path in [
        "/api/code/places",
        "/api/code/tree?place=main",
        "/api/code/refs",
        "/api/code/diff?from=aaaa&to=bbbb",
        "/api/code/graph?path=src/a.cbl&tree=main&program=PAYROLL",
    ] {
        let plain = path.split('?').next().unwrap();
        for method in [Method::POST, Method::PUT, Method::PATCH, Method::DELETE] {
            let (status, answer) = ask(&service, &NOBODY, method.clone(), path).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{method} {path}");
            assert_eq!(answer["error"], "not_found");
            assert_eq!(answer["message"], format!("There is no {method} {plain}."));
        }
    }
    // Reads need no token and no X-PM-Request header.
    let (status, _) = get(&service, "/api/code/places").await;
    assert_eq!(status, StatusCode::OK);
    let _ = PAGE;
}
