//! `GET /api/pool`, `/api/cost` and `/api/time`: their addresses, and that anybody on this machine may read them.

use actix_web::http::StatusCode;
use actix_web::{App, test};
use pm_api::charts::{Ages, Burn, Estimates, Load, Returns};
use pm_api::reports::{Cost, Pool, Times};
use pm_server::{Paths, Service, routes, server};
use serde_json::{Value, json};
use std::path::Path;
use std::process::Command;

async fn ask(service: &Service, host: &str, path: &str) -> (StatusCode, Value) {
    let app = test::init_service(App::new().configure(routes(service.clone()))).await;
    let request = test::TestRequest::get()
        .uri(path)
        .insert_header(("Host", host))
        .to_request();
    match test::try_call_service(&app, request).await {
        Ok(answer) => {
            let status = answer.status();
            let body = test::read_body(answer).await;
            (status, serde_json::from_slice(&body).unwrap())
        }
        Err(error) => (error.error_response().status(), Value::Null),
    }
}

fn git(at: &Path, words: &[&str]) {
    let who = ["-c", "user.name=t", "-c", "user.email=t@example.com"];
    let mut git = Command::new("git");
    git.arg("-C").arg(at).args(who).args(words);
    assert!(git.status().unwrap().success(), "{words:?}");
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

#[actix_web::test]
async fn the_answers_of_the_reports() {
    let folder = tempfile::tempdir().unwrap();
    let repository = folder.path().join("repository");
    let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    std::fs::create_dir_all(repository.join("tools/pm/templates")).unwrap();
    std::fs::create_dir_all(repository.join(".claude/ledger")).unwrap();
    for file in ["roles.toml", "private-words.txt", "templates/software.toml"] {
        std::fs::copy(own.join(file), repository.join("tools/pm").join(file)).unwrap();
    }
    let people = include_str!("../../core/tests/support/people.toml");
    std::fs::write(repository.join("tools/pm/people.toml"), people).unwrap();
    copy_agents(&own, &repository);
    git(folder.path(), &["init", "-q", "-b", "main", "repository"]);
    git(&repository, &["add", "."]);
    git(&repository, &["commit", "-qm", "a"]);
    std::fs::create_dir_all(folder.path().join("usage")).unwrap();
    let service = Service::start(Paths {
        database: folder.path().join("pm.db"),
        repository,
        transcripts: folder.path().join("projects"),
        spool: folder.path().join("spool"),
        revision: "main".into(),
        pool: folder.path().join("pool"),
        chat: folder.path().join("chat"),
    })
    .unwrap();
    service.load(&server()).unwrap();

    let here = "127.0.0.1:8766";
    let (status, pool) = ask(&service, here, "/api/pool").await;
    assert_eq!(status, StatusCode::OK);
    let pool: Pool = serde_json::from_value(pool).unwrap();
    assert_eq!((pool.head.mode.as_str(), pool.reported), ("service", None));
    assert!(pool.head.change > 0 && pool.head.read_at > 0);

    // A new file is seen at the next question.
    let (_, before) = ask(&service, here, "/api/cost").await;
    let before: Cost = serde_json::from_value(before).unwrap();
    assert_eq!((before.agents, before.usd, before.hours), (0, None, None));
    let now = std::process::Command::new("date")
        .args(["-u", "+%Y-%m-%dT%H:%M:%SZ"])
        .output()
        .unwrap();
    let now = String::from_utf8(now.stdout).unwrap();
    let answer = json!({ "at": now.trim(), "id": "x", "input": 1, "output": 5, "cache_read": 0, "cache_write": 0, "tool_uses": 0 });
    let head = json!({ "role": "java-engineer", "tasks": ["T0001"] });
    std::fs::write(
        folder.path().join("usage/a.jsonl"),
        format!("{head}\n{answer}\n"),
    )
    .unwrap();
    let (_, cost) = ask(&service, here, "/api/cost?day=2020-01-01").await;
    let cost: Cost = serde_json::from_value(cost).unwrap();
    assert_eq!((cost.agents, cost.output, cost.today), (1, 5, true));

    let (status, times) = ask(&service, here, "/api/time").await;
    assert_eq!(status, StatusCode::OK, "{times}");
    let times: Times = serde_json::from_value(times).unwrap();
    assert_eq!((times.issues.len(), times.forecast), (0, None));

    let (status, burn) = ask(&service, here, "/api/burn").await;
    assert_eq!(status, StatusCode::OK, "{burn}");
    let burn: Burn = serde_json::from_value(burn).unwrap();
    // No task files: only the point of now, with nothing in it.
    assert_eq!((burn.points.len(), burn.points[0].all.count.left), (1, 0.0));

    let (status, ages) = ask(&service, here, "/api/ages").await;
    assert_eq!(status, StatusCode::OK, "{ages}");
    let ages: Ages = serde_json::from_value(ages).unwrap();
    assert_eq!((ages.items.len(), ages.took), (0, None));
    let (status, returns) = ask(&service, here, "/api/returns").await;
    assert_eq!(status, StatusCode::OK, "{returns}");
    let returns: Returns = serde_json::from_value(returns).unwrap();
    assert_eq!((returns.begin, returns.items.len()), (None, 0));

    let (status, estimates) = ask(&service, here, "/api/estimates").await;
    assert_eq!(status, StatusCode::OK, "{estimates}");
    let estimates: Estimates = serde_json::from_value(estimates).unwrap();
    assert_eq!((estimates.items.len(), estimates.finished), (0, 0));
    let (status, load) = ask(&service, here, "/api/load").await;
    assert_eq!(status, StatusCode::OK, "{load}");
    let load: Load = serde_json::from_value(load).unwrap();
    assert_eq!((load.roles.len(), load.stations.len()), (0, 3));

    let (status, path) = ask(&service, here, "/api/path").await;
    assert_eq!(status, StatusCode::OK, "{path}");
    let path: pm_api::charts::Path = serde_json::from_value(path).unwrap();
    assert_eq!((path.items.len(), path.hours), (0, Some(0.0)));
    let (status, wbs) = ask(&service, here, "/api/wbs").await;
    assert_eq!(status, StatusCode::OK, "{wbs}");
    let wbs: pm_api::charts::Wbs = serde_json::from_value(wbs).unwrap();
    assert_eq!((wbs.items.len(), wbs.made), (0, None));

    for wrong in [
        "/api/cost?day=today",
        "/api/cost?month=1",
        "/api/pool?x=1",
        "/api/time?x=1",
        "/api/burn?x=1",
        "/api/ages?x=1",
        "/api/path?x=1",
        "/api/wbs?x=1",
        "/api/estimates?x=1",
        "/api/load?x=1",
        "/api/returns?x=1",
    ] {
        assert_eq!(
            ask(&service, here, wrong).await.0,
            StatusCode::BAD_REQUEST,
            "{wrong}"
        );
    }
    assert_eq!(
        ask(&service, "evil.example:8766", "/api/cost").await.0,
        StatusCode::BAD_REQUEST
    );
}
