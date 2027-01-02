//! Every change has its history, is done once and loses nothing (DESIGN.md, 3.3, 7.4 and 12).

mod support;

use pm_api::chat::*;
use pm_api::*;
use pm_core::{ItemFilter, Store, TABLES, dump, replay};
use serde_json::{Value, json};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use support::*;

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
        text: text.into(),
    }
}

fn human() -> Actor {
    Actor {
        user: "human".into(),
        run: None,
    }
}

/// Each kind of request by somebody who may send it, each of which changes something after those before it.
fn every_request() -> Vec<(&'static str, Request)> {
    let link = |label: &str| Request::AddLink {
        item: "T0001".into(),
        link: from(json!({ "kind": "page", "target": "p. 31", "label": label })),
    };
    let depend = |kind| Request::AddDepend {
        item: "T0002".into(),
        on: "T0001".into(),
        kind,
    };
    let all = vec![
        ("server", Request::LoadRoles { text: ROLES.into(), agents: None }),
        (
            "server",
            Request::LoadEpics {
                text: "[[epic]]\nid = \"mf\"\nlabel = \"Micro Focus\"\n".into(),
            },
        ),
        ("server", load_people()),
        (
            "human",
            Request::SetPerson {
                person: "java-b".into(),
                set: from(json!({ "name": "叶青", "good_at": ["mf"] })),
                why: "a name".into(),
            },
        ),
        (
            "server",
            Request::LoadTemplate {
                text: TEMPLATE.into(),
            },
        ),
        ("server", Request::LoadTemplate { text: DOCS.into() }),
        ("server", Request::LoadTemplate { text: OPS.into() }),
        (
            "server",
            Request::LoadTemplate {
                text: SPRINT.into(),
            },
        ),
        (
            "server",
            Request::LoadTemplate {
                text: DELIVERY.into(),
            },
        ),
        (
            "server",
            Request::LoadWorkflow {
                text: WORKFLOW.into(),
            },
        ),
        (
            "server",
            Request::LoadSurfaces {
                text: "surface\tpaths\tconsumers\ngrammar.cobol\tcrates/a\tparser\n".into(),
            },
        ),
        ("server", Request::LoadTemplate { text: PLAIN.into() }),
        (
            "human",
            Request::LoadTemplate {
                text: PLAIN.replace("50", "60"),
            },
        ),
        (
            "server",
            Request::LoadWords {
                text: "secret plan".into(),
            },
        ),
        (
            "human",
            Request::SetMode {
                mode: Mode::Service,
            },
        ),
        ("pm", Request::Hello { take_over: false, session: None }),
        // The chat of the board (16.10): every verb once, with the keys it gives.
        (
            "server",
            Request::ChatHook {
                hook: pm_api::ChatHook {
                    at: None,
                    tool_use_id: Some("toolu-inventory".into()),
                    agent_id: None,
                    session_id: Some("sess1234".into()),
                    to: Some("nobody".into()),
                    message: "mirror".into(),
                },
            },
        ),
        (
            "pm",
            Request::ChatMove {
                r#move: MoveMessage { key: "m1".into(), channel: "sprint:2026-12-31".into() },
            },
        ),
        (
            "human",
            Request::ChatMessage {
                post: PostMessage {
                    channel: Some("sprint:2026-12-31".into()),
                    to: None,
                    thread: None,
                    text: "hi @java-a".into(),
                    ask: None,
                },
            },
        ),
        (
            "human",
            Request::ChatRead {
                read: ReadChat { channel: Some("sprint:2026-12-31".into()), up_to_chat: Some(2), ..Default::default() },
            },
        ),
        (
            "human",
            Request::ChatEdit {
                edit: EditMessage { key: "m2".into(), text: "hi @java-b".into(), version: 1 },
            },
        ),
        (
            "human",
            Request::ChatMessage {
                post: PostMessage {
                    channel: Some("sprint:2026-12-31".into()),
                    to: None,
                    thread: None,
                    text: "need @Java 工程师".into(),
                    ask: None,
                },
            },
        ),
        (
            "pm",
            Request::ChatGive {
                give: GiveMention { key: "m3".into(), to: "java-b".into() },
            },
        ),
        (
            "human",
            Request::ChatMessage {
                post: PostMessage {
                    channel: Some("sprint:2026-12-31".into()),
                    to: None,
                    thread: None,
                    text: "choose?".into(),
                    ask: Some(ChatAsk { options: Some(vec!["yes".into(), "no".into()]), recommend: None }),
                },
            },
        ),
        (
            "human",
            Request::ChatDecide {
                decide: DecideMessage { key: "m4".into(), option: Some(0), words: None },
            },
        ),
        (
            "human",
            Request::ChatWithdraw {
                withdraw: WithdrawMessage { key: "m2".into(), version: 2 },
            },
        ),
        (
            "pm",
            Request::ChatSettings {
                settings: ChatSettings { channel: "sprint:2026-12-31".into(), thread_only: Some(Some(false)), slow_seconds: None },
            },
        ),
        (
            "pm",
            Request::ChatDelivery {
                delivery: DeliveryAct { act: "claim".into(), user: Some("java-b".into()), keys: None, how: None, why: None },
            },
        ),
        ("pm", Request::NewRun { user: "wbs".into() }),
        ("pm", add_person("java-x", "java-engineer")),
        (
            "human",
            Request::RetirePerson {
                person: "java-a".into(),
                version: None,
                why: "enough".into(),
            },
        ),
        (
            "pm",
            Request::ActivatePerson {
                person: "java-a".into(),
                version: None,
                why: "back".into(),
            },
        ),
        ("pm", issue(json!({ "short": "线程", "brief": "Do it." }))),
        (
            "human",
            issue(json!({ "title": "Slice 1", "parent": "T0001-2", "small": true })),
        ),
        (
            "wbs",
            set(
                "T0001",
                json!({ "version": 1, "title": "Threads, XML", "priority": "high", "size": "M", "estimate_h": 4, "why": "larger" }),
            ),
        ),
        (
            "pm",
            set(
                "T0001",
                json!({ "version": 2, "estimate_h": 4.5, "branch": "t0001", "short": null }),
            ),
        ),
        (
            "pm",
            set("T0001-1", json!({ "version": 1, "title": "Research" })),
        ),
        ("pm", set("T0002", json!({ "version": 1, "parent": null }))),
        ("pm", depend(DependKind::Order)),
        ("pm", depend(DependKind::Finish)),
        (
            "pm",
            Request::RemoveDepend {
                item: "T0002".into(),
                on: "T0001".into(),
            },
        ),
        ("pm", claim("T0001", "crates/a/**")),
        ("pm", claim("T0001", "crates/b/**")),
        (
            "pm",
            Request::RemoveClaim {
                item: "T0001".into(),
                pattern: "crates/b/**".into(),
            },
        ),
        ("pm", dispatch("T0001-1")),
        (
            "server",
            Request::LinkRun {
                run: "R0003".into(),
                agent: "a5cee3df765e500a6".into(),
            },
        ),
        ("study-a", start("T0001-1")),
        ("study-a", append("Result", "a")),
        ("study-a", write("Result", Some(1), "b \u{1F600} 表")),
        ("study-a", log("T0001", "begun")),
        (
            "study-a",
            Request::Comment {
                item: "T0002".into(),
                text: "why?".into(),
            },
        ),
        ("study-a", link("first")),
        ("study-a", link("the fix")),
        (
            "study-a",
            Request::RemoveLink {
                item: "T0001".into(),
                link: from(json!({ "kind": "page", "target": "p. 31" })),
            },
        ),
        (
            "study-a",
            Request::Stop {
                task: "T0001-1".into(),
            },
        ),
        (
            "study-a",
            Request::Block {
                task: "T0001-1".into(),
                why: "no manual".into(),
            },
        ),
        (
            "pm",
            Request::NewRun {
                user: "study-a".into(),
            },
        ),
        ("study-a", start("T0001-1")),
        ("study-a", submit("T0001-1")),
        ("pm", dispatch("T0001-1")),
        ("check-a", start("T0001-1")),
        ("check-a", give_back("T0001-1", None)),
        (
            "pm",
            Request::Cause {
                task: "T0001-1".into(),
                text: "not read to the end".into(),
            },
        ),
        (
            "pm",
            Request::Withdraw {
                task: "T0001-1".into(),
                user: None,
                why: Some("another is better".into()),
            },
        ),
        ("pm", dispatch("T0001-1")),
        ("study-a", start("T0001-1")),
        ("study-a", submit("T0001-1")),
        ("pm", dispatch("T0001-1")),
        ("check-a", pass("T0001-1")),
        (
            "human",
            Request::Skip {
                task: "T0001-2".into(),
                why: "known already".into(),
            },
        ),
        (
            "pm",
            Request::Reopen {
                task: "T0001-1".into(),
                why: "a".into(),
            },
        ),
        (
            "pm",
            Request::Waive {
                item: "T0001".into(),
                rule: Code::ClaimMissing,
                why: "only docs".into(),
            },
        ),
        (
            "pm",
            state("T0001", IssueState::Blocked, Some("waits for the user")),
        ),
        (
            "human",
            state("T0001", IssueState::Dropped, Some("not wanted")),
        ),
        // Planning: another issue goes through, so that a delivery has something.
        ("human", issue(json!({ "title": "Small" }))),
        (
            "pm",
            Request::SetMark {
                item: "T0003".into(),
                mark: from(json!({ "c": 6, "m": 2, "r": 6, "g": 0, "u": 6, "ground": "p. 31" })),
            },
        ),
        (
            "pm",
            Request::SetFirst {
                item: "T0003".into(),
                words: Some("this first".into()),
                told: Some("this first".into()),
                told_from: None,
            },
        ),
        (
            "pm",
            Request::SetGoal {
                sprint: "2026-12-31".into(),
                goal: "All ways the same".into(),
                told: None,
                told_from: None,
                version: None,
            },
        ),
        (
            "pm",
            Request::ChooseIssue {
                sprint: "2026-12-31".into(),
                issue: "T0002".into(),
                why: None,
                version: None,
            },
        ),
        (
            "pm",
            Request::ChooseIssue {
                sprint: "2026-12-31".into(),
                issue: "T0003".into(),
                why: None,
                version: None,
            },
        ),
        (
            "pm",
            Request::UnchooseIssue {
                sprint: "2026-12-31".into(),
                issue: "T0002".into(),
                why: None,
                version: None,
            },
        ),
        ("server", Request::Clock {}),
        ("pm", state("T0003", IssueState::Doing, None)),
        (
            "human",
            Request::Skip {
                task: "T0003-1".into(),
                why: "a".into(),
            },
        ),
        (
            "human",
            Request::Skip {
                task: "T0003-2".into(),
                why: "a".into(),
            },
        ),
        (
            "human",
            Request::Skip {
                task: "T0003-3".into(),
                why: "a".into(),
            },
        ),
        (
            "human",
            Request::Skip {
                task: "T0003-4".into(),
                why: "a".into(),
            },
        ),
        ("pm", state("T0003", IssueState::MergeQueue, None)),
        (
            "pm",
            Request::Join {
                issue: "T0003".into(),
                commit: "abc".into(),
            },
        ),
        (
            "pm",
            Request::OpenDelivery {
                open: OpenDelivery::default(),
            },
        ),
        (
            "pm",
            Request::TakeOutOfDelivery {
                delivery: "B001".into(),
                issue: "T0003".into(),
                taken: TakenOut {
                    red: "r".into(),
                    cause: "c".into(),
                    repeat: "x".into(),
                },
            },
        ),
        (
            "pm",
            Request::Join {
                issue: "T0003".into(),
                commit: "abe".into(),
            },
        ),
        (
            "pm",
            Request::AddToDelivery {
                delivery: "B001".into(),
                issue: "T0003".into(),
            },
        ),
        (
            "pm",
            Request::GiveUpDelivery {
                delivery: "B001".into(),
                why: "the machine is gone".into(),
            },
        ),
        (
            "pm",
            Request::OpenDelivery {
                open: OpenDelivery::default(),
            },
        ),
        (
            "human",
            Request::Skip {
                task: "B002-1".into(),
                why: "a".into(),
            },
        ),
        (
            "human",
            Request::Skip {
                task: "B002-2".into(),
                why: "a".into(),
            },
        ),
        (
            "human",
            Request::Skip {
                task: "B002-3".into(),
                why: "a".into(),
            },
        ),
        (
            "human",
            Request::Skip {
                task: "B002-4".into(),
                why: "a".into(),
            },
        ),
        (
            "pm",
            Request::PushDelivery {
                delivery: "B002".into(),
                commit: "def".into(),
                confirm: vec!["docs-read".into(), "precheck-clean".into()],
            },
        ),
        (
            "pm",
            Request::CancelSprint {
                sprint: "2026-12-31".into(),
                why: "a holiday".into(),
                told: Some("no work today".into()),
                told_from: None,
            },
        ),
        (
            "human",
            Request::SetReached {
                sprint: "2026-12-31".into(),
                reached: true,
                why: None,
            },
        ),
        (
            "pm",
            Request::Machine {
                act: MachineAct::Hold,
                machine: Some("i-1".into()),
                delivery: Some("b307".into()),
                size: None,
                problem: Some(1),
                why: None,
            },
        ),
        ("pm", issue(json!({ "title": "Of the board" }))),
        (
            "pm",
            Request::SetFlag {
                item: "T0004".into(),
                set: from(json!({ "why": "a", "for": "pm" })),
            },
        ),
        (
            "human",
            Request::TakeFlag {
                item: "T0004".into(),
                why: None,
            },
        ),
        (
            "pm",
            Request::AddFile {
                item: "T0004".into(),
                file: a_file("a.log"),
            },
        ),
        (
            "server",
            Request::AddReport {
                file: NewFile {
                    kind: FileKind::Report,
                    ..a_file("report.md")
                },
                heard: heard("a1", 1),
                run: None,
            },
        ),
        (
            "pm",
            Request::MoveFile {
                file: 1,
                item: "T0004-2".into(),
            },
        ),
        ("pm", Request::WithdrawFile { file: 2 }),
        (
            "human",
            Request::Move {
                task: "T0004-1".into(),
                by: from(json!({ "transition": "leave_out", "why": "a" })),
            },
        ),
        (
            "human",
            Request::ChooseIssue {
                sprint: "2027-01-01".into(),
                issue: "T0004".into(),
                why: None,
                version: None,
            },
        ),
        (
            "human",
            Request::StartSprint {
                sprint: "2027-01-01".into(),
                version: None,
            },
        ),
        (
            "human",
            Request::EndSprint {
                sprint: "2027-01-01".into(),
                reached: false,
                why: Some("a".into()),
                version: None,
            },
        ),
    ];
    // A new kind of request fails here until it stands above.
    let missing: Vec<_> = Request::VERBS
        .iter()
        .filter(|v| !all.iter().any(|(_, r)| r.verb() == **v))
        .collect();
    assert!(missing.is_empty(), "missing in the list: {missing:?}");
    all
}

#[test]
fn no_change_is_without_history() {
    let mut test = Test::empty();
    let mut before = test.tables();
    for (user, request) in every_request() {
        let (seq, who) = (test.last_change(), test.actor(user));
        let answer = test
            .send(&who, None, &request)
            .unwrap_or_else(|r| panic!("{user} {request:?}: {r}"));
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
            (&row["user"], &row["run"]),
            (
                &json!(match who.user.as_str() {
                    "pm" => "chief",
                    "wbs" => "planner",
                    user => user,
                }),
                &json!(who.run)
            )
        );
        assert_eq!(
            (&row["verb"], &row["at"]),
            (&json!(request.verb()), &json!(START))
        );
        before = after;
    }
}

/// The zone of the machine is pinned in a child process of its own, so the result is the same
/// whatever zone the host runs with (DESIGN.md, 12.1).
#[test]
fn the_machine_zone_is_not_used() {
    let done = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "no_change_is_without_history", "--test-threads=1"])
        .env("TZ", "America/Los_Angeles")
        .status()
        .unwrap();
    assert!(done.success(), "under TZ=America/Los_Angeles: {done}");
}

#[test]
fn a_change_tells_what_was_before_and_why() {
    let mut test = Test::with_issue();
    let seq = test.last_change();
    test.done(
        "human",
        set(
            "T0001",
            json!({ "version": 2, "title": "New", "estimate_h": 5, "why": "larger" }),
        ),
    );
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
        of("issue"),
        json!({ "table": "issue", "key": { "item": "T0001" }, "before": { "estimate_h": 4.0 }, "after": { "estimate_h": 5.0 } })
    );
}

#[test]
fn the_history_of_an_issue_has_that_of_its_tasks_and_no_other() {
    let mut test = Test::with_issue();
    test.done("human", issue(json!({})));
    let seq = test.last_change();
    test.done(
        "human",
        set("T0001-1", json!({ "version": 1, "title": "x" })),
    );
    test.done("human", set("T0002", json!({ "version": 1, "title": "x" })));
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
    assert_eq!(items("T0001"), ["T0001-1"]);
    assert_eq!(items("T0001-1"), ["T0001-1"]);
    assert_eq!(items("T0001-2"), Vec::<Value>::new());
    assert_eq!(items("T000"), Vec::<Value>::new());
}

#[test]
fn what_is_not_well_formed_changes_nothing() {
    let mut test = Test::with_issue();
    test.done("human", write("Result", None, "a"));
    let link = from(json!({ "kind": "file", "target": "a" }));
    let cases = [
        (
            issue(json!({ "title": " " })),
            Code::BadRequest,
            "title is empty.",
        ),
        (
            issue(json!({ "parent": "T0009" })),
            Code::NotFound,
            "There is no T0009.",
        ),
        (
            issue(json!({ "template": "cooking" })),
            Code::NotFound,
            "There is no template cooking. There are: delivery, docs, plain, software, sprint.",
        ),
        (
            add_person("java-x", "cook"),
            Code::PersonInvalid,
            "There is no role cook.",
        ),
        (
            set("T0009", json!({ "version": 1, "title": "a" })),
            Code::NotFound,
            "There is no T0009.",
        ),
        (
            set("T0001", json!({ "version": 2 })),
            Code::BadRequest,
            "No field is named.",
        ),
        (
            set("T0001", json!({ "version": 2, "title": null })),
            Code::BadRequest,
            "title is a text which is not empty, not null.",
        ),
        (
            set("T0001", json!({ "version": 2, "priority": "urgent" })),
            Code::BadRequest,
            "priority is one of high, medium, low, or null, not \"urgent\".",
        ),
        (
            set("T0001", json!({ "version": 2, "estimate_h": -1 })),
            Code::BadRequest,
            "estimate_h is hours, 0 or more, or null, not -1.",
        ),
        (
            set("T0001", json!({ "version": 2, "small": 1 })),
            Code::BadRequest,
            "small is true or false, not 1.",
        ),
        (
            set("T0001-1", json!({ "version": 1, "estimate_h": 1 })),
            Code::BadRequest,
            "estimate_h of T0001-1 cannot be set here. These can: title, short.",
        ),
        (
            set("T0001", json!({ "version": 3, "title": "a" })),
            Code::BadRequest,
            "T0001 has version 2, there is no 3 yet.",
        ),
        (
            set("T0001", json!({ "version": 2, "parent": "T0009" })),
            Code::NotFound,
            "There is no T0009.",
        ),
        (
            write("Other", Some(3), "b"),
            Code::BadRequest,
            "T0001 has no text Other yet, and so no version 3: leave the version out.",
        ),
        (append("Result", ""), Code::BadRequest, "text is empty."),
        (log("T0001", "\n"), Code::BadRequest, "text is empty."),
        (
            Request::RemoveLink {
                item: "T0001".into(),
                link,
            },
            Code::NotFound,
            "T0001 has no link file a.",
        ),
        (
            Request::RemoveDepend {
                item: "T0001".into(),
                on: "T0002".into(),
            },
            Code::NotFound,
            "T0001 does not wait for T0002.",
        ),
        (
            Request::RemoveClaim {
                item: "T0001".into(),
                pattern: "docs".into(),
            },
            Code::NotFound,
            "T0001 does not claim docs.",
        ),
        (
            claim("T0001", "../secret"),
            Code::BadRequest,
            "A claim is a path within the repository, such as crates/x/**.",
        ),
        (
            claim("T0001-3", "docs"),
            Code::BadRequest,
            "T0001-3 is no issue: an issue claims paths.",
        ),
        (
            dispatch("T0001"),
            Code::BadRequest,
            "T0001 is no task. A task is called T0001-1.",
        ),
        (
            Request::Waive {
                item: "T0001".into(),
                rule: Code::TaskOrder,
                why: "a".into(),
            },
            Code::BadRequest,
            "Nobody is exempted from task_order. These can be: depends_open, estimate_missing, claim_missing, claim_overlap, role_conflict, own_work, cause_missing, check_failed.",
        ),
        (
            Request::Cause {
                task: "T0001-1".into(),
                text: "a".into(),
            },
            Code::BadRequest,
            "T0001-1 study was not returned.",
        ),
        (
            Request::LinkRun {
                run: "R0099".into(),
                agent: "a".into(),
            },
            Code::NotFound,
            "There is no run R0099.",
        ),
        (
            Request::NewRun { user: "pm".into() },
            Code::BadRequest,
            "The PM registers itself: pm hello pm.",
        ),
        (
            add_person("java-x", "pm"),
            Code::PersonInvalid,
            "pm has one member, chief.",
        ),
    ];
    for (request, code, message) in cases {
        let refused = test.refused("human", request.clone());
        assert_eq!(
            (refused.error, refused.message.as_str()),
            (code, message),
            "{request:?}"
        );
    }
    // The state is not a field like others: it has rules.
    let refused = test.refused(
        "human",
        set("T0001", json!({ "version": 2, "state": "done" })),
    );
    assert!(
        refused
            .message
            .starts_with("state of T0001 cannot be set here."),
        "{refused}"
    );
}

#[test]
fn a_request_sent_twice_is_done_once() {
    let mut test = Test::empty();
    for (n, (user, request)) in every_request().into_iter().enumerate() {
        let (key, who) = (format!("key-{n}"), test.actor(user));
        let mut first = test
            .send(&who, Some(&key), &request)
            .unwrap_or_else(|r| panic!("{user} {request:?}: {r}"));
        let after = (test.tables(), test.last_change());
        // A token is told once: the repeated answer says so.
        if first.more.contains_key("token") {
            assert!(first.more["token"].is_string());
            first.more.insert("token".into(), Value::Null);
            first.more.insert("token_state".into(), json!("given once"));
        }
        assert_eq!(
            test.send(&who, Some(&key), &request).unwrap(),
            first,
            "{request:?}"
        );
        assert_eq!((test.tables(), test.last_change()), after, "{request:?}");
    }
}

#[test]
fn a_key_is_for_one_request_of_one_user_and_for_a_day() {
    let mut test = Test::with_issue();
    let pm = test.actor("pm");
    let mut send = |who: &Actor, text: &str, later: i64| {
        test.later(later);
        test.store.change(who, Some("k"), &log("T0001", text), None)
    };
    let first = send(&human(), "a", 0).unwrap();
    for (who, text) in [(human(), "b"), (pm, "a")] {
        let refused = send(&who, text, 0).unwrap_err();
        assert_eq!(
            (refused.error, refused.message.as_str()),
            (
                Code::BadRequest,
                "The Idempotency-Key k was used for another request (log): take a new one."
            )
        );
    }
    assert_eq!(send(&human(), "a", 24 * 3600 - 1).unwrap(), first);
    assert_ne!(send(&human(), "a", 1).unwrap(), first);
}

#[test]
fn a_repeated_request_which_changed_nothing_still_changes_nothing() {
    let mut test = Test::with_issue();
    let same = set("T0001", json!({ "version": 2, "title": "Threads" }));
    let first = test.store.change(&human(), Some("k"), &same, None).unwrap();
    assert_eq!(first.change, None);
    let seq = test.last_change();
    test.done(
        "human",
        set("T0001", json!({ "version": 2, "title": "Other" })),
    );
    assert_eq!(
        test.store.change(&human(), Some("k"), &same, None).unwrap(),
        first
    );
    assert_eq!(test.item("T0001", &[])["title"], "Other");
    test.tables();
    // It is no row of the history that anybody reads.
    let changes = test
        .store
        .reader()
        .unwrap()
        .changes(Some("T0001"), None, seq - 1)
        .unwrap();
    assert_eq!(changes["changes"].as_array().unwrap().len(), 1);
}

#[test]
fn a_long_history_says_that_there_is_more() {
    let mut test = Test::with_issue();
    (0..200).for_each(|n| drop(test.done("human", log("T0001", &n.to_string()))));
    let item = test.item("T0001", &["changes"]);
    let last = item["changes"][199]["seq"].clone();
    assert_eq!(
        (
            item["changes"].as_array().unwrap().len(),
            &item["changes_next"]
        ),
        (200, &last)
    );
    let rest = test
        .store
        .reader()
        .unwrap()
        .changes(Some("T0001"), None, last.as_i64().unwrap())
        .unwrap();
    assert_eq!(
        (rest["changes"].as_array().unwrap().len(), &rest["next"]),
        (3, &Value::Null)
    );
}

#[test]
fn a_refusal_is_not_kept_for_its_key() {
    let mut test = Test::new();
    assert_eq!(
        test.store
            .change(&human(), Some("k"), &log("T0001", "a"), None)
            .unwrap_err()
            .error,
        Code::NotFound
    );
    test.done("human", issue(json!({})));
    assert!(
        test.store
            .change(&human(), Some("k"), &log("T0001", "a"), None)
            .is_ok()
    );
}

#[test]
fn a_field_conflicts_only_with_itself() {
    let mut test = Test::new();
    test.done("human", issue(json!({})));
    assert_eq!(
        test.done(
            "human",
            set("T0001", json!({ "version": 1, "title": "A", "size": "M" }))
        )
        .version,
        Some(2)
    );
    // Read at version 1 as well: another field is free, the same is not.
    assert_eq!(
        test.done(
            "human",
            set("T0001", json!({ "version": 1, "priority": "low" }))
        )
        .version,
        Some(3)
    );
    for (field, value, now) in [("title", "B", json!("A")), ("size", "L", json!("M"))] {
        let refused = test.refused("pm", set("T0001", json!({ "version": 1, field: value })));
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
    test.refused(
        "human",
        set(
            "T0001",
            json!({ "version": 1, "branch": "b", "title": "B" }),
        ),
    );
    // Its log and its texts are no fields.
    test.done("human", log("T0001", "a"));
    test.done("human", write("Result", None, "a"));
    assert_eq!(test.item("T0001", &[])["version"], 3);
}

#[test]
fn what_is_so_already_is_no_change() {
    let mut test = Test::with_issue();
    test.done("human", write("Result", None, "a"));
    let before = (test.tables(), test.last_change());
    let again = [
        set(
            "T0001",
            json!({ "version": 2, "estimate_h": 4, "title": "Threads" }),
        ),
        claim("T0001", "crates/T0001/**"),
        state("T0001", IssueState::Todo, None),
        Request::LoadRoles { text: ROLES.into(), agents: None },
        Request::LoadTemplate {
            text: TEMPLATE.into(),
        },
        write("Result", Some(1), "a"),
    ];
    for request in again {
        assert_eq!(
            test.done("human", request.clone()).change,
            None,
            "{request:?}"
        );
    }
    assert_eq!((test.tables(), test.last_change()), before);
}

#[test]
fn a_text_is_changed_with_its_version_and_added_to_without() {
    let mut test = Test::new();
    test.done("human", issue(json!({ "brief": "Do it." })));
    assert_eq!(
        test.done("human", write("Result", None, "")).version,
        Some(1)
    );
    assert_eq!(
        test.done("human", write("Result", None, "one")).version,
        Some(2),
        "still empty: no version is needed"
    );
    assert_eq!(
        test.done("human", append("Result", "two\n")).version,
        Some(3)
    );
    assert_eq!(
        test.done("human", append("Result", "three")).version,
        Some(4)
    );
    let refused = test.refused("human", write("Result", Some(2), "x"));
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
    // Another text of the same issue has a version of its own.
    assert_eq!(
        test.done("human", write("Brief", Some(1), "Do it well."))
            .version,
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
fn issues_and_tasks_have_numbers_and_places() {
    let mut test = Test::new();
    test.done("human", issue(json!({ "brief": "Do it." })));
    test.done(
        "human",
        issue(json!({ "parent": "T0001-2", "small": true })),
    );
    test.done("human", issue(json!({})));
    let parts = [
        "tasks", "sections", "log", "comments", "links", "reviews", "users", "sessions", "depends",
        "claims", "waivers", "changes",
    ];
    let first = test.item("T0001", &parts);
    assert_eq!(
        (
            &first["state"],
            &first["position"],
            &first["small"],
            &first["version"]
        ),
        (&json!("todo"), &json!(1), &json!(0), &json!(1))
    );
    assert_eq!(
        (&first["sections"][0]["text"], &first["progress"]),
        (&json!("Do it."), &json!(0))
    );
    assert_eq!(
        (test.states("T0001"), test.states("T0002")),
        (
            "todo todo todo todo".into(),
            "skipped todo todo todo".into()
        )
    );
    assert_eq!(
        (
            &test.item("T0002", &[])["parent"],
            &test.item("T0003", &[])["position"]
        ),
        (&json!("T0001-2"), &json!(2))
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
        test.done("human", issue(json!({ "title": if n % 2 == 0 { format!("Even {n}") } else { format!("Odd {n}") } })));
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
    let issues = ItemFilter {
        kind: Some("issue".into()),
        ..Default::default()
    };
    let first = reader.items(&issues).unwrap();
    assert_eq!((ids(&first).len(), &first["next"]), (200, &json!("T0200")));
    let rest = reader
        .items(&ItemFilter {
            after: Some("T0200".into()),
            ..issues.clone()
        })
        .unwrap();
    assert_eq!(
        (ids(&rest), &rest["next"]),
        (vec!["T0201".to_owned()], &Value::Null)
    );
    let even = reader
        .items(&ItemFilter {
            q: Some("even 20".into()),
            state: Some("todo".into()),
            ..issues.clone()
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
    let mut test = Test::new();
    test.done("human", issue(json!({ "brief": "Do it." })));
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
                    let line = format!("{t}/{n}");
                    store
                        .lock()
                        .unwrap()
                        .change(&human(), None, &append("Result", &line), None)
                        .unwrap();
                    store
                        .lock()
                        .unwrap()
                        .change(&human(), None, &log("T0001", &line), None)
                        .unwrap();
                    // The service has one connection which writes. Of two which write without a pause one starves: SQLite asks
                    // again only every 100 ms, and the other one has the lock at once. Held it was for 0.8 s at most at a load of
                    // 30, waited for 8.6 s.
                    std::thread::sleep(std::time::Duration::from_millis(5));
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
    let found = reader.item("T0001", &["sections", "log"]).unwrap();
    let mut lines: Vec<_> = found["sections"][1]["text"]
        .as_str()
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    let mut logged: Vec<_> = found["log"]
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
    let test = Test::empty();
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
    let mut test = Test::with_issue();
    test.done("human", log("T0001", "a"));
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
    assert_eq!(test.now.load(Ordering::SeqCst), START);
}
