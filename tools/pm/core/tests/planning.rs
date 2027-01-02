//! Sprints, deliveries, marks, `wake` and `next` (DESIGN.md, 4.4, 4.5, 6.1, 6.2).

mod support;

use pm_api::*;
use pm_core::{Agents, Spool};
use serde_json::{Value, json};
use std::collections::HashMap;
use support::*;

const HOUR: i64 = 3600;

fn goal(day: &str, goal: &str, told: Option<&str>) -> Request {
    Request::SetGoal {
        sprint: day.into(),
        goal: goal.into(),
        told: told.map(Into::into),
        told_from: None,
        version: None,
    }
}

fn choose(day: &str, issue: &str, why: Option<&str>) -> Request {
    Request::ChooseIssue {
        sprint: day.into(),
        issue: issue.into(),
        why: why.map(Into::into),
        version: None,
    }
}

fn unchoose(day: &str, issue: &str, why: Option<&str>) -> Request {
    Request::UnchooseIssue {
        sprint: day.into(),
        issue: issue.into(),
        why: why.map(Into::into),
        version: None,
    }
}

fn mark(item: &str, [c, m, r, g, u]: [i64; 5]) -> Request {
    Request::SetMark {
        item: item.into(),
        mark: Mark {
            c,
            m,
            r,
            g,
            u,
            ground: "p. 31".into(),
        },
    }
}

fn open(issues: &[&str]) -> Request {
    Request::OpenDelivery {
        open: OpenDelivery {
            issues: issues.iter().map(|t| (*t).into()).collect(),
            hours: None,
        },
    }
}

fn push(id: &str) -> Request {
    Request::PushDelivery {
        delivery: id.into(),
        commit: "def".into(),
        confirm: vec!["docs-read".into(), "precheck-clean".into()],
    }
}

fn take_out(id: &str, issue: &str, red: &str) -> Request {
    let taken = TakenOut {
        red: red.into(),
        cause: "a fraction".into(),
        repeat: "cargo test x".into(),
    };
    Request::TakeOutOfDelivery {
        delivery: id.into(),
        issue: issue.into(),
        taken,
    }
}

/// The hand-over of the integration test.
fn submit_test(id: &str, confirm: &[&str]) -> Request {
    let confirm = confirm.iter().map(|c| (*c).into()).collect();
    Request::Submit {
        logs: vec![],
        task: format!("{id}-3"),
        submit: Submit {
            what: "all green".into(),
            commits: vec![],
            for_user: None,
            confirm,
        },
    }
}

const CONFIRMED: [&str; 4] = [
    "compile-check-rust",
    "compile-check-java",
    "full-test-green",
    "output-read",
];

impl Test {
    /// The clock of the service at a time of a day, `2027-01-01 09:00`.
    fn at(&mut self, time: &str) {
        let connection = self.store.reader().unwrap();
        let at: i64 = connection
            .connection()
            .query_row("SELECT unixepoch(?1, 'utc')", [time], |r| r.get(0))
            .unwrap();
        self.now.store(at, std::sync::atomic::Ordering::SeqCst);
        self.done("server", Request::Clock {});
    }

    fn sprint(&self, day: &str) -> Value {
        self.store.reader().unwrap().sprint(day).unwrap()
    }

    fn figures(&self, day: &str) -> String {
        let f = self.sprint(day)["figures"].clone();
        let names = [
            "chosen",
            "added",
            "done",
            "done_of_chosen",
            "done_not_chosen",
            "back",
            "dropped",
            "completion",
        ];
        names
            .iter()
            .map(|n| format!("{n} {}", f[n]))
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn row(&self, day: &str, issue: &str) -> Value {
        self.sprint(day)["issues"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["issue"] == issue)
            .cloned()
            .unwrap_or(Value::Null)
    }

    fn wake(&self) -> Value {
        let agents = Agents(self.folder.path().join("projects"));
        let spool = Spool(self.folder.path().join("spool"));
        let now = self.now.load(std::sync::atomic::Ordering::SeqCst);
        self.store
            .reader()
            .unwrap()
            .wake(&self.store.seen(), &agents, &spool, &[], now)
            .unwrap()
    }

    /// `KIND item: text`
    fn lines(&self) -> Vec<String> {
        let wake = self.wake();
        let line = |l: &Value| {
            format!(
                "{} {}: {}",
                l["kind"].as_str().unwrap(),
                l["item"].as_str().unwrap(),
                l["text"].as_str().unwrap()
            )
        };
        // The members came a moment ago; what is told of them stands in people.rs.
        let all = wake["lines"].as_array().unwrap().iter();
        all.filter(|l| l["kind"] != "PEOPLE").map(line).collect()
    }

    /// The integration cases of a delivery, passed.
    fn cases(&mut self, id: &str) {
        std::fs::write(self.folder.path().join(format!("ledger/it/{id}.md")), "").unwrap();
        let task = format!("{id}-1");
        self.write(&task, "integration-designer");
        self.review(&task);
        self.write(&format!("{id}-2"), "merge-tester");
    }

    /// The integration test of a delivery, passed, and the docs looked at.
    fn tested(&mut self, id: &str) {
        let task = format!("{id}-3");
        let user = self.done("pm", dispatch(&task)).more["user"]
            .as_str()
            .unwrap()
            .to_owned();
        self.done(&user, start(&task));
        self.done(&user, submit_test(id, &CONFIRMED));
        self.review(&task);
        if self.states(id).ends_with("todo todo") {
            self.write(&format!("{id}-4"), "docs-writer");
        }
    }
}

#[test]
fn a_sprint_goes_from_nine_to_nine() {
    let mut test = Test::new();
    for _ in 0..4 {
        test.add_issue(json!({}));
    }
    // Without a plan no sprint begins.
    test.at("2027-01-01 08:00");
    assert_eq!(test.item("T0001", &[])["sprint"], Value::Null);
    test.done("pm", goal("2027-01-01", "All ways the same", None));
    for issue in ["T0001", "T0002", "T0003"] {
        test.done("pm", choose("2027-01-01", issue, None));
    }
    test.done("pm", goal("2027-01-01", "All ways give the same", None)); // still a plan
    test.done("pm", unchoose("2027-01-01", "T0003", None));
    assert_eq!(
        (
            &test.sprint("2027-01-01")["state"],
            &test.item("T0001", &[])["sprint"]
        ),
        (&json!("planned"), &Value::Null)
    );
    test.write("T0001-1", "task-investigator");
    test.at("2027-01-01 08:59");
    assert_eq!(test.sprint("2027-01-01")["state"], "planned");
    test.at("2027-01-01 09:00");
    assert_eq!(
        (
            &test.sprint("2027-01-01")["state"],
            &test.item("T0001", &[])["sprint"]
        ),
        (&json!("active"), &json!("2027-01-01"))
    );

    // It runs: goal and issues.
    let refused = test.refused("pm", goal("2027-01-01", "Another", None));
    assert_eq!(
        (refused.error, refused.message.as_str()),
        (
            Code::GoalFixed,
            "The goal stands until 09:00. Only the user changes it or cancels the sprint (--told \"…\")."
        )
    );
    test.done("pm", goal("2027-01-01", "Another", Some("do that instead")));
    test.done("human", goal("2027-01-01", "A third", None));
    let refused = test.refused("pm", choose("2027-01-01", "T0003", None));
    assert_eq!(
        (refused.error, refused.message.as_str()),
        (
            Code::SprintScope,
            "Sprint 2027-01-01 runs since 09:00: --why \"…\", or choose it for 2027-01-02."
        )
    );
    test.done(
        "pm",
        choose("2027-01-01", "T0003", Some("the cause of T0001")),
    );
    assert_eq!(
        test.refused("pm", unchoose("2027-01-01", "T0002", None))
            .error,
        Code::SprintScope
    );
    test.done(
        "pm",
        unchoose("2027-01-01", "T0002", Some("waits for the user")),
    );
    // For tomorrow, while it is still in today's.
    test.done("pm", goal("2027-01-02", "Tomorrow", None));
    test.done("pm", choose("2027-01-02", "T0001", None));
    test.done(
        "pm",
        state("T0003", IssueState::Dropped, Some("not needed")),
    );
    assert_eq!(
        test.figures("2027-01-01"),
        "chosen 2, added 1, done 0, done_of_chosen 0, done_not_chosen 0, back 1, dropped 1, completion 0"
    );

    // 09:00: a change of place, not of state.
    let kept = (
        test.item("T0001", &["tasks"])["tasks"].clone(),
        test.team("study-a"),
    );
    test.at("2027-01-02 09:00");
    assert_eq!(
        (
            &test.sprint("2027-01-01")["state"],
            &test.sprint("2027-01-02")["state"]
        ),
        (&json!("closed"), &json!("active"))
    );
    assert_eq!(
        (
            &test.item("T0001", &[])["state"],
            &test.item("T0001", &[])["sprint"]
        ),
        (&json!("doing"), &json!("2027-01-02"))
    );
    assert_eq!(
        (
            test.item("T0001", &["tasks"])["tasks"].clone(),
            test.team("study-a")["task"].clone()
        ),
        (kept.0, kept.1["task"].clone())
    );
    assert_eq!(
        (
            &test.row("2027-01-01", "T0001")["outcome"],
            &test.row("2027-01-02", "T0001")["outcome"]
        ),
        (&json!("back"), &Value::Null)
    );
    assert_eq!(
        test.refused("pm", choose("2027-01-01", "T0004", Some("a")))
            .message,
        "The sprint 2027-01-01 is closed."
    );
    test.tables();
}

#[test]
fn a_sprint_without_a_goal_and_a_service_that_was_away() {
    let mut test = Test::with_issue();
    test.at("2027-01-01 10:00");
    // Planned within its day: it begins at once.
    test.done("pm", goal("2027-01-01", "a", None));
    test.done("pm", choose("2027-01-01", "T0001", None));
    test.at("2027-01-01 10:01");
    assert_eq!(test.sprint("2027-01-01")["state"], "active");
    let last = test.last_change();
    test.at("2027-01-01 10:02");
    assert_eq!(test.last_change(), last, "the clock alone is no change");
    test.done("pm", goal("2027-01-03", "never seen", None));
    test.done("pm", choose("2027-01-03", "T0001", None));
    // Away over three starts.
    test.at("2027-01-04 11:00");
    let states = ["2027-01-01", "2027-01-03", "2027-01-04"]
        .map(|d| test.sprint(d)["state"].as_str().unwrap().to_owned());
    assert_eq!(states, ["closed", "closed", "active"]);
    assert!(
        test.store.reader().unwrap().sprint("2027-01-02").is_err(),
        "no sprint is made up for a day on which nobody was there"
    );
    assert_eq!(
        (
            &test.item("T0001", &[])["sprint"],
            &test.row("2027-01-03", "T0001")["outcome"]
        ),
        (&Value::Null, &json!("back"))
    );
    assert!(
        test.lines()
            .contains(&"GOAL 2027-01-04: the running sprint has no goal: pm sprint goal".into()),
        "{:?}",
        test.lines()
    );
    test.done("pm", goal("2027-01-04", "written late", None));
    assert!(!test.lines().iter().any(|l| l.starts_with("GOAL")));
    for (day, message) in [
        (
            "2027-01-02",
            "2027-01-02 is over; today's sprint is 2027-01-04.",
        ),
        (
            "2027-02-30",
            "2027-02-30 is no day: a sprint is called by the day it starts, such as 2027-01-01.",
        ),
        (
            "B001",
            "B001 is no day: a sprint is called by the day it starts, such as 2027-01-01.",
        ),
    ] {
        assert_eq!(test.refused("pm", goal(day, "a", None)).message, message);
    }
    assert_eq!(
        test.refused("pm", Request::Clock {}).error,
        Code::NotAllowed
    );
}

/// 09:00 has come and nothing was planned: until the first goal is written, the choice is free.
#[test]
fn the_plan_of_a_day_is_made_in_the_day() {
    let mut test = Test::new();
    (0..3).for_each(|_| drop(test.add_issue(json!({}))));
    test.at("2027-01-01 10:00");
    // The issues first, then the goal.
    test.done("pm", choose("2027-01-01", "T0001", None));
    test.at("2027-01-01 10:01");
    test.done("pm", choose("2027-01-01", "T0002", None));
    test.done("pm", choose("2027-01-01", "T0003", None));
    test.done("pm", unchoose("2027-01-01", "T0003", None));
    assert_eq!(
        (
            &test.item("T0002", &[])["sprint"],
            &test.item("T0003", &[])["sprint"]
        ),
        (&json!("2027-01-01"), &Value::Null)
    );
    test.done("pm", goal("2027-01-01", "a", None));
    assert_eq!(
        test.refused("pm", choose("2027-01-01", "T0003", None))
            .error,
        Code::SprintScope
    );
    assert_eq!(
        test.figures("2027-01-01"),
        "chosen 2, added 0, done 0, done_of_chosen 0, done_not_chosen 0, back 0, dropped 0, completion 0"
    );
}

#[test]
fn after_a_sprint_come_its_report_and_the_retrospective() {
    let mut test = Test::with_issue();
    test.at("2027-01-01 09:00");
    test.done("pm", goal("2027-01-01", "a", None));
    test.at("2027-01-01 09:01");
    let reached = Request::SetReached {
        sprint: "2027-01-01".into(),
        reached: true,
        why: None,
    };
    assert_eq!(
        test.refused("pm", reached.clone()).error,
        Code::BadTransition
    );
    test.at("2027-01-02 09:00");
    test.done("pm", reached);
    assert_eq!(test.sprint("2027-01-01")["reached"], 1);
    // An issue of its own, made at the end.
    let closing =
        "SELECT \"from\" FROM issue_link WHERE \"to\" = '2027-01-01' AND kind = 'relates'";
    let id: String = {
        let reader = test.store.reader().unwrap();
        let connection = reader.connection();
        connection.query_row(closing, [], |r| r.get(0)).unwrap()
    };
    let issue = test.item(&id, &[]);
    assert_eq!(
        (&issue["title"], &issue["template"], &issue["state"]),
        (
            &json!("Sprint 01-01 收尾"),
            &json!("sprint"),
            &json!("doing")
        )
    );
    assert_eq!(test.states(&id), "todo todo");
    let (report, retro) = (&*format!("{id}-1"), &*format!("{id}-2"));
    assert_eq!(test.refused("pm", dispatch(retro)).error, Code::TaskOrder);
    // The report is the PM's own, without a dispatch.
    test.later(1200);
    assert_eq!(
        test.lines(),
        [
            "GOAL 2027-01-02: the running sprint has no goal: pm sprint goal".into(),
            format!("REPORT {report}: yours: pm start {report}, then the text and pm submit")
        ]
    );
    test.done("pm", start(report));
    test.done(
        "pm",
        Request::AppendSection {
            item: id.clone(),
            name: "Report".into(),
            text: "reached".into(),
        },
    );
    test.done("pm", submit(report));
    assert!(
        test.lines().contains(&format!(
            "NOBODY {retro}: in work, and its next task has no author; result passed 09:20"
        )),
        "{:?}",
        test.lines()
    );
    assert_eq!(test.done("pm", dispatch(retro)).more["user"], "mentor");
    test.done("coach", start(retro));
    test.done(
        "coach",
        Request::AppendSection {
            item: id.clone(),
            name: "Retrospective".into(),
            text: "two waits".into(),
        },
    );
    test.done("coach", submit(retro));
    assert_eq!(test.states(&id), "done done");
    test.done("pm", state(&id, IssueState::Done, None));
    assert!(
        !test.lines().iter().any(|l| l.contains(&id)),
        "{:?}",
        test.lines()
    );
    assert!(
        test.change("pm", &log("T0001", "the PM still has its session"))
            .is_ok()
    );
}

#[test]
fn only_the_user_cancels_a_sprint() {
    let mut test = Test::with_issue();
    test.at("2027-01-01 09:00");
    test.done("pm", goal("2027-01-01", "a", None));
    test.done("pm", choose("2027-01-01", "T0001", None));
    test.at("2027-01-01 09:01");
    let cancel = |told: Option<&str>| Request::CancelSprint {
        sprint: "2027-01-01".into(),
        why: "a holiday".into(),
        told: told.map(Into::into),
        told_from: None,
    };
    let refused = test.refused("pm", cancel(None));
    assert_eq!(
        (refused.error, refused.message.as_str()),
        (
            Code::NotAllowed,
            "chief (pm) does this only as the user told: --told \"<words of the user>\"."
        )
    );
    test.done("pm", cancel(Some("no work today")));
    let reader = test.store.reader().unwrap();
    let reason = reader
        .changes(Some("2027-01-01"), Some("pm"), test.last_change() - 1)
        .unwrap()["changes"][0]["reason"]
        .clone();
    assert_eq!(reason, "a holiday (told to the PM: no work today)");
    assert_eq!(
        (
            &test.sprint("2027-01-01")["state"],
            &test.item("T0001", &[])["sprint"]
        ),
        (&json!("cancelled"), &Value::Null)
    );
    test.at("2027-01-01 12:00");
    assert_eq!(
        test.sprint("2027-01-01")["state"],
        "cancelled",
        "the day does not begin again"
    );
    test.at("2027-01-02 09:00");
    assert_eq!(test.sprint("2027-01-02")["state"], "active");
}

#[test]
fn a_delivery_from_its_opening_to_its_push() {
    let mut test = Test::new();
    (0..5).for_each(|_| drop(test.add_issue(json!({}))));
    test.at("2027-01-01 09:00");
    test.done("pm", goal("2027-01-01", "a", None));
    test.done("pm", choose("2027-01-01", "T0001", None));
    test.done("pm", choose("2027-01-01", "T0003", None));
    test.at("2027-01-01 09:01");
    let refused = test.refused("pm", open(&[]));
    assert_eq!(
        (refused.error, refused.message.as_str()),
        (
            Code::NotThrough,
            "No issue is through and joined into next, and in no delivery yet."
        )
    );
    test.through("T0001", 2);
    let join = |issue: &str| Request::Join {
        issue: issue.into(),
        commit: "abc".into(),
    };
    assert_eq!(
        test.refused("pm", join("T0001")).message,
        "T0001 is not through: code is todo."
    );
    assert_eq!(
        test.refused("pm", open(&["T0001"])).message,
        "T0001 is not through: code is todo."
    );
    for n in [3, 4] {
        test.write(&format!("T0001-{n}"), "runtime-engineer");
        test.review(&format!("T0001-{n}"));
    }
    assert_eq!(
        test.refused("pm", open(&["T0001"])).message,
        "T0001 is not through: it is doing."
    );
    test.done("pm", state("T0001", IssueState::MergeQueue, None));
    assert_eq!(
        test.refused("pm", open(&["T0001"])).message,
        "T0001 is not joined into next."
    );
    assert!(
        test.lines()
            .contains(&"JOIN T0001: through, and not joined into next".into())
    );
    test.done("pm", join("T0001"));
    test.ready("T0002");
    test.done("pm", mark("T0002", [6, 6, 6, 0, 6]));

    let opened = test.done("pm", open(&[]));
    assert_eq!(
        (opened.id.as_str(), &opened.more["issues"]),
        ("B001", &json!(["T0002", "T0001"])),
        "in the order of the points"
    );
    // An issue is in one of them.
    let refused = test.refused("pm", open(&["T0002"]));
    assert_eq!(
        (refused.error, refused.message.as_str()),
        (
            Code::CarriedAlready,
            "T0002 is carried by B001: pm delivery remove B001 T0002 first."
        )
    );
    assert_eq!(test.refused("pm", open(&[])).error, Code::NotThrough);
    // A third one, later.
    test.ready("T0003");
    test.done(
        "pm",
        Request::AddToDelivery {
            delivery: "B001".into(),
            issue: "T0003".into(),
        },
    );
    test.cases("B001");
    let answer = test.done("pm", dispatch("B001-3"));
    let tester = answer.more["user"].as_str().unwrap().to_owned();
    test.done(&tester, start("B001-3"));
    let refused = test.refused(&tester, submit_test("B001", &CONFIRMED[..2]));
    assert_eq!(
        (refused.error, refused.message.as_str()),
        (
            Code::ConfirmMissing,
            "Say that it was done: --confirm full-test-green --confirm output-read."
        )
    );
    test.done(&tester, submit_test("B001", &CONFIRMED));
    let refused = test.refused("pm", push("B001"));
    assert_eq!(
        (refused.error, refused.message.as_str()),
        (
            Code::DeliveryUnfinished,
            "B001 cannot be pushed: B001-3 it is in review."
        )
    );
    test.review("B001-3");
    let refused = test.refused("pm", push("B001"));
    assert_eq!(
        refused.message,
        "B001 cannot be pushed: B001-4 docscheck is todo."
    );
    test.write("B001-4", "docs-writer");
    let refused = test.refused(
        "pm",
        Request::PushDelivery {
            delivery: "B001".into(),
            commit: "def".into(),
            confirm: vec!["docs-read".into()],
        },
    );
    assert_eq!(
        (refused.error, refused.message.as_str()),
        (
            Code::ConfirmMissing,
            "Say that it was done: --confirm precheck-clean."
        )
    );
    let who = test.actor("pm");
    let before = test.last_change();
    test.store.would(&who, &push("B001")).unwrap();
    assert_eq!(
        (test.last_change(), &test.item("B001", &[])["state"]),
        (before, &json!("open")),
        "only asked"
    );
    test.done("pm", push("B001"));

    let delivery = test.store.reader().unwrap().delivery("B001").unwrap();
    let outcomes: Vec<_> = delivery["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| (t["issue"].clone(), t["state"].clone(), t["outcome"].clone()))
        .collect();
    assert_eq!(
        outcomes,
        ["T0001", "T0002", "T0003"].map(|t| (json!(t), json!("done"), json!("delivered")))
    );
    assert_eq!(
        (&delivery["state"], &delivery["commit"]),
        (&json!("pushed"), &json!("def"))
    );
    assert_eq!(
        delivery["confirmed"].as_str().unwrap().matches('"').count(),
        12,
        "four of the test and two of the push"
    );
    // T0002 was done and not chosen.
    assert_eq!(
        test.figures("2027-01-01"),
        "chosen 2, added 0, done 3, done_of_chosen 2, done_not_chosen 1, back 0, dropped 0, completion 100"
    );
    assert_eq!(
        (
            &test.row("2027-01-01", "T0002")["delivery"],
            &test.sprint("2027-01-01")["deliveries"]
        ),
        (&json!("B001"), &json!(["B001"]))
    );
    // The fourth one is not in it and stays open.
    assert_eq!(test.item("T0004", &[])["state"], "todo");
    test.tables();
}

#[test]
fn an_issue_pushed_after_nine_counts_where_its_tasks_were_done() {
    let mut test = Test::with_issue();
    test.at("2027-01-01 09:00");
    test.done("pm", goal("2027-01-01", "a", None));
    test.done("pm", choose("2027-01-01", "T0001", None));
    test.at("2027-01-01 09:01");
    test.ready("T0001");
    test.done("pm", open(&[]));
    test.cases("B001");
    test.tested("B001");
    test.at("2027-01-02 09:00");
    assert_eq!(
        (
            &test.item("B001", &[])["state"],
            &test.item("T0001", &[])["delivery"]
        ),
        (&json!("open"), &json!("B001")),
        "a delivery does not end with the day"
    );
    test.done("pm", push("B001"));
    assert_eq!(
        (
            &test.row("2027-01-01", "T0001")["outcome"],
            &test.row("2027-01-01", "T0001")["delivery"],
            &test.row("2027-01-02", "T0001")
        ),
        (&json!("done"), &json!("B001"), &Value::Null)
    );
    // Opened again it is work of no sprint; what was done that day stays so.
    test.done("human", give_back("T0001-3", None));
    assert_eq!(
        (
            test.row("2027-01-02", "T0001"),
            &test.item("T0001", &[])["joined_commit"]
        ),
        (Value::Null, &Value::Null)
    );
}

#[test]
fn a_change_after_the_integration_test_makes_it_due_again() {
    let mut test = Test::new();
    (0..2).for_each(|_| drop(test.add_issue(json!({}))));
    test.ready("T0001");
    test.ready("T0002");
    test.done("pm", open(&[]));
    test.cases("B001");
    test.tested("B001");
    assert_eq!(test.states("B001"), "done done done done todo");
    test.done("human", give_back("T0001-3", None));
    assert_eq!(
        (test.states("B001"), &test.item("T0001", &[])["state"]),
        ("done done todo done todo".into(), &json!("doing"))
    );
    // The test is not handed over before the issue is through again.
    test.done("pm", dispatch("B001-3"));
    test.done("merge-a", start("B001-3"));
    let refused = test.refused("merge-a", submit_test("B001", &CONFIRMED));
    assert_eq!(
        (refused.error, refused.message.as_str()),
        (Code::NotThrough, "T0001 is not through: code is returned.")
    );
    test.write("T0001-3", "runtime-engineer");
    test.review("T0001-3");
    test.write("T0001-4", "runtime-engineer");
    test.review("T0001-4");
    test.done("pm", state("T0001", IssueState::MergeQueue, None));
    // It was changed under the test, which begins again.
    test.done("merge-a", start("B001-3"));
    assert_eq!(
        test.refused("merge-a", submit_test("B001", &CONFIRMED))
            .message,
        "T0001 is not joined into next."
    );
    test.done(
        "pm",
        Request::Join {
            issue: "T0001".into(),
            commit: "fed".into(),
        },
    );
    test.done("merge-a", submit_test("B001", &CONFIRMED));
    test.review("B001-3");
    // One less is another tree; the cases stand.
    test.done("pm", take_out("B001", "T0002", "x_test"));
    assert_eq!(test.states("B001"), "done done todo done todo");
    test.tested("B001");
    // One more needs its cases. It was taken out red: it is joined again first.
    test.done(
        "pm",
        Request::Join {
            issue: "T0002".into(),
            commit: "fee".into(),
        },
    );
    test.done(
        "pm",
        Request::AddToDelivery {
            delivery: "B001".into(),
            issue: "T0002".into(),
        },
    );
    assert_eq!(test.states("B001"), "todo todo todo todo todo");
    // The cases were changed.
    test.cases("B001");
    test.tested("B001");
    test.done("human", give_back("B001-1", None));
    assert_eq!(test.states("B001"), "returned todo todo todo todo");
}

/// The delivery which holds an issue is told what the PM does with it.
#[test]
fn the_pm_takes_an_issue_of_a_delivery_back() {
    let mut test = Test::new();
    (0..2).for_each(|_| drop(test.add_issue(json!({}))));
    test.ready("T0001");
    test.ready("T0002");
    test.done("pm", open(&[]));
    test.cases("B001");
    test.tested("B001");
    let answer = test.done(
        "pm",
        Request::Reopen {
            task: "T0001-3".into(),
            why: "a page was read wrong".into(),
        },
    );
    assert_eq!(
        (&answer.more["delivery"], test.states("B001")),
        (&json!("B001"), "done done todo done todo".into())
    );
    test.write("T0001-3", "runtime-engineer");
    test.review("T0001-3");
    test.write("T0001-4", "runtime-engineer");
    test.review("T0001-4");
    test.done("pm", state("T0001", IssueState::MergeQueue, None));
    test.done(
        "pm",
        Request::Join {
            issue: "T0001".into(),
            commit: "fed".into(),
        },
    );
    test.tested("B001");
    let answer = test.done(
        "pm",
        state("T0002", IssueState::Blocked, Some("the user looks at it")),
    );
    assert_eq!(
        (&answer.more["delivery"], test.states("B001")),
        (&json!("B001"), "done done todo done todo".into())
    );
    assert!(
        test.refused("pm", push("B001"))
            .details
            .contains(&"T0002 is not through: it is blocked.".into())
    );
    // Back again: nothing of it was changed, it only has to be put where it was.
    test.done("pm", state("T0002", IssueState::Doing, None));
    test.done("pm", state("T0002", IssueState::MergeQueue, None));
    test.tested("B001");
    test.done("pm", push("B001"));
    // After the push it goes on as an issue like any other.
    test.done(
        "pm",
        Request::Reopen {
            task: "T0002-3".into(),
            why: "it came back".into(),
        },
    );
    assert_eq!(
        (
            &test.item("T0002", &[])["delivery"],
            &test.item("T0002", &[])["state"]
        ),
        (&Value::Null, &json!("doing"))
    );
}

/// What nobody has tested is not pushed: the PM cannot leave out a task of a delivery.
#[test]
fn the_pm_leaves_out_nothing_of_a_delivery() {
    let mut test = Test::new();
    test.add_issue(json!({}));
    test.ready("T0001");
    test.done("pm", open(&[]));
    let skip = |n: usize| Request::Skip {
        task: format!("B001-{n}"),
        why: "a".into(),
    };
    for n in 1..5 {
        assert_eq!(test.refused("pm", skip(n)).error, Code::NotAllowed);
    }
    assert_eq!(
        test.refused("pm", push("B001")).error,
        Code::DeliveryUnfinished
    );
    for n in 1..5 {
        test.done("human", skip(n));
    }
    // The push is no work of anybody: it is done by the push.
    let words = "B001-5 push is done by the push itself: pm delivery push B001 (or give-up).";
    for refused in [
        test.refused("human", skip(5)),
        test.refused("pm", dispatch("B001-5")),
    ] {
        assert_eq!(
            (refused.error, refused.message.as_str()),
            (Code::BadTransition, words)
        );
    }
    test.done("pm", push("B001"));
    assert!(test.states("B001").ends_with(" done"));
}

/// 308 in its full test, while the cases of 309 are written; one at a time in the full test.
#[test]
fn several_deliveries_are_under_way() {
    let mut test = Test::new();
    (0..2).for_each(|_| drop(test.add_issue(json!({}))));
    for (issue, delivery) in [("T0001", "B001"), ("T0002", "B002")] {
        test.ready(issue);
        assert_eq!(test.done("pm", open(&[])).id, delivery);
        test.cases(delivery);
    }
    let who = |test: &mut Test, task: &str| {
        let answer = test.done("pm", dispatch(task));
        answer.more["user"].as_str().unwrap().to_owned()
    };
    // The docs are looked at beside the test, after the merge.
    let tester = who(&mut test, "B001-3");
    let of_docs = test.lines().into_iter().find(|l| l.contains("B001-4"));
    let of_docs = of_docs.unwrap();
    assert!(of_docs.starts_with("NOBODY B001-4: "), "{of_docs}");
    test.done(&tester, start("B001-3"));
    // The PM may do it as well, and is sent nowhere.
    assert_eq!(
        test.refused("pm", dispatch("B001-4")).message,
        "Name the role for the author of B001-4 docscheck: docs-writer, merge-tester."
    );
    for (wanted, who) in [
        (dispatch_as("B001-4", "pm"), "pm"),
        (dispatch_to("B001-4", "pm"), "chief"),
    ] {
        assert_eq!(
            test.refused("pm", wanted).message,
            format!("{who} works in its own session and is not dispatched.")
        );
    }
    test.write("B001-4", "docs-writer");
    assert_eq!(test.states("B001"), "done done doing done todo");
    let refused = test.refused("pm", dispatch("B002-3"));
    assert_eq!(refused.error, Code::DeliveryOpen);
    let words = "B001-3 is under way since ";
    assert!(refused.message.starts_with(words), "{}", refused.message);
    test.write("B002-4", "docs-writer");
    // A change in the issue of one is no matter of the other.
    test.done(&tester, submit_test("B001", &CONFIRMED));
    test.review("B001-3");
    test.tested("B002");
    test.done("human", give_back("T0002-3", None));
    assert_eq!(test.states("B001"), "done done done done todo");
    assert_eq!(test.states("B002"), "done done todo done todo");
    test.done("pm", push("B001"));
    // An earlier task which is opened again takes the docs along when these build on it.
    test.done("human", give_back("B002-2", None));
    assert_eq!(test.states("B002"), "done returned todo todo todo");
    test.tables();
}

/// The test begins again when an issue changes under it; who is at it stays.
#[test]
fn a_test_under_way_begins_again_when_an_issue_changes() {
    let mut test = Test::new();
    (0..2).for_each(|_| drop(test.add_issue(json!({}))));
    test.ready("T0001");
    test.ready("T0002");
    test.done("pm", open(&[]));
    test.cases("B001");
    test.done("pm", dispatch("B001-3"));
    test.done("merge-a", start("B001-3"));
    test.done("pm", take_out("B001", "T0002", "x_test"));
    assert_eq!(
        (test.states("B001"), &test.team("merge-a")["task"]),
        ("done done todo todo todo".into(), &json!("B001-3"))
    );
    assert_eq!(
        test.refused("merge-a", submit_test("B001", &CONFIRMED))
            .error,
        Code::BadTransition
    );
    test.done("merge-a", start("B001-3"));
    test.done("merge-a", submit_test("B001", &CONFIRMED));
}

#[test]
fn a_red_integration_test_goes_back_to_the_issues_at_fault() {
    let mut test = Test::new();
    (0..2).for_each(|_| drop(test.add_issue(json!({}))));
    test.ready("T0001");
    test.ready("T0002");
    test.done("pm", open(&[]));
    test.cases("B001");
    test.done("pm", dispatch("B001-3"));
    test.done("merge-a", start("B001-3"));
    test.done("merge-a", submit_test("B001", &CONFIRMED));
    let reviewer = test.done("pm", dispatch("B001-3")).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        test.refused(&reviewer, give_back("B001-3", None)).error,
        Code::FaultMissing
    );
    assert_eq!(
        test.refused(&reviewer, give_back("B001-3", Some("T0009:code")))
            .message,
        "T0009:code is no fault: name issues of B001 with design or code, or join."
    );
    let answer = test.done(
        &reviewer,
        give_back("B001-3", Some("T0001:code T0002:design join")),
    );
    assert_eq!(
        answer.more["reopened"],
        json!([
            "B001-3", "T0001-3", "T0001-4", "T0002-2", "T0002-3", "T0002-4"
        ])
    );
    assert_eq!(
        (
            test.states("B001"),
            test.states("T0001"),
            test.states("T0002")
        ),
        (
            "done done returned todo todo".into(),
            "done done returned todo".into(),
            "done returned todo todo".into()
        )
    );
    assert_eq!(
        (
            &test.team("merge-a")["task"],
            &test.team("merge-a")["state"]
        ),
        (&json!("B001-3"), &json!("working")),
        "it goes on with the test"
    );
    let review = test.item("T0001-3", &["reviews"])["reviews"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()["text"]
        .clone();
    assert_eq!(review, "integration test of B001: row 3 is wrong");
    let fault = test.item("B001-3", &["reviews"])["reviews"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()["fault"]
        .clone();
    assert_eq!(fault, "T0001:code T0002:design join");
    test.tables();
}

#[test]
fn a_red_issue_leaves_the_delivery_and_keeps_its_red() {
    let mut test = Test::new();
    (0..2).for_each(|_| drop(test.add_issue(json!({}))));
    test.at("2027-01-01 09:00");
    test.done("pm", goal("2027-01-01", "a", None));
    test.done("pm", choose("2027-01-01", "T0001", None));
    test.at("2027-01-01 09:01");
    test.ready("T0001");
    test.ready("T0002");
    test.done("pm", open(&[]));
    let refused = test.refused("pm", take_out("B001", "T0001", " "));
    assert_eq!(
        (refused.error, refused.message.as_str()),
        (
            Code::RedMissing,
            "Keep what the next delivery starts from: --red \"…\" --cause \"…\" --repeat \"…\"."
        )
    );
    test.done("pm", take_out("B001", "T0001", "x_test"));
    let issue = test.item("T0001", &["tasks"]);
    assert_eq!(
        (&issue["state"], &issue["delivery"], test.states("T0001")),
        (
            &json!("merge-queue"),
            &Value::Null,
            "done done done done".into()
        )
    );
    // It says so by itself, and no delivery takes it as it is.
    assert!(test.lines().contains(&"RED T0001: taken out of B001: x_test (a fraction); repair it (pm reopen), then join it again".into()), "{:?}", test.lines());
    assert_eq!(
        test.refused(
            "pm",
            Request::AddToDelivery {
                delivery: "B001".into(),
                issue: "T0001".into()
            }
        )
        .message,
        "T0001 is not joined into next."
    );
    // The end of the sprint keeps it as well.
    test.at("2027-01-02 09:00");
    let row = test.row("2027-01-01", "T0001");
    assert_eq!(
        (&row["outcome"], &row["red"], &row["cause"]),
        (&json!("back"), &json!("x_test"), &json!("a fraction"))
    );

    // Giving up: the issues stay through.
    let give_up = |why: &str| Request::GiveUpDelivery {
        delivery: "B001".into(),
        why: why.into(),
    };
    assert_eq!(test.refused("pm", give_up("")).error, Code::ReasonMissing);
    test.done("pm", dispatch("B001-1"));
    test.done("pm", give_up("the machine is gone"));
    assert_eq!(
        (
            &test.item("B001", &[])["state"],
            &test.item("T0002", &[])["state"],
            &test.team("it-a")["state"]
        ),
        (&json!("given_up"), &json!("merge-queue"), &json!("free"))
    );
    assert_eq!(
        test.refused("pm", push("B001")).message,
        "B001 is given up."
    );
    assert_eq!(test.done("pm", open(&[])).id, "B002");
}

#[test]
fn who_wrote_an_issue_of_a_delivery_does_not_review_its_test() {
    // One role for all, so that only the user counts.
    let text = DELIVERY.replace("[\"test-reviewer\"]", "[\"runtime-engineer\"]");
    let mut test = Test::new();
    test.done("server", Request::LoadTemplate { text });
    test.add_issue(json!({}));
    test.ready("T0001");
    test.done("pm", open(&[]));
    std::fs::write(test.folder.path().join("ledger/it/B001.md"), "").unwrap();
    test.write("B001-1", "integration-designer");
    let answer = test.done("pm", dispatch("B001-1"));
    assert_eq!(
        (&answer.more["user"], &answer.more["warnings"]),
        (
            &json!("design-a"),
            &json!([
                "design-a reviewed the design of T0001: better another reviewer for B001-1 itdesign"
            ])
        )
    );
    test.done("design-a", pass("B001-1"));
    test.write("B001-2", "merge-tester");
    test.done("pm", dispatch("B001-3"));
    test.done("merge-a", start("B001-3"));
    test.done("merge-a", submit_test("B001", &CONFIRMED));
    let refused = test.refused("pm", dispatch_to("B001-3", "runtime-a"));
    assert_eq!(
        (refused.error, refused.message.as_str()),
        (
            Code::RoleConflict,
            "runtime-a wrote the code of T0001; the it needs another reviewer."
        )
    );
    assert_eq!(
        test.done("pm", dispatch("B001-3")).more["user"],
        "runtime-b"
    );
}

#[test]
fn the_order_of_work() {
    let mut test = Test::new();
    (0..6).for_each(|_| drop(test.add_issue(json!({}))));
    test.done("pm", mark("T0001", [4, 4, 4, 4, 4])); // 40
    test.done("pm", mark("T0002", [10, 0, 6, 0, 0])); // 84.2
    test.done("pm", mark("T0003", [2, 2, 2, 2, 2])); // 20
    test.done(
        "pm",
        Request::AddDepend {
            item: "T0002".into(),
            on: "T0004".into(),
            kind: DependKind::Finish,
        },
    );
    test.done(
        "pm",
        Request::AddDepend {
            item: "T0004".into(),
            on: "T0003".into(),
            kind: DependKind::Finish,
        },
    );
    let next = |test: &Test| test.store.reader().unwrap().next(None).unwrap();
    let ready = |test: &Test| {
        next(test)["ready"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["id"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    // T0002 and T0004 wait; what they wait for has their points.
    assert_eq!(ready(&test), ["T0003", "T0001", "T0005", "T0006"]);
    let first = &next(&test)["ready"][0];
    assert_eq!(
        (&first["points"], &first["own"], &first["inherited"]),
        (&json!(84.2), &json!(20.0), &json!(true))
    );
    // The words of the user go before every figure; among themselves the earlier ones.
    let words = |item: &str, words: Option<&str>| Request::SetFirst {
        item: item.into(),
        words: words.map(Into::into),
        told: None,
        told_from: None,
    };
    assert_eq!(
        test.refused("pm", words("T0006", Some("this first"))).error,
        Code::NotAllowed
    );
    test.done("human", words("T0006", Some("this first")));
    test.done(
        "pm",
        Request::SetFirst {
            item: "T0005".into(),
            words: Some("then this".into()),
            told: Some("then this".into()),
            told_from: None,
        },
    );
    assert_eq!(ready(&test), ["T0006", "T0005", "T0003", "T0001"]);
    test.done("human", words("T0006", None));
    assert_eq!(ready(&test), ["T0005", "T0003", "T0001", "T0006"]);
    // Small ones first: 40 × 1.3 is 52.
    test.done("pm", mark("T0006", [5, 5, 4, 4, 4])); // 45.5
    test.done(
        "pm",
        set("T0001", json!({ "version": 2, "estimate_h": 0.5 })),
    );
    assert_eq!(ready(&test), ["T0005", "T0003", "T0001", "T0006"]);
    // What nobody can begin, because another has its paths, is not named; what a dispatch would ask for is.
    test.done("pm", dispatch("T0003-1"));
    test.done("pm", claim("T0001", "crates/T0003/src"));
    test.done(
        "pm",
        set("T0006", json!({ "version": 4, "estimate_h": null })),
    );
    let refused = |test: &Test| {
        next(test)["refused"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                format!(
                    "{} {}",
                    r["id"].as_str().unwrap(),
                    r["error"].as_str().unwrap()
                )
            })
            .collect::<Vec<_>>()
    };
    // The study of T0001 meets no claim yet: only its code would.
    assert_eq!(ready(&test), ["T0005", "T0001"]);
    assert_eq!(
        refused(&test),
        [
            "T0002 depends_open",
            "T0004 depends_open",
            "T0006 estimate_missing"
        ]
    );
    // A dependency of the task counts as one of the issue.
    test.done(
        "pm",
        Request::AddDepend {
            item: "T0005-1".into(),
            on: "T0003".into(),
            kind: DependKind::Finish,
        },
    );
    assert_eq!(ready(&test), ["T0001"]);
    assert_eq!(next(&test)["in_work"][0]["action"], "study-a writes study");

    for (marks, message) in [
        ([11, 0, 0, 0, 0], "A mark is 0 to 10."),
        ([-1, 0, 0, 0, 0], "A mark is 0 to 10."),
    ] {
        assert_eq!(test.refused("pm", mark("T0001", marks)).message, message);
    }
}

#[test]
fn a_push_sets_the_priorities_which_follow_from_the_points() {
    let mut test = Test::new();
    (0..5).for_each(|_| drop(test.add_issue(json!({}))));
    test.done("pm", mark("T0002", [6, 6, 6, 6, 6]));
    test.done("pm", mark("T0003", [2, 2, 2, 2, 2]));
    test.done("pm", mark("T0004", [2, 2, 2, 2, 2]));
    test.done(
        "pm",
        set("T0004", json!({ "version": 2, "priority": "high" })),
    );
    test.done(
        "human",
        Request::SetFirst {
            item: "T0004".into(),
            words: Some("first".into()),
            told: None,
            told_from: None,
        },
    );
    test.done(
        "pm",
        set("T0005", json!({ "version": 2, "priority": "medium" })),
    );
    test.ready("T0001");
    test.done("pm", open(&[]));
    test.cases("B001");
    test.tested("B001");
    test.done("pm", push("B001"));
    let priorities = ["T0002", "T0003", "T0004", "T0005"]
        .map(|t| test.item(t, &[])["priority"].as_str().unwrap().to_owned());
    assert_eq!(
        priorities,
        ["high", "low", "high", "medium"],
        "not what the user put first, nor what has no marks"
    );
    // A priority which the user named stays, also when the PM was told of it.
    for (n, (user, told)) in [("human", None), ("pm", Some("this is high")), ("pm", None)]
        .into_iter()
        .enumerate()
    {
        let id = test.add_issue(json!({}));
        test.done("pm", mark(&id, [2, 2, 2, 2, 2]));
        test.done(
            user,
            set(
                &id,
                json!({ "version": 2, "priority": "high", "told": told }),
            ),
        );
        assert_eq!(
            test.item(&id, &[])["priority_told"],
            [json!("用户"), json!("this is high"), Value::Null][n]
        );
    }
    test.ready("T0005");
    test.done("pm", open(&[]));
    test.cases("B002");
    test.tested("B002");
    test.done("pm", push("B002"));
    let priorities = ["T0006", "T0007", "T0008"]
        .map(|t| test.item(t, &[])["priority"].as_str().unwrap().to_owned());
    assert_eq!(priorities, ["high", "high", "low"]);
}

#[test]
fn what_is_proposed_for_the_next_sprint() {
    let mut test = Test::new();
    (0..8).for_each(|_| drop(test.add_issue(json!({ "template": "plain" }))));
    let finish = |test: &mut Test, issue: &str| {
        test.write(&format!("{issue}-1"), "helper");
        test.review(&format!("{issue}-2"));
        test.done("pm", state(issue, IssueState::Done, None));
    };
    test.at("2027-01-01 09:00");
    test.done("pm", goal("2027-01-01", "a", None));
    for issue in ["T0001", "T0002", "T0003", "T0004"] {
        test.done("pm", choose("2027-01-01", issue, None));
    }
    test.at("2027-01-01 09:01");
    finish(&mut test, "T0001");
    finish(&mut test, "T0002");
    test.done("pm", mark("T0008", [6, 6, 6, 6, 6]));
    test.at("2027-01-02 09:00");
    test.done("pm", goal("2027-01-03", "b", None));
    let plan = test.sprint("2027-01-03");
    let ids: Vec<_> = plan["proposed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap())
        .collect();
    assert_eq!((&plan["size"], ids), (&json!(2), vec!["T0008", "T0003"]));
    assert_eq!(
        plan["warnings"],
        json!([
            "the last sprint finished 50 % of what was chosen: no new work beyond what was begun"
        ])
    );
    test.done("pm", choose("2027-01-03", "T0008", None));
    assert_eq!(test.sprint("2027-01-03")["proposed"][0]["id"], "T0003");
}

#[test]
fn what_the_pm_sees_when_it_wakes() {
    let mut test = Test::new();
    (0..9).for_each(|_| drop(test.add_issue(json!({}))));
    test.at("2027-01-01 10:00");
    assert_eq!(test.lines(), Vec::<String>::new());

    // A task was passed, and the next one has nobody.
    test.through("T0001", 1);
    assert_eq!(
        test.lines(),
        ["NOBODY T0001-2: in work, and its next task has no author; study passed 10:00"]
    );
    // Handed over, and no reviewer.
    test.write("T0002-1", "task-investigator");
    // Returned twice without a cause, and withdrawn.
    test.done("pm", dispatch("T0003-1"));
    let author = test.item("T0003", &["users"])["users"][0]["user"]
        .as_str()
        .unwrap()
        .to_owned();
    for _ in 0..2 {
        test.done(&author, start("T0003-1"));
        test.done(&author, submit("T0003-1"));
        let reviewer = test.done("pm", dispatch("T0003-1")).more["user"]
            .as_str()
            .unwrap()
            .to_owned();
        test.done(&reviewer, give_back("T0003-1", None));
    }
    test.done(
        "pm",
        Request::Withdraw {
            task: "T0003-1".into(),
            user: None,
            why: None,
        },
    );
    // Through, and still doing.
    test.through("T0004", 4);
    // Blocked: a decision is wanted; paused: it waits for something named.
    test.done("pm", state("T0005", IssueState::Doing, None));
    test.done(
        "pm",
        state("T0005", IssueState::Blocked, Some("which page holds?")),
    );
    test.done("pm", state("T0006", IssueState::Doing, None));
    test.done(
        "pm",
        Request::SetState {
            item: "T0006".into(),
            to: IssueState::Blocked,
            why: Some("the machines first".into()),
            until: Some("T0004".into()),
        },
    );
    // The author blocked its task.
    test.done("pm", dispatch("T0007-1"));
    let blocker = test.item("T0007", &["users"])["users"][0]["user"]
        .as_str()
        .unwrap()
        .to_owned();
    test.done(&blocker, start("T0007-1"));
    test.done(
        &blocker,
        Request::Block {
            task: "T0007-1".into(),
            why: "no manual".into(),
        },
    );
    // One which was cut waits for its parts.
    test.done("pm", dispatch("T0008-1"));
    test.done(
        "pm",
        Request::Withdraw {
            task: "T0008-1".into(),
            user: None,
            why: None,
        },
    );
    test.add_issue(json!({ "parent": "T0008-1" }));
    let lines = test.lines();
    assert_eq!(
        lines,
        [
            "BLOCKED T0005: which page holds?".to_owned(),
            format!("BLOCKED T0007-1: {blocker}: no manual"),
            "CAUSE T0003-1: 2 returns and no common cause: pm cause T0003-1".into(),
            format!("RETURNED T0003-1: 2 returns, nobody at it; was {author}"),
            "REVIEW T0002-1: waits for a reviewer; free: check-a, check-b, check-c".into(),
            "NOBODY T0001-2: in work, and its next task has no author; study passed 10:00".into(),
            "CLOSE T0004: all tasks have passed, and it is still doing".into(),
            "PAUSED T0006: the machines first; waits for T0004 (doing)".into(),
            "PAUSED T0008-1: nobody at it; the issue waits for T0010 (todo)".into(),
        ]
    );
    let wake = test.wake();
    assert_eq!(
        wake["load"],
        json!({ "in_work": 8, "through": 0, "reviews": { "feasibility-checker": 1 } })
    );

    // What it waited for is over: that is said at once.
    test.later(60);
    test.done("pm", state("T0004", IssueState::Dropped, Some("a")));
    assert!(
        test.lines().contains(
            &"RESUME T0006: T0004 is dropped: pm state T0006 doing (the machines first)".into()
        ),
        "{:?}",
        test.lines()
    );
    // Blocked again for another reason, it is not.
    test.done("pm", state("T0006", IssueState::Doing, None));
    test.later(60);
    test.done(
        "pm",
        state("T0006", IssueState::Blocked, Some("which value?")),
    );
    assert!(
        test.lines().contains(&"BLOCKED T0006: which value?".into()),
        "{:?}",
        test.lines()
    );
}

/// Nobody can take the next task, because another issue has its paths: the line says so.
#[test]
fn a_claim_which_stands_in_the_way_is_named() {
    let mut test = Test::new();
    (0..2).for_each(|_| drop(test.add_issue(json!({}))));
    test.through("T0001", 2);
    test.through("T0002", 2);
    test.done("pm", dispatch_as("T0001-3", "runtime-engineer"));
    test.done("pm", claim("T0001", "crates/T0002/src"));
    let line = test
        .lines()
        .into_iter()
        .find(|l| l.starts_with("NOBODY T0002-3"))
        .unwrap();
    assert!(line.ends_with("; not yet: crates/T0002/src is claimed by T0001 (runtime-a). Wait for it, or exempt it: pm waive T0002 claim_overlap --why \"…\"."), "{line}");
}

#[test]
fn a_paused_issue_waits_for_a_delivery_too() {
    let mut test = Test::new();
    (0..2).for_each(|_| drop(test.add_issue(json!({}))));
    test.ready("T0001");
    test.done("pm", open(&[]));
    let pause = |until: &str| Request::SetState {
        item: "T0002".into(),
        to: IssueState::Blocked,
        why: Some("after the push".into()),
        until: Some(until.into()),
    };
    test.done("pm", state("T0002", IssueState::Doing, None));
    assert_eq!(test.refused("pm", pause("B009")).error, Code::NotFound);
    test.done("pm", pause("B001"));
    assert!(
        test.lines()
            .contains(&"PAUSED T0002: after the push; waits for B001 (open)".into()),
        "{:?}",
        test.lines()
    );
    test.later(5 * HOUR);
    assert!(
        test.lines()
            .iter()
            .any(|l| l.starts_with("BOX B001: its hard stop was ")),
        "{:?}",
        test.lines()
    );
    test.done(
        "pm",
        Request::GiveUpDelivery {
            delivery: "B001".into(),
            why: "a".into(),
        },
    );
    assert!(
        test.lines().contains(
            &"RESUME T0002: B001 is given up: pm state T0002 doing (after the push)".into()
        ),
        "{:?}",
        test.lines()
    );
}

#[test]
fn agents_which_are_gone_quiet_or_wait_for_a_dead_run() {
    let mut test = Test::with_issue();
    let task = "T0001-1";
    test.done("pm", dispatch(task));
    test.done("study-a", start(task));
    let folder = test
        .folder
        .path()
        .join("projects/-home-demo-Workspaces-koopa-rs/s1/subagents");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::create_dir_all(test.folder.path().join("spool")).unwrap();
    let transcript = folder.join("agent-a1.jsonl");
    let run = test.team("study-a")["run"].as_str().unwrap().to_owned();
    test.done(
        "server",
        Request::LinkRun {
            run,
            agent: "a1".into(),
        },
    );
    let wrote = |test: &Test, ago: i64| {
        let at = test.now.load(std::sync::atomic::Ordering::SeqCst) - ago;
        std::fs::write(&transcript, "").unwrap();
        std::fs::File::options()
            .write(true)
            .open(&transcript)
            .unwrap()
            .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(at as u64))
            .unwrap();
    };
    let files = |test: &Test| {
        std::fs::read_dir(test.folder.path().join("spool"))
            .unwrap()
            .count()
    };
    // As pool-run.sh writes them.
    let report = |test: &Test, asked: i64, event: &str, pid: u32| {
        let request = format!("{asked}000000-{pid}");
        let text = json!({ "event": event, "request": request, "pid": pid, "task": "T0001", "worktree": "/w/koopa-rs-t0001", "command": "cargo test\nx", "machine": "i-1", "asked": asked as f64 });
        std::fs::write(
            test.folder
                .path()
                .join(format!("spool/{request}-{event}.json")),
            text.to_string(),
        )
        .unwrap();
    };
    let stopped = std::process::Command::new("sleep")
        .arg("0")
        .spawn()
        .and_then(|mut c| c.wait().map(|_| c.id()))
        .unwrap();

    test.later(3 * HOUR);
    wrote(&test, 121 * 60);
    assert_eq!(
        test.lines(),
        ["STALE T0001-1: study-a, no activity for 121 minutes"]
    );
    let asked = test.now.load(std::sync::atomic::Ordering::SeqCst) - 121 * 60;
    // Its last run was killed: no end, and no process.
    report(&test, asked, "asked", stopped);
    report(&test, asked, "began", stopped);
    let dead = test.lines();
    assert_eq!(dead.len(), 1, "{dead:?}");
    assert!(dead[0].starts_with("DEAD-RUN T0001-1: study-a waits for a test run which was killed (\"cargo test\", asked "), "{dead:?}");
    assert!(
        dead[0].ends_with(" on i-1): tell it to run it again"),
        "{dead:?}"
    );
    // It did something else since: it does not wait.
    wrote(&test, 60);
    assert_eq!(test.lines(), Vec::<String>::new());
    // It asked again, and that run lives: a process whose words name the script.
    wrote(&test, 121 * 60);
    let mut alive = std::process::Command::new("bash")
        .args(["-c", "sleep 60; :", "pool-run.sh"])
        .spawn()
        .unwrap();
    report(&test, asked + 5, "asked", alive.id());
    assert_eq!(
        (test.lines(), files(&test)),
        (Vec::new(), 3),
        "quiet for its tests"
    );
    alive.kill().unwrap();
    alive.wait().unwrap();
    report(&test, asked + 5, "ended", alive.id());
    assert_eq!(
        test.lines(),
        ["STALE T0001-1: study-a, no activity for 121 minutes"]
    );

    // It ended without a hand-over.
    std::fs::write(folder.join("agent-a1.meta.json"), r#"{"finished":true}"#).unwrap();
    assert_eq!(
        test.lines(),
        ["LOST T0001-1: study-a: its agent ended without a hand-over: pm resume study-a"]
    );
    // One which was never started.
    test.done(
        "pm",
        Request::NewRun {
            user: "study-a".into(),
        },
    );
    assert_eq!(test.lines(), Vec::<String>::new());
    test.later(601);
    assert!(
        test.lines()[0].starts_with("LOST T0001-1: study-a: no agent has taken it up since "),
        "{:?}",
        test.lines()
    );
    let _: HashMap<String, i64> = test.store.seen();
}

#[test]
fn a_dispatch_tells_how_much_is_in_work() {
    let mut test = Test::new();
    (0..42).for_each(|_| drop(test.add_issue(json!({}))));
    let load = |a: &Answer| {
        (
            a.more["load"].clone(),
            a.more["warnings"]
                .as_array()
                .unwrap()
                .iter()
                .map(|w| w.as_str().unwrap().to_owned())
                .collect::<Vec<_>>(),
        )
    };
    let first = test.done("pm", dispatch("T0001-1"));
    assert_eq!(
        load(&first),
        (
            json!({ "in_work": 1, "through": 0, "reviews": {} }),
            Vec::new()
        )
    );
    (2..=40)
        .for_each(|n| drop(test.done("pm", state(&format!("T{n:04}"), IssueState::Doing, None))));
    assert_eq!(
        load(&test.done("pm", dispatch("T0002-1"))).1,
        Vec::<String>::new(),
        "40 are not too many"
    );
    let last = load(&test.done("pm", dispatch("T0041-1")));
    assert_eq!(
        (&last.0["in_work"], last.1),
        (
            &json!(41),
            vec!["41 issues in work: finish or drop before beginning".to_owned()]
        )
    );
    // One review waits for over an hour; nothing is refused for it.
    test.done("study-a", start("T0001-1"));
    test.done("study-a", submit("T0001-1"));
    test.later(HOUR);
    assert_eq!(test.wake()["warnings"].as_array().unwrap().len(), 1);
    test.later(60);
    assert_eq!(
        test.wake()["warnings"][1],
        "1 tasks wait for feasibility-checker, the first for 61 minutes: dispatch reviewers first"
    );
}

#[test]
fn the_human_may_write_the_brief() {
    let mut test = Test::with_issue();
    let brief = Request::AppendSection {
        item: "T0001".into(),
        name: "Brief".into(),
        text: "First the ISAM part.".into(),
    };
    test.done("human", brief.clone());
    test.done("pm", brief.clone());
    test.done("pm", dispatch("T0001-1"));
    assert_eq!(test.refused("study-a", brief).error, Code::NotAllowed);
}

/// Another session in the place of the PM is told for a day, in `pm wake` and to the next one, also when the PM was quiet.
#[test]
fn a_session_in_the_place_of_the_pm_is_told() {
    let mut test = Test::new();
    let lines = |test: &Test| {
        let mut lines = test.lines();
        lines.retain(|l| l.starts_with("TAKEOVER"));
        lines
    };
    assert_eq!(lines(&test), Vec::<String>::new());
    test.later(700);
    let first = test.done("pm", Request::Hello { take_over: false, session: None });
    assert_eq!(first.more["replaced"], json!([]));
    test.later(60);
    let second = test.done("pm", Request::Hello { take_over: true, session: None });
    let words = |r: &Value| {
        r["reason"]
            .as_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_owned()
    };
    let told: Vec<_> = second.more["replaced"]
        .as_array()
        .unwrap()
        .iter()
        .map(words)
        .collect();
    assert_eq!(told, ["in the place of R0001, which was quiet"]);
    let told = lines(&test);
    assert_eq!(told.len(), 2);
    assert!(
        told[0].contains("in the place of R0001, which was quiet; last act "),
        "{told:?}"
    );
    assert!(
        told[1].contains("in the place of R0002, which was at work; last act "),
        "{told:?}"
    );
    let reader = test.store.reader().unwrap();
    let changes = reader.changes(None, Some("pm"), 0).unwrap();
    let hellos = changes["changes"].as_array().unwrap().iter();
    assert_eq!(hellos.filter(|c| c["verb"] == "hello").count(), 3);
    test.later(24 * 3600 + 1);
    assert_eq!(lines(&test), Vec::<String>::new());
}
