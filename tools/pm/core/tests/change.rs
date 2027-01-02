//! What the user writes on the board: transitions, 受阻, sprints by hand (DESIGN.md, 4.1, 4.4, 7.4 and slice B-3).

mod support;

use pm_api::board::{Issue, Need, Task};
use pm_api::change::{Move, SetFlag};
use pm_api::*;
use pm_core::Agents;
use pm_core::board::{Around, Epics};
use serde_json::{Value, json};
use std::sync::atomic::Ordering;
use support::*;

const DAY: i64 = 24 * 3600;

fn shift(task: &str, fields: Value) -> Request {
    Request::Move {
        task: task.into(),
        by: from::<Move>(fields),
    }
}

fn step(task: &str, transition: &str) -> Request {
    shift(task, json!({ "transition": transition }))
}

fn why(task: &str, transition: &str) -> Request {
    shift(task, json!({ "transition": transition, "why": "少一行" }))
}

fn begin(task: &str, user: &str) -> Request {
    shift(task, json!({ "transition": "start", "user": user }))
}

fn hand_over(task: &str) -> Request {
    shift(task, json!({ "transition": "submit", "what": "写完了" }))
}

fn flag(item: &str, why: &str, on: Option<&str>) -> Request {
    Request::SetFlag {
        item: item.into(),
        set: SetFlag {
            why: Some(why.into()),
            r#for: on.map(Into::into),
        },
    }
}

fn unflag(item: &str) -> Request {
    Request::TakeFlag {
        item: item.into(),
        why: None,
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

fn goal(day: &str, goal: &str, version: Option<i64>) -> Request {
    Request::SetGoal {
        sprint: day.into(),
        goal: goal.into(),
        told: None,
        told_from: None,
        version,
    }
}

fn end(day: &str) -> Request {
    Request::EndSprint {
        sprint: day.into(),
        reached: true,
        why: Some("都做完了".into()),
        version: None,
    }
}

impl Test {
    /// 2026-12-31 at 15:53 by the clock of the machine, wherever it stands: a sprint begins at 09:00 there.
    fn in_the_afternoon(&mut self) {
        let reader = self.store.reader().unwrap();
        let sql = "SELECT unixepoch('2026-12-31 15:53', 'utc')";
        let at: i64 = reader
            .connection()
            .query_row(sql, [], |r| r.get(0))
            .unwrap();
        self.now.store(at, Ordering::SeqCst);
    }

    /// A minute after the one before.
    fn then(&mut self, request: Request) {
        self.later(60);
        self.done("human", request);
    }

    fn no(&mut self, request: Request) -> (Code, String) {
        let refused = self.refused("human", request);
        (refused.error, refused.message)
    }

    fn page(&self, issue: &str) -> Issue {
        self.screen(|r, a| r.issue(issue, a))
    }

    /// Day and state of the sprints in the backlog.
    fn sprints(&self) -> Vec<String> {
        let asked = pm_core::BacklogQuestion::default();
        let backlog = self.screen(|r, a| r.backlog(&asked, a));
        let words = |s: &pm_api::board::Sprint| format!("{} {}", s.id, s.state);
        backlog.sprints.iter().map(words).collect()
    }

    fn screen<T>(&self, what: impl Fn(&pm_core::Reader, &Around<'_>) -> pm_core::Result<T>) -> T {
        let around = Around {
            agents: &Agents(self.folder.path().join("projects")),
            epics: &Epics::default(),
            workflow_fault: None,
            roles_fault: None,
            ledger: self.folder.path(),
            repository: self.folder.path(),
            tests: Default::default(),
            now: self.now.load(Ordering::SeqCst),
        };
        what(&self.store.reader().unwrap(), &around).unwrap()
    }

    fn agent(&mut self, role: &str) -> String {
        self.member(role)
    }
}

fn refused(task: &Task) -> Vec<(&str, Option<Need>)> {
    let all = task.transitions.iter();
    all.map(|t| (t.id.as_str(), t.refused)).collect()
}

#[test]
fn the_user_brings_a_task_from_one_column_to_the_next() {
    let mut test = Test::with_issue();
    let study = test.agent("task-investigator");
    assert_eq!(
        test.no(step("T0001-1", "start")),
        (
            Code::BadRequest,
            "T0001-1 还没有人：选一个成员来做。".into()
        )
    );
    assert_eq!(
        test.no(begin("T0001-2", "designer-a")),
        (
            Code::TaskOrder,
            "T0001-2 现在不能“开始”：前面的 T0001-1 Study 是“待办”。".into()
        )
    );
    let begun = test.done("human", begin("T0001-1", &study));
    assert_eq!(begun.more["state"], "doing");
    assert_eq!(test.states("T0001"), "doing todo todo todo");
    assert_eq!(test.item("T0001", &[])["state"], "doing");
    assert_eq!(test.team(&study)["task"], "T0001-1");

    assert_eq!(
        test.no(step("T0001-1", "submit")),
        (
            Code::SummaryMissing,
            "“提交评审”要写要点：做了什么，几句话。".into()
        )
    );
    test.then(hand_over("T0001-1"));
    assert_eq!(test.states("T0001"), "review todo todo todo");
    // The work is that of the one who has the task: the user can judge it.
    test.then(step("T0001-1", "pass"));
    assert_eq!(test.states("T0001"), "done todo todo todo");
    assert_eq!(test.team(&study)["free"], true);

    let page = test.page("T0001");
    let said: Vec<_> = page.tasks[0]
        .events
        .iter()
        .map(|e| (e.verb.as_str(), e.by.as_deref().unwrap(), e.text.as_str()))
        .collect();
    assert_eq!(
        said,
        [
            ("开始", "human", "交给调查员 d"),
            ("submit", "human", "写完了"),
            ("pass", "human", "")
        ]
    );
}

#[test]
fn a_task_is_given_only_to_who_is_free_and_does_such_work() {
    let mut test = Test::with_issue();
    let other = test.add_issue(json!({ "title": "B" }));
    let (study, java) = (test.agent("task-investigator"), test.agent("java-engineer"));
    test.done("human", begin("T0001-1", &study));
    let first = format!("{other}-1");
    assert_eq!(
        test.no(begin(&first, &study)),
        (Code::UserBusy, "调查员 d 正在做别的任务。".into())
    );
    assert_eq!(
        test.no(begin(&first, &java)),
        (
            Code::NotAllowed,
            "Java 工程师 d 不做Study：可以选调查员。".into()
        )
    );
    assert_eq!(
        test.no(begin(&first, "nobody")),
        (Code::NotFound, "没有成员 nobody。".into())
    );
    test.done(
        "human",
        Request::RetirePerson {
            person: java.clone(),
            version: None,
            why: "x".into(),
        },
    );
    assert_eq!(
        test.no(begin(&first, &java)),
        (Code::UserRetired, "Java 工程师 d 已经离队。".into())
    );
    let free = |id: &str| test.team(id)["free"].clone();
    assert_eq!(
        [
            free(&study),
            free(&java),
            free("pm"),
            free("human"),
            free("server")
        ],
        [
            json!(false),
            json!(false),
            json!(true),
            json!(false),
            json!(false)
        ]
    );
    test.done(
        "human",
        Request::AddDepend {
            item: other.clone(),
            on: "T0001".into(),
            kind: DependKind::Finish,
        },
    );
    let new = test.agent("task-investigator");
    assert_eq!(
        test.no(begin(&first, &new)),
        (
            Code::DependsOpen,
            format!("{other} 要等 T0001 完成，现在不能开始。")
        )
    );
}

#[test]
fn a_return_has_its_reason_and_the_author_goes_on() {
    let mut test = Test::with_issue();
    let study = test.agent("task-investigator");
    test.done("human", begin("T0001-1", &study));
    test.then(hand_over("T0001-1"));
    for nothing in [json!(null), json!("  ")] {
        let asked = shift("T0001-1", json!({ "transition": "return", "why": nothing }));
        assert_eq!(
            test.no(asked),
            (Code::ReasonMissing, "“退回修改”要写原因。".into())
        );
    }
    test.then(why("T0001-1", "return"));
    let page = test.page("T0001");
    assert_eq!(
        (page.tasks[0].row.state.as_str(), page.tasks[0].row.returned),
        ("doing", 1)
    );
    let holder = page.tasks[0].row.holder.as_ref().unwrap();
    assert_eq!(holder.user.as_deref(), Some("调查员 d"));
    let last = page.tasks[0].events.last().unwrap();
    assert_eq!(
        (last.verb.as_str(), last.text.as_str()),
        ("return", "少一行")
    );
    assert_eq!(last.role.as_ref().unwrap().label, "用户");
    // The second hand-over goes the same way.
    test.then(hand_over("T0001-1"));
    test.then(step("T0001-1", "pass"));
    assert_eq!(test.states("T0001"), "done todo todo todo");
}

#[test]
fn only_the_transitions_of_the_file_and_only_from_their_state() {
    let mut test = Test::with_issue();
    assert_eq!(
        test.no(step("T0001-1", "pass")),
        (
            Code::BadTransition,
            "T0001-1 现在是“待办”，不能“通过”。可以做的：开始、不做。".into()
        )
    );
    assert_eq!(test.no(step("T0001-1", "fly")).0, Code::BadTransition);
    assert_eq!(
        test.no(step("T0009-1", "start")),
        (Code::NotFound, "没有任务 T0009-1。".into())
    );
}

#[test]
fn back_to_the_beginning_left_out_and_opened_again() {
    let mut test = Test::with_issue();
    let study = test.agent("task-investigator");
    test.done("human", begin("T0001-1", &study));
    assert_eq!(test.no(step("T0001-1", "put_back")).0, Code::ReasonMissing);
    test.done("human", why("T0001-1", "put_back"));
    assert_eq!(test.states("T0001"), "todo todo todo todo");
    assert_eq!(test.team(&study)["free"], true);
    let events = test.page("T0001").tasks[0].events.clone();
    assert_eq!(
        (events[1].verb.as_str(), events[1].text.as_str()),
        ("退回待办", "少一行")
    );

    test.done("human", why("T0001-1", "leave_out"));
    assert_eq!(test.states("T0001"), "skipped todo todo todo");
    test.done("human", why("T0001-1", "take_back"));
    assert_eq!(test.states("T0001"), "todo todo todo todo");
    assert_eq!(test.page("T0001").tasks[0].left_out, None);

    test.done("human", why("T0001-1", "leave_out"));
    test.done("pm", dispatch_as("T0001-2", "internal-designer"));
    // The one who was dispatched has it already: nobody is named.
    test.done("human", step("T0001-2", "start"));
    test.done("human", hand_over("T0001-2"));
    test.done("human", step("T0001-2", "pass"));
    test.done("pm", dispatch_as("T0001-3", "java-engineer"));
    // The later task begins anew, and whoever had it is free.
    test.done("human", why("T0001-2", "reopen"));
    assert_eq!(test.states("T0001"), "skipped returned todo todo");
    assert_eq!(test.team("java-a")["free"], true);
    let page = test.page("T0001");
    let gone_back = page.tasks[1].events.last().unwrap();
    assert_eq!(gone_back.verb, "重新打开");
}

#[test]
fn an_agent_does_what_its_role_may_with_its_own_task() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_as("T0001-1", "task-investigator"));
    test.agent("task-investigator");
    test.done("study-a", step("T0001-1", "start"));
    let refused = test.refused("study-a", step("T0001-1", "put_back"));
    assert_eq!(
        (refused.error, refused.message.as_str()),
        (
            Code::NotAllowed,
            "task-investigator 不能对 T0001-1 做“退回待办”：可以做的是 human、pm。"
        )
    );
    test.done("study-a", hand_over("T0001-1"));
    // As a checker it may judge, and not this.
    test.done("pm", dispatch("T0001-1"));
    test.done("check-a", step("T0001-1", "pass"));
    test.done("pm", dispatch_as("T0001-2", "feasibility-checker"));
    test.done("check-a", step("T0001-2", "start"));
    test.done("check-a", hand_over("T0001-2"));
    let refused = test.refused("check-a", step("T0001-2", "pass"));
    assert_eq!(refused.error, Code::OwnWork);
}

#[test]
fn a_blocked_task_and_a_blocked_issue_stop_the_work() {
    let mut test = Test::with_issue();
    let other = test.add_issue(json!({ "title": "B" }));
    let study = test.agent("task-investigator");
    test.done("human", begin("T0001-1", &study));
    assert_eq!(
        test.no(flag("T0001-1", " ", None)),
        (Code::ReasonMissing, "标记“受阻”要写原因。".into())
    );
    assert_eq!(
        test.no(flag("T0001-1", "x", Some("T0999"))).0,
        Code::NotFound
    );
    assert_eq!(test.no(flag("T0001-1", "x", Some("#77"))).0, Code::NotFound);
    assert_eq!(
        test.no(flag("T0001-1", "x", Some("T0001-1"))).0,
        Code::BadRequest
    );
    assert_eq!(test.no(flag("T0999", "x", None)).0, Code::NotFound);
    test.done("human", flag("T0001-1", "没有权限", Some("S3 的写权限")));
    assert_eq!(
        test.no(hand_over("T0001-1")),
        (
            Code::Flagged,
            "T0001-1 现在不能“提交评审”：T0001-1 受阻（没有权限）。".into()
        )
    );
    let page = test.page("T0001");
    let own = page.tasks[0].row.flag.clone().unwrap();
    assert_eq!(page.tasks[0].row.state, "doing", "it stays in its column");
    assert_eq!(own.r#for[0].words.as_deref(), Some("S3 的写权限"));
    assert!(page.flag.is_none() && page.tasks[1].row.flag.is_none());
    assert_eq!(refused(&page.tasks[0])[1], ("submit", Some(Need::Free)));
    test.done("human", unflag("T0001-1"));
    assert_eq!(
        test.no(unflag("T0001-1")),
        (Code::NotFound, "T0001-1 没有标记“受阻”。".into())
    );

    test.done("human", flag("T0001", "等它", Some(&other)));
    // Written anew: one flag, the newer reason.
    test.done("human", flag("T0001", "还在等它", Some(&other)));
    let page = test.page("T0001");
    let shown = page.tasks[3].row.flag.clone().unwrap();
    assert!(shown.of_issue);
    assert_eq!(shown.reason.as_deref(), Some("还在等它"));
    assert_eq!(shown.r#for[0].item.as_deref(), Some(other.as_str()));
    assert_eq!(test.no(hand_over("T0001-1")).0, Code::Flagged);
    // Back to its beginning needs no such thing.
    test.done("human", why("T0001-1", "put_back"));
    test.done("human", unflag("T0001"));
    assert!(test.page("T0001").flag.is_none());

    // Others flag only where they have a task.
    test.done("pm", dispatch_as("T0001-1", "task-investigator"));
    test.done(&study, flag("T0001-1", "x", Some("pm")));
    test.done("human", unflag("T0001-1"));
    test.done(&study, start("T0001-1"));
    test.done("human", flag("T0001", "x", None));
    assert_eq!(test.refused(&study, submit("T0001-1")).error, Code::Flagged);
    assert_eq!(
        test.refused(&study, flag(&other, "x", None)).error,
        Code::NotAssigned
    );
}

#[test]
fn what_the_ledger_called_blocked_can_be_taken_away() {
    let mut test = Test::with_issue();
    test.done("pm", state("T0001", IssueState::Doing, None));
    test.done("pm", state("T0001", IssueState::Blocked, Some("x")));
    assert_eq!(test.no(begin("T0001-1", "study-a")).0, Code::Flagged);
    test.done("human", unflag("T0001"));
    assert_eq!(test.item("T0001", &[])["state"], "doing");
}

#[test]
fn the_page_says_what_stops_each_button() {
    let mut test = Test::with_issue();
    let page = test.page("T0001");
    assert_eq!(
        refused(&page.tasks[0]),
        [("start", None), ("leave_out", None)]
    );
    assert_eq!(
        refused(&page.tasks[1]),
        [("start", Some(Need::BeforeDone)), ("leave_out", None)]
    );
    let study = test.agent("task-investigator");
    test.done("human", begin("T0001-1", &study));
    test.done("human", hand_over("T0001-1"));
    let page = test.page("T0001");
    assert_eq!(refused(&page.tasks[0]), [("pass", None), ("return", None)]);
}

#[test]
fn the_later_of_two_changes_is_refused() {
    let mut test = Test::with_issue();
    let study = test.agent("task-investigator");
    test.done("human", begin("T0001-1", &study));
    test.done("human", hand_over("T0001-1"));
    let read = test.item("T0001-1", &[])["version"].clone();
    let pass = shift("T0001-1", json!({ "transition": "pass", "version": read }));
    // Returned and handed over anew: what is to be passed was never seen.
    test.done("human", why("T0001-1", "return"));
    test.done("human", hand_over("T0001-1"));
    let refused = test.refused("human", pass.clone());
    assert_eq!(refused.error, Code::VersionConflict);
    test.done("human", why("T0001-1", "return"));
    let current = test.refused("human", pass).current.unwrap();
    assert_eq!(
        current["state"], "doing",
        "as the screens call it, not `returned`"
    );
    test.done("human", hand_over("T0001-1"));
    assert!(refused.message.contains("被用户改过"), "{refused}");
    assert_eq!(refused.current.unwrap()["state"], "review");
    // Of two who do the same the second finds another state.
    test.done("human", step("T0001-1", "pass"));
    assert_eq!(test.no(step("T0001-1", "pass")).0, Code::BadTransition);

    let day = "2027-01-02";
    test.done("human", goal(day, "一", None));
    let read = test.item(day, &[])["version"].as_i64();
    test.done("human", goal(day, "二", read));
    let refused = test.refused("human", goal(day, "三", read));
    assert_eq!(refused.error, Code::VersionConflict);
    assert_eq!(refused.current.unwrap()["goal"], "二");
    // Another field was changed since: no matter.
    test.done("human", choose(day, "T0001", None));
    assert_eq!(test.item(day, &[])["goal"], "二");
}

#[test]
fn an_issue_stands_in_one_sprint_and_a_running_one_asks_why() {
    let mut test = Test::with_issue();
    let (one, two) = ("2026-12-31", "2027-01-01");
    let open = |test: &Test, day: &str| {
        let tasks = test.store.reader().unwrap().sprint(day).unwrap()["issues"].clone();
        let open = tasks.as_array().unwrap().iter();
        open.filter(|t| t["outcome"].is_null()).count()
    };
    test.done("human", choose(one, "T0001", None));
    test.done("human", choose(two, "T0001", None));
    assert_eq!((open(&test, one), open(&test, two)), (0, 1));
    test.done("human", choose(one, "T0001", None));
    test.done("human", goal(one, "推送", None));
    test.done(
        "human",
        Request::StartSprint {
            sprint: one.into(),
            version: None,
        },
    );
    assert_eq!(test.item("T0001", &[])["sprint"], one);

    // Out of the running one, whose goal stands.
    let words = "Sprint 2026-12-31 已经开始，目标已定：加入或移出事项要写原因。";
    assert_eq!(
        test.no(choose(two, "T0001", None)),
        (Code::SprintScope, words.into())
    );
    assert_eq!(
        (open(&test, one), open(&test, two)),
        (1, 0),
        "all or nothing"
    );
    test.done("human", choose(two, "T0001", Some("明天做")));
    assert_eq!((open(&test, one), open(&test, two)), (0, 1));
    assert_eq!(test.item("T0001", &[])["sprint"], Value::Null);
    assert_eq!(test.no(choose(one, "T0001", None)).0, Code::SprintScope);
    test.done("human", choose(one, "T0001", Some("还是今天")));
    let out = |why: Option<&str>| Request::UnchooseIssue {
        sprint: one.into(),
        issue: "T0001".into(),
        why: why.map(Into::into),
        version: None,
    };
    assert_eq!(test.no(out(None)).0, Code::SprintScope);
    test.done("human", out(Some("不急")));
    assert_eq!(open(&test, one), 0);
    let asked = pm_core::BacklogQuestion::default();
    let backlog = test.screen(|r, a| r.backlog(&asked, a));
    assert!(backlog.sprints.iter().all(|s| s.issues.is_empty()));
    assert_eq!(backlog.backlog.issues[0].id, "T0001");
}

#[test]
fn a_sprint_is_started_and_ended_by_hand() {
    let mut test = Test::with_issue();
    test.in_the_afternoon();
    // START is 2026-12-31 after 09:00.
    let (today, next, later) = ("2026-12-31", "2027-01-01", "2027-01-03");
    let start = |day: &str| Request::StartSprint {
        sprint: day.into(),
        version: None,
    };
    assert_eq!(
        test.no(start(today)),
        (
            Code::SprintScope,
            "Sprint 2026-12-31 还没有事项，不能开始。".into()
        )
    );
    test.done("human", goal(today, "推送", None));
    assert_eq!(test.no(start(today)).0, Code::SprintScope);
    test.done("human", choose(today, "T0001", None));
    test.done("human", start(today));
    let other = test.add_issue(json!({ "title": "B" }));
    test.done("human", choose(next, &other, None));
    test.done("human", choose(later, &other, None));
    assert_eq!(
        test.no(start(later)),
        (
            Code::BadTransition,
            "Sprint 2026-12-31 还在进行，先结束它。".into()
        )
    );
    assert_eq!(test.no(end(next)).0, Code::BadTransition);

    test.done("human", end(today));
    let over = test.item(today, &[]);
    let now = test.now.load(Ordering::SeqCst);
    assert_eq!(
        (
            &over["state"],
            &over["reached"],
            &over["reason"],
            &over["to"]
        ),
        (&json!("closed"), &json!(1), &json!("都做完了"), &json!(now))
    );
    // What is not done is in the backlog, its state as it was.
    let issue = test.item("T0001", &[]);
    assert_eq!(
        (&issue["sprint"], &issue["state"]),
        (&Value::Null, &json!("todo"))
    );
    assert_eq!(test.no(end(today)).0, Code::BadTransition);
    assert_eq!(test.no(start(today)).0, Code::BadTransition);

    // The clock begins none before its time, and leaves alone what was begun by hand.
    test.done("server", Request::Clock {});
    let state = |test: &Test, day: &str| test.item(day, &[])["state"].clone();
    assert_eq!(
        test.no(start(later)),
        (
            Code::BadTransition,
            "Sprint 2027-01-03 最早可以提前一天开始。".into()
        )
    );
    let there = ["2027-01-01 next", "2027-01-03 planned"];
    assert_eq!(test.sprints(), there, "that of today is over");
    test.done("human", choose(next, &other, None));
    test.done("human", start(next));
    test.done("server", Request::Clock {});
    // It is the running one, a day before its time.
    assert_eq!(
        test.sprints(),
        [
            "2027-01-01 running",
            "2027-01-02 next",
            "2027-01-03 planned"
        ]
    );
    assert_eq!(
        (state(&test, today), state(&test, next)),
        (json!("closed"), json!("active"))
    );
    test.later(DAY);
    test.done("server", Request::Clock {});
    assert_eq!(state(&test, next), "active");
    test.later(DAY);
    test.done("server", Request::Clock {});
    assert_eq!(state(&test, next), "closed");

    // An agent of the team plans no sprint.
    test.agent("java-engineer");
    test.done("pm", dispatch_as("T0001-1", "task-investigator"));
    assert_eq!(test.refused("study-a", end(later)).error, Code::NotAllowed);
}

/// Every task of an issue as `software` has them, by the user.
fn done_by_the_user(test: &mut Test, issue: &str) {
    for n in 1..=4 {
        test.done("human", why(&format!("{issue}-{n}"), "leave_out"));
    }
    let last = format!("{issue}-4");
    test.done("human", why(&last, "take_back"));
    let java = test.agent("java-engineer");
    test.then(begin(&last, &java));
    test.then(hand_over(&last));
    test.then(step(&last, "pass"));
}

fn wake(test: &Test) -> Vec<String> {
    let agents = Agents(test.folder.path().join("projects"));
    let spool = pm_core::Spool(test.folder.path().join("spool"));
    let now = test.now.load(Ordering::SeqCst);
    let reader = test.store.reader().unwrap();
    let seen = test.store.seen();
    let wake = reader.wake(&seen, &agents, &spool, &[], now).unwrap();
    let words = |l: &Value| {
        let of = |n: &str| l[n].as_str().unwrap().to_owned();
        format!("{} {}: {}", of("kind"), of("item"), of("text"))
    };
    wake["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(words)
        .collect()
}

#[test]
fn what_is_done_and_not_pushed_stays_in_the_sprint_which_ends() {
    let mut test = Test::with_issue();
    let other = test.add_issue(json!({ "title": "B" }));
    let day = "2026-12-31";
    for issue in ["T0001", other.as_str()] {
        test.done("human", choose(day, issue, None));
    }
    test.done(
        "human",
        Request::StartSprint {
            sprint: day.into(),
            version: None,
        },
    );
    done_by_the_user(&mut test, "T0001");
    assert!(test.page("T0001").not_pushed);
    test.done("human", end(day));
    let sprint = test.store.reader().unwrap().sprint(day).unwrap();
    let outcome: Vec<_> = sprint["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| {
            (
                i["issue"].as_str().unwrap().to_owned(),
                i["outcome"].clone(),
            )
        })
        .collect();
    assert_eq!(
        outcome,
        [
            ("T0001".to_owned(), json!("done")),
            (other.clone(), json!("back"))
        ]
    );
    let page = test.page("T0001");
    assert_eq!(
        (page.state.as_str(), page.not_pushed, page.sprint.as_deref()),
        ("done", true, Some(day))
    );
    assert_eq!(test.item(&other, &[])["sprint"], Value::Null);
    // Opened again it is work, and no more of a sprint which is over.
    test.done("human", why("T0001-4", "reopen"));
    assert_eq!(test.page("T0001").sprint, None);
}

#[test]
fn a_flag_which_waited_for_an_issue_is_told_and_stays() {
    let mut test = Test::with_issue();
    let other = test.add_issue(json!({ "title": "B" }));
    test.done("human", flag("T0001", "同一个文件", Some(&other)));
    test.done("human", flag("T0001-2", "没有权限", None));
    let lines = wake(&test);
    let has = |lines: &[String], line: &str| lines.iter().any(|l| l == line);
    assert!(
        has(
            &lines,
            &format!("PAUSED T0001: 同一个文件; waits for {other}")
        ),
        "{lines:?}"
    );
    assert!(has(&lines, "BLOCKED T0001-2: 没有权限"), "{lines:?}");
    // Done, and not pushed yet.
    done_by_the_user(&mut test, &other);
    let lines = wake(&test);
    let line = format!("RESUME T0001: {other} is done: 受阻 can be taken away (同一个文件)");
    assert!(has(&lines, &line), "{lines:?}");
    assert!(test.page("T0001").flag.is_some());
    test.done("human", unflag("T0001"));
    assert!(!wake(&test).iter().any(|l| l.contains(" T0001:")));
}

fn repository(test: &Test) -> String {
    let at = test.folder.path().join("repository");
    std::fs::create_dir_all(&at).unwrap();
    let git = |words: &[&str]| {
        let mut git = std::process::Command::new("git");
        git.arg("-C")
            .arg(&at)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"]);
        let out = git.args(words).output().unwrap();
        assert!(out.status.success(), "{words:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["commit", "-q", "--allow-empty", "-m", "a"]);
    git(&["rev-parse", "main"])
}

#[test]
fn the_push_takes_the_commit_or_the_tip_of_main() {
    for given in [Some("abc1234"), None] {
        let mut test = Test::with_issue();
        test.ready("T0001");
        test.done(
            "pm",
            Request::OpenDelivery {
                open: OpenDelivery::default(),
            },
        );
        std::fs::write(test.folder.path().join("ledger/it/B001.md"), "").unwrap();
        let push = shift(
            "B001-5",
            json!({ "transition": "push", "commit": given, "confirm": ["docs-read", "precheck-clean"] }),
        );
        assert_eq!(
            test.no(push.clone()),
            (
                Code::DeliveryUnfinished,
                "B001 还不能推送：集成用例、合并、集成测试、文档检查还没有完成。".into()
            )
        );
        let page = test.page("B001");
        assert_eq!(
            refused(&page.tasks[4]),
            [("push", Some(Need::BeforeDone)), ("leave_out", None)]
        );
        assert_eq!(test.no(step("B001-2", "start")).0, Code::TaskOrder);
        assert_eq!(test.no(step("B001-6", "start")).0, Code::NotFound);
        for n in 1..5 {
            test.done("human", why(&format!("B001-{n}"), "leave_out"));
        }
        assert_eq!(test.states("B001"), "skipped skipped skipped skipped todo");
        let commit = match given {
            Some(commit) => commit.to_owned(),
            None => {
                assert_eq!(
                    test.no(push.clone()),
                    (
                        Code::SummaryMissing,
                        "读不到 main 的最新提交：请写上推送的提交号。".into()
                    )
                );
                repository(&test)
            }
        };
        let done = test.done("human", push.clone());
        assert_eq!(done.more["commit"], commit.as_str());
        assert_eq!(test.item("B001", &[])["commit"], commit.as_str());
        let page = test.page("T0001");
        assert_eq!((page.not_pushed, page.pushed.is_some()), (false, true));
        assert_eq!(test.no(push).0, Code::BadTransition);
    }
}

#[test]
fn a_delivery_without_its_push_is_given_up() {
    let mut test = Test::with_issue();
    test.ready("T0001");
    test.done(
        "pm",
        Request::OpenDelivery {
            open: OpenDelivery::default(),
        },
    );
    assert_eq!(test.no(step("B001-5", "leave_out")).0, Code::ReasonMissing);
    test.done("human", why("B001-5", "leave_out"));
    assert_eq!(test.item("B001", &[])["state"], "given_up");
    assert!(test.page("T0001").not_pushed);
}

#[test]
fn an_issue_which_somebody_moved_meanwhile_stays_there() {
    let mut test = Test::with_issue();
    let version = test.item("T0001", &[])["version"].as_i64();
    test.done("pm", choose("2027-01-01", "T0001", None));
    let late = Request::ChooseIssue {
        sprint: "2027-01-02".into(),
        issue: "T0001".into(),
        why: None,
        version,
    };
    let refused = test.refused("human", late);
    assert_eq!(refused.error, Code::VersionConflict);
    assert_eq!(refused.current.unwrap()["sprint"], "2027-01-01");
}

#[test]
fn a_sprint_which_was_ended_meanwhile_takes_nothing() {
    let mut test = Test::with_issue();
    let day = "2026-12-31";
    test.done("human", choose(day, "T0001", None));
    let version = test.item(day, &[])["version"].as_i64();
    test.done(
        "human",
        Request::StartSprint {
            sprint: day.into(),
            version,
        },
    );
    let late = Request::EndSprint {
        sprint: day.into(),
        reached: true,
        why: None,
        version,
    };
    assert_eq!(test.no(late).0, Code::VersionConflict);
}

#[test]
fn the_first_sprint_begun_and_ended_before_its_day_brings_no_other() {
    let mut test = Test::with_issue();
    test.in_the_afternoon();
    let day = "2027-01-01";
    test.done("human", choose(day, "T0001", None));
    test.done(
        "human",
        Request::StartSprint {
            sprint: day.into(),
            version: None,
        },
    );
    test.later(600);
    test.done("human", end(day));
    test.done("server", Request::Clock {});
    assert_eq!(
        test.sprints(),
        ["2027-01-02 next", "2027-01-02 planned"][..1]
    );
}

#[test]
fn a_verdict_is_that_of_the_reviewer_who_was_given_it() {
    let mut test = Test::with_issue();
    let other = test.add_issue(json!({ "title": "B" }));
    test.write("T0001-1", "task-investigator");
    test.write(&format!("{other}-1"), "task-investigator");
    // A checker, but of the other issue.
    let checker = test.done("pm", dispatch(&format!("{other}-1"))).more["user"]
        .as_str()
        .unwrap()
        .to_owned();
    for asked in [step("T0001-1", "pass"), why("T0001-1", "return")] {
        assert_eq!(test.refused(&checker, asked).error, Code::NotAssigned);
    }
    test.done(&checker, step(&format!("{other}-1"), "pass"));
    // The user was given none, and may.
    test.done("human", step("T0001-1", "pass"));
}

#[test]
fn a_task_taken_back_puts_its_issue_into_work_again() {
    for pushed in [false, true] {
        let mut test = Test::with_issue();
        test.done("human", why("T0001-1", "leave_out"));
        for (n, role) in [
            (2, "internal-designer"),
            (3, "java-engineer"),
            (4, "java-engineer"),
        ] {
            test.write(&format!("T0001-{n}"), role);
            test.review(&format!("T0001-{n}"));
        }
        test.done("pm", state("T0001", IssueState::MergeQueue, None));
        let join = Request::Join {
            issue: "T0001".into(),
            commit: "abc".into(),
        };
        test.done("pm", join);
        if pushed {
            delivery_of_all(&mut test);
            test.done("human", push(None, &["docs-read", "precheck-clean"]));
            assert_eq!(test.item("T0001", &[])["state"], "done");
        }
        test.done("human", why("T0001-1", "take_back"));
        let issue = test.item("T0001", &[]);
        assert_eq!(
            (&issue["state"], &issue["joined_commit"], &issue["finished"]),
            (&json!("doing"), &Value::Null, &Value::Null)
        );
        assert_eq!(test.page("T0001").state, "doing");
    }
}

/// B001 with every issue which is through; its own tasks are left out.
fn delivery_of_all(test: &mut Test) {
    repository(test);
    let open = OpenDelivery::default();
    test.done("pm", Request::OpenDelivery { open });
    for n in 1..=4 {
        test.done("human", why(&format!("B001-{n}"), "leave_out"));
    }
}

fn push(commit: Option<&str>, confirm: &[&str]) -> Request {
    let by = json!({ "transition": "push", "commit": commit, "confirm": confirm });
    shift("B001-5", by)
}

#[test]
fn a_push_needs_its_confirmations_and_no_blocked_issue() {
    let mut test = Test::with_issue();
    test.ready("T0001");
    delivery_of_all(&mut test);
    let page = test.page("B001");
    let way = &page.tasks[4].transitions[0];
    let asked: Vec<_> = way.confirm.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(asked, ["docs-read", "precheck-clean"]);
    let refused = test.refused("human", push(None, &["docs-read"]));
    assert_eq!(
        (refused.error, refused.message.as_str(), refused.details),
        (
            Code::ConfirmMissing,
            "要先确认：推送前的检查没有问题。",
            vec!["precheck-clean".to_owned()]
        )
    );
    let all = ["docs-read", "precheck-clean"];
    for (item, words) in [
        ("T0001", "B001 还不能推送：T0001 受阻（结果不对）。"),
        ("B001", "B001 还不能推送：B001 受阻（结果不对）。"),
    ] {
        test.done("human", flag(item, "结果不对", None));
        assert_eq!(test.no(push(None, &all)), (Code::Flagged, words.into()));
        let by_command = Request::PushDelivery {
            delivery: "B001".into(),
            commit: "abc".into(),
            confirm: all.map(Into::into).to_vec(),
        };
        assert_eq!(test.refused("pm", by_command).error, Code::Flagged);
        let page = test.page("B001");
        assert_eq!(page.tasks[4].transitions[0].refused, Some(Need::Free));
        test.done("human", unflag(item));
    }
    test.done("human", push(None, &all));
    let kept = test.item("B001", &[])["confirmed"].clone();
    assert_eq!(kept, json!(json!(all).to_string()));
}

#[test]
fn a_blocked_issue_makes_the_integration_test_due_again() {
    let mut test = Test::with_issue();
    test.ready("T0001");
    test.done(
        "pm",
        Request::OpenDelivery {
            open: OpenDelivery::default(),
        },
    );
    std::fs::write(test.folder.path().join("ledger/it/B001.md"), "").unwrap();
    test.write("B001-1", "integration-designer");
    test.review("B001-1");
    test.done("human", why("B001-2", "leave_out"));
    let tester = test.agent("merge-tester");
    test.done("human", begin("B001-3", &tester));
    let points = [
        "compile-check-rust",
        "compile-check-java",
        "full-test-green",
        "output-read",
    ];
    let submit = |confirm: &[&str]| {
        let by = json!({ "transition": "submit", "what": "全绿", "confirm": confirm });
        shift("B001-3", by)
    };
    assert_eq!(test.no(submit(&points[1..])).0, Code::ConfirmMissing);
    test.done("human", submit(&points));
    test.done("human", step("B001-3", "pass"));
    assert_eq!(test.states("B001"), "done skipped done todo todo");
    test.done("human", flag("T0001", "结果不对", None));
    assert_eq!(test.states("B001"), "done skipped todo todo todo");
}

/// Each task of a delivery has one number: that of the board, of the verbs of the agents and of its row.
#[test]
fn a_whole_delivery_by_the_numbers_of_the_board() {
    let mut test = Test::with_issue();
    test.ready("T0001");
    let open = OpenDelivery::default();
    test.done("pm", Request::OpenDelivery { open });
    std::fs::write(test.folder.path().join("ledger/it/B001.md"), "").unwrap();
    let kinds = [
        ("itdesign", "integration-designer"),
        ("merge", "merge-tester"),
        ("it", "merge-tester"),
        ("docscheck", "docs-writer"),
        ("push", ""),
    ];
    for (n, (kind, role)) in (1..).zip(kinds) {
        let task = format!("B001-{n}");
        let row = test.item(&task, &[]);
        assert_eq!((&row["id"], &row["key"]), (&json!(task), &json!(kind)));
        // 受阻 is at this one and at no other.
        test.done("human", flag(&task, "等机器", None));
        let page = test.page("B001");
        let flagged: Vec<_> = page
            .tasks
            .iter()
            .filter(|t| t.row.flag.is_some())
            .map(|t| t.row.id.as_str())
            .collect();
        assert_eq!(flagged, [task.as_str()]);
        assert_eq!(page.tasks[n - 1].row.kind.id, kind);
        if kind == "push" {
            let bare = step(&task, "push");
            assert_eq!(test.no(bare).0, Code::Flagged);
            test.done("human", unflag(&task));
            repository(&test);
            test.done("human", push(None, &["docs-read", "precheck-clean"]));
            continue;
        }
        let user = test.agent(role);
        assert_eq!(test.no(begin(&task, &user)).0, Code::Flagged);
        test.done("human", unflag(&task));
        test.done("human", begin(&task, &user));
        let ways = test.page("B001").tasks[n - 1].transitions.clone();
        let submit = ways.iter().find(|t| t.id == "submit").unwrap();
        let confirm: Vec<_> = submit.confirm.iter().map(|c| c.id.clone()).collect();
        let submit = json!({ "transition": "submit", "what": "做完了", "confirm": confirm });
        test.done("human", shift(&task, submit));
        if matches!(kind, "itdesign" | "it") {
            assert_eq!(test.item(&task, &[])["state"], "review");
            test.done("human", step(&task, "pass"));
        }
        assert_eq!(test.item(&task, &[])["state"], "done");
        let events = &test.page("B001").tasks[n - 1].events;
        assert!(!events.is_empty(), "{task}");
    }
    assert_eq!(test.item("B001", &[])["state"], "pushed");
    assert!(test.page("T0001").pushed.is_some());
    test.tables();
}

/// A part which is 完成 goes with its parent; an open one is work of its own, and only named.
#[test]
fn the_parts_of_what_is_pushed() {
    let mut test = Test::with_issue();
    test.ready("T0001");
    let parent = |of: &str| json!({ "title": "B", "parent": of });
    let done = test.add_issue(parent("T0001-3"));
    let below = test.add_issue(parent(&done));
    let open = test.add_issue(parent("T0001"));
    let blocked = test.add_issue(parent(&open));
    done_by_the_user(&mut test, &done);
    done_by_the_user(&mut test, &below);
    // 完成, and never joined into next: it stays.
    let alone = test.add_issue(parent("T0001"));
    done_by_the_user(&mut test, &alone);
    let join = |issue: &str| Request::Join {
        issue: issue.into(),
        commit: "abc".into(),
    };
    test.done("human", join(&done));
    test.done("human", join(&below));
    test.done("human", flag(&blocked, "等机器", None));
    delivery_of_all(&mut test);
    let page = test.page("B001");
    let way = page.tasks[4].transitions[0].clone();
    let hint = format!(
        "还没有完成的拆分：{open}、{blocked}；完成了但没有合入 next、不会一起推送的拆分：{alone}"
    );
    assert_eq!((way.id.as_str(), way.refused), ("push", None));
    assert_eq!(way.hint, Some(hint));

    let all = ["docs-read", "precheck-clean"];
    // It would be pushed as well, so its 受阻 counts.
    test.done("human", flag(&done, "结果不对", None));
    assert_eq!(test.no(push(None, &all)).0, Code::Flagged);
    test.done("human", unflag(&done));
    let pushed = test.done("human", push(None, &all));
    assert_eq!(pushed.more["parts"], json!([done, below]));
    for issue in ["T0001", &done, &below] {
        let page = test.page(issue);
        assert_eq!((page.not_pushed, page.pushed.is_some()), (false, true));
        assert_eq!(page.delivery.as_deref(), Some("B001"), "{issue}");
    }
    for issue in [&open, &blocked] {
        assert_eq!(test.item(issue, &[])["state"], "todo");
        assert_eq!(test.page(issue).delivery, None);
    }
    let page = test.page(&alone);
    assert_eq!(
        (page.not_pushed, page.pushed, page.delivery),
        (true, None, None)
    );
    test.tables();
}

/// An old page or a request by hand gets no further than the board, which has no button there.
#[test]
fn the_tasks_of_a_pushed_delivery_stay_as_they_are() {
    for given_up in [false, true] {
        let mut test = Test::with_issue();
        test.ready("T0001");
        delivery_of_all(&mut test);
        if given_up {
            test.done("human", why("B001-5", "leave_out"));
        } else {
            test.done("human", push(None, &["docs-read", "precheck-clean"]));
        }
        let words = "B001 已经推送或已经放弃，它的任务不能再改。";
        for asked in [why("B001-3", "take_back"), step("B001-3", "start")] {
            assert_eq!(test.no(asked), (Code::BadTransition, words.into()));
        }
    }
}

/// The types which the workflow names kinds of.
fn with_all_types() -> Test {
    let mut test = Test::with_issue();
    test.all_types();
    test
}

/// A task stays in a state which only `workflow.toml` has, until it is moved on.
#[test]
fn a_task_keeps_its_exact_state() {
    let mut test = with_all_types();
    let load = |text: String| Request::LoadWorkflow { text };
    test.done("server", load(with_to_test()));
    let user = test.agent("task-investigator");
    let state = |test: &Test| {
        let row = test.page("T0001").tasks[0].row.clone();
        (row.state, row.since)
    };
    test.then(begin("T0001-1", &user));
    test.then(step("T0001-1", "built"));
    let now = test.now.load(Ordering::SeqCst);
    assert_eq!(state(&test), ("totest".into(), Some(now)));
    assert_eq!(test.item("T0001-1", &[])["state"], "doing");
    let page = test.page("T0001");
    let ways: Vec<_> = refused(&page.tasks[0]).iter().map(|t| t.0).collect();
    assert_eq!(ways, ["tested", "back"]);
    // From the page and by the verb of the agent the same way.
    assert_eq!(
        test.no(hand_over("T0001-1")),
        (
            Code::BadTransition,
            "T0001-1 现在是“待测”，不能“提交评审”。可以做的：测完送审、接着做。".into()
        )
    );
    // A new file: the state is another, of the same category; else it is refused.
    let renamed = with_to_test().replace("\"totest\"", "\"for-test\"");
    let told = |to: &str| format!("{renamed}\n[replaced]\ntotest = \"{to}\"\n");
    let refused = test.refused("server", load(told("review")));
    assert_eq!(
        refused.message,
        "workflow.toml: T0001-1 is in totest, and review is no state of the same category in the workflow default."
    );
    assert_eq!(state(&test).0, "totest");
    test.done("server", load(told("for-test")));
    assert_eq!(state(&test).0, "for-test");
    test.then(step("T0001-1", "back"));
    assert_eq!(state(&test).0, "doing");
    test.then(step("T0001-1", "built"));
    // Whatever else moves it, takes it out of there.
    let what = json!({ "transition": "tested", "what": "写完了" });
    test.then(shift("T0001-1", what));
    assert_eq!(state(&test).0, "review");
    assert_eq!(test.item("T0001-1", &[])["workflow_state"], Value::Null);
    test.tables();
}

/// The verbs of the agents go the ways of the workflow too.
#[test]
fn a_verb_does_not_jump_over_a_state() {
    let mut test = with_all_types();
    // Only what was tested is handed over.
    let submitted = "label = \"提交评审\"\nfrom = [\"doing\"]";
    let text = with_to_test().replacen(submitted, &submitted.replace("doing", "totest"), 1);
    test.done("server", Request::LoadWorkflow { text });
    let user = test.done("pm", dispatch("T0001-1")).more["user"].clone();
    let user = user.as_str().unwrap();
    test.done(user, start("T0001-1"));
    let refused = test.refused(user, submit("T0001-1"));
    assert_eq!(
        (refused.error, refused.message.as_str()),
        (
            Code::BadTransition,
            "T0001-1 study is 进行中, and no transition leads from there to 评审中. It is moved first, by one of built (可以测了), put_back (退回待办), leave_out (不做)."
        )
    );
    test.done(user, step("T0001-1", "built"));
    test.done(user, submit("T0001-1"));
    assert_eq!(test.states("T0001"), "review todo todo todo");
}
