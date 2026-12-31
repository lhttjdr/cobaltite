//! The addresses of DESIGN.md, 7.1, which slice 1a has: status, body, and that no request changes anything without a user.

use actix_web::http::{Method, StatusCode};
use actix_web::{App, test};
use pm_api::Actor;
use pm_server::{Service, Who, nobody, routes};
use serde_json::{Value, json};
use std::sync::Arc;

/// Stands for the tokens: the header says who it is.
fn by_header() -> Who {
    Arc::new(|http| {
        http.headers().get("Test-User").map(|u| Actor {
            user: u.to_str().unwrap().into(),
            run: None,
        })
    })
}

struct Client {
    service: Service,
    folder: tempfile::TempDir,
}

struct Ask<'a> {
    user: Option<&'a str>,
    key: Option<&'a str>,
    host: &'a str,
}

const HUMAN: Ask<'static> = Ask {
    user: Some("human"),
    key: None,
    host: "127.0.0.1:8766",
};

impl Client {
    fn new(who: Who) -> Client {
        let folder = tempfile::tempdir().unwrap();
        Client {
            service: Service::open(folder.path().join("pm.db"), who).unwrap(),
            folder,
        }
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
        for (name, value) in [("Test-User", ask.user), ("Idempotency-Key", ask.key)] {
            if let Some(value) = value {
                request = request.insert_header((name, value));
            }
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

    async fn get(&self, path: &str) -> (u16, Value) {
        let (status, answer) = self
            .ask(
                &Ask {
                    user: None,
                    ..HUMAN
                },
                Method::GET,
                path,
                "",
            )
            .await;
        (status.as_u16(), answer)
    }
}

/// Each address which changes something, in an order in which each works.
fn changing() -> Vec<(Method, &'static str, Value, u16, Value)> {
    let task = json!({ "title": "Threads", "brief": "Do it.", "steps": [{ "key": "code", "title": "Code" }] });
    let link = json!({ "kind": "page", "target": "p. 31" });
    vec![
        (
            Method::POST,
            "/api/items",
            task,
            201,
            json!({ "id": "T0001", "version": 1, "change": 2 }),
        ),
        (
            Method::PATCH,
            "/api/items/T0001",
            json!({ "version": 1, "size": "M" }),
            200,
            json!({ "id": "T0001", "version": 2, "change": 3 }),
        ),
        (
            Method::PUT,
            "/api/items/T0001/sections/Where%20it%20stands",
            json!({ "text": "a" }),
            200,
            json!({ "id": "T0001", "version": 1, "change": 4 }),
        ),
        (
            Method::POST,
            "/api/items/T0001/sections/Result/append",
            json!({ "text": "b" }),
            200,
            json!({ "id": "T0001", "version": 1, "change": 5 }),
        ),
        (
            Method::POST,
            "/api/items/T0001/log",
            json!({ "text": "c" }),
            201,
            json!({ "id": "T0001", "number": 1, "change": 6 }),
        ),
        (
            Method::POST,
            "/api/items/T0001.1/comments",
            json!({ "text": "d" }),
            201,
            json!({ "id": "T0001.1", "number": 2, "change": 7 }),
        ),
        (
            Method::POST,
            "/api/items/T0001/links",
            link.clone(),
            201,
            json!({ "id": "T0001", "change": 8 }),
        ),
        (
            Method::DELETE,
            "/api/items/T0001/links",
            link,
            200,
            json!({ "id": "T0001", "change": 9 }),
        ),
    ]
}

#[actix_web::test]
async fn each_address_changes_and_reads() {
    let client = Client::new(by_header());
    for (method, path, body, status, answer) in changing() {
        assert_eq!(
            client.send(method, path, body).await,
            (status, answer),
            "{path}"
        );
    }
    assert_eq!(
        client.get("/api/health").await,
        (200, json!({ "version": "0.1.0", "change": 9 }))
    );
    let (status, task) = client.get("/api/items/T0001?with=sections,log,steps").await;
    assert_eq!(
        (
            status,
            &task["size"],
            &task["log"][0]["text"],
            &task["steps"][0]["key"]
        ),
        (200, &json!("M"), &json!("c"), &json!("code"))
    );
    let names: Vec<_> = task["sections"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Brief", "Where it stands", "Result"]);
    let (_, found) = client.get("/api/items?state=todo&kind=task&q=thr").await;
    assert_eq!(
        (found["items"].as_array().unwrap().len(), &found["next"]),
        (1, &Value::Null)
    );
    let (_, found) = client
        .get("/api/changes?item=T0001&user=human&since=7")
        .await;
    let verbs: Vec<_> = found["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["verb"].as_str().unwrap())
        .collect();
    assert_eq!(verbs, ["add_link", "remove_link"]);
    let (_, found) = client.get("/api/users").await;
    assert_eq!(found["users"][0]["id"], "human");
}

#[actix_web::test]
async fn without_a_user_everything_is_only_read() {
    let client = Client::new(nobody());
    let user = (
        Method::POST,
        "/api/users",
        json!({ "role": "java-engineer" }),
        201,
        Value::Null,
    );
    for (method, path, body, ..) in changing().into_iter().chain([user]) {
        // Not even with the header of the tests.
        let (status, answer) = client.send(method, path, body).await;
        assert_eq!(
            (status, &answer["error"], &answer["change"]),
            (401, &json!("no_user"), &Value::Null),
            "{path}"
        );
        assert!(
            answer["message"]
                .as_str()
                .unwrap()
                .starts_with("No user: give your token"),
            "{answer}"
        );
    }
    assert_eq!(client.get("/api/health").await.1["change"], 1);
}

#[actix_web::test]
async fn a_repeated_request_gets_the_first_answer() {
    let client = Client::new(by_header());
    let ask = Ask {
        key: Some("6f1c"),
        ..HUMAN
    };
    let task = json!({ "title": "Threads" }).to_string();
    let first = client
        .ask(&ask, Method::POST, "/api/items", task.clone())
        .await;
    assert_eq!(
        client
            .ask(&ask, Method::POST, "/api/items", task.clone())
            .await,
        first
    );
    assert_eq!(client.get("/api/health").await.1["change"], 2);
    let (status, _) = client
        .ask(
            &Ask {
                key: Some(""),
                ..HUMAN
            },
            Method::POST,
            "/api/items",
            task,
        )
        .await;
    assert_eq!(status, 400);
}

#[actix_web::test]
async fn refusals_have_their_status_and_say_what_is_wrong() {
    let client = Client::new(by_header());
    client
        .send(
            Method::POST,
            "/api/items",
            json!({ "title": "Threads", "brief": "Do it." }),
        )
        .await;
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
            "/api/users",
            json!({ "role": "cook" }),
            404,
            "not_found",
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

#[actix_web::test]
async fn other_names_of_this_machine_are_not_answered() {
    let client = Client::new(by_header());
    for (host, status) in [
        ("127.0.0.1:8766", 200),
        ("localhost", 200),
        ("evil.example:8766", 400),
        ("127.0.0.1.evil.example", 400),
        ("", 400),
    ] {
        let (got, _) = client
            .ask(&Ask { host, ..HUMAN }, Method::GET, "/api/health", "")
            .await;
        assert_eq!(got, status, "{host}");
    }
    assert!(client.folder.path().join("pm.db").exists());
}
