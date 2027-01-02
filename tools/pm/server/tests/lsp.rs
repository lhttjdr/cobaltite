//! `/api/lsp`: the WebSocket bridge to `cobaltite-lsp --stdio` (DESIGN.md 7.9, 9.14), on a real port with awc.

use actix_web::http::Method;
use actix_web::{App, HttpServer, test};
use awc::ws;
use futures_util::{SinkExt, StreamExt};
use pm_server::{Paths, Service, Tools, routes, server};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

const HOST: &str = "127.0.0.1:8766";
const FULL: &str = "语言服务已满（最多 4 个连接），稍后再试。";
const BAD: &str = "语言服务器的消息不对。";
const EXITED: &str = "语言服务退出了。";

struct Repo {
    folder: tempfile::TempDir,
    repository: PathBuf,
    worktree: PathBuf,
    scripts: PathBuf,
    markers: PathBuf,
}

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
        std::fs::create_dir_all(repository.join(".claude/ledger/selfcheck")).unwrap();
        write(&repository.join("src/a.cbl"), "       DISPLAY 1\n");
        write(&repository.join("tools/pm/DESIGN.md"), "# design\n");
        git(&repository, &["init", "-q", "-b", "main"]);
        git(&repository, &["add", "-A"]);
        git(&repository, &["commit", "-qm", "initial"]);
        git(&repository, &["checkout", "-q", "-b", "t0001"]);
        write(&repository.join("src/wt.cbl"), "       DISPLAY 2\n");
        git(&repository, &["add", "-A"]);
        git(&repository, &["commit", "-qm", "work of t0001"]);
        git(&repository, &["checkout", "-q", "main"]);
        let worktree = folder.path().join("koopa-rs-t0001");
        git(&repository, &["worktree", "add", "-q", worktree.to_str().unwrap(), "t0001"]);
        let scripts = folder.path().join("scripts");
        let markers = folder.path().join("markers");
        std::fs::create_dir_all(&scripts).unwrap();
        std::fs::create_dir_all(&markers).unwrap();
        Repo {
            folder,
            repository,
            worktree,
            scripts,
            markers,
        }
    }

    fn service(&self, lsp: PathBuf) -> Service {
        let paths = Paths {
            database: self.folder.path().join("pm.db"),
            repository: self.repository.clone(),
            transcripts: self.folder.path().join("projects"),
            spool: self.folder.path().join("spool"),
            revision: "main".into(),
            pool: self.folder.path().join("pool"),
            chat: self.folder.path().join("chat"),
        };
        let tools = Tools {
            lsp,
            cobaltite: PathBuf::from("cobaltite"),
        };
        let service = Service::start_with(paths, tools).unwrap();
        service.load(&server()).unwrap();
        service.copies_go_away();
        service
    }

    fn python(&self, name: &str, body: &str) -> PathBuf {
        let marker = format!("{:?}", self.markers.display().to_string());
        let file = self.scripts.join(name);
        std::fs::write(&file, format!("#!/usr/bin/env python3\n{}\n", body.replace("__MARKERS__", &marker))).unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
        file
    }

    fn echo_script(&self) -> PathBuf {
        self.python(
            "echo",
            r#"
import sys, os, json
marker = __MARKERS__
os.makedirs(marker, exist_ok=True)
open(os.path.join(marker, f"{os.getpid()}.json"), "w").write(json.dumps({"argv": sys.argv[1:], "cwd": os.getcwd(), "pid": os.getpid()}))
inp = sys.stdin.buffer
out = sys.stdout.buffer
while True:
    header = b""
    while not header.endswith(b"\r\n\r\n"):
        c = inp.read(1)
        if not c:
            sys.exit(0)
        header += c
    length = None
    for line in header.decode().split("\r\n"):
        if line.lower().startswith("content-length:"):
            length = int(line.split(":", 1)[1].strip())
    body = inp.read(length) if length is not None else b""
    out.write(b"Content-Length: %d\r\n\r\n" % len(body))
    out.write(body)
    out.flush()
"#,
        )
    }

    fn marks(&self) -> Vec<Value> {
        let mut found: Vec<Value> = std::fs::read_dir(&self.markers)
            .unwrap()
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
            .map(|e| serde_json::from_str(&std::fs::read_to_string(e.path()).unwrap()).unwrap())
            .collect();
        found.sort_by_key(|v| v["pid"].as_i64().unwrap_or(0));
        found
    }
}

async fn wait_for<T>(what: &str, mut check: impl FnMut() -> Option<T>) -> T {
    let began = Instant::now();
    loop {
        if let Some(value) = check() {
            return value;
        }
        assert!(began.elapsed() < Duration::from_secs(5), "timed out waiting for {what}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

fn alive(pid: i64) -> bool {
    Command::new("kill")
        .arg("-0")
        .arg(pid.to_string())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

async fn wait_dead(pid: i64) {
    wait_for("child to be reaped", || (!alive(pid)).then_some(())).await;
}

async fn serve(service: Service) -> (String, actix_web::dev::ServerHandle) {
    let server = HttpServer::new(move || App::new().configure(routes(service.clone())))
        .workers(2)
        .bind(("127.0.0.1", 0))
        .unwrap();
    let addr = server.addrs()[0];
    let server = server.run();
    let handle = server.handle();
    actix_web::rt::spawn(server);
    (format!("127.0.0.1:{}", addr.port()), handle)
}

macro_rules! connect {
    ($host:expr, $place:expr) => {{
        let host = &$host;
        let origin = format!("http://{host}");
        let url = format!("ws://{host}/api/lsp?place={}", $place);
        match awc::Client::new()
            .ws(url)
            .origin(origin)
            .max_frame_size(16 << 20)
            .connect()
            .await
        {
            Ok((response, conn)) => (conn, response.status().as_u16()),
            Err(error) => panic!("connect: {error}"),
        }
    }};
}

async fn frame<S, D>(conn: &mut S) -> ws::Frame
where
    S: futures_util::Stream<Item = Result<ws::Frame, D>> + Unpin,
    D: std::fmt::Debug,
{
    loop {
        let next = conn.next().await.expect("connection closed").expect("frame");
        match next {
            ws::Frame::Ping(_) | ws::Frame::Pong(_) => continue,
            other => return other,
        }
    }
}

async fn send<S, W>(conn: &mut S, message: ws::Message)
where
    S: futures_util::Sink<ws::Message, Error = W> + Unpin,
    W: std::fmt::Debug,
{
    conn.send(message).await.unwrap();
}

async fn text<S, D>(conn: &mut S) -> String
where
    S: futures_util::Stream<Item = Result<ws::Frame, D>> + Unpin,
    D: std::fmt::Debug,
{
    match frame(conn).await {
        ws::Frame::Text(bytes) => String::from_utf8(bytes.to_vec()).unwrap(),
        other => panic!("expected text, got {other:?}"),
    }
}

async fn closed<S, D>(conn: &mut S) -> (u16, Option<String>)
where
    S: futures_util::Stream<Item = Result<ws::Frame, D>> + Unpin,
    D: std::fmt::Debug,
{
    match frame(conn).await {
        ws::Frame::Close(Some(reason)) => (u16::from(reason.code), reason.description),
        other => panic!("expected close, got {other:?}"),
    }
}

async fn echo<S, D, W>(conn: &mut S) -> String
where
    S: futures_util::Stream<Item = Result<ws::Frame, D>> + futures_util::Sink<ws::Message, Error = W> + Unpin,
    D: std::fmt::Debug,
    W: std::fmt::Debug,
{
    let message = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#;
    send(conn, ws::Message::Text(message.into())).await;
    text(conn).await
}

async fn plain(service: &Service, method: Method, path: &str, headers: &[(&str, &str)]) -> (u16, Value) {
    let app = test::init_service(App::new().configure(routes(service.clone()))).await;
    let mut request = test::TestRequest::with_uri(path)
        .method(method)
        .insert_header(("Host", HOST));
    for (name, value) in headers {
        request = request.insert_header((*name, *value));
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
    (status.as_u16(), serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

#[actix_web::test]
async fn lsp_refusals() {
    let repo = Repo::new();
    let script = repo.echo_script();
    let service = repo.service(script);
    let origin = format!("http://{HOST}");
    let page = [("Origin", origin.as_str())];
    let (status, answer) = plain(&service, Method::GET, "/api/lsp?place=main", &[("Host", "evil.example:8766")]).await;
    assert_eq!(status, 400);
    assert_eq!(answer["error"], "bad_request");
    assert_eq!(answer["message"], "The service answers only to 127.0.0.1 and localhost.");
    let (status, answer) = plain(&service, Method::GET, "/api/lsp?place=nope", &page).await;
    assert_eq!(status, 404);
    assert_eq!(answer["error"], "not_found");
    assert_eq!(answer["message"], "没有这个位置：nope。");
    // Place before Origin: unknown place with no Origin is still 404.
    let (status, answer) = plain(&service, Method::GET, "/api/lsp?place=nope", &[]).await;
    assert_eq!((status, answer["message"].as_str()), (404, Some("没有这个位置：nope。")));
    for headers in [
        vec![],
        vec![("Origin", "http://evil.example")],
        vec![("Origin", "http://127.0.0.1:9999")],
    ] {
        let (status, answer) = plain(&service, Method::GET, "/api/lsp?place=main", &headers).await;
        assert_eq!(status, 403, "{headers:?}");
        assert_eq!(answer["error"], "not_allowed");
        assert_eq!(answer["message"], "The language service answers only to the page of this service.");
    }
    // Missing place is 400 not well formed before Origin.
    let (status, answer) = plain(&service, Method::GET, "/api/lsp", &[("Origin", "http://evil.example")]).await;
    assert_eq!(status, 400);
    assert_eq!(answer["error"], "bad_request");
    assert!(answer["message"].as_str().unwrap().contains("missing field `place`"));
    let (status, answer) = plain(&service, Method::GET, "/api/lsp?place=main&x=1", &page).await;
    assert_eq!(status, 400);
    assert!(answer["message"].as_str().unwrap().starts_with("The request is not well formed: "));
    // No new write: POST is 404.
    let (status, answer) = plain(&service, Method::POST, "/api/lsp?place=main", &page).await;
    assert_eq!(status, 404);
    assert_eq!(answer["message"], "There is no POST /api/lsp.");
    // No process was spawned by any refusal.
    assert!(repo.marks().is_empty(), "{:?}", repo.marks());
}

#[actix_web::test]
async fn lsp_relays() {
    let repo = Repo::new();
    let script = repo.echo_script();
    let service = repo.service(script);
    let (addr, handle) = serve(service).await;
    let (mut conn, status) = connect!(addr, "main");
    assert_eq!(status, 101);
    let mark = wait_for("first child", || repo.marks().pop()).await;
    assert_eq!(mark["argv"], json!(["--stdio"]));
    assert_eq!(mark["cwd"], repo.repository.display().to_string());
    let first = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#;
    send(&mut conn, ws::Message::Text(first.into())).await;
    assert_eq!(text(&mut conn).await, first);
    // The LSP text is relayed unchanged, private words included (the stated limit, C87).
    let private = r#"{"jsonrpc":"2.0","id":2,"method":"test/echo","params":{"word":"Bunny Hill"}}"#;
    send(&mut conn, ws::Message::Text(private.into())).await;
    assert_eq!(text(&mut conn).await, private);
    send(&mut conn, ws::Message::Close(None)).await;
    drop(conn);
    wait_dead(mark["pid"].as_i64().unwrap()).await;

    // localhost with its Origin, and the worktree place.
    let port = addr.rsplit_once(':').unwrap().1;
    let localhost = format!("localhost:{port}");
    let (mut conn, status) = connect!(localhost, "main");
    assert_eq!(status, 101);
    assert_eq!(echo(&mut conn).await, r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#);
    let (mut conn2, status) = connect!(addr, "koopa-rs-t0001");
    assert_eq!(status, 101);
    assert_eq!(echo(&mut conn2).await, r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#);
    let marks = wait_for("three children", || {
        let marks = repo.marks();
        (marks.len() == 3).then_some(marks)
    })
    .await;
    assert!(marks.iter().any(|m| m["cwd"] == repo.worktree.display().to_string()));
    assert!(marks.iter().all(|m| m["argv"] == json!(["--stdio"])));
    drop(conn);
    drop(conn2);
    for mark in marks {
        wait_dead(mark["pid"].as_i64().unwrap()).await;
    }
    handle.stop(true).await;
}

#[actix_web::test]
async fn lsp_full() {
    let repo = Repo::new();
    let script = repo.echo_script();
    let service = repo.service(script);
    let (addr, handle) = serve(service).await;
    let (mut a, status) = connect!(addr, "main");
    assert_eq!(status, 101);
    assert_eq!(echo(&mut a).await, r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#);
    let (mut b, _) = connect!(addr, "main");
    assert_eq!(echo(&mut b).await, r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#);
    let (mut c, _) = connect!(addr, "main");
    assert_eq!(echo(&mut c).await, r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#);
    let (mut d, _) = connect!(addr, "main");
    assert_eq!(echo(&mut d).await, r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#);
    let marks = repo.marks();
    assert_eq!(marks.len(), 4);
    let (mut fifth, status) = connect!(addr, "main");
    assert_eq!(status, 101);
    assert_eq!(closed(&mut fifth).await, (1013, Some(FULL.to_owned())));
    drop(fifth);
    // Closing one lets a new one in.
    let first_pid = marks[0]["pid"].as_i64().unwrap();
    send(&mut a, ws::Message::Close(None)).await;
    drop(a);
    wait_dead(first_pid).await;
    let (mut next, status) = connect!(addr, "main");
    assert_eq!(status, 101);
    assert_eq!(echo(&mut next).await, r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#);
    for conn in [&mut b, &mut c, &mut d, &mut next] {
        send(conn, ws::Message::Close(None)).await;
    }
    drop(b);
    drop(c);
    drop(d);
    drop(next);
    for mark in repo.marks() {
        wait_dead(mark["pid"].as_i64().unwrap()).await;
    }
    handle.stop(true).await;
}

#[actix_web::test]
async fn lsp_missing() {
    let repo = Repo::new();
    let missing = repo.scripts.join("no-such-lsp");
    let service = repo.service(missing.clone());
    let (addr, handle) = serve(service).await;
    let (mut conn, status) = connect!(addr, "main");
    assert_eq!(status, 101);
    let (code, reason) = closed(&mut conn).await;
    assert_eq!(code, 1011);
    assert_eq!(
        reason.as_deref(),
        Some(format!("语言服务没有启动：找不到 {}（启动 pm-server 时用 --lsp 指定路径）。", missing.display()).as_str())
    );
    handle.stop(true).await;
}

#[actix_web::test]
async fn lsp_ends() {
    let repo = Repo::new();
    let exit = repo.python(
        "exit",
        r#"
import sys, os, json
marker = __MARKERS__
os.makedirs(marker, exist_ok=True)
open(os.path.join(marker, f"{os.getpid()}.json"), "w").write(json.dumps({"argv": sys.argv[1:], "cwd": os.getcwd(), "pid": os.getpid()}))
sys.exit(0)
"#,
    );
    let service = repo.service(exit);
    let (addr, handle) = serve(service).await;
    let (mut conn, status) = connect!(addr, "main");
    assert_eq!(status, 101);
    let mark = wait_for("exit child", || repo.marks().pop()).await;
    let (code, reason) = closed(&mut conn).await;
    assert_eq!(code, 1011);
    assert_eq!(reason.as_deref(), Some(EXITED));
    wait_dead(mark["pid"].as_i64().unwrap()).await;
    drop(conn);
    handle.stop(true).await;

    // A client close kills the child and reaps it, and a slot is freed.
    let repo = Repo::new();
    let script = repo.echo_script();
    let service = repo.service(script);
    let (addr, handle) = serve(service).await;
    let (mut conn, _) = connect!(addr, "main");
    assert_eq!(echo(&mut conn).await, r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#);
    let mark = wait_for("echo child", || repo.marks().pop()).await;
    let pid = mark["pid"].as_i64().unwrap();
    send(&mut conn, ws::Message::Close(None)).await;
    drop(conn);
    wait_dead(pid).await;
    let (mut again, status) = connect!(addr, "main");
    assert_eq!(status, 101);
    assert_eq!(echo(&mut again).await, r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#);
    let mark2 = wait_for("second child", || repo.marks().into_iter().find(|m| m["pid"].as_i64() != Some(pid))).await;
    drop(again);
    wait_dead(mark2["pid"].as_i64().unwrap()).await;
    handle.stop(true).await;
}

#[actix_web::test]
async fn lsp_bad_frames() {
    let run_child_bad = |name: &str, raw: &str| -> (Repo, PathBuf) {
        let repo = Repo::new();
        let body = format!(
            "import sys, os, json, time\nmarker = __MARKERS__\nos.makedirs(marker, exist_ok=True)\nopen(os.path.join(marker, str(os.getpid()) + '.json'), 'w').write(json.dumps({{'pid': os.getpid()}}))\nsys.stdout.buffer.write({raw:?}.encode())\nsys.stdout.buffer.flush()\ntime.sleep(20)\n"
        );
        let script = repo.python(name, &body);
        (repo, script)
    };
    for (name, raw) in [
        ("badcl", "Content-Length: abc\r\n\r\n"),
        ("badhead", &format!("X: {}\r\n\r\n", "a".repeat(9000))),
        ("badbig", "Content-Length: 8388609\r\n\r\n"),
    ] {
        let (repo, script) = run_child_bad(name, raw);
        let service = repo.service(script);
        let (addr, handle) = serve(service).await;
        let (mut conn, _) = connect!(addr, "main");
        let mark = wait_for("bad child", || repo.marks().pop()).await;
        let (code, reason) = closed(&mut conn).await;
        assert_eq!(code, 1011, "{name}");
        assert_eq!(reason.as_deref(), Some(BAD), "{name}");
        wait_dead(mark["pid"].as_i64().unwrap()).await;
        drop(conn);
        handle.stop(true).await;
    }

    let repo = Repo::new();
    let script = repo.echo_script();
    let service = repo.service(script);
    let (addr, handle) = serve(service).await;
    // binary frame from the page: 1003
    let (mut conn, _) = connect!(addr, "main");
    let mark = wait_for("binary child", || repo.marks().pop()).await;
    send(&mut conn, ws::Message::Binary(vec![1, 2, 3].into())).await;
    let (code, _) = closed(&mut conn).await;
    assert_eq!(code, 1003);
    drop(conn);
    wait_dead(mark["pid"].as_i64().unwrap()).await;
    // not JSON: 1008
    let (mut conn, _) = connect!(addr, "main");
    let mark = wait_for("json child", || repo.marks().pop()).await;
    send(&mut conn, ws::Message::Text("not json".into())).await;
    assert_eq!(closed(&mut conn).await, (1008, Some("消息不是 JSON。".to_owned())));
    drop(conn);
    wait_dead(mark["pid"].as_i64().unwrap()).await;
    // above 8 MiB: 1009
    let (mut conn, _) = connect!(addr, "main");
    let mark = wait_for("big child", || repo.marks().pop()).await;
    let big = "a".repeat((8 << 20) + 1);
    send(&mut conn, ws::Message::Text(big.into())).await;
    assert_eq!(closed(&mut conn).await, (1009, Some("消息太大。".to_owned())));
    drop(conn);
    wait_dead(mark["pid"].as_i64().unwrap()).await;
    handle.stop(true).await;
}

#[actix_web::test]
async fn lsp_two_sessions() {
    let repo = Repo::new();
    let script = repo.echo_script();
    let service = repo.service(script);
    let (addr, handle) = serve(service.clone()).await;
    let (mut main, status) = connect!(addr, "main");
    assert_eq!(status, 101);
    let (mut wt, status) = connect!(addr, "koopa-rs-t0001");
    assert_eq!(status, 101);
    let marks = wait_for("two children", || {
        let marks = repo.marks();
        (marks.len() == 2).then_some(marks)
    })
    .await;
    let main_mark = marks.iter().find(|m| m["cwd"] == repo.repository.display().to_string()).unwrap();
    let wt_mark = marks.iter().find(|m| m["cwd"] == repo.worktree.display().to_string()).unwrap();
    assert_ne!(main_mark["pid"], wt_mark["pid"]);
    // a GET answers while the sessions are open
    let mut answer = awc::Client::new()
        .get(format!("http://{addr}/api/code/tree?place=main"))
        .send()
        .await
        .unwrap();
    assert_eq!(answer.status(), 200);
    let body: Value = answer.json().await.unwrap();
    assert_eq!(body["place"], "main");
    // closing one leaves the other
    send(&mut main, ws::Message::Close(None)).await;
    drop(main);
    wait_dead(main_mark["pid"].as_i64().unwrap()).await;
    assert!(alive(wt_mark["pid"].as_i64().unwrap()));
    assert_eq!(echo(&mut wt).await, r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#);
    send(&mut wt, ws::Message::Close(None)).await;
    drop(wt);
    wait_dead(wt_mark["pid"].as_i64().unwrap()).await;
    handle.stop(true).await;
}
