//! The addresses of DESIGN.md, 7.1, which are there so far: status, body, and who may ask for a change.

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

fn token(answer: &(u16, Value)) -> String {
    answer.1["token"]
        .as_str()
        .unwrap_or_else(|| panic!("no token: {answer:?}"))
        .to_owned()
}

/// A fault in the file on `main` is told in `wake` until a good one is there; everything else is taken up.
#[actix_web::test]
async fn a_faulty_workflow_on_main() {
    let client = Client::new();
    let repository = client.folder.path().join("repository");
    let file = repository.join("tools/pm/workflow.toml");
    let good = include_str!("../../workflow.toml");
    let commit = |text: &str| {
        std::fs::write(&file, text).unwrap();
        git(&repository, &["add", "."]);
        git(&repository, &["commit", "-qm", "a"]);
        client.service.load(&server())
    };
    let told = async || {
        let wake = client.get("/api/wake").await.1;
        let lines = without_people(&wake);
        let words = |l: &Value| format!("{} {}", l["kind"], l["text"]);
        lines.iter().map(words).collect::<Vec<_>>()
    };
    assert_eq!(commit(good).unwrap()[9], "workflow");
    assert_eq!(told().await, Vec::<String>::new());
    let line = good.lines().position(|l| l.contains("待办")).unwrap() + 1;
    assert!(commit(&good.replacen("label = \"待办\"", "label = \"\"", 1)).is_err());
    assert_eq!(
        told().await,
        [format!(
            "\"WORKFLOW\" \"workflow.toml, line {line}: a label is empty. The one before stays in force\""
        )]
    );
    commit(good).unwrap();
    assert_eq!(told().await, Vec::<String>::new());
}

/// A page which has the answer already gets 304, until something changed; and the whole backlog comes in one answer.
#[actix_web::test]
async fn an_answer_which_is_there_already() {
    let client = Client::new();
    for title in ["A", "B", "C"] {
        let body = json!({ "title": title, "template": "software" });
        client.send(Method::POST, "/api/items", body).await;
    }
    let app = test::init_service(App::new().configure(routes(client.service.clone()))).await;
    let ask = async |path: &str, tag: Option<&str>| {
        let mut asked = test::TestRequest::get()
            .uri(path)
            .insert_header(("Host", HOST));
        if let Some(tag) = tag {
            asked = asked.insert_header(("If-None-Match", tag));
        }
        let answer = test::call_service(&app, asked.to_request()).await;
        let tag = answer.headers().get("ETag").unwrap();
        let tag = tag.to_str().unwrap().to_owned();
        assert_eq!(answer.headers().get("Cache-Control").unwrap(), "no-cache");
        let status = answer.status().as_u16();
        (status, tag, test::read_body(answer).await)
    };
    for path in [
        "/api/board?sprint=all",
        "/api/backlog",
        "/api/issues/T0001",
        "/api/people",
        "/api/workflow",
    ] {
        // The minute can end between two questions: then it is asked again.
        let mut same = false;
        for _ in 0..3 {
            let (status, tag, body) = ask(path, None).await;
            assert_eq!((status, body.is_empty()), (200, false), "{path}");
            let (status, again, body) = ask(path, Some(&tag)).await;
            if status == 304 {
                assert_eq!((again == tag, body.len()), (true, 0), "{path}");
                same = true;
                break;
            }
        }
        assert!(same, "{path}");
    }
    let (_, tag, _) = ask("/api/backlog", None).await;
    let (status, other, _) = ask("/api/backlog?most=1000", Some(&tag)).await;
    assert_eq!((status, other == tag), (200, false), "another question");
    client
        .send(
            Method::POST,
            "/api/items/T0001/comments",
            json!({ "text": "a" }),
        )
        .await;
    assert_eq!(
        ask("/api/backlog", Some(&tag)).await.0,
        200,
        "after a change"
    );
    let (_, tag, _) = ask("/api/backlog", None).await;
    let it = client.folder.path().join("repository/.claude/ledger/it");
    std::fs::create_dir_all(&it).unwrap();
    std::fs::write(it.join("B309.md"), "## Tasks\n").unwrap();
    assert_eq!(
        ask("/api/backlog", Some(&tag)).await.0,
        200,
        "after a line of the PM"
    );

    let count = async |ask: &str| {
        let list = client.get(&format!("/api/backlog?most={ask}")).await.1;
        let list = &list["backlog"];
        (
            list["issues"].as_array().unwrap().len(),
            list["after"].clone(),
        )
    };
    assert_eq!(count("2").await, (2, json!("T0002")));
    assert_eq!(count("5000").await, (3, Value::Null));
}

/// The page 成员, before the switch and by its questions.
#[actix_web::test]
async fn the_members_by_their_addresses() {
    let client = Client::new();
    let count = async |ask: &str| {
        let (status, found) = client.get(&format!("/api/people{ask}")).await;
        assert_eq!(status, 200, "{found}");
        found["people"].as_array().unwrap().len()
    };
    let (_, all) = client.get("/api/people").await;
    let one = &all["people"][0];
    assert_eq!(
        (&one["id"], &one["role"]["label"], &one["in_file"]),
        (&json!("chief"), &json!("项目经理"), &json!(true))
    );
    assert_eq!(
        (&one["state"], &one["version"]),
        (&json!("free"), &json!(1))
    );
    let roles = all["roles"].as_array().unwrap();
    assert_eq!(roles.len(), 21);
    assert_eq!(roles[0]["at_work"], json!([]));
    assert_eq!(count("?role=java-engineer").await, 3);
    let body = json!({ "why": "enough" });
    client
        .send(Method::POST, "/api/people/java-a/retire", body)
        .await;
    assert_eq!(count("?role=java-engineer&active=1").await, 2);
    assert_eq!(count("?role=java-engineer&free=0").await, 1);
    let (status, page) = client.get("/api/people/pm").await;
    assert_eq!((status, &page["member"]["id"]), (200, &json!("chief")));
    assert_eq!(page["changes"][0]["text"], "成为成员");
    assert_eq!(client.get("/api/people/nobody").await.0, 404);
}

/// What moves on `main` is taken up without a word; a fault in one file keeps no other back.
#[actix_web::test]
async fn main_moves() {
    let client = Client::new();
    let repository = client.folder.path().join("repository");
    let commit = |name: &str, text: &str| {
        std::fs::write(repository.join("tools/pm").join(name), text).unwrap();
        git(&repository, &["add", "."]);
        git(&repository, &["commit", "-qm", "a"]);
    };
    let version = async || client.get("/api/workflow").await.1["head"]["workflow"].clone();
    client.service.look_at_main().unwrap();
    assert_eq!(version().await, 0);
    commit("workflow.toml", include_str!("../../workflow.toml"));
    commit("epics.toml", "[issues]\nT0001 = \"mf\"\n");
    assert!(
        client.service.look_at_main().is_err(),
        "the epics have a fault"
    );
    assert_eq!(version().await, 1, "and the workflow is there");
    let wake = client.get("/api/wake").await.1;
    assert_eq!(without_people(&wake)[0]["kind"], "EPICS");
    client.service.look_at_main().unwrap(); // told once
    // The roles are wrong, and the epics good again.
    commit(
        "epics.toml",
        "[[epic]]\nid = \"mf\"\nlabel = \"MF\"\n[issues]\n",
    );
    commit("roles.toml", "[set.x]\n");
    assert!(client.service.look_at_main().is_err());
    let wake = client.get("/api/wake").await.1;
    let lines = without_people(&wake);
    let kinds: Vec<_> = lines.iter().map(|l| &l["kind"]).collect();
    assert_eq!(kinds, ["AGENTS"]);
}

/// The four answers of the screens come over HTTP, each with its head; what is not known is refused with its name.
#[actix_web::test]
async fn the_screens_read() {
    let client = Client::new().with_issue().await;
    for (path, field) in [
        ("/api/board?sprint=all&show=issues&all_tasks=1", "cards"),
        ("/api/backlog?q=threads", "sprints"),
        ("/api/issues/T0001", "tasks"),
        ("/api/workflow", "states"),
    ] {
        let (status, answer) = client.get(path).await;
        assert_eq!(
            (status, &answer["head"]["mode"]),
            (200, &json!("service")),
            "{path}"
        );
        assert!(!answer[field].as_array().unwrap().is_empty(), "{path}");
    }
    let (_, issue) = client.get("/api/issues/T0001").await;
    assert_eq!(issue["tasks"][0]["id"], "T0001-1");
    assert_eq!(issue["tasks"][0]["transitions"][0]["refused"], Value::Null);
    assert_eq!(client.get("/api/issues/T0009").await.0, 404);
    // Not even while somebody holds the store: a pass over the files takes seconds.
    let held = client.service.hold();
    let answer =
        actix_web::rt::time::timeout(std::time::Duration::from_secs(5), client.get("/api/board"));
    assert_eq!(answer.await.expect("it waits for the store").0, 200);
    drop(held);
    let (status, refused) = client.get("/api/board?colour=1").await;
    assert_eq!(status, 400);
    assert!(refused["message"].as_str().unwrap().contains("colour"));
}

#[actix_web::test]
async fn each_address_changes_and_reads() {
    let client = Client::new();
    let link = json!({ "kind": "page", "target": "p. 31" });
    let issue = json!({ "title": "Threads", "template": "software", "brief": "Do it." });
    let first = client.last_change().await;
    let tasks: Vec<(Method, &str, Value, u16, &str)> = vec![
        (Method::POST, "/api/items", issue.clone(), 201, "T0001"),
        (Method::POST, "/api/items", issue, 201, "T0002"),
        (
            Method::PATCH,
            "/api/items/T0001",
            json!({ "version": 1, "size": "M", "estimate_h": 4 }),
            200,
            "T0001",
        ),
        (
            Method::PUT,
            "/api/items/T0001/sections/Where%20it%20stands",
            json!({ "text": "a" }),
            200,
            "T0001",
        ),
        (
            Method::POST,
            "/api/items/T0001/sections/Result/append",
            json!({ "text": "b" }),
            200,
            "T0001",
        ),
        (
            Method::POST,
            "/api/items/T0001/log",
            json!({ "text": "c" }),
            201,
            "T0001",
        ),
        (
            Method::POST,
            "/api/items/T0001-1/comments",
            json!({ "text": "d" }),
            201,
            "T0001-1",
        ),
        (
            Method::POST,
            "/api/items/T0001/links",
            link.clone(),
            201,
            "T0001",
        ),
        (Method::DELETE, "/api/items/T0001/links", link, 200, "T0001"),
        (
            Method::POST,
            "/api/items/T0001/claims",
            json!({ "pattern": "docs/**" }),
            201,
            "T0001",
        ),
        (
            Method::DELETE,
            "/api/items/T0001/claims",
            json!({ "pattern": "docs/**" }),
            200,
            "T0001",
        ),
        (
            Method::POST,
            "/api/items/T0001/depends",
            json!({ "on": "T0002", "kind": "finish" }),
            201,
            "T0001",
        ),
        (
            Method::DELETE,
            "/api/items/T0001/depends",
            json!({ "on": "T0002" }),
            200,
            "T0001",
        ),
        (
            Method::POST,
            "/api/items/T0001/waivers",
            json!({ "rule": "claim_missing", "why": "docs" }),
            201,
            "T0001",
        ),
        (
            Method::POST,
            "/api/items/T0002/state",
            json!({ "to": "dropped", "why": "twice" }),
            200,
            "T0002",
        ),
        (
            Method::POST,
            "/api/people",
            json!({ "id": "ye-qing", "name": "叶青", "role": "java-engineer", "why": "more work" }),
            201,
            "ye-qing",
        ),
        (
            Method::POST,
            "/api/people/ye-qing/retire",
            json!({ "why": "a" }),
            200,
            "ye-qing",
        ),
        (
            Method::POST,
            "/api/people/ye-qing/activate",
            json!({ "version": 2, "why": "b" }),
            200,
            "ye-qing",
        ),
        (
            Method::PATCH,
            "/api/people/ye-qing",
            json!({ "version": 3, "name": "叶清", "why": "a slip" }),
            200,
            "ye-qing",
        ),
        (
            Method::POST,
            "/api/users/wbs/resume",
            json!({ "new": true }),
            200,
            "planner",
        ),
        (
            Method::POST,
            "/api/runs/R0001/link",
            json!({ "agent": "a1" }),
            200,
            "R0001",
        ),
        (
            Method::POST,
            "/api/tasks/T0001-1/skip",
            json!({ "why": "known" }),
            200,
            "T0001-1",
        ),
        (
            Method::POST,
            "/api/dispatch",
            json!({ "task": "T0001-2", "role": "internal-designer" }),
            201,
            "T0001-2",
        ),
        (
            Method::POST,
            "/api/tasks/T0001-2/withdraw",
            json!({}),
            200,
            "T0001-2",
        ),
    ];
    let count = tasks.len() as i64;
    for (n, (method, path, body, status, id)) in (1..).zip(tasks) {
        let (got, answer) = client.send(method, path, body).await;
        assert_eq!(
            (got, answer["id"].as_str(), answer["change"].as_i64()),
            (status, Some(id), Some(first + n)),
            "{path}: {answer}"
        );
    }
    assert_eq!(
        client.get("/api/health").await,
        (
            200,
            json!({ "version": "0.1.0", "change": first + count, "zone": client.get("/api/health").await.1["zone"] })
        )
    );
    let (status, issue) = client
        .get("/api/items/T0001?with=sections,log,tasks,users")
        .await;
    assert_eq!(
        (
            status,
            &issue["size"],
            &issue["log"][0]["text"],
            &issue["tasks"][0]["key"]
        ),
        (200, &json!("M"), &json!("c"), &json!("study"))
    );
    let names: Vec<_> = issue["sections"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Brief", "Where it stands", "Result"]);
    let (_, found) = client.get("/api/items?state=doing&kind=issue&q=thr").await;
    assert_eq!(
        (found["items"].as_array().unwrap().len(), &found["next"]),
        (1, &Value::Null)
    );
    let (_, found) = client
        .get(&format!(
            "/api/changes?item=T0001&user=human&since={}",
            first + count - 2
        ))
        .await;
    let verbs: Vec<_> = found["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["verb"].as_str().unwrap())
        .collect();
    assert_eq!(verbs, ["dispatch", "withdraw"]);
    let (_, found) = client.get("/api/users?role=internal-designer").await;
    assert_eq!(
        (&found["users"][0]["id"], &found["users"][0]["state"]),
        (&json!("designer-a"), &json!("free"))
    );
    assert_eq!(
        client.get("/api/users/wbs/resume").await.0,
        404,
        "resuming is no reading address"
    );
    let (status, run) = client
        .ask(&NOBODY, Method::POST, "/api/users/wbs/resume", "")
        .await;
    assert_eq!(
        (status.as_u16(), &run["run"], &run["agent_id"]),
        (200, &json!("R0001"), &json!("a1"))
    );
}

#[actix_web::test]
async fn an_issue_by_its_pm_an_author_and_a_reviewer() {
    let client = Client::new().with_issue().await;
    let pm = token(
        &client
            .ask(&NOBODY, Method::POST, "/api/hello", "")
            .await
            .into_answer(),
    );
    let dispatched = client
        .with(
            &pm,
            Method::POST,
            "/api/dispatch",
            json!({ "task": "T0001-1", "role": "internal-designer" }),
        )
        .await;
    assert_eq!(
        (dispatched.0, &dispatched.1["user"], &dispatched.1["name"]),
        (201, &json!("designer-a"), &json!("设计师甲"))
    );
    let author = token(&dispatched);
    let post = |token: String, path: &'static str, body: Value| {
        let client = &client;
        async move { client.with(&token, Method::POST, path, body).await }
    };
    assert_eq!(
        post(author.clone(), "/api/tasks/T0001-1/start", json!({}))
            .await
            .0,
        200
    );
    let (status, refused) = post(
        author.clone(),
        "/api/items/T0001/state",
        json!({ "to": "blocked", "why": "a" }),
    )
    .await;
    assert_eq!((status, &refused["error"]), (403, &json!("not_allowed")));
    assert_eq!(
        post(
            author.clone(),
            "/api/tasks/T0001-1/submit/try",
            json!({ "what": "a" })
        )
        .await,
        (200, json!({ "missing": [] }))
    );
    assert_eq!(
        post(
            author.clone(),
            "/api/tasks/T0001-1/submit",
            json!({ "what": "a", "commits": ["9e041c978"] })
        )
        .await
        .0,
        200
    );
    let reviewer = token(&post(pm.clone(), "/api/dispatch", json!({ "task": "T0001-1" })).await);
    let (status, answer) = post(
        reviewer.clone(),
        "/api/tasks/T0001-1/return",
        json!({ "points": "row 3" }),
    )
    .await;
    assert_eq!(
        (status, &answer["round"], &answer["goes_on"]),
        (200, &json!(2), &json!("designer-a"))
    );
    let (status, refused) = post(
        reviewer,
        "/api/items/T0001/comments",
        json!({ "text": "a" }),
    )
    .await;
    assert_eq!(
        (status, &refused["error"]),
        (401, &json!("no_user")),
        "its run is over"
    );
    assert_eq!(
        post(author.clone(), "/api/tasks/T0001-1/start", json!({}))
            .await
            .0,
        200
    );
    assert_eq!(
        post(author, "/api/tasks/T0001-1/submit", json!({ "what": "b" }))
            .await
            .0,
        200
    );
    let reviewer = token(&post(pm, "/api/dispatch", json!({ "task": "T0001-1" })).await);
    assert_eq!(
        post(
            reviewer,
            "/api/tasks/T0001-1/pass",
            json!({ "what": "all" })
        )
        .await
        .0,
        200
    );
    assert_eq!(client.get("/api/items/T0001").await.1["progress"], 40);
}

/// The answer of `ask` as that of `with`.
trait IntoAnswer {
    fn into_answer(self) -> (u16, Value);
}

impl IntoAnswer for (StatusCode, Value) {
    fn into_answer(self) -> (u16, Value) {
        (self.0.as_u16(), self.1)
    }
}

#[actix_web::test]
async fn without_a_user_everything_is_only_read() {
    let client = Client::new().with_issue().await;
    client.ask(&NOBODY, Method::POST, "/api/hello", "").await;
    let before = client.last_change().await;
    let addresses = [
        (
            Method::POST,
            "/api/items",
            json!({ "title": "a", "template": "tool" }),
        ),
        (
            Method::PATCH,
            "/api/items/T0001",
            json!({ "version": 2, "title": "b" }),
        ),
        (
            Method::PUT,
            "/api/items/T0001/sections/Result",
            json!({ "text": "a" }),
        ),
        (
            Method::POST,
            "/api/items/T0001/sections/Result/append",
            json!({ "text": "a" }),
        ),
        (Method::POST, "/api/items/T0001/log", json!({ "text": "a" })),
        (
            Method::DELETE,
            "/api/items/T0001/links",
            json!({ "kind": "page", "target": "a" }),
        ),
        (Method::POST, "/api/dispatch", json!({ "task": "T0001-1" })),
        (Method::POST, "/api/tasks/T0001-1/start", json!({})),
        (
            Method::POST,
            "/api/tasks/T0001-1/submit/try",
            json!({ "what": "a" }),
        ),
        (
            Method::POST,
            "/api/people",
            json!({ "id": "a", "name": "a", "role": "java-engineer", "why": "a" }),
        ),
        (
            Method::PATCH,
            "/api/people/java-a",
            json!({ "name": "a", "why": "a" }),
        ),
        (
            Method::POST,
            "/api/people/java-a/retire",
            json!({ "why": "a" }),
        ),
        (
            Method::POST,
            "/api/users/wbs/resume",
            json!({ "new": true }),
        ),
        (
            Method::POST,
            "/api/runs/R0001/link",
            json!({ "agent": "a" }),
        ),
        (Method::POST, "/api/templates/load", json!({})),
    ];
    // Nothing; half of what the page sends; the page of somebody else; tokens which are none.
    let asks: [&[(&str, &str)]; 7] = [
        &[],
        &[("X-PM-Request", "1")],
        &[("Origin", PAGE)],
        &[("X-PM-Request", "1"), ("Origin", "http://evil.example")],
        &[("Authorization", "Bearer R0001.aaaaaaaaaaaaaaaaaaaaaaaa")],
        &[("Authorization", "Basic x")],
        &[
            ("Authorization", "Bearer x"),
            ("X-PM-Request", "1"),
            ("Origin", PAGE),
        ],
    ];
    for (method, path, body) in addresses {
        for headers in asks {
            let (status, answer) = client
                .ask(
                    &Ask {
                        host: HOST,
                        headers,
                    },
                    method.clone(),
                    path,
                    body.to_string(),
                )
                .await;
            assert_eq!(
                (status.as_u16(), &answer["error"], &answer["change"]),
                (401, &json!("no_user"), &Value::Null),
                "{path} {headers:?}"
            );
            assert!(
                answer["message"]
                    .as_str()
                    .unwrap()
                    .starts_with("No user: give your token"),
                "{answer}"
            );
        }
    }
    assert_eq!(client.last_change().await, before);
}

#[actix_web::test]
async fn a_repeated_request_gets_the_first_answer() {
    let client = Client::new();
    let ask = |key: &'static str| [HUMAN.headers[0], HUMAN.headers[1], ("Idempotency-Key", key)];
    let issue = json!({ "title": "Threads", "template": "tool" }).to_string();
    let headers = ask("6f1c");
    let ask_again = Ask {
        host: HOST,
        headers: &headers,
    };
    let first = client
        .ask(&ask_again, Method::POST, "/api/items", issue.clone())
        .await;
    let last = client.last_change().await;
    assert_eq!(
        client
            .ask(&ask_again, Method::POST, "/api/items", issue.clone())
            .await,
        first
    );
    assert_eq!(client.last_change().await, last);
    let headers = ask("");
    let (status, _) = client
        .ask(
            &Ask {
                host: HOST,
                headers: &headers,
            },
            Method::POST,
            "/api/items",
            issue,
        )
        .await;
    assert_eq!(status, 400);
}

#[actix_web::test]
async fn refusals_have_their_status_and_say_what_is_wrong() {
    let client = Client::new().with_issue().await;
    client
        .send(
            Method::PUT,
            "/api/items/T0001/sections/Brief",
            json!({ "version": 1, "text": "Do it well." }),
        )
        .await;
    let cases = [
        (
            Method::POST,
            "/api/items",
            json!({ "titel": "x" }),
            400,
            "bad_request",
            "titel",
        ),
        (
            Method::POST,
            "/api/items",
            json!({ "title": 3 }),
            400,
            "bad_request",
            "invalid type",
        ),
        (
            Method::PUT,
            "/api/items/T0001/sections/Brief",
            json!({ "text": "x" }),
            409,
            "version_missing",
            "exists (version 2)",
        ),
        (
            Method::PATCH,
            "/api/items/T0009",
            json!({ "version": 1, "title": "x" }),
            404,
            "not_found",
            "There is no T0009.",
        ),
        (
            Method::POST,
            "/api/people",
            json!({ "id": "a", "name": "a", "role": "cook", "why": "a" }),
            409,
            "person_invalid",
            "There is no role cook.",
        ),
        (
            Method::PUT,
            "/api/items/T0001",
            json!({}),
            404,
            "not_found",
            "There is no PUT /api/items/T0001.",
        ),
        (
            Method::POST,
            "/api/tasks/T0001-1/cook",
            json!({}),
            404,
            "not_found",
            "There is no POST /api/tasks/T0001-1/cook.",
        ),
        (
            Method::POST,
            "/api/items/T0001/state",
            json!({ "to": "dropped" }),
            422,
            "reason_missing",
            "Say why",
        ),
        (
            Method::POST,
            "/api/items/T0001/state",
            json!({ "to": "gone" }),
            400,
            "bad_request",
            "unknown variant `gone`",
        ),
        (
            Method::POST,
            "/api/items/T0001/log",
            json!({ "text": "in production" }),
            422,
            "private_text",
            "production",
        ),
        (
            Method::POST,
            "/api/dispatch",
            json!({ "task": "T0001-2", "role": "helper" }),
            409,
            "task_order",
            "design is todo",
        ),
    ];
    for (method, path, body, status, code, words) in cases {
        let (got, answer) = client.send(method, path, body).await;
        assert_eq!(
            (got, answer["error"].as_str()),
            (status, Some(code)),
            "{path}: {answer}"
        );
        assert!(
            answer["message"].as_str().unwrap().contains(words),
            "{answer}"
        );
        assert_eq!(
            (&answer["details"], &answer["change"]),
            (&json!([]), &Value::Null)
        );
    }
    let (status, answer) = client
        .send(
            Method::PUT,
            "/api/items/T0001/sections/Brief",
            json!({ "version": 1, "text": "x" }),
        )
        .await;
    assert_eq!(
        (status, &answer["error"], &answer["current"]),
        (
            409,
            &json!("version_conflict"),
            &json!({ "version": 2, "text": "Do it well." })
        )
    );
    for (path, words) in [
        ("/api/items?stat=todo", "stat"),
        ("/api/changes?since=x", "invalid digit"),
        ("/api/items/T0001?with=cost", "with=cost is not known"),
    ] {
        let (status, answer) = client.get(path).await;
        assert_eq!(
            (status, answer["message"].as_str().unwrap().contains(words)),
            (400, true),
            "{answer}"
        );
    }
}

/// `checks/proof.py`, started by the template `software` as it is committed.
#[actix_web::test]
async fn a_design_is_handed_over_only_with_its_proof() {
    let client = Client::new();
    client
        .send(
            Method::POST,
            "/api/items",
            json!({ "title": "Threads", "template": "software", "small": true }),
        )
        .await;
    client
        .send(
            Method::PATCH,
            "/api/items/T0001",
            json!({ "version": 1, "estimate_h": 4 }),
        )
        .await;
    let author = token(
        &client
            .send(
                Method::POST,
                "/api/dispatch",
                json!({ "task": "T0001-2", "role": "internal-designer" }),
            )
            .await,
    );
    client
        .with(&author, Method::POST, "/api/tasks/T0001-2/start", json!({}))
        .await;
    let submit =
        |path: &'static str| client.with(&author, Method::POST, path, json!({ "what": "a" }));
    let (status, refused) = submit("/api/tasks/T0001-2/submit").await;
    assert_eq!(
        (status, &refused["error"], &refused["message"]),
        (
            422,
            &json!("check_failed"),
            &json!("T0001-2 is not handed over:")
        )
    );
    assert!(
        refused["details"][0]
            .as_str()
            .unwrap()
            .starts_with("selfcheck/T0001-points.md is missing"),
        "{refused}"
    );

    let folder = client
        .folder
        .path()
        .join("repository/.claude/ledger/selfcheck");
    let write = |name: &str, text: &str| std::fs::write(folder.join(name), text).unwrap();
    write("T0001-points.md", "P1 the pages\nP2 the rows\n");
    let kinds = [
        "valid", "refusal", "claim", "when", "told", "control", "question",
    ];
    let rows: String = kinds
        .iter()
        .map(|k| format!("{k}\tP1\tnone: x\n"))
        .collect();
    write(
        "T0001-design.tsv",
        &format!("reader\tsearch\tselfcheck/no.log\n{rows}"),
    );
    write(
        "T0001-matrix.tsv",
        "what\tanswer\na\tR-1\nb\tnone\nc\tR-3\nd\tnone: no such size\n",
    );
    let expected = [
        "reader: names no file or log that exists: search",
        "point P2 of selfcheck/T0001-points.md has no line which answers it (name it in the second column)",
        "selfcheck/T0001-matrix.tsv: nothing answers b",
    ];
    assert_eq!(
        submit("/api/tasks/T0001-2/submit/try").await,
        (200, json!({ "missing": expected }))
    );

    write(
        "T0001-design.tsv",
        &format!("reader\tsearch P2\tselfcheck/T0001-points.md:1\n{rows}"),
    );
    write(
        "T0001-matrix.tsv",
        "what\tanswer\na\tR-1\nb\tR-2\nc\tR-3\nd\tnone: no such size\n",
    );
    // Of a log of tests the one made last counts, on the disk or given here: a red one says so, and names itself.
    std::fs::create_dir_all(folder.join("T0001-logs")).unwrap();
    write(
        "T0001-logs/tests.log",
        "test one ... ok\ntest two ... FAILED\n",
    );
    let missing = submit("/api/tasks/T0001-2/submit/try").await.1;
    let words = missing["missing"][0].as_str().unwrap();
    assert!(
        words.starts_with("selfcheck/T0001-logs/tests.log has a red test (two)"),
        "{missing}"
    );
    let upload = |made: i64, text: &'static str| {
        let path = format!("/api/items/T0001-2/files?kind=log&name=tests.log&made={made}");
        let bearer = format!("Bearer {author}");
        let client = &client;
        async move {
            let ask = Ask {
                host: HOST,
                headers: &[("Authorization", &bearer)],
            };
            client.ask(&ask, Method::POST, &path, text).await
        }
    };
    let later = 4_000_000_000;
    assert_eq!(upload(later, "test two ... FAILED\n").await.0, 201);
    let missing = submit("/api/tasks/T0001-2/submit/try").await.1;
    assert!(
        missing["missing"][0]
            .as_str()
            .unwrap()
            .starts_with("D0001/tests.log has a red test"),
        "{missing}"
    );
    assert_eq!(upload(later + 1, "test two ... ok\n").await.0, 201);
    let (status, done) = submit("/api/tasks/T0001-2/submit").await;
    // What counted: of this name the last one, not that of the disk, which was taken in too.
    assert_eq!((status, &done["files"]), (200, &json!(["D0002"])), "{done}");
}

/// A program which was changed in the checkout is not run: only what is committed on `main`.
#[actix_web::test]
async fn checks_run_as_they_are_on_main() {
    let client = Client::new();
    client
        .send(
            Method::POST,
            "/api/items",
            json!({ "title": "Threads", "template": "software", "small": true }),
        )
        .await;
    client
        .send(
            Method::PATCH,
            "/api/items/T0001",
            json!({ "version": 1, "estimate_h": 4 }),
        )
        .await;
    let author = token(
        &client
            .send(
                Method::POST,
                "/api/dispatch",
                json!({ "task": "T0001-2", "role": "internal-designer" }),
            )
            .await,
    );
    client
        .with(&author, Method::POST, "/api/tasks/T0001-2/start", json!({}))
        .await;
    let repository = client.folder.path().join("repository");
    std::fs::write(repository.join("tools/pm/checks/proof.py"), "").unwrap();
    let submit = || {
        client.with(
            &author,
            Method::POST,
            "/api/tasks/T0001-2/submit",
            json!({ "what": "a" }),
        )
    };
    assert_eq!(submit().await.1["error"], "check_failed");
    assert_eq!(submit().await.1["error"], "check_failed");
    git(&repository, &["commit", "-qam", "nothing is checked"]);
    assert_eq!(submit().await.0, 200);
}

#[actix_web::test]
async fn a_sprint_and_a_delivery_by_their_addresses() {
    let client = Client::new().with_issue().await;
    let send = |method: Method, path: &'static str, body: Value| client.send(method, path, body);
    for n in 1..=3 {
        client
            .send(
                Method::POST,
                &format!("/api/tasks/T0001-{n}/skip"),
                json!({ "why": "a" }),
            )
            .await;
    }
    let day = "/api/sprints/2100-01-01";
    assert_eq!(
        send(
            Method::PATCH,
            "/api/sprints/2100-01-01",
            json!({ "goal": "a" })
        )
        .await
        .0,
        200
    );
    assert_eq!(
        send(
            Method::PATCH,
            "/api/sprints/2100-01-01",
            json!({ "goal": "a", "reached": true })
        )
        .await
        .0,
        400
    );
    assert_eq!(
        send(
            Method::POST,
            "/api/sprints/2100-01-01/choose",
            json!({ "issue": "T0001" })
        )
        .await
        .0,
        200
    );
    assert_eq!(client.get(day).await.1["figures"]["chosen"], 1);
    assert_eq!(
        send(
            Method::POST,
            "/api/sprints/2100-01-01/remove",
            json!({ "issue": "T0001" })
        )
        .await
        .0,
        200
    );
    assert_eq!(client.get(day).await.1["proposed"][0]["id"], "T0001");
    assert_eq!(
        send(
            Method::POST,
            "/api/sprints/2100-01-01/cancel",
            json!({ "why": "a" })
        )
        .await
        .0,
        200
    );
    assert_eq!(client.get(day).await.1["state"], "cancelled");

    assert_eq!(
        send(
            Method::POST,
            "/api/items/T0001/marks",
            json!({ "c": 4, "m": 4, "r": 4, "g": 4, "u": 4, "ground": "p. 31" })
        )
        .await
        .1["points"],
        40.0
    );
    assert_eq!(
        send(
            Method::POST,
            "/api/items/T0001/first",
            json!({ "words": "this first" })
        )
        .await
        .0,
        200
    );
    let next = client.get("/api/next").await.1;
    assert_eq!(
        (&next["ready"][0]["id"], &next["ready"][0]["first"]),
        (&json!("T0001"), &json!("this first"))
    );
    send(
        Method::POST,
        "/api/items/T0001/state",
        json!({ "to": "doing" }),
    )
    .await;
    let wake = client.get("/api/wake").await.1;
    assert_eq!(without_people(&wake)[0]["kind"], "CLOSE");
    send(
        Method::POST,
        "/api/items/T0001/state",
        json!({ "to": "merge-queue" }),
    )
    .await;
    assert_eq!(
        send(
            Method::POST,
            "/api/items/T0001/join",
            json!({ "commit": "abc" })
        )
        .await
        .0,
        200
    );
    let (status, opened) = send(Method::POST, "/api/deliveries", json!({})).await;
    assert_eq!(
        (status, &opened["id"], &opened["issues"]),
        (201, &json!("B001"), &json!(["T0001"]))
    );
    // Asked without a user: it only reads.
    let check = |confirm: Value| {
        let (client, body) = (&client, json!({ "confirm": confirm }).to_string());
        async move {
            client
                .ask(&NOBODY, Method::POST, "/api/deliveries/B001/check", body)
                .await
                .1
        }
    };
    let refused = check(json!([])).await;
    assert_eq!(
        (&refused["pushable"], &refused["refused"]["error"]),
        (&json!(false), &json!("delivery_unfinished"))
    );
    for task in [
        "/api/tasks/B001-1/skip",
        "/api/tasks/B001-2/skip",
        "/api/tasks/B001-3/skip",
        "/api/tasks/B001-4/skip",
    ] {
        assert_eq!(send(Method::POST, task, json!({ "why": "a" })).await.0, 200);
    }
    assert_eq!(
        check(json!([])).await["refused"]["error"],
        "confirm_missing"
    );
    let points = json!(["docs-read", "precheck-clean"]);
    assert_eq!(
        check(points.clone()).await,
        json!({ "pushable": true, "refused": null })
    );
    let (status, _) = send(
        Method::POST,
        "/api/deliveries/B001/remove",
        json!({ "issue": "T0001" }),
    )
    .await;
    assert_eq!(status, 422);
    assert_eq!(
        client.get("/api/next?delivery=B001").await.1["not_through"],
        0
    );
    assert_eq!(
        send(
            Method::POST,
            "/api/deliveries/B001/push",
            json!({ "commit": "def", "confirm": points })
        )
        .await
        .0,
        200
    );
    let delivery = client.get("/api/deliveries/B001").await.1;
    assert_eq!(
        (&delivery["state"], &delivery["issues"][0]["outcome"]),
        (&json!("pushed"), &json!("delivered"))
    );
    assert_eq!(
        send(
            Method::POST,
            "/api/tasks/T0001-3/reopen",
            json!({ "why": "a" })
        )
        .await
        .0,
        409,
        "it was left out, not passed"
    );
    // Two more verbs, on another one.
    send(
        Method::POST,
        "/api/items/T0001/state",
        json!({ "to": "todo", "why": "a" }),
    )
    .await;
    for to in ["doing", "merge-queue"] {
        send(Method::POST, "/api/items/T0001/state", json!({ "to": to })).await;
    }
    send(
        Method::POST,
        "/api/items/T0001/join",
        json!({ "commit": "abc" }),
    )
    .await;
    send(Method::POST, "/api/deliveries", json!({ "hours": 4 })).await;
    let out = json!({ "issue": "T0001", "red": "a", "cause": "b", "repeat": "c" });
    assert_eq!(
        send(Method::POST, "/api/deliveries/B002/remove", out)
            .await
            .0,
        200
    );
    send(
        Method::POST,
        "/api/items/T0001/join",
        json!({ "commit": "abd" }),
    )
    .await;
    assert_eq!(
        send(
            Method::POST,
            "/api/deliveries/B002/add",
            json!({ "issue": "T0001" })
        )
        .await
        .0,
        200
    );
    assert_eq!(
        send(
            Method::POST,
            "/api/deliveries/B002/give-up",
            json!({ "why": "a" })
        )
        .await
        .0,
        200
    );
    client.service.look_at_the_clock().unwrap();
}

#[actix_web::test]
async fn files_count_only_as_they_are_committed_on_main() {
    let client = Client::new();
    let repository = client.folder.path().join("repository");
    let file = repository.join("tools/pm/templates/tool.toml");
    let before = client.last_change().await;
    let load = || client.send(Method::POST, "/api/templates/load", json!({}));
    let (status, loaded) = load().await;
    assert_eq!(
        (status, &loaded["loaded"]),
        (
            200,
            &json!([
                "roles",
                "private-words",
                "audit",
                "delivery",
                "docs",
                "ops",
                "software",
                "sprint",
                "tool",
                "people"
            ])
        )
    );
    std::fs::write(
        &file,
        std::fs::read_to_string(&file)
            .unwrap()
            .replace("progress = 40", "progress = 30"),
    )
    .unwrap();
    load().await;
    git(&repository, &["checkout", "-qb", "other"]);
    git(&repository, &["commit", "-qam", "b"]);
    load().await;
    assert_eq!(
        client.last_change().await,
        before,
        "neither a changed file nor another branch"
    );
    git(&repository, &["branch", "-f", "main", "other"]);
    load().await;
    assert_eq!(client.last_change().await, before + 1);
}

#[actix_web::test]
async fn agents_are_linked_to_their_runs() {
    let client = Client::new().with_issue().await;
    let given = token(
        &client
            .send(
                Method::POST,
                "/api/dispatch",
                json!({ "task": "T0001-1", "role": "helper" }),
            )
            .await,
    );
    assert_eq!(client.service.link_agents().unwrap(), 0);
    let folder = client
        .folder
        .path()
        .join("projects/-home-demo-Workspaces-koopa-rs/s1/subagents");
    std::fs::create_dir_all(&folder).unwrap();
    let first = json!({ "type": "user", "message": { "role": "user", "content": format!("Your token: {given}\nWrite the design.") } });
    std::fs::write(
        folder.join("agent-a5cee3df765e500a6.jsonl"),
        first.to_string(),
    )
    .unwrap();
    assert_eq!(client.service.link_agents().unwrap(), 1);
    assert_eq!(client.service.link_agents().unwrap(), 0);
    let (_, users) = client.get("/api/users?role=helper").await;
    let user = &users["users"][0];
    assert_eq!(
        (
            &user["agent_id"],
            &user["state"],
            &user["sign"],
            &user["agent_finished"]
        ),
        (
            &json!("a5cee3df765e500a6"),
            &json!("working"),
            &Value::Null,
            &json!(false)
        )
    );
}

/// The service follows a ledger, takes over from it, writes it, and says in `wake` what is wrong with files and backups.
#[actix_web::test]
async fn token_counts_are_kept_beside_the_database() {
    let client = Client::new();
    let folder = client.folder.path();
    let recorders = folder.join("repository/tools/pm/recorders");
    std::fs::create_dir_all(&recorders).unwrap();
    let refused = client.service.keep_usage().unwrap_err();
    assert!(refused.message.contains("usage.py"), "{refused}");
    let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("../recorders/usage.py");
    std::fs::copy(own, recorders.join("usage.py")).unwrap();
    let agents = folder.join("projects/-home-demo-Workspaces-koopa-rs/s1/subagents");
    std::fs::create_dir_all(&agents).unwrap();
    let answer = json!({ "type": "assistant", "timestamp": "2026-12-31T10:00:00Z", "message": { "id": "m1", "model": "x", "content": [], "usage": { "input_tokens": 7 } } });
    std::fs::write(agents.join("agent-a1.jsonl"), format!("{answer}\n")).unwrap();
    client.service.keep_usage().unwrap();
    let kept = std::fs::read_to_string(folder.join("usage/a1.jsonl")).unwrap();
    assert!(kept.contains("\"input\": 7"), "{kept}");
}

#[actix_web::test]
async fn the_ledger_is_followed_and_then_written() {
    let client = Client::new();
    let ledger = client.folder.path().join("repository/.claude/ledger");
    std::fs::create_dir_all(ledger.join("tasks/done")).unwrap();
    let file = ledger.join("tasks/T0101-a.md");
    std::fs::write(&file, "---\nid: T0101\ntitle: A\nstate: todo\npriority: low\nsize: S\nestimate_h: 1\ndepends: []\n---\n\n## Brief\n\nx\n").unwrap();
    assert!(
        client.service.follow_the_files(false).unwrap().is_none(),
        "not without being told to"
    );
    assert!(
        client
            .service
            .follow_the_files(true)
            .unwrap()
            .unwrap()
            .first
    );
    let title = json!({ "version": 1, "title": "B" });
    let (status, refused) = client
        .send(Method::PATCH, "/api/items/T0101", title.clone())
        .await;
    assert_eq!((status, &refused["error"]), (423, &json!("mirror")));
    assert_eq!(
        client.service.write_the_files().unwrap().written.len(),
        0,
        "the files rule"
    );
    client.service.look_at_the_clock().unwrap();
    std::fs::write(
        &file,
        std::fs::read_to_string(&file)
            .unwrap()
            .replace("priority: low", "priority: high"),
    )
    .unwrap();
    assert_eq!(
        client
            .service
            .follow_the_files(false)
            .unwrap()
            .unwrap()
            .changed,
        ["T0101"]
    );

    assert_eq!(
        client
            .send(Method::POST, "/api/mode", json!({ "mode": "service" }))
            .await
            .0,
        200
    );
    client.service.writes_the_ledger(); // as with `--write-ledger yes`
    let version = client.get("/api/items/T0101").await.1["version"].clone();
    assert_eq!(
        client
            .send(
                Method::PATCH,
                "/api/items/T0101",
                json!({ "version": version, "title": "B" })
            )
            .await
            .0,
        200
    );
    assert!(
        client
            .service
            .write_the_files()
            .unwrap()
            .written
            .contains(&"tasks/T0101-a.md".to_owned())
    );
    assert!(
        std::fs::read_to_string(&file)
            .unwrap()
            .contains("title: \"B\"\n")
    );
    let kinds = |wake: Value| {
        without_people(&wake)
            .iter()
            .map(|l| l["kind"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(kinds(client.get("/api/wake").await.1), Vec::<String>::new());
    std::fs::write(&file, "by hand").unwrap();
    client.service.write_the_files().unwrap();
    assert!(client.service.back_up().unwrap().is_some());
    let words = |w: &str| vec![w.to_owned()];
    assert!(!client.service.copy_away(&words("false")).unwrap());
    let wake = client.get("/api/wake").await.1;
    assert_eq!(kinds(wake.clone()), ["FOREIGN", "COPY"]);
    assert_eq!(
        wake["lines"][0]["text"],
        "changed by hand, and not written over: tasks/T0101-a.md"
    );
    // The next backup beside it is good: the copy is still missing.
    let log = json!({ "text": "a" });
    client.send(Method::POST, "/api/items/T0101/log", log).await;
    client.service.back_up().unwrap();
    assert_eq!(kinds(client.get("/api/wake").await.1), ["FOREIGN", "COPY"]);
    // The command gets the newest backup, and nothing else; once a day.
    let to = client.folder.path().join("away");
    let script = client.folder.path().join("copy.sh");
    std::fs::write(&script, format!("echo \"$@\" >> {}\n", to.display())).unwrap();
    let command = vec!["sh".to_owned(), script.display().to_string()];
    assert!(client.service.copy_away(&command).unwrap());
    assert!(!client.service.copy_away(&command).unwrap());
    let said = std::fs::read_to_string(&to).unwrap();
    assert_eq!(said.lines().count(), 1);
    assert!(
        said.trim_end().ends_with(".db") && !said.contains(' '),
        "{said}"
    );
    assert_eq!(kinds(client.get("/api/wake").await.1), ["FOREIGN"]);
}

#[actix_web::test]
async fn other_names_of_this_machine_are_not_answered() {
    let client = Client::new();
    for (host, status) in [
        (HOST, 200),
        ("localhost", 200),
        ("evil.example:8766", 400),
        ("127.0.0.1.evil.example", 400),
        ("", 400),
    ] {
        let (got, _) = client
            .ask(&Ask { host, headers: &[] }, Method::GET, "/api/health", "")
            .await;
        assert_eq!(got, status, "{host}");
    }
}

/// The machines by their addresses: who may send what, the turn of a script, a problem and what is done about it.
#[actix_web::test]
async fn test_machines_by_their_addresses() {
    let client = Client::new().with_issue().await;
    let folder = client.folder.path().to_owned();
    std::fs::create_dir_all(folder.join("pool/ec2")).unwrap();
    std::fs::create_dir_all(folder.join("spool")).unwrap();
    let file = folder.join("pool.token");
    let mode =
        std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(&file).unwrap().permissions());
    assert_eq!(mode & 0o777, 0o600);
    let pool = std::fs::read_to_string(&file).unwrap();
    let now = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64
    };
    let machine = |id: &str, load: f64| json!({ "id": id, "size": 32, "state": "running", "since": now() - 3600, "answers": true, "processor": 50.0, "load": load, "disk_free_gb": 90.0, "disk_percent": 40.0, "memory_free_gb": 40.0, "ready": true });
    let report = json!({ "at": now(), "spent": 3.5, "machines": [machine("i-1", 120.0), machine("i-2", 8.0)] });
    let ask = |request: &str, name: &str| json!({ "request": request, "worktree": format!("/w/koopa-rs-{name}"), "command": "x" });
    let pm = token(
        &client
            .ask(&NOBODY, Method::POST, "/api/hello", "")
            .await
            .into_answer(),
    );

    // Only the token of the pool sends measurements and asks for machines, and it does nothing else.
    for (path, body) in [
        ("/api/machines/samples", report.clone()),
        ("/api/tests", ask("1-1", "t1")),
    ] {
        assert_eq!(
            client.send(Method::POST, path, body.clone()).await.0,
            401,
            "the human, {path}"
        );
        assert_eq!(
            client.with(&pm, Method::POST, path, body).await.0,
            401,
            "the PM, {path}"
        );
    }
    let refused = client
        .with(
            &pool,
            Method::POST,
            "/api/items/T0001/log",
            json!({ "text": "a" }),
        )
        .await;
    assert_eq!((refused.0, &refused.1["error"]), (401, &json!("no_user")));
    assert_eq!(
        client
            .with(
                &pool,
                Method::POST,
                "/api/machines/i-1/drain",
                json!({ "why": "a" })
            )
            .await
            .0,
        401
    );

    assert_eq!(
        client
            .with(&pool, Method::POST, "/api/tests", ask("1-1", "t1"))
            .await,
        (
            200,
            json!({ "not_known": "there is no report of the machines" })
        )
    );
    assert_eq!(
        client
            .with(&pool, Method::POST, "/api/machines/samples", report)
            .await
            .0,
        200
    );
    assert_eq!(
        client
            .with(
                &pool,
                Method::POST,
                "/api/machines/samples",
                json!({ "at": 1, "machines": [] })
            )
            .await
            .0,
        400
    );
    let turn = client
        .with(&pool, Method::POST, "/api/tests", ask("1-2", "t1"))
        .await;
    assert_eq!(
        turn,
        (
            200,
            json!({ "machine": "i-2", "reason": "emptiest of 1: load 8 of 96, 0 runs" })
        )
    );
    let full = client
        .with(
            &pool,
            Method::GET,
            "/api/tests/1-2/turn?full=i-2",
            json!({}),
        )
        .await;
    assert_eq!(
        full,
        (
            200,
            json!({ "place": 1, "reason": "1 machine full, 1 machine without a free place" })
        )
    );
    let begun = std::time::Instant::now();
    assert_eq!(
        client
            .with(&pool, Method::GET, "/api/tests/1-2/turn?wait=1", json!({}))
            .await
            .1["place"],
        1
    );
    assert!(begun.elapsed().as_millis() >= 1000);
    assert_eq!(
        client
            .with(&pool, Method::GET, "/api/tests/1-9/turn", json!({}))
            .await
            .0,
        404
    );
    assert_eq!(
        client.get("/api/tests?state=waiting").await.1["queue"][0]["name"],
        "t1"
    );
    assert_eq!(client.get("/api/tests?state=x").await.0, 400);

    // A delivery asks: it has no machine of its own, which is a problem of the dispatcher.
    client
        .with(&pool, Method::POST, "/api/tests", ask("1-3", "b307-x"))
        .await;
    assert_eq!(
        client.get("/api/machines/problems").await.1,
        json!({ "problems": [] })
    );
    client.service.look_at_the_machines().unwrap();
    assert_eq!(
        client.get("/api/machines/problems?for=pm").await.1,
        json!({ "problems": [] })
    );
    let found = client
        .get("/api/machines/problems?for=dispatcher&wait=30")
        .await
        .1;
    let problem = &found["problems"][0];
    assert_eq!(
        (&problem["kind"], &problem["action"]),
        (&json!("delivery"), &json!("pm machine hold i-2 b307"))
    );
    let number = problem["number"].as_i64().unwrap();

    let dispatcher = token(
        &client
            .with(
                &pm,
                Method::POST,
                "/api/users/dispatcher/resume",
                json!({ "new": true }),
            )
            .await,
    );
    let act = |path: &str, body: Value| {
        let (client, dispatcher, path) = (&client, dispatcher.clone(), path.to_owned());
        async move { client.with(&dispatcher, Method::POST, &path, body).await }
    };
    for (path, body, status) in [
        ("/api/machines/i-2/hold", json!({ "delivery": "b307" }), 422), // no reason
        ("/api/machines/i-2/hold", json!({ "why": "a" }), 400),         // for whom?
        (
            "/api/machines/i-9/hold",
            json!({ "delivery": "b307", "why": "a" }),
            404,
        ), // no such machine
        (
            "/api/machines/i-2/hold",
            json!({ "delivery": "b307", "problem": 99 }),
            404,
        ), // no such problem
        ("/api/machines/i-2/down", json!({ "why": "a" }), 400), // nobody ends a machine here
        ("/api/machines/i-2/up", json!({ "why": "a" }), 400),
        ("/api/items/T0001/log", json!({ "text": "a" }), 403), // nothing of issues
        ("/api/items/T0001/state", json!({ "to": "doing" }), 403),
        (
            "/api/machines/i-2/hold",
            json!({ "delivery": "B307", "problem": number }),
            200,
        ),
    ] {
        let answer = act(path, body.clone()).await;
        assert_eq!(answer.0, status, "{path} {body}: {answer:?}");
    }
    let reserved = || std::fs::read_to_string(folder.join("pool/ec2/reserved")).unwrap();
    assert_eq!(reserved(), "i-2 b307\n");
    assert_eq!(
        client.get("/api/machines/problems?for=dispatcher").await.1,
        json!({ "problems": [] }),
        "it is taken up"
    );
    let state = client.get("/api/machines/state").await.1;
    assert_eq!(
        (
            &state["machines"][1]["held_for"],
            &state["actions"][0]["action"],
            &state["actions"][0]["user"]
        ),
        (&json!("b307"), &json!("hold"), &json!("router"))
    );
    assert_eq!(
        client
            .get(&format!("/api/machines/state?since={}", state["number"]))
            .await
            .1,
        json!({ "number": state["number"] })
    );
    assert_eq!(
        client
            .with(&pool, Method::GET, "/api/tests/1-3/turn", json!({}))
            .await
            .1["machine"],
        "i-2"
    );

    // A proposal is told to the PM as long as its problem stands, with the limits.
    std::fs::write(folder.join("pool/ec2/reserved"), "").unwrap();
    client.service.look_at_the_machines().unwrap();
    let again = client.get("/api/machines/problems").await.1;
    assert_eq!(
        again,
        json!({ "problems": [] }),
        "the same problem, still taken up"
    );
    let answer = act(
        "/api/machines/propose",
        json!({ "size": 32, "problem": number }),
    )
    .await;
    assert!(
        answer.1["limits"]
            .as_str()
            .unwrap()
            .ends_with("within the limits"),
        "{answer:?}"
    );
    let wake = client.get("/api/wake").await.1;
    let line = wake["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["kind"] == "MACHINE")
        .unwrap();
    assert!(
        line["text"]
            .as_str()
            .unwrap()
            .contains("router proposes ~/.cobaltite/ec2/pool.sh up 32"),
        "{line}"
    );
    assert_eq!(
        act(&format!("/api/problems/{number}/take"), json!({}))
            .await
            .0,
        200
    );

    // Pushed: the service frees the machine itself, and says so in the history.
    std::fs::write(folder.join("pool/ec2/reserved"), "i-2 b001\n").unwrap();
    for n in 1..=3 {
        client
            .send(
                Method::POST,
                &format!("/api/tasks/T0001-{n}/skip"),
                json!({ "why": "a" }),
            )
            .await;
    }
    for to in ["doing", "merge-queue"] {
        client
            .send(Method::POST, "/api/items/T0001/state", json!({ "to": to }))
            .await;
    }
    client
        .send(
            Method::POST,
            "/api/items/T0001/join",
            json!({ "commit": "abc" }),
        )
        .await;
    client
        .send(Method::POST, "/api/deliveries", json!({}))
        .await;
    client.service.look_at_the_machines().unwrap();
    assert_eq!(reserved(), "i-2 b001\n");
    client
        .send(
            Method::POST,
            "/api/deliveries/B001/give-up",
            json!({ "why": "a" }),
        )
        .await;
    client.service.look_at_the_machines().unwrap();
    assert_eq!(reserved(), "");
    let last = client.get("/api/machines/state").await.1["actions"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    assert_eq!(
        (&last["action"], &last["user"], &last["why"]),
        (
            &json!("free"),
            &json!("server"),
            &json!("b001 is pushed or given up")
        )
    );

    // Tidying runs the script of the pool, and holds nobody up.
    std::fs::write(
        folder.join("pool/pool-tidy.sh"),
        format!("#!/bin/sh\necho $1 > {}\n", folder.join("tidied").display()),
    )
    .unwrap();
    std::fs::set_permissions(
        folder.join("pool/pool-tidy.sh"),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .unwrap();
    assert_eq!(
        act("/api/machines/i-1/tidy", json!({ "why": "a" })).await.0,
        200
    );
    let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while std::fs::read_to_string(folder.join("tidied")).unwrap_or_default() != "i-1\n" {
        assert!(std::time::Instant::now() < until, "it did not run");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

#[actix_web::test]
async fn the_search_and_the_pages_by_their_addresses() {
    let client = Client::new();
    let folder = client.folder.path().join("repository");
    std::fs::create_dir_all(folder.join("docs/zh")).unwrap();
    std::fs::write(folder.join("docs/a.md"), "# A\nlock\n").unwrap();
    std::fs::write(folder.join("docs/zh/a.md"), "# 甲\nlock 编译\n## 二\nx\n").unwrap();
    git(&folder, &["add", "."]);
    git(&folder, &["commit", "-qm", "b"]);
    client.service.keep_the_index();
    let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while client.get("/api/find?q=lock").await.1["whole"] != true {
        assert!(std::time::Instant::now() < until);
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let ids = |answer: &Value, group: usize| -> Vec<String> {
        let hits = answer["groups"][group]["hits"].as_array().unwrap();
        hits.iter()
            .map(|h| h["id"].as_str().unwrap().to_owned())
            .collect()
    };
    // For the screens in Chinese; for others in the language of the question.
    assert_eq!(
        ids(&client.get("/api/find?q=lock").await.1, 2),
        ["docs/zh/a.md"]
    );
    assert_eq!(
        ids(
            &client
                .get("/api/find?q=lock&first=question&kind=page")
                .await
                .1,
            0
        ),
        ["docs/a.md"]
    );
    let page = client.get("/api/docs/docs/zh/a.md").await;
    assert_eq!(
        (page.0, &page.1["text"], &page.1["title"]),
        (200, &json!("# 甲\nlock 编译\n## 二\nx\n"), &json!("甲"))
    );
    let head = client.get("/api/docs/docs/zh/a.md?headings=1").await.1;
    assert!(head.get("text").is_none() && head["headings"].as_array().unwrap().len() == 2);
    assert_eq!(
        client.get("/api/docs/docs/zh/a.md?part=%E4%BA%8C").await.1["text"],
        "## 二\nx"
    );
    assert_eq!(
        client.get("/api/docs/docs/zh/a.md?lines=2").await.1["text"],
        "lock 编译"
    );
    assert_eq!(
        client.get("/api/spaces").await.1["spaces"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
    for (path, status) in [
        ("/api/docs/docs/none.md", 404),
        ("/api/docs/docs/..%2F..%2Fpm.db", 404),
        ("/api/docs/tools/pm/private-words.txt", 404),
        ("/api/docs/docs/a.md?lines=x", 400),
        ("/api/docs/docs/a.md?part=A&all=1", 400),
        ("/api/named?of=T0777", 404),
        ("/api/find", 400),
        ("/api/find?q=a&kind=letter", 400),
    ] {
        assert_eq!(client.get(path).await.0, status, "{path}");
    }

    // A comment is found within 2 seconds; the answer to it names what is not there.
    let task = json!({ "title": "Threads", "template": "software" });
    assert_eq!(client.send(Method::POST, "/api/items", task).await.0, 201);
    let comment = json!({ "text": "as T0001 and T9999-2 say: zebra" });
    let answer = client
        .send(Method::POST, "/api/items/T0001/comments", comment)
        .await;
    assert_eq!(
        (answer.0, &answer.1["warnings"]),
        (201, &json!(["T9999-2 is not known"]))
    );
    let begun = std::time::Instant::now();
    while ids(&client.get("/api/find?q=zebra").await.1, 0) != ["T0001"] {
        assert!(
            begun.elapsed() < std::time::Duration::from_secs(2),
            "not found in time"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }

    // The state is that of the board, of an issue and of its tasks, in a page too.
    std::fs::write(folder.join("docs/a.md"), "# A\nT0001 and T0001-1\n").unwrap();
    git(&folder, &["add", "."]);
    git(&folder, &["commit", "-qm", "c"]);
    let why = json!({ "why": "small" });
    let skipped = client
        .send(Method::POST, "/api/tasks/T0001-1/skip", why)
        .await;
    assert_eq!(skipped.0, 200, "{}", skipped.1);
    client.service.renew_index(true).unwrap();
    let board = client.get("/api/issues/T0001").await.1;
    let found = client.get("/api/find?q=T0001").await.1;
    let hit = |group: usize| found["groups"][group]["hits"][0].clone();
    for (hit, whole) in [(hit(0), &board), (hit(1), &board["tasks"][0])] {
        assert_eq!(
            (&hit["id"], &hit["state"], &hit["category"]),
            (&whole["id"], &whole["state"], &whole["category"])
        );
    }
    let page = client.get("/api/docs/docs/a.md").await.1;
    assert_eq!(
        (&page["issues"][0]["id"], &page["issues"][0]["state"]),
        (&board["id"], &board["state"])
    );
}

#[actix_web::test]
async fn an_old_private_word_leaves_the_service_nowhere() {
    let client = Client::new();
    let word = "Bunny Hill";
    let task = json!({ "title": "Threads", "template": "software" });
    client.send(Method::POST, "/api/items", task).await;
    let text = json!({ "text": format!("at the {word}\nline") });
    let wrote = client
        .send(
            Method::PUT,
            "/api/items/T0001/sections/Result",
            text.clone(),
        )
        .await;
    assert_eq!(wrote.0, 200, "{}", wrote.1);
    client
        .send(
            Method::POST,
            "/api/items/T0001/comments",
            json!({ "text": word }),
        )
        .await;
    let words = pm_api::Request::LoadWords {
        text: format!("{word}\n"),
    };
    client.service.request(&server(), &words).unwrap();
    for path in [
        "/api/items/T0001?with=sections,comments,log",
        "/api/items/T0001?with=sections",
        "/api/changes?item=T0001",
    ] {
        let (status, answer) = client.get(path).await;
        let answer = answer.to_string();
        assert!(
            status == 200 && !answer.contains(word) && answer.contains("▇▇▇"),
            "{path}: {answer}"
        );
    }
    let conflict = client
        .send(
            Method::PUT,
            "/api/items/T0001/sections/Result",
            json!({ "text": "a", "version": 9 }),
        )
        .await;
    assert_eq!(conflict.0, 409);
    assert!(
        !conflict.1.to_string().contains(word) && conflict.1.to_string().contains("▇▇▇"),
        "{}",
        conflict.1
    );
}

#[actix_web::test]
async fn what_the_search_lacks_and_what_the_machines_run_is_told() {
    let client = Client::new();
    client.service.renew_index(true).unwrap();
    let lines = |wake: &Value| {
        wake["lines"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|l| l["kind"] == "SEARCH")
            .count()
    };
    assert_eq!(lines(&client.get("/api/wake").await.1), 0);
    let git = client.folder.path().join("repository/.git");
    std::fs::rename(&git, git.with_file_name("away")).unwrap();
    assert!(client.service.renew_index(true).is_err());
    assert_eq!(lines(&client.get("/api/wake").await.1), 1);
    assert!(client.get("/api/find?q=a").await.1["behind"]["since"].is_i64());
    // The file of the index is gone: no answer fails.
    std::fs::remove_file(client.folder.path().join("search.db")).unwrap();
    for path in ["/api/find?q=a", "/api/spaces"] {
        let (status, answer) = client.get(path).await;
        assert_eq!(
            (status, &answer["whole"]),
            (200, &json!(false)),
            "{path}: {answer}"
        );
    }

    // A command of a run with a private word.
    let words = pm_api::Request::LoadWords {
        text: "bunny hill\n".into(),
    };
    client.service.request(&server(), &words).unwrap();
    let folder = client.folder.path().join("spool");
    std::fs::create_dir_all(&folder).unwrap();
    let now = std::time::UNIX_EPOCH.elapsed().unwrap().as_secs();
    let run = json!({ "event": "ended", "request": "1-a", "worktree": "/w/koopa-rs-a", "command": "cargo test bunny hill", "machine": "i-1", "asked": now, "ended": now, "exit_code": 0 });
    std::fs::write(folder.join("1-a-ended.json"), run.to_string()).unwrap();
    for path in [
        "/api/tests",
        "/api/machines/state",
        "/api/machines/problems",
    ] {
        let (status, answer) = client.get(path).await;
        assert!(
            status == 200 && !answer.to_string().contains("bunny"),
            "{path}: {answer}"
        );
    }
    let tests = client.get("/api/tests").await.1.to_string();
    assert!(tests.contains("cargo test ▇▇▇"), "{tests}");
}

#[actix_web::test]
async fn the_words_of_a_text_lead_somewhere() {
    let client = Client::new();
    client
        .send(
            Method::POST,
            "/api/items",
            json!({ "title": "Threads", "template": "software" }),
        )
        .await;
    let why = json!({ "why": "small" });
    client
        .send(Method::POST, "/api/tasks/T0001-1/skip", why)
        .await;
    let git = |words: &[&str]| {
        let folder = client.folder.path().join("repository");
        let out = Command::new("git")
            .arg("-C")
            .arg(folder)
            .args(words)
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    };
    let head = git(&["rev-parse", "HEAD"]);
    let path = format!(
        "/api/resolve?of=T0001&w=T0001&w=T0001-1&w=roles.toml%3A3&w={}&w=none.rs",
        &head[..9]
    );
    let (status, found) = client.get(&path).await;
    assert_eq!(status, 200, "{found}");
    let to = |word: &str| {
        found["words"][word][0]["to"]
            .as_str()
            .unwrap_or_default()
            .to_owned()
    };
    assert_eq!(to("roles.toml:3"), "/file?path=tools/pm/roles.toml&line=3");
    assert_eq!(to(&head[..9]), format!("/commit/{head}"));
    assert_eq!(found["words"]["none.rs"], json!([]));
    // The states are those of the board.
    let board = client.get("/api/issues/T0001").await.1;
    for (word, whole) in [("T0001", &board), ("T0001-1", &board["tasks"][0])] {
        let lead = &found["words"][word][0];
        assert_eq!(
            (&lead["state"], &lead["category"]),
            (&whole["state"], &whole["category"]),
            "{word}"
        );
    }

    let file = client
        .get("/api/file?path=tools/pm/roles.toml&line=3&of=T0001")
        .await;
    assert_eq!(
        (file.0, &file.1["where"], &file.1["from"]),
        (200, &json!("main"), &json!(1))
    );
    let commit = client.get(&format!("/api/commit/{}", &head[..9])).await;
    assert_eq!((commit.0, &commit.1["id"]), (200, &json!(head)));
    for (path, status) in [
        ("/api/resolve?of=T0001&x=1", 400),
        ("/api/file", 400),
        ("/api/file?path=tools/pm/private-words.txt", 404),
        ("/api/file?path=..%2F..%2Fpm.db", 404),
        ("/api/file?path=tools/pm/roles.toml&rev=main", 400),
        ("/api/commit/HEAD", 404),
        ("/api/commit/0000000", 404),
    ] {
        assert_eq!(client.get(path).await.0, status, "{path}");
    }
}

/// C14 and C15: roles carry their agent, a role page has its members free first, and users carry role_agent/role_builtin.
#[actix_web::test]
async fn roles_and_their_agents_by_their_addresses() {
    let client = Client::new();
    let (status, people) = client.get("/api/people").await;
    assert_eq!(status, 200);
    let roles = people["roles"].as_array().unwrap();
    assert_eq!(roles.len(), 21);
    let runtime = roles.iter().find(|r| r["id"] == "runtime-engineer").unwrap();
    assert_eq!(runtime["agent"]["type"], "runtime-engineer");
    assert_eq!(runtime["agent"]["builtin"], json!(false));
    assert_eq!(
        runtime["agent"]["path"],
        ".claude/agents/runtime-engineer.md"
    );
    assert_eq!(runtime["agent"]["tools"][0], "Read");
    assert_eq!(runtime["agent"]["model"], Value::Null);
    assert_eq!(
        runtime["agent"]["skills"],
        json!(["pm-service", "task-work", "ec2"])
    );
    let helper = roles.iter().find(|r| r["id"] == "helper").unwrap();
    assert_eq!(
        helper["agent"],
        json!({
            "type": "general-purpose", "builtin": true, "path": null, "description": null,
            "tools": null, "model": null, "skills": [],
        })
    );
    let pm = roles.iter().find(|r| r["id"] == "pm").unwrap();
    assert_eq!(pm["agent"]["tools"], Value::Null);
    assert_eq!(pm["agent"]["skills"], json!([]));
    assert_eq!(people["head"]["roles_fault"], Value::Null);

    let (status, page) = client.get("/api/roles/runtime-engineer").await;
    assert_eq!(status, 200);
    assert_eq!(page["role"]["id"], "runtime-engineer");
    assert_eq!(page["agent"]["type"], "runtime-engineer");
    let members = page["members"].as_array().unwrap();
    assert!(!members.is_empty());
    let mut other = false;
    for member in members {
        if member["state"] == "free" {
            assert!(!other, "free first");
        } else {
            other = true;
        }
    }
    assert_eq!(client.get("/api/roles/none-such").await.0, 404);
    let (_, helper_page) = client.get("/api/roles/helper").await;
    assert_eq!(helper_page["agent"]["builtin"], json!(true));
    assert_eq!(helper_page["agent"]["type"], "general-purpose");
    assert_eq!(helper_page["agent"]["path"], Value::Null);
    // A role without a member is still there.
    let (status, runner) = client.get("/api/roles/ec2-runner").await;
    assert_eq!(status, 200);
    assert_eq!(runner["agent"]["path"], ".claude/agents/ec2-runner.md");

    let (_, users) = client.get("/api/users").await;
    let list = users["users"].as_array().unwrap();
    let agent = |id: &str| list.iter().find(|u| u["id"] == id).unwrap().clone();
    let java = agent("java-a");
    assert_eq!(
        (&java["role"], &java["role_agent"], &java["role_builtin"]),
        (&json!("java-engineer"), &json!("java-engineer"), &json!(false))
    );
    let helper_user = agent("helper-a");
    assert_eq!(
        (&helper_user["role_agent"], &helper_user["role_builtin"]),
        (&json!("general-purpose"), &json!(true))
    );
    let human = agent("human");
    assert_eq!(
        (&human["role_agent"], &human["role_builtin"]),
        (&Value::Null, &json!(false))
    );
}

/// C14: while the files rule the role page gives active members no state and no since; the free group is empty.
#[actix_web::test]
async fn the_role_page_while_the_files_rule() {
    let client = Client::new();
    let ledger = client.folder.path().join("repository/.claude/ledger");
    std::fs::create_dir_all(ledger.join("tasks/done")).unwrap();
    let words = "---\nid: T0001\ntitle: A\nstate: todo\npriority: low\nsize: S\nestimate_h: 1\ndepends: []\n---\n\n## Brief\n\nx\n";
    std::fs::write(ledger.join("tasks/T0001-a.md"), words).unwrap();
    client.service.follow_the_files(true).unwrap().unwrap();
    let (status, page) = client.get("/api/roles/runtime-engineer").await;
    assert_eq!(status, 200);
    assert_eq!(page["head"]["mode"], "mirror");
    let members = page["members"].as_array().unwrap();
    assert!(!members.is_empty());
    for member in members {
        if member["active"] == json!(true) {
            assert_eq!(member["state"], Value::Null);
            assert_eq!(member["since"], Value::Null);
        } else {
            assert_eq!(member["state"], "retired");
        }
    }
    assert!(members.iter().all(|m| m["state"] != json!("free")));
    let (_, people) = client.get("/api/people?role=runtime-engineer").await;
    let ids: Vec<_> = members.iter().map(|m| m["id"].clone()).collect();
    let expected: Vec<_> = people["people"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["id"].clone())
        .collect();
    assert_eq!(ids, expected, "the order of /api/people");
}

/// An ETag of a page, as a browser sends it back.
macro_rules! ask_tag {
    ($app:expr, $path:expr, $tag:expr) => {{
        let mut asked = test::TestRequest::get()
            .uri($path)
            .insert_header(("Host", HOST));
        let tag: Option<&str> = $tag;
        if let Some(tag) = tag {
            asked = asked.insert_header(("If-None-Match", tag));
        }
        let answer = test::call_service(&$app, asked.to_request()).await;
        let tag = answer
            .headers()
            .get("ETag")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_owned();
        let status = answer.status().as_u16();
        let body = test::read_body(answer).await;
        let value: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
        (status, tag, value)
    }};
}

/// C10, C11, C12, C25: an agent file changed on main is taken up; a branch changes nothing; the tag follows roles_fault;
/// look-alikes are ignored.
#[actix_web::test]
async fn agent_files_on_main_reload_and_a_branch_does_not() {
    let client = Client::new();
    let repository = client.folder.path().join("repository");
    let file = repository.join(".claude/agents/runtime-engineer.md");
    let original = std::fs::read_to_string(&file).unwrap();
    client.service.look_at_main().unwrap(); // the first look takes what is there already
    let changed = original.replace(
        "Implements execution in Cobaltite:",
        "New description of the runtime work:",
    );
    let app = test::init_service(App::new().configure(routes(client.service.clone()))).await;
    let (before, tag) = {
        let (status, tag, _) = ask_tag!(app, "/api/roles/runtime-engineer", None);
        assert_eq!(status, 200);
        (client.last_change().await, tag)
    };
    let (status, _, body) = ask_tag!(app, "/api/roles/runtime-engineer", Some(tag.as_str()));
    assert_eq!(status, 304, "{body}");

    // C10: only the agent file changed on main.
    std::fs::write(&file, &changed).unwrap();
    git(&repository, &["add", "."]);
    git(&repository, &["commit", "-qm", "b"]);
    client.service.look_at_main().unwrap();
    assert_eq!(client.last_change().await, before + 1);
    let (_, page) = client.get("/api/roles/runtime-engineer").await;
    assert!(
        page["agent"]["description"]
            .as_str()
            .unwrap()
            .starts_with("New description of the runtime work:")
    );
    let (_, people) = client.get("/api/people").await;
    let role = people["roles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == "runtime-engineer")
        .unwrap();
    assert!(role["agent"]["description"]
        .as_str()
        .unwrap()
        .starts_with("New description of the runtime work:"));
    let (_, changes) = client.get("/api/changes?last=10").await;
    let last = changes["changes"].as_array().unwrap().last().unwrap();
    assert_eq!(last["verb"], "load_roles");
    let fields = last["fields"].as_array().unwrap();
    let agent = fields
        .iter()
        .find(|f| f["table"] == "agent" && f["key"]["name"] == "runtime-engineer")
        .unwrap();
    assert!(agent["before"]["description"]
        .as_str()
        .unwrap()
        .starts_with("Implements execution in Cobaltite:"));
    assert!(agent["after"]["description"]
        .as_str()
        .unwrap()
        .starts_with("New description of the runtime work:"));
    // Asked again with the old tag: the new answer.
    let (status, new_tag, body) = ask_tag!(app, "/api/roles/runtime-engineer", Some(tag.as_str()));
    assert_eq!(status, 200, "{body}");
    assert_ne!(new_tag, tag);

    // C11: a branch changes .claude/agents, not main.
    git(&repository, &["checkout", "-qb", "other"]);
    std::fs::write(
        &file,
        changed.replace(
            "New description of the runtime work:",
            "On a branch only:",
        ),
    )
    .unwrap();
    git(&repository, &["add", "."]);
    git(&repository, &["commit", "-qm", "c"]);
    let change = client.last_change().await;
    client.service.look_at_main().unwrap();
    assert_eq!(client.last_change().await, change);
    let (_, page) = client.get("/api/roles/runtime-engineer").await;
    assert!(page["agent"]["description"]
        .as_str()
        .unwrap()
        .starts_with("New description of the runtime work:"));
    git(&repository, &["checkout", "-q", "main"]);

    // C25: look-alikes in .claude/agents are ignored.
    std::fs::write(repository.join(".claude/agents/notes.txt"), "x").unwrap();
    std::fs::write(repository.join(".claude/agents/README"), "x").unwrap();
    std::fs::create_dir_all(repository.join(".claude/agents/sub")).unwrap();
    std::fs::write(
        repository.join(".claude/agents/sub/foo.md"),
        "---\nname: foo\ndescription: x\n---\n",
    )
    .unwrap();
    git(&repository, &["add", "."]);
    git(&repository, &["commit", "-qm", "d"]);
    client.service.look_at_main().unwrap();
    let (_, people) = client.get("/api/people").await;
    assert_eq!(people["roles"].as_array().unwrap().len(), 21);
    assert_eq!(people["head"]["roles_fault"], Value::Null);
    let wake = client.get("/api/wake").await.1;
    assert!(without_people(&wake).is_empty(), "{wake}");
}

/// C2, C7, C9, C12: a drift of roles.toml and .claude/agents is told once in wake and head until a good load.
#[actix_web::test]
async fn a_roles_drift_is_told_until_a_good_load() {
    let client = Client::new();
    let repository = client.folder.path().join("repository");
    let file = repository.join(".claude/agents/runtime-engineer.md");
    let original = std::fs::read_to_string(&file).unwrap();
    client.service.look_at_main().unwrap(); // the first look takes what is there already
    let app = test::init_service(App::new().configure(routes(client.service.clone()))).await;
    let (status, tag, _) = ask_tag!(app, "/api/people", None);
    assert_eq!(status, 200);
    let before = client.last_change().await;
    let before_tables = {
        let connection = rusqlite::Connection::open(client.folder.path().join("pm.db")).unwrap();
        let count = |table: &str| -> i64 {
            connection
                .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
                .unwrap()
        };
        (count("role"), count("agent"))
    };

    std::fs::remove_file(&file).unwrap();
    git(&repository, &["add", "-A"]);
    git(&repository, &["commit", "-qm", "a role without its file"]);
    assert!(client.service.look_at_main().is_err());
    assert_eq!(client.last_change().await, before, "nothing was stored");
    let expected = "tools/pm/roles.toml line 57: runtime-engineer runs as runtime-engineer, but .claude/agents/runtime-engineer.md is not there";
    let (_, people) = client.get("/api/people").await;
    assert_eq!(people["head"]["roles_fault"], expected);
    let wake = client.get("/api/wake").await.1;
    let lines = without_people(&wake);
    assert_eq!(lines.len(), 1, "{wake}");
    assert_eq!(
        (
            &lines[0]["kind"],
            &lines[0]["item"],
            &lines[0]["key"],
            &lines[0]["since"],
            &lines[0]["text"],
        ),
        (
            &json!("AGENTS"),
            &json!(""),
            &json!(""),
            &Value::Null,
            &json!(expected)
        )
    );
    // The roles and agents of before stay.
    let connection = rusqlite::Connection::open(client.folder.path().join("pm.db")).unwrap();
    let count = |table: &str| -> i64 {
        connection
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .unwrap()
    };
    assert_eq!((count("role"), count("agent")), before_tables);
    // C12: a 304 with the old tag never hides the drift.
    let (status, new_tag, body) = ask_tag!(app, "/api/people", Some(tag.as_str()));
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["head"]["roles_fault"], expected);
    assert_ne!(new_tag, tag);

    // A good set after a refused one clears the line and loads.
    std::fs::write(
        &file,
        original.replace(
            "Implements execution in Cobaltite:",
            "Restored description of the runtime work:",
        ),
    )
    .unwrap();
    git(&repository, &["add", "."]);
    git(&repository, &["commit", "-qm", "back"]);
    client.service.look_at_main().unwrap();
    assert_eq!(client.last_change().await, before + 1);
    let (_, page) = client.get("/api/roles/runtime-engineer").await;
    assert!(page["agent"]["description"]
        .as_str()
        .unwrap()
        .starts_with("Restored description of the runtime work:"));
    let (_, people) = client.get("/api/people").await;
    assert_eq!(people["head"]["roles_fault"], Value::Null);
    let wake = client.get("/api/wake").await.1;
    assert!(without_people(&wake).is_empty(), "{wake}");
    let (status, _, body) = ask_tag!(app, "/api/people", Some(new_tag.as_str()));
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["head"]["roles_fault"], Value::Null);

    // A refusal with several details: roles_fault and the wake AGENTS line are the details joined with "; ".
    std::fs::write(
        repository.join(".claude/agents/foo.md"),
        "---\nname: foo\ndescription: x\n---\n",
    )
    .unwrap();
    std::fs::remove_file(&file).unwrap();
    git(&repository, &["add", "-A"]);
    git(&repository, &["commit", "-qm", "two faults"]);
    let (status, answer) = client
        .send(Method::POST, "/api/templates/load", json!({}))
        .await;
    let two = [
        ".claude/agents/foo.md: this agent belongs to no role in roles.toml",
        "tools/pm/roles.toml line 57: runtime-engineer runs as runtime-engineer, but .claude/agents/runtime-engineer.md is not there",
    ];
    assert_eq!(status, 400, "{answer}");
    assert_eq!(answer["error"], json!("bad_request"));
    assert_eq!(answer["message"], json!(two[0]));
    assert_eq!(answer["details"], json!(two));
    let joined = two.join("; ");
    let (_, people) = client.get("/api/people").await;
    assert_eq!(people["head"]["roles_fault"], json!(joined));
    let wake = client.get("/api/wake").await.1;
    let lines = without_people(&wake);
    assert_eq!(lines.len(), 1, "{wake}");
    assert_eq!(lines[0]["kind"], json!("AGENTS"));
    assert_eq!(lines[0]["text"], json!(joined));
}

/// C22 and C24: the reads before the items; a roles drift beside good words and templates; and the first fault in item order.
#[actix_web::test]
async fn a_bad_machines_file_and_item_order_on_load() {
    let client = Client::new();
    let repository = client.folder.path().join("repository");
    let app = test::init_service(App::new().configure(routes(client.service.clone()))).await;
    let (_, tag, _) = ask_tag!(app, "/api/people", None);
    // C24: machines.toml on main with a fault: the answer comes before any item.
    let before = client.last_change().await;
    std::fs::write(repository.join("tools/pm/machines.toml"), "cores = 0\n").unwrap();
    git(&repository, &["add", "."]);
    git(&repository, &["commit", "-qm", "bad machines"]);
    let refused = client.service.load(&server()).unwrap_err();
    assert!(refused.message.starts_with("machines.toml:"), "{refused}");
    assert_eq!(client.last_change().await, before);
    assert_eq!(client.get("/api/people").await.1["head"]["roles_fault"], Value::Null);
    assert!(without_people(&client.get("/api/wake").await.1).is_empty());
    git(&repository, &["rm", "-q", "tools/pm/machines.toml"]);
    git(&repository, &["commit", "-qm", "no machines"]);

    // C22: a roles drift beside a changed word and template: they load, roles stay, the answer is the roles fault.
    let template = repository.join("tools/pm/templates/tool.toml");
    let original_template = std::fs::read_to_string(&template).unwrap();
    std::fs::write(
        &template,
        original_template.replace("progress = 40", "progress = 30"),
    )
    .unwrap();
    let words = repository.join("tools/pm/private-words.txt");
    let original_words = std::fs::read_to_string(&words).unwrap();
    std::fs::write(&words, format!("{original_words}\nnot-a-secret-word\n")).unwrap();
    let roles = repository.join("tools/pm/roles.toml");
    let original_roles = std::fs::read_to_string(&roles).unwrap();
    let omitted = original_roles
        .lines()
        .filter(|l| !l.starts_with("runtime-engineer ="))
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(&roles, &omitted).unwrap();
    git(&repository, &["add", "."]);
    git(&repository, &["commit", "-qm", "a drift beside good words"]);
    let (status, answer) = client
        .send(Method::POST, "/api/templates/load", json!({}))
        .await;
    let missing = "roles.toml: the role runtime-engineer is missing. It has users or a history: leave it in, and retire them.";
    assert_eq!(
        (status, &answer["error"], &answer["message"]),
        (400, &json!("bad_request"), &json!(missing))
    );
    assert_eq!(answer["details"], json!([missing]));
    // Words and template of the same main loaded; roles and agent rows stayed.
    let connection = rusqlite::Connection::open(client.folder.path().join("pm.db")).unwrap();
    let max_version = |name: &str, table: &str| -> i64 {
        connection
            .query_row(
                &format!("SELECT max(version) FROM {table} WHERE name = ?1"),
                [name],
                |r| r.get(0),
            )
            .unwrap()
    };
    assert_eq!(max_version("roles", "setting"), 1);
    assert_eq!(max_version("private-words", "setting"), 2);
    assert_eq!(max_version("tool", "template"), 2);
    assert_eq!(
        connection
            .query_row("SELECT count(*) FROM role", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        21
    );
    assert_eq!(
        connection
            .query_row("SELECT count(*) FROM agent", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        20
    );
    drop(connection);
    let (_, people) = client.get("/api/people").await;
    assert_eq!(people["head"]["roles_fault"], missing);
    let wake = client.get("/api/wake").await.1;
    let lines = without_people(&wake);
    let agents = lines.iter().find(|l| l["kind"] == "AGENTS").unwrap();
    assert_eq!(agents["text"], missing);
    // Answering a page with the old tag shows the drift.
    let (status, _, body) = ask_tag!(app, "/api/people", Some(tag.as_str()));
    assert_eq!(status, 200, "{body}");

    // A good load clears it.
    std::fs::write(&roles, &original_roles).unwrap();
    git(&repository, &["add", "."]);
    git(&repository, &["commit", "-qm", "roles back"]);
    let (status, loaded) = client
        .send(Method::POST, "/api/templates/load", json!({}))
        .await;
    assert_eq!(status, 200, "{loaded}");
    assert_eq!(loaded["loaded"][0], "roles");
    let (_, people) = client.get("/api/people").await;
    assert_eq!(people["head"]["roles_fault"], Value::Null);
    assert!(without_people(&client.get("/api/wake").await.1).is_empty());

    // Several items faulty: the first fault in the order roles, words, templates, workflow, epics, people; each in wake.
    std::fs::write(&roles, "[set.x]\n").unwrap();
    std::fs::write(&template, "name = \"tool\"\n").unwrap();
    std::fs::write(
        repository.join("tools/pm/workflow.toml"),
        include_str!("../../workflow.toml").replacen("label = \"待办\"", "label = \"\"", 1),
    )
    .unwrap();
    std::fs::write(
        repository.join("tools/pm/epics.toml"),
        "[issues]\nT0001 = \"none-such\"\n",
    )
    .unwrap();
    std::fs::write(repository.join("tools/pm/people.toml"), "[[person]]\nid = \"x\"\n").unwrap();
    git(&repository, &["add", "."]);
    git(&repository, &["commit", "-qm", "everything wrong"]);
    let (status, answer) = client
        .send(Method::POST, "/api/templates/load", json!({}))
        .await;
    assert_eq!(status, 400, "{answer}");
    assert!(answer["message"].as_str().unwrap().starts_with("roles.toml: "));
    let wake = client.get("/api/wake").await.1;
    let all: Vec<_> = wake["lines"].as_array().unwrap().iter().collect();
    let kinds: Vec<_> = all
        .iter()
        .map(|l| l["kind"].as_str().unwrap().to_owned())
        .collect();
    for kind in ["AGENTS", "TYPES", "WORKFLOW", "EPICS", "PEOPLE"] {
        assert!(kinds.contains(&kind.to_owned()), "{kind} in {kinds:?}");
    }
    let agents = all
        .iter()
        .find(|l| l["kind"] == "AGENTS")
        .map(|l| (*l).clone())
        .unwrap();
    let people = client.get("/api/people").await.1;
    assert_eq!(people["head"]["roles_fault"], agents["text"]);
}

/// C24: a git fault while `load::from` reads a file of `main` is the answer before any item.
#[actix_web::test]
async fn a_git_fault_in_load_from_is_the_answer_before_any_item() {
    let client = Client::new();
    let repository = client.folder.path().join("repository");
    let before = client.last_change().await;
    git(&repository, &["rm", "-q", "tools/pm/roles.toml"]);
    git(&repository, &["commit", "-qm", "no roles"]);
    let refused = client.service.load(&server()).unwrap_err();
    assert!(
        refused
            .message
            .starts_with("git show main:tools/pm/roles.toml in "),
        "{refused}"
    );
    assert_eq!(client.last_change().await, before, "nothing was stored");
    let (_, people) = client.get("/api/people").await;
    assert_eq!(people["head"]["roles_fault"], Value::Null);
    assert_eq!(people["roles"].as_array().unwrap().len(), 21);
    assert!(without_people(&client.get("/api/wake").await.1).is_empty());
}

/// C24 (2.7): a git fault which reads the tree of `main:.claude/agents` is the answer before any item,
/// while `roles.toml` is readable; it is not an empty agent list.
#[actix_web::test]
async fn a_git_fault_in_agent_files_is_the_answer_before_any_item() {
    let client = Client::new();
    let repository = client.folder.path().join("repository");
    let before = client.last_change().await;
    corrupt_loose_object(&repository, "main:.claude/agents");
    let shown = Command::new("git")
        .arg("-C")
        .arg(&repository)
        .args(["show", "main:tools/pm/roles.toml"])
        .output()
        .unwrap();
    assert!(
        shown.status.success(),
        "roles.toml reads: {}",
        String::from_utf8_lossy(&shown.stderr)
    );
    let refused = client.service.load(&server()).unwrap_err();
    assert!(
        refused
            .message
            .starts_with("git ls-tree main .claude/agents/ in "),
        "{refused}"
    );
    assert_eq!(client.last_change().await, before, "nothing was stored");
    let (_, people) = client.get("/api/people").await;
    assert_eq!(people["head"]["roles_fault"], Value::Null);
    assert_eq!(people["roles"].as_array().unwrap().len(), 21);
    assert!(without_people(&client.get("/api/wake").await.1).is_empty());
}

/// C21 (2.7): a `main` without `.claude/agents` is an empty listing (exit 0), so `agents: Some([])` refuses
/// every non-built-in role with its missing-file line; it is no git fault.
#[actix_web::test]
async fn an_absent_agents_folder_refuses_as_an_empty_list() {
    let client = Client::new();
    let repository = client.folder.path().join("repository");
    let before = client.last_change().await;
    git(&repository, &["rm", "-r", "-q", ".claude/agents"]);
    git(&repository, &["commit", "-qm", "no agents folder"]);
    let refused = client.service.load(&server()).unwrap_err();
    assert!(!refused.message.starts_with("git "), "{refused}");
    assert_eq!(refused.details.len(), 20, "{refused}");
    assert!(
        !refused.details.iter().any(|l| l.contains("helper")),
        "{refused}"
    );
    assert!(
        refused.details.iter().any(|l| l
            == "tools/pm/roles.toml line 57: runtime-engineer runs as runtime-engineer, but .claude/agents/runtime-engineer.md is not there"),
        "{refused}"
    );
    assert_eq!(refused.message, refused.details[0]);
    assert_eq!(client.last_change().await, before, "the roles before stay");
    let joined = refused.details.join("; ");
    let (_, people) = client.get("/api/people").await;
    assert_eq!(people["head"]["roles_fault"], json!(joined));
    assert_eq!(people["roles"].as_array().unwrap().len(), 21);
    let wake = client.get("/api/wake").await.1;
    let lines = without_people(&wake);
    assert_eq!(lines.len(), 1, "{wake}");
    assert_eq!(lines[0]["kind"], json!("AGENTS"));
    assert_eq!(lines[0]["text"], json!(joined));
}

/// C24 (7.10): a git fault while `load::workflow`, `load::epics` or `load::people` reads its file returns
/// after the items before it were sent; they stay loaded.
#[actix_web::test]
async fn a_git_fault_of_a_later_file_keeps_the_items_before() {
    for file in [
        "tools/pm/workflow.toml",
        "tools/pm/epics.toml",
        "tools/pm/people.toml",
    ] {
        let client = Client::new();
        let repository = client.folder.path().join("repository");
        let words = repository.join("tools/pm/private-words.txt");
        let original = std::fs::read_to_string(&words).unwrap();
        std::fs::write(&words, format!("{original}\nnot-a-secret-word\n")).unwrap();
        let text = if file.ends_with("people.toml") {
            "[[person]]\nid = \"x\"\n"
        } else {
            "x = 1\n"
        };
        std::fs::write(repository.join(file), text).unwrap();
        git(&repository, &["add", "."]);
        git(&repository, &["commit", "-qm", "words and a later file"]);
        let before = client.last_change().await;
        let object = format!("main:{file}");
        corrupt_loose_object(&repository, &object);
        let refused = client.service.load(&server()).unwrap_err();
        assert!(
            refused
                .message
                .starts_with(&format!("git show {object} in ")),
            "{file}: {refused}"
        );
        assert_eq!(
            client.last_change().await,
            before + 1,
            "{file}: the words item before it stayed loaded"
        );
    }
/// The head of an answer with the content of a file, and the content.
async fn content(client: &Client, path: &str) -> (u16, Vec<(String, String)>, Vec<u8>) {
    let app = test::init_service(App::new().configure(routes(client.service.clone()))).await;
    let request = test::TestRequest::with_uri(path).insert_header(("Host", HOST));
    let answer = test::call_service(&app, request.to_request()).await;
    let head = answer.headers().iter();
    let head = head
        .map(|(n, v)| (n.to_string(), v.to_str().unwrap().to_owned()))
        .collect();
    (
        answer.status().as_u16(),
        head,
        test::read_body(answer).await.to_vec(),
    )
}

#[actix_web::test]
async fn files_come_and_go_and_are_never_a_page() {
    let client = Client::new();
    client
        .send(
            Method::POST,
            "/api/items",
            json!({ "title": "Threads", "template": "software" }),
        )
        .await;
    let give = |kind: &str, name: &str, bytes: &[u8]| {
        let path = format!("/api/items/T0001/files?kind={kind}&name={name}&made=100");
        let (client, bytes) = (&client, bytes.to_vec());
        async move { client.ask(&HUMAN, Method::POST, &path, bytes).await }
    };
    let script = b"<script>fetch('/api/items', {method: 'POST'})</script>";
    let (status, answer) = give("log", "a.html", script).await;
    assert_eq!(
        (status.as_u16(), &answer["file"]),
        (201, &json!("D0001")),
        "{answer}"
    );
    assert_eq!(
        give("log", "sjis.log", b"\x93\xfa\n\x96\x7b\n").await.0,
        201
    );
    assert_eq!(give("picture", "a.png", b"\x89PNG\r\n\x1a\nx").await.0, 201);
    let head = |found: &(u16, Vec<(String, String)>, Vec<u8>), name: &str| {
        found
            .1
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    };
    for (file, media, name, bytes) in [
        ("D0001", "text/plain; charset=utf-8", "a.html", &script[..]),
        (
            "D0002",
            "application/octet-stream",
            "sjis.log",
            b"\x93\xfa\n\x96\x7b\n",
        ),
        ("D0003", "image/png", "a.png", b"\x89PNG\r\n\x1a\nx"),
    ] {
        let found = content(&client, &format!("/api/files/{file}/content")).await;
        assert_eq!((found.0, &found.2[..]), (200, bytes), "{file}");
        for (header, value) in [
            ("content-type", media),
            (
                "content-disposition",
                &format!("attachment; filename=\"{name}\""),
            ),
            ("x-content-type-options", "nosniff"),
            ("content-security-policy", "default-src 'none'; sandbox"),
            ("cross-origin-resource-policy", "same-origin"),
        ] {
            assert_eq!(head(&found, header), value, "{file} {header}");
        }
    }
    assert_eq!(
        content(&client, "/api/files/D0002/content?lines=2-9")
            .await
            .2,
        b"\x96\x7b\n"
    );
    assert_eq!(
        content(&client, "/api/files/D0002/content?lines=-1")
            .await
            .2,
        b"\x96\x7b\n"
    );
    for path in [
        "/api/files/D0003/content?lines=1-2",
        "/api/files/D0001/content?lines=0-2",
        "/api/files/D0001/content?lines=x",
        "/api/files/x",
    ] {
        assert_eq!(client.get(path).await.0, 400, "{path}");
    }
    assert_eq!(client.get("/api/files/D0099").await.0, 404);

    // What is wrong, and nobody: each with its number.
    for (kind, name, bytes, status) in [
        ("picture", "a.svg", &b"<svg/>"[..], 415),
        (
            "log",
            "key.log",
            b"a\nAuthorization: Bearer abcdefghijkl",
            422,
        ),
        ("report", "a.md", b"a", 400),
        ("log", "a%2Fb", b"a", 400),
        ("other", "a", b"a", 400),
        ("picture", "a.png", &vec![0; (4 << 20) + 1], 413),
        ("log", "a.log", &vec![b'a'; (8 << 20) + 1], 413),
    ] {
        let (is, answer) = give(kind, name, bytes).await;
        assert_eq!(is.as_u16(), status, "{kind} {name}: {answer}");
    }
    let path = "/api/items/T0001/files?kind=log&name=a.log&made=1";
    assert_eq!(client.ask(&NOBODY, Method::POST, path, "a").await.0, 401);
    let other = Ask {
        host: "evil.example:8766",
        ..NOBODY
    };
    assert_eq!(
        client
            .ask(&other, Method::GET, "/api/files/D0001/content", "")
            .await
            .0,
        400
    );

    let listed = client
        .get("/api/items/T0001/files?kind=log&newest=1")
        .await
        .1;
    assert_eq!(listed["files"].as_array().unwrap().len(), 2);
    assert_eq!(
        client
            .send(
                Method::POST,
                "/api/files/D0001/move",
                json!({ "item": "T0001-1" })
            )
            .await
            .0,
        200
    );
    assert_eq!(client.get("/api/files/D0001").await.1["item"], "T0001-1");
    assert_eq!(
        client
            .send(Method::POST, "/api/files/D0001/withdraw", json!({}))
            .await
            .0,
        200
    );
    assert_eq!(
        content(&client, "/api/files/D0001/content").await.0,
        200,
        "by its number it is there"
    );
    // No bytes in the history.
    let changes = client.get("/api/changes?item=T0001").await.1.to_string();
    assert!(changes.contains("sjis.log") && !changes.contains("<script>"));
    // A word which came into the list later is hidden in an old file too.
    let words = pm_api::Request::LoadWords {
        text: "fetch\n".into(),
    };
    client.service.request(&server(), &words).unwrap();
    let hidden = String::from_utf8(content(&client, "/api/files/D0001/content").await.2).unwrap();
    assert!(hidden.contains("<script>▇▇▇("), "{hidden}");
}

#[actix_web::test]
async fn a_report_of_the_hook_is_read_and_found() {
    let client = Client::new();
    client
        .send(
            Method::POST,
            "/api/items",
            json!({ "title": "Threads", "template": "software", "small": true }),
        )
        .await;
    client
        .send(
            Method::PATCH,
            "/api/items/T0001",
            json!({ "version": 1, "estimate_h": 4 }),
        )
        .await;
    let given = client
        .send(
            Method::POST,
            "/api/dispatch",
            json!({ "task": "T0001-2", "role": "internal-designer" }),
        )
        .await;
    let token = token(&given);
    let agents = client
        .folder
        .path()
        .join("projects/-home-demo-Workspaces-koopa-rs/s/subagents");
    std::fs::create_dir_all(&agents).unwrap();
    let brief = json!({ "type": "user", "timestamp": "2020-01-01T00:00:00.000Z", "message": { "content": format!("T0001\npm -t {token} brief") } });
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64;
    std::fs::write(agents.join("agent-a1.jsonl"), format!("{brief}\n")).unwrap();
    std::fs::write(agents.join("agent-a1.meta.json"), "{}").unwrap();
    std::fs::create_dir_all(client.service.reports()).unwrap();
    let told = json!({ "event": "PostToolUse", "time": now, "agent_id": "a1", "agent_type": "internal-designer", "text": "T0001 review\nDone: the zebra table\nNeeds: none" });
    std::fs::write(client.service.reports().join("1.json"), told.to_string()).unwrap();
    assert_eq!(client.service.take_reports().unwrap(), 1);

    let reports = client.get("/api/issues/T0001/reports").await.1;
    let report = &reports["files"][0];
    assert_eq!(
        (
            &report["id"],
            &report["item"],
            &report["user"],
            &report["agent"]
        ),
        (
            &json!("D0001"),
            &json!("T0001-2"),
            &json!("designer-a"),
            &json!("a1")
        )
    );
    assert_eq!(client.get("/api/issues/T0777/reports").await.0, 404);
    // On the page of the issue, as a comment of its own kind.
    let issue = client.get("/api/items/T0001?with=comments").await.1;
    assert_eq!(
        (&issue["comments"][0]["file"], &issue["comments"][0]["user"]),
        (&json!(1), &json!("designer-a"))
    );
    // Found once, in the task; the comment to it is no second hit.
    client.service.renew_index(true).unwrap();
    let found = client.get("/api/find?q=zebra%20table").await.1;
    let counts: Vec<_> = found["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["count"].clone())
        .collect();
    assert_eq!(counts, [0, 1, 0]);
    let hit = &found["groups"][1]["hits"][0];
    assert_eq!(
        (&hit["id"], &hit["what"], &hit["heading"]),
        (&json!("T0001-2"), &json!("report"), &json!("Report D0001"))
    );
}
