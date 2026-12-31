//! Every change has its history, is done once and loses nothing (DESIGN.md, 3.3, 7.4 and 12).

use pm_api::*;
use pm_core::{ItemFilter, Store, TABLES, dump, replay};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};

struct Test {
    store: Store,
    path: PathBuf,
    now: Arc<AtomicI64>,
    _folder: tempfile::TempDir,
}

fn human() -> Actor {
    Actor {
        user: "human".into(),
        run: None,
    }
}

fn server() -> Actor {
    Actor {
        user: "server".into(),
        run: None,
    }
}

fn from<T: serde::de::DeserializeOwned>(value: Value) -> T {
    serde_json::from_value(value).unwrap()
}

impl Test {
    fn new() -> Test {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("pm.db");
        let now = Arc::new(AtomicI64::new(1_798_700_000));
        let clock = now.clone();
        let store =
            Store::open_with_clock(&path, Box::new(move || clock.load(Ordering::SeqCst))).unwrap();
        Test {
            store,
            path,
            now,
            _folder: folder,
        }
    }

    fn with_task() -> Test {
        let mut test = Test::new();
        test.done(new_task());
        test
    }

    fn change(&mut self, request: &Request) -> Result<Answer, Refusal> {
        self.store.change(&human(), None, request)
    }

    fn done(&mut self, request: Request) -> Answer {
        self.change(&request)
            .unwrap_or_else(|r| panic!("{request:?}: {r}"))
    }

    /// The tables as they are, after a check that the history gives the same.
    fn tables(&self) -> pm_core::Tables {
        let reader = self.store.reader().unwrap();
        let tables = dump(reader.connection()).unwrap();
        let again = dump(&replay(reader.connection()).unwrap()).unwrap();
        for (name, rows) in &tables {
            assert_eq!(
                rows, &again[name],
                "the history does not give the table {name}"
            );
        }
        tables
    }

    fn item(&self, id: &str, with: &[&str]) -> Value {
        self.store.reader().unwrap().item(id, with).unwrap()
    }

    fn last_change(&self) -> i64 {
        self.store.reader().unwrap().last_change().unwrap()
    }
}

fn new_task() -> Request {
    Request::NewTask(from(json!({
        "title": "Threads", "short": "线程", "brief": "Do it.",
        "steps": [{ "key": "design", "title": "Design" }, { "key": "code", "title": "Code" }],
    })))
}

fn set(item: &str, fields: Value) -> Request {
    Request::SetFields {
        item: item.into(),
        set: from(fields),
    }
}

fn write(name: &str, version: Option<i64>, text: &str) -> Request {
    Request::WriteSection {
        item: "T0001".into(),
        name: name.into(),
        write: WriteSection {
            version,
            text: text.into(),
        },
    }
}

fn append(name: &str, text: &str) -> Request {
    Request::AppendSection {
        item: "T0001".into(),
        name: name.into(),
        append: Text { text: text.into() },
    }
}

fn log(text: &str) -> Request {
    Request::Log {
        item: "T0001".into(),
        text: Text { text: text.into() },
    }
}

/// Each kind of request, some more than once, each of which changes something after those before it.
fn every_request() -> Vec<Request> {
    let link = |label: &str| Request::AddLink {
        item: "T0001".into(),
        link: from(json!({ "kind": "commit", "target": "9e041c978", "label": label })),
    };
    let all = vec![
        Request::NewRole(from(
            json!({ "name": "java-engineer", "label": "Java 工程师", "short": "java" }),
        )),
        Request::NewRole(from(
            json!({ "name": "pm", "label": "项目经理", "short": "pm", "single": true, "permission_set": "pm" }),
        )),
        Request::NewUser(NewUser {
            role: "java-engineer".into(),
        }),
        Request::NewUser(NewUser {
            role: "java-engineer".into(),
        }),
        Request::NewUser(NewUser { role: "pm".into() }),
        new_task(),
        Request::NewTask(from(json!({ "title": "Slice 1", "parent": "T0001.2" }))),
        set(
            "T0001",
            json!({ "version": 1, "title": "Threads, XML", "priority": "high", "small": true, "size": "M", "estimate_h": 4, "why": "larger" }),
        ),
        set(
            "T0001",
            json!({ "version": 2, "estimate_h": 4.5, "branch": "t0001", "short": null }),
        ),
        set(
            "T0001.1",
            json!({ "version": 1, "title": "Internal design" }),
        ),
        write("Result", None, "a"),
        write("Result", Some(1), "b \u{1F600} 表"),
        append("Result", "c"),
        append("Stands", "nothing yet"),
        log("begun"),
        Request::Comment {
            item: "T0001.1".into(),
            text: Text {
                text: "why?".into(),
            },
        },
        link("first"),
        link("the fix"),
        Request::RemoveLink {
            item: "T0001".into(),
            link: from(json!({ "kind": "commit", "target": "9e041c978" })),
        },
    ];
    // A new kind of request does not compile here until it is named, and fails until it stands above.
    let number = |r: &Request| match r {
        Request::NewRole(_) => 0,
        Request::NewUser(_) => 1,
        Request::NewTask(_) => 2,
        Request::SetFields { .. } => 3,
        Request::WriteSection { .. } => 4,
        Request::AppendSection { .. } => 5,
        Request::Log { .. } => 6,
        Request::Comment { .. } => 7,
        Request::AddLink { .. } => 8,
        Request::RemoveLink { .. } => 9,
    };
    let kinds: std::collections::BTreeSet<_> = all.iter().map(number).collect();
    assert!(
        kinds.into_iter().eq(0..10),
        "a kind of request is missing in the list"
    );
    all
}

#[test]
fn no_change_is_without_history() {
    let mut test = Test::new();
    let mut before = test.tables();
    for request in every_request() {
        let seq = test.last_change();
        let answer = test.done(request.clone());
        let after = test.tables(); // compares them with the replay
        assert_ne!(before, after, "{request:?} changed nothing");
        assert_eq!(
            (answer.change, test.last_change()),
            (Some(seq + 1), seq + 1),
            "one row for {request:?}"
        );
        let changes = test
            .store
            .reader()
            .unwrap()
            .changes(None, None, seq)
            .unwrap();
        let row = &changes["changes"][0];
        assert_eq!(
            (&row["user"], &row["verb"], &row["at"]),
            (
                &json!("human"),
                &json!(request.verb()),
                &json!(1_798_700_000)
            )
        );
        before = after;
    }
}

#[test]
fn a_change_tells_what_was_before_and_why() {
    let mut test = Test::with_task();
    let seq = test.last_change();
    test.done(set(
        "T0001",
        json!({ "version": 1, "title": "New", "estimate_h": 4, "why": "larger" }),
    ));
    let changes = test
        .store
        .reader()
        .unwrap()
        .changes(Some("T0001"), Some("human"), seq)
        .unwrap();
    let row = &changes["changes"][0];
    assert_eq!(
        (&row["item"], &row["reason"]),
        (&json!("T0001"), &json!("larger"))
    );
    let of = |table: &str| {
        row["fields"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["table"] == table)
            .unwrap()
            .clone()
    };
    assert_eq!(
        of("item"),
        json!({ "table": "item", "key": { "id": "T0001" }, "before": { "title": "Threads" }, "after": { "title": "New" } })
    );
    assert_eq!(
        of("task"),
        json!({ "table": "task", "key": { "item": "T0001" }, "before": { "estimate_h": null }, "after": { "estimate_h": 4.0 } })
    );
}

#[test]
fn the_history_of_a_task_has_that_of_its_steps_and_no_other() {
    let mut test = Test::with_task();
    test.done(new_task());
    let seq = test.last_change();
    test.done(set("T0001.1", json!({ "version": 1, "title": "x" })));
    test.done(set("T0002", json!({ "version": 1, "title": "x" })));
    let items = |id: &str| -> Vec<Value> {
        let found = test
            .store
            .reader()
            .unwrap()
            .changes(Some(id), None, seq)
            .unwrap();
        found["changes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["item"].clone())
            .collect()
    };
    assert_eq!(items("T0001"), ["T0001.1"]);
    assert_eq!(items("T0001.1"), ["T0001.1"]);
    assert_eq!(items("T0001.2"), Vec::<Value>::new());
    assert_eq!(items("T000"), Vec::<Value>::new());
}

#[test]
fn a_refused_request_changes_nothing() {
    let mut test = Test::with_task();
    test.done(write("Result", None, "a"));
    let before = (test.tables(), test.last_change());
    let task = |fields: Value| Request::NewTask(from(fields));
    let cases = [
        (
            task(json!({ "title": " " })),
            Code::BadRequest,
            "title is empty.",
        ),
        (
            task(json!({ "title": "a", "parent": "T0009" })),
            Code::NotFound,
            "There is no T0009.",
        ),
        (
            task(
                json!({ "title": "a", "steps": [{ "key": "code", "title": "a" }, { "key": "code", "title": "b" }] }),
            ),
            Code::BadRequest,
            "Two steps are called code.",
        ),
        (
            Request::NewUser(NewUser {
                role: "cook".into(),
            }),
            Code::NotFound,
            "There is no role cook.",
        ),
        (
            set("T0009", json!({ "version": 1, "title": "a" })),
            Code::NotFound,
            "There is no T0009.",
        ),
        (
            set("T0001", json!({ "version": 1 })),
            Code::BadRequest,
            "No field is named.",
        ),
        (
            set("T0001", json!({ "version": 1, "title": null })),
            Code::BadRequest,
            "title is a text which is not empty, not null.",
        ),
        (
            set("T0001", json!({ "version": 1, "priority": "urgent" })),
            Code::BadRequest,
            "priority is one of high, medium, low, or null, not \"urgent\".",
        ),
        (
            set("T0001", json!({ "version": 1, "estimate_h": -1 })),
            Code::BadRequest,
            "estimate_h is hours, 0 or more, or null, not -1.",
        ),
        (
            set("T0001", json!({ "version": 1, "small": 1 })),
            Code::BadRequest,
            "small is true or false, not 1.",
        ),
        (
            set("T0001.1", json!({ "version": 1, "estimate_h": 1 })),
            Code::BadRequest,
            "estimate_h of T0001.1 cannot be set here. These can: title, short.",
        ),
        (
            set("T0001", json!({ "title": "a" })),
            Code::VersionMissing,
            "T0001 has version 1: read it, then give the version which you read.",
        ),
        (
            set("T0001", json!({ "version": 2, "title": "a" })),
            Code::BadRequest,
            "T0001 has version 1, there is no 2 yet.",
        ),
        (
            write("Result", None, "b"),
            Code::VersionMissing,
            "Result of T0001 exists (version 1): read it, then give version 1, or add to its end.",
        ),
        (
            write("Other", Some(3), "b"),
            Code::BadRequest,
            "T0001 has no text Other yet, and so no version 3: leave the version out.",
        ),
        (append("Result", ""), Code::BadRequest, "text is empty."),
        (log("\n"), Code::BadRequest, "text is empty."),
        (
            Request::RemoveLink {
                item: "T0001".into(),
                link: from(json!({ "kind": "file", "target": "a" })),
            },
            Code::NotFound,
            "T0001 has no link file a.",
        ),
    ];
    for (request, code, message) in cases {
        let refused = test.change(&request).unwrap_err();
        assert_eq!(
            (refused.error, refused.message.as_str()),
            (code, message),
            "{request:?}"
        );
        assert_eq!((test.tables(), test.last_change()), before, "{request:?}");
    }
    // The state is not a field like others: it has rules.
    let refused = test
        .change(&set("T0001", json!({ "version": 1, "state": "done" })))
        .unwrap_err();
    assert!(
        refused
            .message
            .starts_with("state of T0001 cannot be set here."),
        "{refused}"
    );
}

#[test]
fn only_a_known_user_with_an_open_run_changes() {
    let mut test = Test::with_task();
    let before = test.last_change();
    let cases = [
        (None, "nobody", "No user nobody."),
        (
            Some("R0001"),
            "human",
            "The run R0001 of human is not open; ask the PM.",
        ),
    ];
    for (run, user, message) in cases {
        let who = Actor {
            user: user.into(),
            run: run.map(str::to_owned),
        };
        let refused = test.store.change(&who, None, &log("a")).unwrap_err();
        assert_eq!(
            (refused.error, refused.message.as_str()),
            (Code::NoUser, message)
        );
    }
    assert_eq!(test.last_change(), before);
}

#[test]
fn a_request_sent_twice_is_done_once() {
    let mut test = Test::new();
    for (n, request) in every_request().into_iter().enumerate() {
        let key = format!("key-{n}");
        let first = test.store.change(&human(), Some(&key), &request).unwrap();
        let after = (test.tables(), test.last_change());
        assert_eq!(
            test.store.change(&human(), Some(&key), &request).unwrap(),
            first,
            "{request:?}"
        );
        assert_eq!((test.tables(), test.last_change()), after, "{request:?}");
    }
}

#[test]
fn a_key_is_for_one_request_of_one_user_and_for_a_day() {
    let mut test = Test::with_task();
    let mut send = |who: Actor, text: &str, later: i64| {
        test.now.fetch_add(later, Ordering::SeqCst);
        test.store.change(&who, Some("k"), &log(text))
    };
    let first = send(human(), "a", 0).unwrap();
    for (who, text) in [(human(), "b"), (server(), "a")] {
        let refused = send(who, text, 0).unwrap_err();
        assert_eq!(
            (refused.error, refused.message.as_str()),
            (
                Code::BadRequest,
                "The Idempotency-Key k was used for another request (log): take a new one."
            )
        );
    }
    assert_eq!(send(human(), "a", 24 * 3600 - 1).unwrap(), first);
    assert_ne!(send(human(), "a", 1).unwrap(), first);
}

#[test]
fn a_refusal_is_not_kept_for_its_key() {
    let mut test = Test::new();
    assert_eq!(
        test.store
            .change(&human(), Some("k"), &log("a"))
            .unwrap_err()
            .error,
        Code::NotFound
    );
    test.done(new_task());
    assert!(test.store.change(&human(), Some("k"), &log("a")).is_ok());
}

#[test]
fn a_field_conflicts_only_with_itself() {
    let mut test = Test::with_task();
    assert_eq!(
        test.done(set(
            "T0001",
            json!({ "version": 1, "title": "A", "size": "M" })
        ))
        .version,
        Some(2)
    );
    // Read at version 1 as well: another field is free, the same is not.
    assert_eq!(
        test.done(set("T0001", json!({ "version": 1, "priority": "low" })))
            .version,
        Some(3)
    );
    for (field, value, now) in [("title", "B", json!("A")), ("size", "L", json!("M"))] {
        let refused = test
            .change(&set("T0001", json!({ "version": 1, field: value })))
            .unwrap_err();
        assert_eq!(refused.error, Code::VersionConflict);
        assert!(
            refused
                .message
                .starts_with(&format!("{field} of T0001 was changed by human at ")),
            "{refused}"
        );
        assert!(
            refused.message.ends_with(" (version 3, yours 1)."),
            "{refused}"
        );
        assert_eq!(refused.current, Some(json!({ "version": 3, field: now })));
    }
    // One in conflict stops the others of the same request.
    assert!(
        test.change(&set(
            "T0001",
            json!({ "version": 1, "branch": "b", "title": "B" })
        ))
        .is_err()
    );
    assert_eq!(test.item("T0001", &[])["branch"], Value::Null);
    // Its log and its texts are no fields.
    test.done(log("a"));
    test.done(write("Result", None, "a"));
    assert_eq!(test.item("T0001", &[])["version"], 3);
}

#[test]
fn what_is_so_already_is_no_change() {
    let mut test = Test::with_task();
    test.done(set("T0001", json!({ "version": 1, "estimate_h": 4 })));
    test.done(write("Result", None, "a"));
    let before = (test.tables(), test.last_change());
    assert_eq!(
        test.done(set(
            "T0001",
            json!({ "version": 2, "estimate_h": 4, "title": "Threads" })
        ))
        .change,
        None
    );
    assert_eq!(
        test.done(write("Result", Some(1), "a")),
        Answer {
            id: "T0001".into(),
            version: Some(1),
            number: None,
            change: None
        }
    );
    assert_eq!((test.tables(), test.last_change()), before);
}

#[test]
fn a_text_is_changed_with_its_version_and_added_to_without() {
    let mut test = Test::with_task();
    assert_eq!(test.done(write("Result", None, "")).version, Some(1));
    assert_eq!(
        test.done(write("Result", None, "one")).version,
        Some(2),
        "still empty: no version is needed"
    );
    assert_eq!(test.done(append("Result", "two\n")).version, Some(3));
    assert_eq!(test.done(append("Result", "three")).version, Some(4));
    let refused = test.change(&write("Result", Some(2), "x")).unwrap_err();
    assert_eq!(refused.error, Code::VersionConflict);
    assert!(
        refused
            .message
            .starts_with("Result of T0001 was changed by human at "),
        "{refused}"
    );
    assert_eq!(
        refused.current,
        Some(json!({ "version": 4, "text": "one\ntwo\nthree" }))
    );
    // Another text of the same task has a version of its own.
    assert_eq!(
        test.done(write("Brief", Some(1), "Do it well.")).version,
        Some(2)
    );
    let sections = test.item("T0001", &["sections"])["sections"].clone();
    let names: Vec<_> = sections
        .as_array()
        .unwrap()
        .iter()
        .map(|s| (s["name"].clone(), s["version"].clone()))
        .collect();
    assert_eq!(
        names,
        [(json!("Brief"), json!(2)), (json!("Result"), json!(4))]
    );
}

#[test]
fn users_get_their_letters_and_signs() {
    let mut test = Test::new();
    test.done(Request::NewRole(from(
        json!({ "name": "java-engineer", "label": "Java 工程师", "short": "java" }),
    )));
    test.done(Request::NewRole(from(
        json!({ "name": "process-coach", "label": "流程教练", "short": "coach", "single": true }),
    )));
    let ids: Vec<_> = (0..27)
        .map(|_| {
            test.done(Request::NewUser(NewUser {
                role: "java-engineer".into(),
            }))
            .id
        })
        .collect();
    assert_eq!(
        (ids[0].as_str(), ids[25].as_str(), ids[26].as_str()),
        ("java-a", "java-z", "java-aa")
    );
    let users = test
        .store
        .reader()
        .unwrap()
        .users(Some("java-engineer"))
        .unwrap();
    assert_eq!(
        (&users["users"][0]["name"], &users["users"][22]["name"]),
        (&json!("Java 工程师甲"), &json!("Java 工程师甲2"))
    );

    let coach = Request::NewUser(NewUser {
        role: "process-coach".into(),
    });
    assert_eq!(test.done(coach.clone()).id, "coach");
    assert_eq!(
        test.change(&coach).unwrap_err().message,
        "The role process-coach has one worker only, coach."
    );
    for (name, label, short) in [
        ("java-engineer", "x", "x"),
        ("x", "流程教练", "x"),
        ("x", "x", "java"),
        ("x", "x", "J-1"),
    ] {
        let role = Request::NewRole(from(
            json!({ "name": name, "label": label, "short": short }),
        ));
        assert_eq!(
            test.change(&role).unwrap_err().error,
            Code::BadRequest,
            "{role:?}"
        );
    }
    test.tables();
}

#[test]
fn tasks_and_steps_have_numbers_and_places() {
    let mut test = Test::with_task();
    test.done(Request::NewTask(from(
        json!({ "title": "Slice", "parent": "T0001.2" }),
    )));
    test.done(new_task());
    let task = test.item(
        "T0001",
        &[
            "steps", "sections", "log", "comments", "links", "reviews", "changes",
        ],
    );
    assert_eq!(
        (
            &task["state"],
            &task["position"],
            &task["small"],
            &task["version"]
        ),
        (&json!("todo"), &json!(1), &json!(0), &json!(1))
    );
    assert_eq!(task["sections"][0]["text"], "Do it.");
    let steps: Vec<_> = task["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| (s["id"].clone(), s["key"].clone(), s["round"].clone()))
        .collect();
    assert_eq!(
        steps,
        [
            (json!("T0001.1"), json!("design"), json!(1)),
            (json!("T0001.2"), json!("code"), json!(1))
        ]
    );
    assert_eq!(
        (
            &test.item("T0002", &[])["parent"],
            &test.item("T0003", &[])["position"]
        ),
        (&json!("T0001.2"), &json!(2))
    );
    let refused = test
        .store
        .reader()
        .unwrap()
        .item("T0001", &["cost"])
        .unwrap_err();
    assert!(
        refused.message.starts_with("with=cost is not known."),
        "{refused}"
    );
}

#[test]
fn a_long_list_comes_in_parts() {
    let mut test = Test::new();
    for n in 1..=201 {
        test.done(Request::NewTask(from(
            json!({ "title": if n % 2 == 0 { format!("Even {n}") } else { format!("Odd {n}") } }),
        )));
    }
    let reader = test.store.reader().unwrap();
    let ids = |found: &Value| {
        found["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["id"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    let first = reader.items(&ItemFilter::default()).unwrap();
    assert_eq!((ids(&first).len(), &first["next"]), (200, &json!("T0200")));
    let rest = reader
        .items(&ItemFilter {
            after: Some("T0200".into()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(
        (ids(&rest), &rest["next"]),
        (vec!["T0201".to_owned()], &Value::Null)
    );
    let even = reader
        .items(&ItemFilter {
            q: Some("even 20".into()),
            kind: Some("task".into()),
            state: Some("todo".into()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(ids(&even), ["T0020", "T0200"]);
    let none = reader
        .items(&ItemFilter {
            state: Some("done".into()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(ids(&none), Vec::<String>::new());
    let changes = reader.changes(None, None, 0).unwrap();
    assert_eq!(
        (
            changes["changes"].as_array().unwrap().len(),
            &changes["next"]
        ),
        (200, &json!(200))
    );
}

#[test]
fn many_at_once_lose_nothing() {
    let test = Test::with_task();
    let path = test.path.clone();
    let store = Arc::new(Mutex::new(test.store));
    // One more process with the same file, beside those which share a connection.
    let other = Arc::new(Mutex::new(Store::open(&path).unwrap()));
    let threads: Vec<_> = (0..8)
        .map(|t| {
            let store = if t % 2 == 0 {
                store.clone()
            } else {
                other.clone()
            };
            std::thread::spawn(move || {
                for n in 0..20 {
                    store
                        .lock()
                        .unwrap()
                        .change(&human(), None, &append("Result", &format!("{t}/{n}")))
                        .unwrap();
                    store
                        .lock()
                        .unwrap()
                        .change(&human(), None, &log(&format!("{t}/{n}")))
                        .unwrap();
                }
            })
        })
        .collect();
    let reader = pm_core::Reader::open(&path).unwrap();
    while !threads.iter().all(|t| t.is_finished()) {
        // What is read is of one moment: a text and its version belong together.
        let sections = reader.item("T0001", &["sections"]).unwrap()["sections"].clone();
        if let Some(result) = sections.get(1) {
            assert_eq!(
                result["text"].as_str().unwrap().lines().count() as i64,
                result["version"].as_i64().unwrap()
            );
        }
    }
    threads.into_iter().for_each(|t| t.join().unwrap());
    let mut expected: Vec<_> = (0..8)
        .flat_map(|t| (0..20).map(move |n| format!("{t}/{n}")))
        .collect();
    expected.sort();
    let task = reader.item("T0001", &["sections", "log"]).unwrap();
    let mut lines: Vec<_> = task["sections"][1]["text"]
        .as_str()
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    let mut logged: Vec<_> = task["log"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["text"].as_str().unwrap().to_owned())
        .collect();
    lines.sort();
    logged.sort();
    assert_eq!((&lines, &logged), (&expected, &expected));
    assert_eq!(
        dump(reader.connection()).unwrap(),
        dump(&replay(reader.connection()).unwrap()).unwrap()
    );
}

#[test]
fn a_reader_cannot_write() {
    let test = Test::new();
    let refused = test
        .store
        .reader()
        .unwrap()
        .connection()
        .execute("DELETE FROM user", [])
        .unwrap_err()
        .to_string();
    assert!(refused.contains("readonly"), "{refused}");
}

#[test]
fn the_list_of_tables_is_that_of_the_database() {
    let test = Test::new();
    let reader = test.store.reader().unwrap();
    let mut statement = reader.connection().prepare("SELECT name FROM sqlite_schema WHERE type = 'table' AND name <> 'change' ORDER BY name").unwrap();
    let names: Vec<String> = statement
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let mut listed: Vec<_> = TABLES.iter().map(|t| t.name.to_owned()).collect();
    listed.sort();
    assert_eq!(names, listed);
    for table in &TABLES {
        let mut statement = reader
            .connection()
            .prepare("SELECT name FROM pragma_table_info(?1) WHERE pk > 0 ORDER BY pk")
            .unwrap();
        let key: Vec<String> = statement
            .query_map([table.name], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(key, table.key, "{}", table.name);
        if let Some(item) = table.item {
            assert!(
                reader
                    .connection()
                    .prepare(&format!("SELECT \"{item}\" FROM {}", table.name))
                    .is_ok(),
                "{}",
                table.name
            );
        }
    }
}

#[test]
fn opened_again_it_is_the_same() {
    let mut test = Test::with_task();
    test.done(log("a"));
    let before = (test.tables(), test.last_change());
    let again = Store::open(&test.path).unwrap();
    let reader = again.reader().unwrap();
    assert_eq!(
        (
            dump(reader.connection()).unwrap(),
            reader.last_change().unwrap()
        ),
        before
    );
}
