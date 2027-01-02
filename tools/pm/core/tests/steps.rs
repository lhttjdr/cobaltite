//! Tasks, assignments, runs and templates (DESIGN.md, 2.2 to 2.6, 4.1, 4.2, 5).

mod support;

use pm_api::*;
use pm_core::{Permission, Roles, Scope};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use support::*;

fn reviewer_for(task: &str) -> Request {
    Request::Dispatch {
        dispatch: Dispatch {
            task: task.into(),
            duty: Some(Duty::Reviewer),
            ..Dispatch::default()
        },
    }
}

/// T0001-1 in a state, with its author and reviewer where the state has them.
fn at(state: &str) -> Test {
    let mut test = Test::with_issue();
    let task = "T0001-1";
    if state == "skipped" {
        test.done(
            "human",
            Request::Skip {
                task: task.into(),
                why: "a".into(),
            },
        );
        return test;
    }
    test.done("pm", dispatch(task));
    test.done("pm", reviewer_for(task));
    if state == "todo" {
        return test;
    }
    test.done("study-a", start(task));
    match state {
        "doing" => {}
        "blocked" => drop(test.done(
            "study-a",
            Request::Block {
                task: task.into(),
                why: "a".into(),
            },
        )),
        _ => drop(test.done("study-a", submit(task))),
    }
    match state {
        "returned" => {
            test.done("check-a", give_back(task, None));
            test.done("pm", reviewer_for(task));
        }
        "done" => drop(test.done("check-a", pass(task))),
        _ => {}
    }
    assert_eq!(test.item(task, &[])["state"], state);
    test
}

#[test]
fn each_state_of_a_task_and_what_follows() {
    let task = "T0001-1";
    type Follows = &'static [(&'static str, &'static str)];
    let verbs: [(&str, Request, Follows); 8] = [
        (
            "study-a",
            start(task),
            &[
                ("todo", "doing"),
                ("doing", "doing"),
                ("returned", "doing"),
                ("blocked", "doing"),
            ],
        ),
        ("study-a", submit(task), &[("doing", "review")]),
        (
            "study-a",
            Request::Block {
                task: task.into(),
                why: "a".into(),
            },
            &[("doing", "blocked"), ("returned", "blocked")],
        ),
        ("check-a", pass(task), &[("review", "done")]),
        ("check-a", give_back(task, None), &[("review", "returned")]),
        ("human", pass(task), &[("review", "done")]),
        (
            "human",
            give_back(task, None),
            &[("review", "returned"), ("done", "returned")],
        ),
        (
            "human",
            Request::Skip {
                task: task.into(),
                why: "a".into(),
            },
            &[
                ("todo", "skipped"),
                ("doing", "skipped"),
                ("review", "skipped"),
                ("returned", "skipped"),
                ("blocked", "skipped"),
            ],
        ),
    ];
    for from in [
        "todo", "doing", "review", "returned", "blocked", "done", "skipped",
    ] {
        for (user, request, follows) in &verbs {
            let mut test = at(from);
            match follows.iter().find(|(state, _)| *state == from) {
                Some((_, to)) => {
                    test.done(user, request.clone());
                    assert_eq!(
                        test.item(task, &[])["state"],
                        *to,
                        "{from} {user} {request:?}"
                    );
                }
                None => {
                    let refused = test.refused(user, request.clone());
                    let codes = [
                        Code::BadTransition,
                        Code::SubmitFirst,
                        Code::NotAssigned,
                        Code::NoUser,
                    ];
                    assert!(
                        codes.contains(&refused.error),
                        "{from} {user} {request:?}: {refused}"
                    );
                }
            }
        }
    }
}

#[test]
fn each_state_of_an_issue_and_what_follows() {
    use IssueState::*;
    // With all tasks passed, so that only the state decides.
    let ready = |from: IssueState| {
        let mut test = Test::with_issue();
        if from != Todo {
            test.through("T0001", 4);
        }
        if from == Todo {
            (1..=4).for_each(|n| {
                drop(test.done(
                    "human",
                    Request::Skip {
                        task: format!("T0001-{n}"),
                        why: "a".into(),
                    },
                ))
            });
        }
        if !matches!(from, Todo | Doing) {
            test.done("pm", state("T0001", from, Some("a")));
        }
        test
    };
    let follows = [
        (Todo, vec![Doing, Dropped]),
        (Doing, vec![Blocked, MergeQueue, Dropped]),
        (Blocked, vec![Doing, Todo, Dropped]),
        (MergeQueue, vec![Blocked, Dropped]),
        (Dropped, vec![]),
    ];
    for (from, next) in follows {
        for to in IssueState::ALL.iter().filter(|t| **t != from) {
            let mut test = ready(from);
            let request = state("T0001", *to, Some("a"));
            if next.contains(to) {
                test.done("pm", request);
                let issue = test.item("T0001", &[]);
                assert_eq!(
                    (&issue["state"], issue["finished"].is_null()),
                    (&json!(to.name()), *to != Dropped),
                    "{from:?} {to:?}"
                );
            } else {
                assert_eq!(
                    test.refused("pm", request).error,
                    Code::BadTransition,
                    "{from:?} {to:?}"
                );
            }
        }
    }
    // One which needs no push ends by itself, and can be opened again.
    let mut test = Test::new();
    test.add_issue(json!({ "template": "plain" }));
    assert_eq!(test.write("T0001-1", "helper"), "helper-a");
    assert_eq!(
        test.states("T0001"),
        "done todo",
        "without a reviewer it is done when it is submitted"
    );
    assert_eq!(test.team("helper-a")["state"], "free");
    test.review("T0001-2");
    test.done("pm", state("T0001", Done, None));
    assert_eq!(test.item("T0001", &[])["progress"], 100);
    assert_eq!(
        test.refused("pm", state("T0001", Doing, Some("a"))).error,
        Code::BadTransition
    );
    assert_eq!(
        test.refused("pm", state("T0001", Todo, None)).error,
        Code::ReasonMissing
    );
    test.done("pm", state("T0001", Todo, Some("it came back")));
    assert_eq!(test.item("T0001", &[])["finished"], Value::Null);
}

#[test]
fn an_issue_from_the_first_task_to_the_last() {
    let mut test = Test::with_issue();
    let first = test.done("pm", dispatch("T0001-1"));
    assert_eq!(
        (&first.more["user"], &first.more["name"], &first.more["run"]),
        (&json!("study-a"), &json!("调查员甲"), &json!("R0002"))
    );
    assert_eq!(
        (&first.more["issue_state"], &first.more["duty"]),
        (&json!("doing"), &json!("author"))
    );
    test.done("study-a", start("T0001-1"));
    test.later(25 * 60);
    test.done("study-a", submit("T0001-1"));
    assert_eq!(
        (
            &test.team("study-a")["state"],
            &test.team("study-a")["task"]
        ),
        (&json!("waiting"), &json!("T0001-1"))
    );
    test.review("T0001-1");
    assert_eq!(test.team("study-a")["state"], "free");
    let progress = |t: &Test| t.item("T0001", &[])["progress"].as_i64().unwrap();
    assert_eq!(progress(&test), 10);
    for (n, (role, percent)) in [
        ("internal-designer", 40),
        ("runtime-engineer", 75),
        ("runtime-engineer", 95),
    ]
    .into_iter()
    .enumerate()
    {
        test.write(&format!("T0001-{}", n + 2), role);
        test.review(&format!("T0001-{}", n + 2));
        assert_eq!(progress(&test), percent);
    }
    test.done("pm", state("T0001", IssueState::MergeQueue, None));
    let issue = test.item("T0001", &["sessions", "reviews", "users"]);
    let work = &issue["sessions"][0];
    assert_eq!(
        (&work["user"], &work["run"], &work["minutes"]),
        (&json!("study-a"), &json!("R0002"), &json!(25))
    );
    assert_eq!(issue["reviews"].as_array().unwrap().len(), 4);
    assert!(
        issue["users"]
            .as_array()
            .unwrap()
            .iter()
            .all(|u| !u["until"].is_null())
    );
    // The one who wrote the code also tested it, as it was free and knew the issue.
    assert_eq!(
        (&issue["users"][4]["user"], &issue["users"][6]["user"]),
        (&json!("runtime-a"), &json!("runtime-a"))
    );
    assert_eq!(
        test.item("T0001-1", &["links"])["links"][0]["target"],
        "9e041c978"
    );
}

#[test]
fn the_user_who_knows_it_is_taken_first() {
    let mut test = Test::with_issue();
    test.add_issue(json!({}));
    test.add_issue(json!({}));
    let who = |a: &Answer| {
        (
            a.more["user"].as_str().unwrap().to_owned(),
            a.more["why_this_user"].as_str().unwrap().to_owned(),
        )
    };
    test.done("pm", dispatch("T0001-1"));
    assert_eq!(
        who(&test.done("pm", dispatch("T0002-1"))),
        ("study-b".into(), "free for the longest time".into())
    );
    let withdraw = |task: &str| Request::Withdraw {
        task: task.into(),
        user: None,
        why: None,
    };
    test.later(60);
    test.done("pm", withdraw("T0002-1"));
    test.later(60);
    test.done("pm", withdraw("T0001-1"));
    assert_eq!(
        who(&test.done("pm", dispatch("T0003-1"))),
        ("study-c".into(), "free for the longest time".into())
    );
    test.done("pm", withdraw("T0003-1"));
    assert_eq!(
        who(&test.done("pm", dispatch("T0002-1"))),
        ("study-b".into(), "worked at this task before".into())
    );
    // The reviewer who returned it gets the next round.
    test.done("study-b", start("T0002-1"));
    test.done("study-b", submit("T0002-1"));
    test.done("pm", dispatch("T0002-1"));
    test.done("check-a", give_back("T0002-1", None));
    test.member("feasibility-checker");
    assert_eq!(
        (
            &test.team("check-a")["state"],
            &test.team("study-b")["state"]
        ),
        (&json!("free"), &json!("working"))
    );
    test.done("study-b", start("T0002-1"));
    test.done("study-b", submit("T0002-1"));
    assert_eq!(who(&test.done("pm", dispatch("T0002-1"))).0, "check-a");
}

#[test]
fn a_return_goes_to_the_task_at_fault() {
    // The tester finds a fault of the code: its author, who also wrote the test, goes on at once.
    let mut test = Test::with_issue();
    test.through("T0001", 3);
    test.write("T0001-4", "runtime-engineer");
    test.done("pm", dispatch("T0001-4"));
    let run = test.team("runtime-a")["run"].clone();
    let answer = test.done("test-a", give_back("T0001-4", Some("code")));
    assert_eq!(
        (
            &answer.more["round"],
            &answer.more["reopened"],
            &answer.more["goes_on"]
        ),
        (
            &json!(2),
            &json!(["T0001-3", "T0001-4"]),
            &json!("runtime-a")
        )
    );
    assert_eq!(test.states("T0001"), "done done returned todo");
    let author = test.team("runtime-a");
    assert_eq!(
        (&author["task"], &author["run"], &author["state"]),
        (&json!("T0001-3"), &run, &json!("working"))
    );
    assert_eq!(
        (
            &test.item("T0001-3", &[])["round"],
            &test.item("T0001-4", &[])["round"]
        ),
        (&json!(2), &json!(2))
    );
    test.done("runtime-a", start("T0001-3"));

    // The author of the code finds a fault of the design: he is not bound any more; the designer was free, and is asked again.
    let answer = test.done("runtime-a", give_back("T0001-3", Some("design")));
    assert_eq!(
        (&answer.more["reopened"], &answer.more["goes_on"]),
        (&json!(["T0001-2", "T0001-3"]), &Value::Null)
    );
    assert_eq!(
        (test.states("T0001"), &test.team("runtime-a")["state"]),
        ("done returned todo todo".into(), &json!("free"))
    );
    assert_eq!(
        (
            &test.item("T0001-2", &[])["round"],
            &test.item("T0001-3", &[])["round"]
        ),
        (&json!(2), &json!(2)),
        "no return of the code"
    );
    let review = test.item("T0001-2", &["reviews"])["reviews"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    assert_eq!(
        (&review["user"], &review["verdict"]),
        (&json!("runtime-a"), &json!("return"))
    );
    assert_eq!(
        test.done("pm", dispatch_as("T0001-2", "internal-designer"))
            .more["user"],
        "designer-a"
    );
    test.done("designer-a", start("T0001-2"));
    test.done("designer-a", submit("T0001-2"));

    // The reviewer of the design finds that the study was wrong.
    test.done("pm", dispatch("T0001-2"));
    test.done("design-a", give_back("T0001-2", Some("study")));
    assert_eq!(
        (test.states("T0001"), &test.team("designer-a")["state"]),
        ("returned todo todo todo".into(), &json!("free"))
    );
}

#[test]
fn what_may_not_be_returned() {
    let mut test = Test::with_issue();
    test.through("T0001", 2);
    test.done("pm", dispatch_as("T0001-3", "runtime-engineer"));
    let refused = test.refused("runtime-a", give_back("T0001-3", None));
    assert_eq!(
        (refused.error, refused.message.as_str()),
        (
            Code::FaultMissing,
            "T0001-3 code is the own task: name the earlier one which is wrong (--fault design)."
        )
    );
    let refused = test.refused("runtime-a", give_back("T0001-3", Some("study")));
    assert_eq!(
        refused.message,
        "study is not opened again from a later task: ask the PM."
    );
    let refused = test.refused("runtime-a", give_back("T0001-3", Some("cooking")));
    assert_eq!(
        refused.message,
        "T0001 has no task cooking. Its tasks: study, design, code, unit."
    );
    assert_eq!(
        test.refused("pm", give_back("T0001-3", Some("design")))
            .error,
        Code::NotAllowed
    );
    test.done("runtime-a", start("T0001-3"));
    test.done("runtime-a", submit("T0001-3"));
    test.done("pm", dispatch("T0001-3"));
    let refused = test.refused("rules-a", give_back("T0001-3", Some("study")));
    assert_eq!(
        refused.message,
        "A return of T0001-3 code goes to: design, code."
    );
    // The reviewer of a later task returns the design, as its author can.
    test.done("rules-a", give_back("T0001-3", Some("design")));
    assert_eq!(test.states("T0001"), "done returned todo todo");
}

#[test]
fn a_return_brings_a_waiting_issue_back_to_work() {
    let mut test = Test::with_issue();
    test.through("T0001", 4);
    test.done("pm", state("T0001", IssueState::MergeQueue, None));
    test.done("human", give_back("T0001-2", None));
    assert_eq!(
        (test.states("T0001"), &test.item("T0001", &[])["state"]),
        ("done returned todo todo".into(), &json!("doing"))
    );
}

/// The PM's way back, from work, from `merge-queue` and from `done`.
#[test]
fn the_pm_opens_a_passed_task_again() {
    let reopen = |task: &str, why: &str| Request::Reopen {
        task: task.into(),
        why: why.into(),
    };
    let mut test = Test::with_issue();
    test.through("T0001", 4);
    assert_eq!(
        test.refused("pm", reopen("T0001-3", " ")).error,
        Code::ReasonMissing
    );
    assert_eq!(
        test.refused("test-a", reopen("T0001-3", "a")).error,
        Code::NoUser
    );
    test.done("pm", state("T0001", IssueState::MergeQueue, None));
    test.done(
        "pm",
        Request::Join {
            issue: "T0001".into(),
            commit: "abc".into(),
        },
    );
    let answer = test.done("pm", reopen("T0001-3", "next has another form of it"));
    assert_eq!(
        (
            &answer.more["round"],
            &answer.more["reopened"],
            &answer.more["delivery"]
        ),
        (&json!(2), &json!(["T0001-3", "T0001-4"]), &Value::Null)
    );
    let issue = test.item("T0001", &["reviews"]);
    assert_eq!(
        (
            test.states("T0001"),
            &issue["state"],
            &issue["joined_commit"]
        ),
        (
            "done done returned todo".into(),
            &json!("doing"),
            &Value::Null
        )
    );
    assert_eq!(
        issue["reviews"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["verdict"] == "pass")
            .count(),
        4,
        "what was passed stays, and there is no return"
    );
    assert_eq!(
        test.refused("pm", reopen("T0001-3", "a")).message,
        "T0001-3 code is returned: only a task which has passed is opened again."
    );
    // The one who wrote it is taken again. Two of these are no second return: no cause is asked for.
    let again = |test: &mut Test| {
        assert_eq!(test.write("T0001-3", "runtime-engineer"), "runtime-a");
        test.review("T0001-3");
        test.write("T0001-4", "runtime-engineer");
        test.review("T0001-4");
    };
    again(&mut test);
    test.done("pm", reopen("T0001-3", "once more"));
    again(&mut test);

    // The study, which a designer found wrong.
    test.done("pm", reopen("T0001-1", "the pages say otherwise"));
    assert_eq!(test.states("T0001"), "returned todo todo todo");

    // From done.
    let id = test.add_issue(json!({ "template": "plain" }));
    test.write("T0002-1", "helper");
    test.review("T0002-2");
    test.done("pm", state(&id, IssueState::Done, None));
    test.done("pm", reopen("T0002-1", "it came back"));
    let issue = test.item(&id, &[]);
    assert_eq!(
        (test.states(&id), &issue["state"], &issue["finished"]),
        ("returned todo".into(), &json!("doing"), &Value::Null)
    );
    test.done("pm", state(&id, IssueState::Dropped, Some("a")));
    assert_eq!(
        test.refused("pm", reopen("T0002-1", "a")).error,
        Code::BadTransition
    );
    test.tables();
}

#[test]
fn only_the_human_leaves_out_what_was_begun() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch("T0001-1"));
    test.done("study-a", start("T0001-1"));
    let skip = Request::Skip {
        task: "T0001-1".into(),
        why: "known".into(),
    };
    assert_eq!(test.refused("pm", skip.clone()).error, Code::NotAllowed);
    test.done("human", skip.clone());
    assert_eq!(
        (test.states("T0001"), &test.team("study-a")["state"]),
        ("skipped todo todo todo".into(), &json!("free"))
    );
    test.write("T0001-2", "internal-designer");
    test.review("T0001-2");
    assert_eq!(
        test.refused(
            "human",
            Request::Skip {
                task: "T0001-2".into(),
                why: "a".into()
            }
        )
        .error,
        Code::BadTransition,
        "it has passed"
    );
}

/// The PM leaves out only what the template names for a small issue: no review and no test waits for its good will.
#[test]
fn the_pm_leaves_out_only_the_study_of_a_small_issue() {
    let mut test = Test::with_issue();
    let skip = |n: usize| Request::Skip {
        task: format!("T0001-{n}"),
        why: "a".into(),
    };
    for n in 1..=4 {
        assert_eq!(test.refused("pm", skip(n)).error, Code::NotAllowed, "{n}");
    }
    test.done("pm", set("T0001", json!({ "version": 2, "small": true })));
    test.done("pm", skip(1));
    for n in 2..=4 {
        let refused = test.refused("pm", skip(n));
        assert!(
            refused
                .message
                .contains(": only the study of a small issue"),
            "{refused}"
        );
    }
    for n in 2..=4 {
        test.done("human", skip(n));
    }
    test.done("pm", state("T0001", IssueState::Doing, None));
    test.done("pm", state("T0001", IssueState::MergeQueue, None));
}

#[test]
fn withdrawing_asks_whom_when_there_are_two() {
    let mut test = Test::with_issue();
    test.write("T0001-1", "task-investigator");
    test.done("pm", dispatch("T0001-1"));
    let withdraw = |user: Option<&str>| Request::Withdraw {
        task: "T0001-1".into(),
        user: user.map(Into::into),
        why: None,
    };
    assert_eq!(
        test.refused("pm", withdraw(None)).message,
        "T0001-1 study has study-a (author) and check-a (reviewer): name the one to withdraw."
    );
    test.done("pm", withdraw(Some("check-a")));
    assert_eq!(
        (
            &test.team("study-a")["state"],
            &test.team("check-a")["state"]
        ),
        (&json!("waiting"), &json!("free"))
    );
    test.done("pm", withdraw(None));
}

#[test]
fn the_brief_is_the_brief_with_a_space_too() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch("T0001-1"));
    let append = |name: &str| Request::AppendSection {
        item: "T0001".into(),
        name: name.into(),
        text: "a".into(),
    };
    assert_eq!(
        test.refused("study-a", append(" Brief ")).error,
        Code::NotAllowed
    );
    test.done("study-a", append("Result "));
    test.done("study-a", append("Result"));
    let sections = test.item("T0001", &["sections"])["sections"].clone();
    assert_eq!(
        (
            sections.as_array().unwrap().len(),
            &sections[0]["name"],
            &sections[0]["text"]
        ),
        (1, &json!("Result"), &json!("a\na"))
    );
}

#[test]
fn a_task_which_is_submitted_again_opens_the_later_ones() {
    let mut test = Test::with_issue();
    test.through("T0001", 1);
    test.write("T0001-2", "internal-designer");
    test.done("human", give_back("T0001-1", None));
    assert_eq!(
        (test.states("T0001"), &test.team("designer-a")["state"]),
        ("returned todo todo todo".into(), &json!("free"))
    );
    test.done("pm", dispatch("T0001-1"));
    test.done("study-a", start("T0001-1"));
    test.done("study-a", submit("T0001-1"));
    assert_eq!(test.states("T0001"), "review todo todo todo");
}

#[test]
fn a_blocked_issue_frees_its_users_and_goes_on() {
    let mut test = Test::with_issue();
    test.write("T0001-1", "task-investigator");
    test.done("pm", dispatch("T0001-1"));
    test.done("pm", state("T0001", IssueState::Blocked, Some("a")));
    assert_eq!(
        (
            &test.team("study-a")["state"],
            &test.team("check-a")["state"]
        ),
        (&json!("free"), &json!("free"))
    );
    assert_eq!(
        test.refused("pm", dispatch("T0001-1")).message,
        "T0001 is blocked: a task of it cannot be dispatched."
    );
    test.done("pm", state("T0001", IssueState::Doing, None));
    test.review("T0001-1");
}

#[test]
fn a_token_is_void_when_its_run_is_over_and_stands_nowhere() {
    let mut test = Test::with_issue();
    let token = |a: &Answer| a.more["token"].as_str().unwrap().to_owned();
    let mut tokens = vec![token(&test.done("pm", dispatch("T0001-1")))];
    assert_eq!(tokens[0].len(), "R0002.".len() + 24);
    let works = |test: &mut Test, token: &str| {
        let Some(who) = test.store.identify(token).unwrap() else {
            return false;
        };
        test.store
            .change(
                &who,
                None,
                &Request::Comment {
                    item: "T0001".into(),
                    text: "a".into(),
                },
                None,
            )
            .is_ok()
    };
    assert!(works(&mut test, &tokens[0]));
    assert!(
        !works(&mut test, &tokens[0].replace("R0002", "R0001")),
        "of another run"
    );
    assert!(!works(&mut test, "R0002.") && !works(&mut test, "R0002") && !works(&mut test, ""));
    // A new run for the same user.
    tokens.push(token(&test.done(
        "pm",
        Request::NewRun {
            user: "study-a".into(),
        },
    )));
    assert_eq!(
        (works(&mut test, &tokens[0]), works(&mut test, &tokens[1])),
        (false, true)
    );
    // The end of the assignment.
    test.done("study-a", start("T0001-1"));
    test.done("study-a", submit("T0001-1"));
    assert!(works(&mut test, &tokens[1]), "it waits for its review");
    tokens.push(token(&test.done("pm", dispatch("T0001-1"))));
    test.done("check-a", pass("T0001-1"));
    assert_eq!(
        (works(&mut test, &tokens[1]), works(&mut test, &tokens[2])),
        (false, false)
    );
    test.done(
        "pm",
        Request::RetirePerson {
            person: "study-a".into(),
            version: None,
            why: "a".into(),
        },
    );
    assert!(!works(&mut test, &tokens[1]));
    // The PM who takes over.
    tokens.push(token(&test.done("pm", Request::Hello { take_over: true, session: None })));
    tokens.push(token(&test.done("pm", Request::Hello { take_over: true, session: None })));
    assert_eq!(
        (works(&mut test, &tokens[3]), works(&mut test, &tokens[4])),
        (false, true)
    );

    for entry in std::fs::read_dir(test.folder.path())
        .unwrap()
        .flatten()
        .filter(|e| e.path().is_file())
    {
        let bytes = std::fs::read(entry.path()).unwrap();
        for token in &tokens {
            let secret = token.split_once('.').unwrap().1.as_bytes();
            assert!(
                !bytes.windows(secret.len()).any(|w| w == secret),
                "a token stands in {:?}",
                entry.path()
            );
        }
    }
    let reader = test.store.reader().unwrap();
    assert!(
        !reader
            .changes(None, None, 0)
            .unwrap()
            .to_string()
            .contains("token_hash")
    );
}

#[test]
fn a_pm_who_is_quiet_is_replaced() {
    let mut test = Test::with_issue();
    let token = test.done("pm", Request::Hello { take_over: true, session: None }).more["token"]
        .as_str()
        .unwrap()
        .to_owned();
    // A call which only reads is a sign of life too.
    test.later(500);
    test.store.identify(&token).unwrap().unwrap();
    test.later(500);
    assert_eq!(
        test.refused("pm", Request::Hello { take_over: false, session: None })
            .error,
        Code::PmActive
    );
    test.later(100);
    test.done("pm", Request::Hello { take_over: false, session: None });
}

#[test]
fn a_session_which_nobody_ended_is_over_with_the_last_sign_of_life() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch("T0001-1"));
    test.done("study-a", start("T0001-1"));
    test.later(600);
    test.done("study-a", log("T0001-1", "half"));
    test.later(7200);
    test.done(
        "pm",
        Request::NewRun {
            user: "study-a".into(),
        },
    );
    test.done("study-a", start("T0001-1"));
    test.later(300);
    test.done(
        "study-a",
        Request::Stop {
            task: "T0001-1".into(),
        },
    );
    let sessions = test.item("T0001-1", &["sessions"])["sessions"].clone();
    assert_eq!(
        (&sessions[0]["minutes"], &sessions[1]["minutes"]),
        (&json!(10), &json!(5))
    );
}

#[test]
fn the_pm_hands_over_for_an_agent_which_has_ended() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch("T0001-1"));
    test.done("study-a", start("T0001-1"));
    assert_eq!(test.team("study-a")["sign"], Value::Null);
    test.agent_ends("study-a");
    assert_eq!(
        (
            &test.team("study-a")["sign"],
            &test.team("study-a")["agent_finished"]
        ),
        (&json!("LOST"), &json!(true))
    );
    let submit = |for_user: Option<&str>| Request::Submit {
        logs: vec![],
        task: "T0001-1".into(),
        submit: Submit {
            what: "found its commit".into(),
            commits: vec![],
            for_user: for_user.map(Into::into),
            confirm: vec![],
        },
    };
    assert_eq!(
        test.refused("pm", submit(None)).message,
        "Name the user whose agent has ended: --for <user>."
    );
    test.done("pm", submit(Some("study-a")));
    let task = test.item("T0001-1", &["changes"]);
    let last = task["changes"].as_array().unwrap().last().unwrap();
    assert_eq!(
        (&task["submitted_by"], &last["user"], &last["for_user"]),
        (&json!("study-a"), &json!("chief"), &json!("study-a"))
    );
    assert_eq!(
        test.team("study-a")["sign"],
        Value::Null,
        "finished and in review is normal"
    );
    // Nobody else does it for another.
    test.add_issue(json!({}));
    test.done("pm", dispatch("T0002-1"));
    let other = Request::Submit {
        logs: vec![],
        task: "T0002-1".into(),
        submit: Submit {
            what: "a".into(),
            commits: vec![],
            for_user: Some("study-a".into()),
            confirm: vec![],
        },
    };
    assert_eq!(test.refused("study-b", other).error, Code::NotAllowed);
}

#[test]
fn the_history_of_a_task_has_all_that_was_done_with_it() {
    let mut test = Test::with_issue();
    let task = "T0001-1";
    let withdraw = |user: &str| Request::Withdraw {
        task: task.into(),
        user: Some(user.into()),
        why: None,
    };
    let since = test.last_change();
    test.done("pm", dispatch(task));
    test.done("study-a", start(task));
    test.done("study-a", Request::Stop { task: task.into() });
    test.done("study-a", start(task));
    test.done("study-a", submit(task));
    test.done("pm", dispatch(task));
    test.done("pm", withdraw("check-a"));
    test.done("pm", withdraw("study-a"));
    for item in [task, "T0001"] {
        let found = test
            .store
            .reader()
            .unwrap()
            .changes(Some(item), None, since)
            .unwrap();
        let verbs: Vec<_> = found["changes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["verb"].as_str().unwrap())
            .collect();
        assert_eq!(
            verbs,
            [
                "dispatch", "start", "stop", "start", "submit", "dispatch", "withdraw", "withdraw"
            ],
            "{item}"
        );
    }
}

#[test]
fn the_human_hands_over_what_an_author_has() {
    let mut test = Test::with_issue();
    let refused = test.refused("human", submit("T0001-1"));
    assert_eq!(refused.error, Code::NotAssigned);
    let author = test.done("pm", dispatch("T0001-1")).more["user"].clone();
    test.done(author.as_str().unwrap(), start("T0001-1"));
    test.done("human", submit("T0001-1"));
    assert_eq!(test.item("T0001-1", &[])["submitted_by"], author);
}

/// A file with a fault is not kept, and one which leaves out a state says what becomes of its issues (DESIGN.md, 4.1).
#[test]
fn a_faulty_workflow_leaves_the_one_before_in_force() {
    let mut test = Test::new();
    let load = |text: &str| Request::LoadWorkflow { text: text.into() };
    let versions = |t: &Test| {
        let settings = t.tables()["setting"].clone();
        settings.iter().filter(|s| s["name"] == "workflow").count()
    };
    test.done("server", Request::LoadTemplate { text: OPS.into() });
    test.done("server", load(WORKFLOW));
    let unknown = WORKFLOW.replacen("\"rules-reviewer\"", "\"cook\"", 1);
    let refused = test.refused("server", load(&unknown));
    let line = WORKFLOW
        .lines()
        .position(|l| l.contains("\"rules-reviewer\""))
        .unwrap()
        + 1;
    assert_eq!(
        refused.message,
        format!("workflow.toml, line {line}: there is no role cook.")
    );
    let renamed = WORKFLOW.replace("\"review\"", "\"reading\"");
    let renamed = renamed.replace("category = \"reading\"", "category = \"review\"");
    let renamed = renamed.replace("kinds = [\"reading\"", "kinds = [\"review\"");
    let refused = test.refused("pm", load(&renamed));
    assert!(
        refused.message.contains("review was a state until now"),
        "{refused}"
    );
    assert_eq!(versions(&test), 1);
    test.done(
        "pm",
        load(&format!("{renamed}\n[replaced]\nreview = \"reading\"\n")),
    );
    assert_eq!(versions(&test), 2);
    // As it is already: no new version.
    assert_eq!(
        test.done(
            "human",
            load(&format!("{renamed}\n[replaced]\nreview = \"reading\"\n"))
        )
        .change,
        None
    );
}

/// DESIGN.md, 2.6, against `roles.toml`.
#[test]
fn the_permissions_are_those_of_the_design() {
    let roles = Roles::parse(ROLES).unwrap();
    let design = include_str!("../../DESIGN.md");
    let (_, table) = design.split_once("| Permission | Human |").unwrap();
    let sets = [
        "human", "pm", "wbs", "author", "reviewer", "helper", "coach",
    ];
    let rows = [
        ("Create issues and tasks", Permission::Create),
        ("Drop an issue", Permission::State),
        ("Open a passed task again", Permission::State),
        ("Assign, withdraw", Permission::Assign),
        ("Submit a task", Permission::Submit),
        ("Pass or return a task", Permission::Verdict),
        ("Return a passed earlier task", Permission::ReturnEarlier),
        ("Log, result", Permission::Write),
        ("Comment; propose", Permission::Comment),
        ("Marks for the priority", Permission::Mark),
        ("Goal and issues of a sprint", Permission::Plan),
        ("Cancel a sprint", Permission::CancelSprint),
        ("\"First\"", Permission::First),
        ("Exempt an issue", Permission::Waive),
        ("Load types", Permission::Load),
        ("Hold, drain and tidy", Permission::Machines),
    ];
    for (words, permission) in rows {
        let row = table
            .lines()
            .find(|l| l.trim_start_matches("| ").starts_with(words))
            .unwrap_or_else(|| panic!("no row {words}"));
        let cells: Vec<_> = row
            .trim_matches('|')
            .split('|')
            .skip(1)
            .map(str::trim)
            .collect();
        assert_eq!(cells.len(), sets.len(), "{row}");
        for (set, cell) in sets.iter().zip(cells) {
            let expected = match cell {
                // Its improvements are issues with the slice of the findings.
                "no" | "improvements (4.6)" => None,
                "own" | "own retrospective" | "from the own later task" => Some(Scope::Own),
                "for a user whose agent ended" => Some(Scope::Ended),
                "comment" => Some(Scope::All),
                "only as told by the user" => Some(Scope::Told),
                cell if cell.starts_with("yes")
                    || cell.starts_with("with a reason")
                    || cell.starts_with("what is committed") =>
                {
                    Some(Scope::All)
                }
                cell => panic!("{words}, {set}: {cell}"),
            };
            assert_eq!(roles.scope(set, permission), expected, "{words}, {set}");
        }
    }
    // Checks the study, and may also write the design.
    for permission in [
        Permission::Submit,
        Permission::Verdict,
        Permission::ReturnEarlier,
        Permission::Write,
    ] {
        assert_eq!(roles.scope("checker", permission), Some(Scope::Own));
    }
    let set = |role: &str| roles.role[role].set.as_str();
    for role in ["design-reviewer", "rules-reviewer", "test-reviewer"] {
        assert_eq!(set(role), "reviewer");
    }
    for role in [
        "task-investigator",
        "internal-designer",
        "runtime-engineer",
        "web-engineer",
        "manual-researcher",
        "docs-writer",
        "integration-designer",
        "ec2-runner",
        "merge-tester",
    ] {
        assert_eq!(set(role), "author");
    }
}

#[test]
fn roles_which_do_not_fit_are_refused() {
    let mut test = Test::new();
    let cases = [
        (
            ROLES.replace("set = \"helper\"", "set = \"cook\""),
            "roles.toml: the set cook of helper is not there.",
        ),
        (
            ROLES.replace("short = \"java\"", "short = \"J-1\""),
            "roles.toml: short of java-engineer has only small letters and digits: it begins the ids of users.",
        ),
        (
            ROLES
                .lines()
                .filter(|l| !l.starts_with("java-engineer"))
                .collect::<Vec<_>>()
                .join("\n"),
            "roles.toml: the role java-engineer is missing. It has users or a history: leave it in, and retire them.",
        ),
    ];
    for (text, message) in cases {
        assert_eq!(
            test.refused("human", Request::LoadRoles { text, agents: None }).message,
            message
        );
    }
    let refused = test.refused(
        "human",
        Request::LoadRoles {
            text: ROLES.replace("\"waive\"", "\"fly\""),
            agents: None,
        },
    );
    assert!(
        refused.message.contains("unknown variant `fly`"),
        "{refused}"
    );
}

/// An issue of the old ledger has no template (DESIGN.md, 11.1).
#[test]
fn what_has_no_template_says_so() {
    let mut test = Test::with_issue();
    rusqlite_raw(
        &test.path,
        "UPDATE issue SET template = NULL, template_version = NULL",
    );
    let refused = test
        .change("pm", &state("T0001", IssueState::Doing, None))
        .unwrap_err();
    assert_eq!(
        (refused.error, refused.message.as_str()),
        (
            Code::BadRequest,
            "T0001 has no template and so no tasks: it comes from the old ledger, or has not come to its end."
        )
    );
}

/// Roles which an older program took and this one cannot read: good ones can be loaded, and only that.
#[test]
fn roles_which_cannot_be_read_lock_nobody_out() {
    let mut test = Test::with_issue();
    let path = test.path.clone();
    rusqlite_raw(
        &path,
        "UPDATE setting SET text = 'set = 3' WHERE name = 'roles'",
    );
    let refused = test.change("human", &log("T0001", "a")).unwrap_err();
    assert!(
        refused
            .message
            .starts_with("The roles in the database cannot be read, load good ones first"),
        "{refused}"
    );
    let who = Actor {
        user: "server".into(),
        run: None,
    };
    test.store
        .change(&who, None, &Request::LoadRoles { text: ROLES.into(), agents: None }, None)
        .unwrap();
    test.change("human", &log("T0001", "a")).unwrap();
}

/// Writes past the store, as another program could have.
fn rusqlite_raw(path: &std::path::Path, sql: &str) {
    rusqlite::Connection::open(path)
        .unwrap()
        .execute(sql, [])
        .unwrap();
}

/// Every template of this folder, with one issue from its start to its end.
#[test]
fn each_template_goes_from_start_to_end() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../templates");
    let mut names = Vec::new();
    for file in std::fs::read_dir(folder).unwrap().flatten() {
        let mut test = Test::new();
        let text = std::fs::read_to_string(file.path()).unwrap();
        let name = test
            .done("server", Request::LoadTemplate { text: text.clone() })
            .id;
        assert_eq!(file.file_name().to_string_lossy(), format!("{name}.toml"));
        if matches!(name.as_str(), "delivery" | "sprint") {
            names.push(name); // no issues: planning.rs
            continue;
        }
        let id = test.add_issue(json!({ "template": name }));
        // The programs of the checks have tests of their own.
        test.done(
            "pm",
            Request::Waive {
                item: id.clone(),
                rule: Code::CheckFailed,
                why: "a test".into(),
            },
        );
        let template = pm_core::Template::parse(&text).unwrap();
        for (n, task) in (1..).zip(&template.task) {
            let task_id = format!("{id}-{n}");
            for (duty, roles) in [
                (Duty::Author, &task.author),
                (Duty::Reviewer, &task.reviewer),
            ] {
                let Some(role) = roles.first() else { continue };
                let user = test.done("pm", dispatch_as(&task_id, role)).more["user"]
                    .as_str()
                    .unwrap()
                    .to_owned();
                if duty == Duty::Author {
                    test.done(&user, start(&task_id));
                    if task.written {
                        test.done(
                            "human",
                            Request::WriteSection {
                                item: id.clone(),
                                name: "Result".into(),
                                write: WriteSection {
                                    version: None,
                                    text: "Public surface: none\n".into(),
                                },
                            },
                        );
                    }
                    test.done(&user, submit(&task_id));
                } else {
                    test.done(&user, pass(&task_id));
                }
            }
            assert_eq!(test.item(&id, &[])["progress"], task.progress);
        }
        let end = if template.finish == pm_core::Finish::Direct {
            IssueState::Done
        } else {
            IssueState::MergeQueue
        };
        test.done("pm", state(&id, end, None));
        names.push(name);
    }
    names.sort();
    assert_eq!(
        names,
        [
            "audit", "delivery", "docs", "ops", "software", "sprint", "tool"
        ]
    );
}

#[test]
fn a_template_with_a_fault_is_refused_with_its_line() {
    let mut test = Test::new();
    let text = include_str!("../../templates/software.toml");
    let line = |word: &str| text.lines().position(|l| l.contains(word)).unwrap() + 1;
    let cases = [
        (
            text.replace("key = \"unit\"", "key = \"code\""),
            format!(
                "line {}: two tasks are called code.",
                line("key = \"unit\"")
            ),
        ),
        (
            text.replace(
                "fault = [\"design\", \"code\"]",
                "fault = [\"desing\", \"code\"]",
            ),
            format!(
                "line {}: fault of unit names desing, which is no task before it.",
                line("fault = [\"design\", \"code\"]")
            ),
        ),
        (
            text.replace("change_files = [\"code\"]", "change_files = [\"kode\"]"),
            format!(
                "line {}: change_files names kode, which is no task.",
                line("change_files")
            ),
        ),
        (
            text.replace("\"study:reviewer\"", "\"study:writer\""),
            format!(
                "line {}: study:writer is no duty: write <task>:author or <task>:reviewer.",
                line("study:reviewer")
            ),
        ),
        (
            text.replace("\"rules-reviewer\"", "\"rule-reviewer\""),
            format!(
                "line {}: there is no role rule-reviewer.",
                line("rules-reviewer")
            ),
        ),
    ];
    for (text, message) in cases {
        let refused = test.refused("human", Request::LoadTemplate { text });
        assert_eq!(
            (refused.error, refused.message),
            (
                Code::BadRequest,
                format!("The template software, {message}")
            )
        );
    }
    let refused = test.refused(
        "human",
        Request::LoadTemplate {
            text: text.replace("progress = 40", "progres = 40"),
        },
    );
    assert!(
        refused
            .message
            .contains(&format!("line {}", line("progress = 40"))),
        "{refused}"
    );
}

#[test]
fn an_issue_keeps_the_template_with_which_it_began() {
    let mut test = Test::with_issue();
    test.done(
        "human",
        Request::LoadTemplate {
            text: TEMPLATE.replace("progress = 10", "progress = 20"),
        },
    );
    test.add_issue(json!({}));
    test.through("T0001", 1);
    test.through("T0002", 1);
    assert_eq!(
        (
            &test.item("T0001", &[])["progress"],
            &test.item("T0002", &[])["progress"]
        ),
        (&json!(10), &json!(20))
    );
}

/// Somebody who sends requests which often do not fit. The same number gives the same requests.
struct Client {
    number: u64,
    seed: u64,
    pm: Actor,
    logged: Vec<String>,
}

type Shared<T> = Arc<Mutex<T>>;

impl Client {
    fn new(number: u64, pm: &Actor) -> Client {
        Client {
            number,
            seed: number * 7919 + 1,
            pm: pm.clone(),
            logged: Vec::new(),
        }
    }

    fn any(&mut self, below: usize) -> usize {
        self.seed = self
            .seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.seed >> 33) as usize % below
    }

    /// One request, with a token of `tokens` (token, task) or as the PM.
    fn send(&mut self, store: &Mutex<pm_core::Store>, tokens: &Mutex<Vec<(String, String)>>) {
        // Mostly the task at which something can happen now.
        let issue = format!("T{:04}", self.any(6) + 1);
        let tasks = store
            .lock()
            .unwrap()
            .reader()
            .unwrap()
            .item(&issue, &["tasks"])
            .unwrap()["tasks"]
            .clone();
        let open = tasks
            .as_array()
            .unwrap()
            .iter()
            .position(|s| !matches!(s["state"].as_str(), Some("done" | "skipped")));
        let at = if self.any(5) == 0 {
            self.any(4)
        } else {
            open.unwrap_or(1)
        };
        let task = format!("{issue}-{}", at + 1);
        let fault = [None, Some("study"), Some("design"), Some("code")][self.any(4)];
        let back = self.any(8);
        let has = {
            let tokens = tokens.lock().unwrap();
            (!tokens.is_empty())
                .then(|| tokens[tokens.len() - 1 - back.min(tokens.len() - 1)].clone())
        };
        let pm = self.pm.clone();
        let (who, request) = match (self.any(10), has) {
            (0..=2, _) | (_, None) => {
                let role = [
                    None,
                    Some("internal-designer"),
                    Some("runtime-engineer"),
                    Some("java-engineer"),
                ][self.any(4)];
                (pm, role.map_or(dispatch(&task), |r| dispatch_as(&task, r)))
            }
            (3, _) if open.is_none() => (
                pm,
                Request::Reopen {
                    task,
                    why: "a".into(),
                },
            ),
            (3, _) => {
                let request = match self.any(12) {
                    0 => Request::Withdraw {
                        task,
                        user: None,
                        why: None,
                    },
                    1..=5 => Request::Cause {
                        task,
                        text: "a".into(),
                    },
                    6..=8 => state(
                        &issue,
                        if self.any(4) == 0 {
                            IssueState::Blocked
                        } else {
                            IssueState::Doing
                        },
                        Some("a"),
                    ),
                    _ => log(&task, &format!("{}/{}", self.number, self.logged.len())),
                };
                (pm, request)
            }
            (n, Some((token, own))) => {
                let Some(who) = store.lock().unwrap().identify(&token).unwrap() else {
                    return;
                };
                let request = match n {
                    4 | 5 => start(&own),
                    6 | 7 => submit(&own),
                    8 => pass(&own),
                    _ => give_back(&own, fault),
                };
                (who, request)
            }
        };
        match pm_core::send(store, &who, None, &request) {
            Ok(answer) => {
                if let Some(token) = answer.more.get("token").and_then(Value::as_str) {
                    tokens
                        .lock()
                        .unwrap()
                        .push((token.into(), answer.more["task"].as_str().unwrap().into()));
                }
                if let Request::Log { text, .. } = request {
                    self.logged.push(text);
                }
            }
            Err(refused) => assert_ne!(refused.error, Code::Internal, "{request:?}: {refused}"),
        }
    }
}

const CLIENTS: u64 = 20;

fn requests_of_each() -> usize {
    std::env::var("PM_RANDOM_REQUESTS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(40)
}

fn six_issues() -> (Test, Actor) {
    let mut test = Test::new();
    (0..6).for_each(|n| drop(test.add_issue(json!({ "small": n % 2 == 0 }))));
    let pm = test.actor("pm");
    (test, pm)
}

/// At the same time, in an order which nobody knows: no rule is broken in the end, and nothing is lost.
#[test]
fn many_at_once_with_random_requests_break_no_rule() {
    let (mut test, pm) = six_issues();
    let store: Shared<_> = Arc::new(Mutex::new(test.store));
    let tokens = Arc::new(Mutex::new(Vec::new()));
    let clients: Vec<_> = (0..CLIENTS)
        .map(|number| {
            let (store, tokens, mut client) =
                (store.clone(), tokens.clone(), Client::new(number, &pm));
            std::thread::spawn(move || {
                (0..requests_of_each()).for_each(|_| client.send(&store, &tokens));
                // One which always fits, so that each of them has something that must not be lost.
                let last = format!("{number}/last");
                pm_core::send(&store, &client.pm, None, &log("T0001", &last)).unwrap();
                client.logged.push(last);
                client.logged
            })
        })
        .collect();
    let logged: Vec<_> = clients
        .into_iter()
        .flat_map(|c| c.join().unwrap())
        .collect();
    test.store = Arc::into_inner(store).unwrap().into_inner().unwrap();
    assert!(logged.len() >= CLIENTS as usize);
    no_rule_is_broken(&test, &logged);
}

/// The same clients one after the other: always the same requests in the same order, so how far they come is certain.
#[test]
fn random_requests_get_far_and_break_no_rule() {
    let (mut test, pm) = six_issues();
    let (store, tokens) = (Mutex::new(test.store), Mutex::new(Vec::new()));
    let mut clients: Vec<_> = (0..CLIENTS)
        .map(|number| Client::new(number, &pm))
        .collect();
    for _ in 0..requests_of_each() {
        clients.iter_mut().for_each(|c| c.send(&store, &tokens));
    }
    test.store = store.into_inner().unwrap();
    let logged: Vec<_> = clients.into_iter().flat_map(|c| c.logged).collect();
    no_rule_is_broken(&test, &logged);
    let tables = test.tables();
    let count = |verdict: &str| {
        tables["review"]
            .iter()
            .filter(|r| r["verdict"] == verdict)
            .count()
    };
    let (passes, returns) = (count("pass"), count("return"));
    assert!(
        passes > 5 && returns > 2 && !logged.is_empty(),
        "{passes} passes, {returns} returns: the requests do not get far"
    );
}

fn no_rule_is_broken(test: &Test, logged: &[String]) {
    let tables = test.tables();
    let open = |table: &str, end: &str| {
        tables[table]
            .iter()
            .filter(|r| r[end].is_null())
            .collect::<Vec<_>>()
    };
    let assigned = open("assignment", "until");
    let states = |id: &Value| {
        tables["item"].iter().find(|i| i["id"] == *id).unwrap()["state"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    for a in &assigned {
        assert_eq!(
            assigned.iter().filter(|b| b["user"] == a["user"]).count(),
            1,
            "two issues: {a:?}"
        );
        assert_eq!(
            assigned
                .iter()
                .filter(|b| b["task"] == a["task"] && b["duty"] == a["duty"])
                .count(),
            1,
            "two at a task: {a:?}"
        );
        assert!(
            !matches!(states(&a["task"]).as_str(), "done" | "skipped"),
            "nothing to do: {a:?}"
        );
        assert_eq!(
            open("run", "ended")
                .iter()
                .filter(|r| r["user"] == a["user"])
                .count(),
            1,
            "no run: {a:?}"
        );
    }
    assert_eq!(
        open("run", "ended").len(),
        assigned.len() + 1,
        "the PM has one more"
    );
    for session in open("session", "to") {
        assert!(
            assigned
                .iter()
                .any(|a| a["user"] == session["user"] && a["task"] == session["task"]),
            "{session:?}"
        );
    }
    for task in &tables["task"] {
        let wrote = |duty: &str| {
            tables["assignment"]
                .iter()
                .filter(|a| a["task"] == task["item"] && a["duty"] == duty)
                .map(|a| a["user"].clone())
                .collect::<Vec<_>>()
        };
        assert!(
            wrote("author")
                .iter()
                .all(|u| !wrote("reviewer").contains(u)),
            "own work at {}",
            task["item"]
        );
        // What is worked at stands on tasks which are done.
        let (issue, n) = task["item"].as_str().unwrap().split_once('-').unwrap();
        if matches!(
            states(&task["item"]).as_str(),
            "doing" | "review" | "done" | "blocked"
        ) {
            for before in 1..n.parse::<i64>().unwrap() {
                let before = states(&json!(format!("{issue}-{before}")));
                assert!(
                    matches!(before.as_str(), "done" | "skipped"),
                    "{} stands on a task which is {before}",
                    task["item"]
                );
            }
        }
    }
    let kept: Vec<_> = tables["entry"]
        .iter()
        .map(|e| e["text"].as_str().unwrap())
        .collect();
    assert!(
        logged.iter().all(|l| kept.contains(&l.as_str())),
        "a line was lost"
    );
}
