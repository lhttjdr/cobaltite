//! The work ledger in a browser, live: Kanban by loop, Gantt chart, burn chart, AOE/AOV and a table.
//!
//! `cobaltite-board [ledger folder] [port]`, then http://127.0.0.1:8765/. It listens on this machine only and changes nothing in
//! the ledger. The rules stay where they are: loops from `gate.py json`, points from `score.py`, networks from `network.js`.
//! The page hears of a change through `/api/events` and then reads `/api/state`.

use std::collections::{BTreeMap, HashMap, hash_map::DefaultHasher};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, RwLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use actix_web::http::header;
use actix_web::middleware::DefaultHeaders;
use actix_web::{App, HttpRequest, HttpResponse, HttpServer, guard, web};
use chrono::{Local, NaiveDateTime, TimeZone};
use regex::Regex;
use serde_json::{Map, Value, json};
use tokio::sync::watch;

const DAY: i64 = 86_400;
type Result<T> = std::result::Result<T, String>;

/// What is read beside the task files, each at its own pace.
#[derive(Default)]
struct Sources {
    gates: Value,
    points: HashMap<String, i64>,
    times: HashMap<String, (Option<i64>, Option<i64>)>,
    pool: Value,
    networks: HashMap<&'static str, String>,
    tasks: Vec<Map<String, Value>>,
}

struct Board {
    ledger: PathBuf,
    home: PathBuf,
    sources: RwLock<Sources>,
    answer: RwLock<Arc<str>>,
    /// The hash of the answer: it changes when there is something new to see.
    changed: watch::Sender<u64>,
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// The output of a command which ended well within a minute.
async fn output(folder: &Path, program: impl AsRef<std::ffi::OsStr>, args: &[&str]) -> Result<String> {
    let mut command = tokio::process::Command::new(program);
    command.args(args).current_dir(folder).stdin(Stdio::null()).kill_on_drop(true);
    let done = tokio::time::timeout(Duration::from_secs(60), command.output());
    let done = done.await.map_err(|_| format!("{args:?}: no answer in a minute"))?.map_err(|e| format!("{args:?}: {e}"))?;
    if !done.status.success() {
        return Err(format!("{args:?}: {}", String::from_utf8_lossy(&done.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&done.stdout).into_owned())
}

/// The task files with the time of their last change.
fn task_files(ledger: &Path) -> Vec<(PathBuf, SystemTime)> {
    let mut files = Vec::new();
    for folder in ["tasks", "tasks/done"] {
        for entry in std::fs::read_dir(ledger.join(folder)).into_iter().flatten().flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with('T') && name.ends_with(".md") {
                if let Ok(time) = entry.metadata().and_then(|m| m.modified()) {
                    files.push((entry.path(), time));
                }
            }
        }
    }
    files.sort();
    files
}

/// The head of a task file; `None` for a file without an id.
fn task(text: &str) -> Option<Map<String, Value>> {
    let head = text.strip_prefix("---")?.split("\n---").next()?;
    let field = |key: &str| {
        let line = head.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(':'));
        line.unwrap_or("").trim().trim_matches('"').to_string()
    };
    let number = |key: &str| {
        let value = field(key);
        let digits = value.trim_start_matches(|c: char| !c.is_ascii_digit());
        let end = digits.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(digits.len());
        digits[..end].parse::<f64>().unwrap_or(0.0)
    };
    let id = field("id");
    if id.is_empty() {
        return None;
    }
    let title = field("title");
    let short = Some(field("short")).filter(|s| !s.is_empty()).unwrap_or_else(|| title.clone());
    let depends = field("depends");
    let deps: Vec<&str> = depends.split(|c: char| !c.is_ascii_alphanumeric()).filter(|d| is_id(d)).collect();
    let p0 = field("parent");
    let parent = if p0.is_empty() { field("epic") } else { p0 };
    let sp0 = field("sprint");
    let sprint = if sp0.is_empty() { field("batch") } else { sp0 };
    let value = json!({
        "id": id, "title": title, "short": short, "state": field("state").split(' ').next(), "priority": field("priority"),
        "batch": field("batch"), "owner": field("owner"), "est": number("estimate_h"), "progress": number("progress").min(100.0), "deps": deps,
        "parent": parent, "sprint": sprint, "from_sprint": field("from_sprint"),
    });
    value.as_object().cloned()
}

fn is_id(text: &str) -> bool {
    text.len() == 5 && text.starts_with('T') && text[1..].bytes().all(|b| b.is_ascii_digit())
}

fn is_closed(task: &Map<String, Value>) -> bool {
    matches!(task["state"].as_str(), Some("merged" | "dropped" | "done"))
}

/// Of each task the time of the commit which first showed it in work, and of the one which closed it.
fn times(log: &str) -> HashMap<String, (Option<i64>, Option<i64>)> {
    let id = Regex::new(r"T\d{4}").expect("a fixed pattern");
    let (mut out, mut at, mut current) = (HashMap::<String, (Option<i64>, Option<i64>)>::new(), 0, String::new());
    for line in log.lines() {
        if let Some(time) = line.strip_prefix('@').and_then(|t| t.parse().ok()) {
            at = time;
        } else if line.starts_with("+++ ") {
            current = id.find(line).map_or(String::new(), |m| m.as_str().to_string());
        } else if let Some(state) = line.strip_prefix("+state:").filter(|_| !current.is_empty()) {
            let entry = out.entry(current.clone()).or_default();
            match state.split_whitespace().next() {
                Some("running" | "review" | "doing") => {
                    entry.0.get_or_insert(at);
                    entry.1 = None;
                }
                Some("merged" | "dropped" | "done") => {
                    entry.1.get_or_insert(at);
                }
                _ => {}
            }
        }
    }
    out
}

/// `points order band T0001 …` lines of score.py: the second number is the points of a task.
fn points(text: &str) -> HashMap<String, i64> {
    let line = Regex::new(r"^ *\d+ +(\d+)\S* .*?(T\d{4})").expect("a fixed pattern");
    text.lines().filter_map(|l| line.captures(l)).filter_map(|c| Some((c[2].to_string(), c[1].parse().ok()?))).collect()
}

/// The hours of burn.tsv: time, all tasks, closed tasks.
fn burn(text: &str) -> Vec<Value> {
    let hour = |line: &str| {
        let mut cells = line.split('\t');
        let time = NaiveDateTime::parse_from_str(&format!("{}:00", cells.next()?), "%Y-%m-%d %H:%M").ok()?;
        let time = Local.from_local_datetime(&time).earliest()?.timestamp();
        Some(json!([time, cells.next()?.parse::<i64>().ok()?, cells.next()?.parse::<i64>().ok()?]))
    };
    text.lines().filter_map(hour).collect()
}

/// The agents which wrote in the last five minutes, by the description they were started with.
fn agents(home: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let sessions = home.join(".claude/projects/-home-demo-Workspaces-koopa-rs");
    for session in std::fs::read_dir(sessions).into_iter().flatten().flatten() {
        for file in std::fs::read_dir(session.path().join("subagents")).into_iter().flatten().flatten() {
            let path = file.path();
            let is_new = || file.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e.as_secs() < 300));
            if path.extension().is_some_and(|e| e == "jsonl") && is_new() {
                let about = std::fs::read(path.with_extension("meta.json")).ok();
                let about: Value = about.and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
                out.push(about["description"].as_str().unwrap_or("").to_string());
            }
        }
    }
    out.sort();
    out
}

impl Board {
    /// Joins what is known to the answer of `/api/state`, and wakes the pages if it is another one.
    fn publish(&self) {
        let sources = self.sources.read().expect("no panic while it is held");
        let (now, mut events) = (now(), HashMap::<&str, Vec<&Value>>::new());
        for event in sources.gates["events"].as_array().into_iter().flatten() {
            events.entry(event["task"].as_str().unwrap_or("")).or_default().push(event);
        }
        // The batch of a closed task whose file has no such field (batches.py), and the reviews that returned a task.
        let known = std::fs::read_to_string(self.ledger.join("batches.tsv")).unwrap_or_default();
        let known: HashMap<&str, &str> = known.lines().filter_map(|l| l.split_once('\t')).collect();
        let mut returns = HashMap::<String, u32>::new();
        for line in std::fs::read_to_string(self.ledger.join("returns.tsv")).unwrap_or_default().lines() {
            let mut cells = line.split('\t');
            if let (Some(batch), _, Some("return")) = (cells.next(), cells.next(), cells.next()) {
                *returns.entry(batch.to_string()).or_default() += 1;
            }
        }
        let (mut shown, mut archive, mut closed, mut work) = (Vec::new(), Vec::new(), 0, 0);
        for task in &sources.tasks {
            let id = task["id"].as_str().unwrap_or("");
            let (start, end) = sources.times.get(id).copied().unwrap_or_default();
            let is_closed = is_closed(task);
            closed += i64::from(is_closed);
            work += i64::from(matches!(task["state"].as_str(), Some("running" | "review" | "doing" | "blocked")));
            let is_old = is_closed && end.is_none_or(|e| now - e > 3 * DAY);
            let mut task = task.clone();
            if let Some(batch) = known.get(id).filter(|_| is_closed && task["batch"] == "") {
                task.insert("batch".into(), json!(batch.split('\t').next()));
            }
            task.insert("start".into(), json!(start));
            task.insert("end".into(), json!(end.filter(|_| is_closed)));
            task.insert("points".into(), json!(sources.points.get(id)));
            task.insert("events".into(), json!(events.get(id).cloned().unwrap_or_default()));
            if let Some(gates) = sources.gates["tasks"][id].as_object().filter(|_| !is_closed) {
                task.extend(gates.clone());
            }
            if is_old { &mut archive } else { &mut shown }.push(Value::Object(task));
        }
        let burn = burn(&std::fs::read_to_string(self.ledger.join("burn.tsv")).unwrap_or_default());
        let state = json!({
            "tasks": shown, "archive": archive, "total": sources.tasks.len(), "closed": closed, "work": work, "burn": burn,
            "batches": sources.gates["batches"], "returns": returns, "pool": sources.pool, "agents": agents(&self.home),
        });
        drop(sources);
        let text = state.to_string();
        let mut hash = DefaultHasher::new();
        text.hash(&mut hash);
        let hash = hash.finish();
        self.changed.send_if_modified(|old| {
            if *old == hash {
                return false;
            }
            *self.answer.write().expect("no panic while it is held") = text.into();
            *old = hash;
            true
        });
    }

    fn change(&self, set: impl FnOnce(&mut Sources)) {
        set(&mut self.sources.write().expect("no panic while it is held"));
        self.publish();
    }

    async fn read_gates(&self) -> Result<()> {
        let text = output(&self.ledger, "python3", &["-I", "gate.py", "json"]).await?;
        let gates = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        self.change(|s| s.gates = gates);
        Ok(())
    }

    async fn read_points(&self) -> Result<()> {
        let text = output(&self.ledger, "python3", &["-I", "score.py", "9999"]).await?;
        self.change(|s| s.points = points(&text));
        Ok(())
    }

    async fn read_times(&self) -> Result<()> {
        let args = ["log", "--reverse", "--first-parent", "--format=@%ct", "-p", "-U0", "--no-renames", "main", "--", "tasks"];
        let text = output(&self.ledger, "git", &args).await?;
        self.change(|s| s.times = times(&text));
        Ok(())
    }

    async fn read_pool(&self) -> Result<()> {
        let tool = self.home.join(".cobaltite/ec2/pool.sh");
        let count = output(&self.ledger, &tool, &["list"]).await?.lines().filter(|l| l.starts_with("i-")).count();
        let spend: Value = serde_json::from_str(output(&self.ledger, &tool, &["spend"]).await?.trim()).unwrap_or_default();
        self.change(|s| s.pool = json!({"count": count, "usd": spend["usd"]}));
        Ok(())
    }

    /// Draws the networks in a folder of its own, so that the files of the ledger stay as they are.
    async fn draw_networks(&self) -> Result<()> {
        let folder = self.home.join(".cache/cobaltite-board");
        std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        for file in ["rebuild-board.js", "network.js", "board.md"] {
            std::fs::copy(self.ledger.join(file), folder.join(file)).map_err(|e| format!("{file}: {e}"))?;
        }
        let link = folder.join("tasks");
        if std::fs::read_link(&link).ok().as_deref() != Some(&self.ledger.join("tasks")) {
            let _ = std::fs::remove_file(&link);
            std::os::unix::fs::symlink(self.ledger.join("tasks"), &link).map_err(|e| e.to_string())?;
        }
        output(&folder, "node", &["rebuild-board.js", &Local::now().format("%F %H:%M").to_string()]).await?;
        for name in ["aoe", "aov"] {
            let text = std::fs::read_to_string(folder.join(format!("network-{name}.svg"))).map_err(|e| e.to_string())?;
            self.sources.write().expect("no panic while it is held").networks.insert(name, text);
        }
        Ok(())
    }

    /// Looks at the ledger every two seconds; what a change touches is read again, the rest once a minute.
    async fn watch(self: Arc<Self>) {
        let mut read = BTreeMap::<PathBuf, (SystemTime, Option<Map<String, Value>>)>::new();
        let (mut gates_of, mut turn) = (None, 0u64);
        loop {
            let files = task_files(&self.ledger);
            let mut is_changed = files.len() != read.len();
            for (path, time) in &files {
                if read.get(path).is_none_or(|(t, _)| t != time) {
                    is_changed = true;
                    read.insert(path.clone(), (*time, std::fs::read_to_string(path).ok().and_then(|t| task(&t))));
                }
            }
            if is_changed {
                read.retain(|path, _| files.binary_search_by(|(p, _)| p.cmp(path)).is_ok());
                let tasks = read.values().filter_map(|(_, t)| t.clone()).collect();
                self.change(|s| s.tasks = tasks);
            }
            let log = std::fs::metadata(self.ledger.join("gates.tsv")).and_then(|m| m.modified()).ok();
            let mut failed = Vec::new();
            if is_changed || log != gates_of {
                gates_of = log;
                failed.push(self.read_gates().await);
                failed.push(self.read_points().await);
                failed.push(self.draw_networks().await);
            }
            if turn.is_multiple_of(30) {
                let ledger = self.ledger.clone();
                tokio::task::spawn_blocking(move || {
                    let _ = std::process::Command::new("python3").arg("-I").arg("burn.py").current_dir(&ledger).output();
                });
                failed.push(self.read_times().await);
                let board = self.clone();
                tokio::spawn(async move { tell(board.read_pool().await) });
            }
            failed.into_iter().for_each(tell);
            self.publish();
            turn += 1;
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
    }
}

fn tell(result: Result<()>) {
    if let Err(message) = result {
        eprintln!("{} {message}", Local::now().format("%F %T"));
    }
}

async fn state(board: web::Data<Board>, request: HttpRequest) -> HttpResponse {
    let tag = format!("\"{:x}\"", *board.changed.borrow());
    if request.headers().get(header::IF_NONE_MATCH).is_some_and(|t| t.as_bytes() == tag.as_bytes()) {
        return HttpResponse::NotModified().insert_header((header::ETAG, tag)).finish();
    }
    let text = board.answer.read().expect("no panic while it is held").to_string();
    HttpResponse::Ok().content_type("application/json; charset=utf-8").insert_header((header::ETAG, tag)).body(text)
}

/// A line for each change, and one every 15 seconds so that a lost connection is noticed.
async fn events(board: web::Data<Board>) -> HttpResponse {
    let changes = board.changed.subscribe();
    let stream = futures_util::stream::unfold((changes, true), |(mut changes, is_first)| async move {
        let line = if is_first {
            "data: hello\n\n"
        } else {
            match tokio::time::timeout(Duration::from_secs(15), changes.changed()).await {
                Ok(Ok(())) => "data: changed\n\n",
                Ok(Err(_)) => return None,
                Err(_) => "data: here\n\n",
            }
        };
        Some((Ok::<_, actix_web::Error>(web::Bytes::from_static(line.as_bytes())), (changes, false)))
    });
    HttpResponse::Ok().content_type("text/event-stream").streaming(stream)
}

/// The same news as `/api/events`, over a WebSocket (`/api/ws`): the whole state when the page comes, and again after each change.
async fn socket(board: web::Data<Board>, request: HttpRequest, body: web::Payload) -> actix_web::Result<HttpResponse> {
    let (response, mut session, mut messages) = actix_ws::handle(&request, body)?;
    actix_web::rt::spawn(async move {
        let mut changes = board.changed.subscribe();
        loop {
            let text = board.answer.read().expect("no panic while it is held").to_string();
            if session.text(text).await.is_err() {
                return;
            }
            // Until the next change, a message from the page, or 15 seconds (the page knows the line is alive by what arrives).
            let go_on = loop {
                tokio::select! {
                    changed = changes.changed() => break changed.is_ok(),
                    message = messages.recv() => match message {
                        Some(Ok(actix_ws::Message::Ping(bytes))) => {
                            if session.pong(&bytes).await.is_err() {
                                break false;
                            }
                        }
                        Some(Ok(actix_ws::Message::Close(_))) | None => break false,
                        Some(Err(_)) => break false,
                        Some(Ok(_)) => {}
                    },
                    () = tokio::time::sleep(Duration::from_secs(15)) => break true,
                }
            };
            if !go_on {
                break;
            }
        }
        let _ = session.close(None).await;
    });
    Ok(response)
}

async fn network(board: web::Data<Board>, name: web::Path<String>) -> HttpResponse {
    let sources = board.sources.read().expect("no panic while it is held");
    match sources.networks.get(name.as_str()) {
        Some(text) => HttpResponse::Ok().content_type("image/svg+xml; charset=utf-8").body(text.clone()),
        None => HttpResponse::NotFound().body("not drawn yet"),
    }
}

fn file(kind: &'static str, text: &'static str) -> HttpResponse {
    HttpResponse::Ok().content_type(kind).body(text)
}

/// The mock-up of the new board (T1297), until that board is there. It has its script in the page, so it gets a policy of its own.
async fn mock() -> HttpResponse {
    let path = PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join("Workspaces/koopa-rs-t1297-1g/tools/pm/mock/index.html");
    match std::fs::read(path) {
        Ok(page) => HttpResponse::Ok()
            .content_type("text/html; charset=utf-8")
            .insert_header((header::CONTENT_SECURITY_POLICY, "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:"))
            .body(page),
        Err(_) => HttpResponse::NotFound().body("The mock-up is not on this machine any more."),
    }
}

/// Only under a name of this machine, so that no page of the web reads the board through a name of its own.
fn is_local(context: &guard::GuardContext) -> bool {
    let host = context.head().headers().get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or("");
    matches!(host.rsplit_once(':').map_or(host, |(name, _)| name), "127.0.0.1" | "localhost")
}

fn routes(config: &mut web::ServiceConfig) {
    config.service(
        web::scope("")
            .guard(guard::fn_guard(is_local))
            .route("/", web::get().to(async || file("text/html; charset=utf-8", include_str!("../page/index.html"))))
            .route("/app.js", web::get().to(async || file("text/javascript; charset=utf-8", include_str!("../page/app.js"))))
            .route("/style.css", web::get().to(async || file("text/css; charset=utf-8", include_str!("../page/style.css"))))
            .route("/mock", web::get().to(mock))
            .route("/api/state", web::get().to(state))
            .route("/api/events", web::get().to(events))
            .route("/api/ws", web::get().to(socket))
            .route("/{name}.svg", web::get().to(network)),
    );
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let mut args = std::env::args().skip(1);
    let ledger = args.next().map_or_else(|| PathBuf::from("."), PathBuf::from).canonicalize()?;
    let port = args.next().and_then(|p| p.parse().ok()).unwrap_or(8765);
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let board = Arc::new(Board { ledger, home, sources: RwLock::default(), answer: RwLock::new("{}".into()), changed: watch::channel(0).0 });
    tokio::spawn(board.clone().watch());
    let data = web::Data::from(board);
    let server = HttpServer::new(move || {
        let headers = DefaultHeaders::new()
            .add((header::CACHE_CONTROL, "no-cache"))
            .add((header::X_CONTENT_TYPE_OPTIONS, "nosniff"))
            .add((header::CONTENT_SECURITY_POLICY, "default-src 'self'; style-src 'self' 'unsafe-inline'; connect-src 'self' ws://127.0.0.1:* ws://localhost:*; frame-ancestors 'self' vscode-webview:"));
        App::new().app_data(data.clone()).wrap(headers).configure(routes)
    });
    println!("http://127.0.0.1:{port}/");
    server.workers(2).shutdown_timeout(1).bind(("127.0.0.1", port))?.run().await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn head_of_a_task_file() {
        let t = task("---\nid: T0001\ntitle: \"A: b\"\nstate: running (x)\nestimate_h: 1.5\nprogress: 40%\ndepends: [T0002, T0003]\n---\n\nstate: merged\n").unwrap();
        assert_eq!((t["short"].as_str(), t["state"].as_str()), (Some("A: b"), Some("running")));
        assert_eq!((t["est"].as_f64(), t["progress"].as_f64()), (Some(1.5), Some(40.0)));
        assert_eq!(t["deps"], json!(["T0002", "T0003"]));
        assert!(task("no head").is_none());
    }

    #[test]
    fn times_of_a_task_opened_again() {
        let log = "@10\n+++ b/tasks/T0001-a.md\n+state: running\n@20\n+++ b/tasks/T0001-a.md\n+state: merged\n@30\n+++ b/tasks/T0001-a.md\n+state: review\n";
        assert_eq!(times(log)["T0001"], (Some(10), None));
    }

    #[test]
    fn points_are_the_second_number() {
        assert_eq!(points("  114   87  now   T1118 running\n   54   60^ next  T0375 planned\n"), HashMap::from([("T1118".into(), 87), ("T0375".into(), 60)]));
    }
}
