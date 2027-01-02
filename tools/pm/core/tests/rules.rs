//! The rules of DESIGN.md, 4.3: each code where it refuses, and just beside it where it does not.

mod support;

use pm_api::*;
use pm_core::Store;
use serde_json::json;
use std::collections::BTreeSet;
use support::*;

/// `make` brings the data to the point; `beside` changes one thing, after which the same request, or the one it gives, passes.
struct Case {
    code: Code,
    make: fn(&mut Test),
    user: &'static str,
    request: Request,
    message: &'static str,
    details: &'static [&'static str],
    beside: fn(&mut Test) -> Option<(&'static str, Request)>,
}

fn case(
    code: Code,
    user: &'static str,
    request: Request,
    message: &'static str,
    make: fn(&mut Test),
    beside: fn(&mut Test) -> Option<(&'static str, Request)>,
) -> Case {
    Case {
        code,
        make,
        user,
        request,
        message,
        details: &[],
        beside,
    }
}

fn waive(item: &str, rule: Code) -> Request {
    Request::Waive {
        item: item.into(),
        rule,
        why: "small".into(),
    }
}

fn cause(task: &str) -> Request {
    Request::Cause {
        task: task.into(),
        text: "no search for other places".into(),
    }
}

fn block(task: &str, why: &str) -> Request {
    Request::Block {
        task: task.into(),
        why: why.into(),
    }
}

fn depend(item: &str, on: &str) -> Request {
    Request::AddDepend {
        item: item.into(),
        on: on.into(),
        kind: DependKind::Finish,
    }
}

/// The code of T0001 is ready to be dispatched.
fn before_code(t: &mut Test) {
    t.through("T0001", 2);
}

/// The study of T0001 was returned twice.
fn returned_twice(t: &mut Test) {
    t.done("pm", dispatch("T0001-1"));
    for _ in 0..2 {
        t.done("study-a", start("T0001-1"));
        t.done("study-a", submit("T0001-1"));
        t.done("pm", dispatch("T0001-1"));
        t.done("check-a", give_back("T0001-1", None));
    }
}

fn cases() -> Vec<Case> {
    use Code::*;
    vec![
        case(
            NoUser,
            "nobody",
            log("T0001", "a"),
            "No user nobody.",
            |_| {},
            |_| Some(("human", log("T0001", "a"))),
        ),
        case(
            NoUser,
            "java-a",
            log("T0001-1", "a"),
            "java-a acts only with the token of its run.",
            |t| drop(t.member("java-engineer")),
            |t| {
                before_code(t);
                t.done("pm", dispatch_to("T0001-3", "java-a"));
                Some(("java-a", log("T0001-3", "a")))
            },
        ),
        case(
            NoUser,
            "human",
            Request::Hello { take_over: true, session: None },
            "Only a session of the PM registers itself: pm hello pm.",
            |_| {},
            |_| Some(("pm", Request::Hello { take_over: true, session: None })),
        ),
        case(
            PmActive,
            "pm",
            Request::Hello { take_over: false, session: None },
            "chief is active since ? (last act ?), and there is one PM. An agent has a token of its own: it stands in the first line of its brief. When it is void, report to the PM.",
            |t| t.later(599),
            |t| {
                t.later(1);
                None
            },
        ),
        case(
            NotAllowed,
            "study-a",
            state("T0001", IssueState::Blocked, Some("a")),
            "study-a (task-investigator) may not change the state of an issue: the PM does. Use: pm block \"<reason>\".",
            |t| {
                t.done("pm", dispatch("T0001-1"));
                t.done("study-a", start("T0001-1"));
            },
            |_| Some(("study-a", block("T0001-1", "a"))),
        ),
        case(
            NotAllowed,
            "study-a",
            Request::AppendSection {
                item: "T0001".into(),
                name: "Brief".into(),
                text: "a".into(),
            },
            "study-a (task-investigator) may not create issues or change their fields, dependencies, claims or brief: the PM does. Write what is needed: pm comment \"…\".",
            |t| drop(t.done("pm", dispatch("T0001-1"))),
            |_| {
                Some((
                    "study-a",
                    Request::AppendSection {
                        item: "T0001".into(),
                        name: "Result".into(),
                        text: "a".into(),
                    },
                ))
            },
        ),
        case(
            NotAllowed,
            "pm",
            pass("T0001-1"),
            "chief (pm) may not pass or return a task: its reviewer does.",
            |t| drop(t.write("T0001-1", "task-investigator")),
            |_| Some(("human", pass("T0001-1"))),
        ),
        case(
            NotAllowed,
            "pm",
            waive("T0001", OwnWork),
            "chief (pm) exempts nobody from own_work: only the human can.",
            |_| {},
            |_| Some(("human", waive("T0001", OwnWork))),
        ),
        case(
            NotAllowed,
            "pm",
            dispatch_as("T0001-1", "java-engineer"),
            "java-engineer is no author of T0001-1 study: the template software names task-investigator.",
            |_| {},
            |_| Some(("pm", dispatch_as("T0001-1", "task-investigator"))),
        ),
        case(
            NotAllowed,
            "pm",
            Request::Submit {
                logs: vec![],
                task: "T0001-1".into(),
                submit: Submit {
                    what: "a".into(),
                    commits: vec![],
                    for_user: Some("study-a".into()),
                    confirm: vec![],
                },
            },
            "study-a has not ended, as far as is known: it submits T0001-1 study itself.",
            |t| {
                t.done("pm", dispatch("T0001-1"));
                t.done("study-a", start("T0001-1"));
            },
            |t| {
                t.agent_ends("study-a");
                None
            },
        ),
        case(
            NotAssigned,
            "study-a",
            log("T0001-2", "a"),
            "study-a has no assignment at T0001-2.",
            |t| drop(t.done("pm", dispatch("T0001-1"))),
            |_| Some(("study-a", log("T0001", "a"))),
        ),
        case(
            NotAssigned,
            "study-b",
            start("T0001-1"),
            "study-b has no assignment at T0001-1 (author: study-a).",
            |t| {
                t.add_issue(json!({}));
                t.done("pm", dispatch("T0001-1"));
                t.done("pm", dispatch("T0002-1"));
            },
            |_| Some(("study-b", start("T0002-1"))),
        ),
        case(
            UserBusy,
            "pm",
            dispatch_to("T0002-1", "study-a"),
            "study-a has T0001-1 (in review, since ?). Leave out --user, and a free one is taken.",
            |t| {
                t.add_issue(json!({}));
                t.write("T0001-1", "task-investigator");
            },
            |t| {
                t.review("T0001-1");
                None
            },
        ),
        case(
            UserRetired,
            "pm",
            dispatch_to("T0001-1", "study-a"),
            "study-a is retired.",
            |t| {
                t.member("task-investigator");
                t.done(
                    "pm",
                    Request::RetirePerson {
                        person: "study-a".into(),
                        version: None,
                        why: "a".into(),
                    },
                );
            },
            |t| {
                t.done(
                    "pm",
                    Request::ActivatePerson {
                        person: "study-a".into(),
                        version: None,
                        why: "back".into(),
                    },
                );
                None
            },
        ),
        case(
            UserRetired,
            "pm",
            Request::RetirePerson {
                person: "study-a".into(),
                version: None,
                why: "a".into(),
            },
            "study-a has T0001-1: withdraw it first.",
            |t| drop(t.done("pm", dispatch("T0001-1"))),
            |t| {
                t.done(
                    "pm",
                    Request::Withdraw {
                        task: "T0001-1".into(),
                        user: None,
                        why: None,
                    },
                );
                None
            },
        ),
        case(
            BadTransition,
            "pm",
            state("T0001", IssueState::MergeQueue, None),
            "T0001 is blocked: from there only doing or todo or dropped.",
            |t| {
                t.through("T0001", 4);
                t.done("pm", state("T0001", IssueState::Blocked, Some("a")));
            },
            |t| {
                t.done("pm", state("T0001", IssueState::Doing, None));
                None
            },
        ),
        case(
            BadTransition,
            "pm",
            state("T0001", IssueState::Done, None),
            "T0001 is merge-queue: from there only blocked or dropped. It is done by the push of its delivery.",
            |t| {
                t.through("T0001", 4);
                t.done("pm", state("T0001", IssueState::MergeQueue, None));
            },
            |_| Some(("pm", state("T0001", IssueState::Dropped, Some("a")))),
        ),
        case(
            BadTransition,
            "study-a",
            submit("T0001-1"),
            "T0001-1 study is todo: it is submitted from doing (pm start).",
            |t| drop(t.done("pm", dispatch("T0001-1"))),
            |t| {
                t.done("study-a", start("T0001-1"));
                None
            },
        ),
        case(
            ReasonMissing,
            "pm",
            state("T0001", IssueState::Dropped, None),
            "Say why: --why \"…\".",
            |_| {},
            |_| Some(("pm", state("T0001", IssueState::Dropped, Some("a")))),
        ),
        case(
            ReasonMissing,
            "pm",
            Request::Skip {
                task: "T0001-1".into(),
                why: " ".into(),
            },
            "Say why: --why \"…\".",
            |_| {},
            |_| {
                Some((
                    "human",
                    Request::Skip {
                        task: "T0001-1".into(),
                        why: "a".into(),
                    },
                ))
            },
        ),
        case(
            DependsOpen,
            "pm",
            dispatch("T0001-1"),
            "T0001 waits for T0002 (doing, 10 %).",
            |t| {
                t.add_issue(json!({}));
                t.through("T0002", 1);
                t.done("pm", depend("T0001", "T0002"));
            },
            |t| {
                t.done(
                    "pm",
                    Request::AddDepend {
                        item: "T0001".into(),
                        on: "T0002".into(),
                        kind: DependKind::Order,
                    },
                );
                None
            },
        ),
        // A reviewer may always be dispatched.
        case(
            DependsOpen,
            "pm",
            dispatch_as("T0001-2", "internal-designer"),
            "T0001 waits for T0002 (todo, 0 %).",
            |t| {
                t.add_issue(json!({}));
                t.write("T0001-1", "task-investigator");
                t.done("pm", depend("T0001", "T0002"));
                t.review("T0001-1");
            },
            |t| {
                t.done("pm", waive("T0001", DependsOpen));
                None
            },
        ),
        case(
            DependsCircle,
            "pm",
            depend("T0002", "T0001"),
            "T0002 -> T0001 -> T0003 -> T0002 is a circle.",
            |t| {
                t.add_issue(json!({}));
                t.add_issue(json!({}));
                t.done("pm", depend("T0001", "T0003"));
                t.done("pm", depend("T0003", "T0002"));
            },
            |_| Some(("pm", depend("T0001", "T0002"))),
        ),
        // A part cannot wait for the whole, which waits for its parts.
        case(
            DependsCircle,
            "pm",
            depend("T0002", "T0001"),
            "T0002 -> T0001 -> T0001-2 -> T0002 is a circle.",
            |t| drop(t.add_issue(json!({ "parent": "T0001-2" }))),
            |_| Some(("pm", depend("T0002", "T0001-1"))),
        ),
        case(
            DependsCircle,
            "pm",
            set("T0001", json!({ "version": 2, "parent": "T0002" })),
            "T0002 -> T0001 -> T0001-1 -> T0002 is a circle.",
            |t| drop(t.add_issue(json!({ "parent": "T0001-1" }))),
            |t| {
                t.add_issue(json!({}));
                Some((
                    "pm",
                    set("T0001", json!({ "version": 2, "parent": "T0003" })),
                ))
            },
        ),
        case(
            ClaimOverlap,
            "pm",
            dispatch_as("T0001-3", "java-engineer"),
            "crates/T0001/src/** is claimed by T0002 (runtime-a). Wait for it, or exempt it: pm waive T0001 claim_overlap --why \"…\".",
            |t| {
                before_code(t);
                t.add_issue(json!({}));
                t.through("T0002", 2);
                t.done("pm", dispatch_as("T0002-3", "runtime-engineer"));
                t.done("pm", claim("T0002", "crates/T0001/src/**"));
            },
            |t| {
                t.done(
                    "pm",
                    Request::RemoveClaim {
                        item: "T0002".into(),
                        pattern: "crates/T0001/src/**".into(),
                    },
                );
                None
            },
        ),
        // A design is never refused for it.
        case(
            ClaimOverlap,
            "pm",
            dispatch_as("T0001-3", "java-engineer"),
            "crates/T0001/** is claimed by T0002. Wait for it, or exempt it: pm waive T0001 claim_overlap --why \"…\".",
            |t| {
                t.add_issue(json!({}));
                t.through("T0002", 1);
                t.done("pm", claim("T0002", "crates/T0001/**"));
                before_code(t);
            },
            |t| {
                t.done("pm", state("T0002", IssueState::Dropped, Some("a")));
                None
            },
        ),
        case(
            ClaimMissing,
            "pm",
            dispatch_as("T0001-3", "java-engineer"),
            "T0001 claims no path: pm set T0001 claims=…",
            |t| {
                t.done(
                    "pm",
                    Request::RemoveClaim {
                        item: "T0001".into(),
                        pattern: "crates/T0001/**".into(),
                    },
                );
                before_code(t);
            },
            |t| {
                t.done("pm", claim("T0001", "docs/a.md"));
                None
            },
        ),
        case(
            EstimateMissing,
            "pm",
            dispatch("T0001-1"),
            "T0001 has no estimate: pm set T0001 estimate_h=…",
            |t| {
                drop(t.done(
                    "pm",
                    set("T0001", json!({ "version": 2, "estimate_h": null })),
                ))
            },
            |t| {
                t.done(
                    "pm",
                    set("T0001", json!({ "version": 3, "estimate_h": 12 })),
                );
                None
            },
        ),
        case(
            EstimateMissing,
            "pm",
            dispatch("T0001-1"),
            "T0001 has 12.5 h: cut it (pm new --parent T0001).",
            |t| {
                drop(t.done(
                    "pm",
                    set("T0001", json!({ "version": 2, "estimate_h": 12.5 })),
                ))
            },
            |t| {
                t.add_issue(json!({ "parent": "T0001-1" }));
                None
            },
        ),
        case(
            TaskOrder,
            "pm",
            dispatch_as("T0001-2", "internal-designer"),
            "T0001-2 design cannot be begun: study is in review.",
            |t| drop(t.write("T0001-1", "task-investigator")),
            |t| {
                t.review("T0001-1");
                None
            },
        ),
        case(
            TaskTaken,
            "pm",
            dispatch("T0001-1"),
            "T0001-1 has the author study-a since ?: pm withdraw study-a first.",
            |t| drop(t.done("pm", dispatch("T0001-1"))),
            |t| {
                t.done(
                    "pm",
                    Request::Withdraw {
                        task: "T0001-1".into(),
                        user: None,
                        why: None,
                    },
                );
                None
            },
        ),
        case(
            SubmitFirst,
            "check-a",
            pass("T0001-1"),
            "T0001-1 study was not submitted (it is doing).",
            |t| {
                t.done("pm", dispatch("T0001-1"));
                t.done("study-a", start("T0001-1"));
                t.done(
                    "pm",
                    Request::Dispatch {
                        dispatch: Dispatch {
                            task: "T0001-1".into(),
                            duty: Some(Duty::Reviewer),
                            ..Dispatch::default()
                        },
                    },
                );
            },
            |t| {
                t.done("study-a", submit("T0001-1"));
                None
            },
        ),
        case(
            CauseMissing,
            "check-a",
            Request::Return {
                task: "T0001-1".into(),
                points: " ".into(),
                fault: None,
            },
            "Say what is wrong with T0001-1 study: a return has its points.",
            |t| {
                t.write("T0001-1", "task-investigator");
                t.done("pm", dispatch("T0001-1"));
            },
            |_| Some(("check-a", give_back("T0001-1", None))),
        ),
        case(
            CauseMissing,
            "study-a",
            start("T0001-1"),
            "Second return of T0001-1: the PM writes the common cause first (pm cause T0001-1 \"…\").",
            returned_twice,
            |t| {
                t.done("pm", cause("T0001-1"));
                None
            },
        ),
        case(
            FaultMissing,
            "test-a",
            give_back("T0001-4", None),
            "Name where the fault is: --fault design or --fault code.",
            |t| {
                t.through("T0001", 3);
                t.write("T0001-4", "runtime-engineer");
                t.done("pm", dispatch("T0001-4"));
            },
            |_| Some(("test-a", give_back("T0001-4", Some("code")))),
        ),
        Case {
            details: &["selfcheck/T0001-code.tsv is missing. Write it."],
            ..case(
                CheckFailed,
                "runtime-a",
                submit("T0001-3"),
                "T0001-3 is not handed over:",
                |t| {
                    before_code(t);
                    t.done("pm", dispatch_as("T0001-3", "runtime-engineer"));
                    t.done("runtime-a", start("T0001-3"));
                    std::fs::remove_file(t.folder.path().join("ledger/selfcheck/T0001-code.tsv"))
                        .unwrap();
                },
                |t| {
                    std::fs::write(t.folder.path().join("ledger/selfcheck/T0001-code.tsv"), "")
                        .unwrap();
                    None
                },
            )
        },
        case(
            OpenParts,
            "pm",
            state("T0001", IssueState::MergeQueue, None),
            "T0001 has open parts: T0002 (todo).",
            |t| {
                t.through("T0001", 4);
                t.add_issue(json!({ "parent": "T0001-3" }));
            },
            |t| {
                t.done("pm", state("T0002", IssueState::Dropped, Some("a")));
                None
            },
        ),
        case(
            OpenParts,
            "pm",
            state("T0001", IssueState::MergeQueue, None),
            "T0001 has open parts: T0001-4 (todo).",
            |t| drop(t.through("T0001", 3)),
            |t| {
                t.done(
                    "human",
                    Request::Skip {
                        task: "T0001-4".into(),
                        why: "a".into(),
                    },
                );
                None
            },
        ),
        case(
            VersionMissing,
            "pm",
            set("T0001", json!({ "title": "a" })),
            "T0001 has version 2: read it, then give the version which you read.",
            |_| {},
            |_| Some(("pm", set("T0001", json!({ "version": 2, "title": "a" })))),
        ),
        case(
            VersionConflict,
            "pm",
            set("T0001", json!({ "version": 1, "estimate_h": 5 })),
            "estimate_h of T0001 was changed by chief at ? (version 2, yours 1).",
            |_| {},
            |_| Some(("pm", set("T0001", json!({ "version": 1, "size": "M" })))),
        ),
        case(
            PrivateText,
            "human",
            log("T0001", "In the  User\u{2019}s SYSTEM it fails"),
            "Take this out first, the repository is public: \"the user's system\".",
            |t| {
                drop(t.done(
                    "server",
                    Request::LoadWords {
                        text: include_str!("../../private-words.txt").into(),
                    },
                ))
            },
            |_| {
                Some((
                    "human",
                    log("T0001", "In the user's systems it fails; reproduction"),
                ))
            },
        ),
        case(
            PrivateText,
            "human",
            log("T0001", "use R0412.abcdefghijkmnpqrstuvwxyz now"),
            "Take this out first, the repository is public: \"R0412.…, a token\".",
            |_| {},
            |_| Some(("human", log("T0001", "use R0412.abc now"))),
        ),
        Case {
            code: SurfaceInvalid,
            make: |t| {
                t.done(
                    "server",
                    Request::LoadTemplate {
                        text: r#"
name = "written"
label = "x"
finish = "direct"
task = [
  { key = "code", label = "Code", progress = 75, author = ["runtime-engineer"], reviewer = ["rules-reviewer"], written = true },
]
"#
                        .into(),
                    },
                );
                let _ = t.add_issue(json!({ "template": "written" }));
                t.done("pm", dispatch_to("T0002-1", "runtime-a"));
                t.done("runtime-a", start("T0002-1"));
            },
            user: "runtime-a",
            request: submit("T0002-1"),
            message: "T0002-1 is not handed over:",
            details: &[
                "The Result has no Public surface block: write \"Public surface: none\", or one \"- \" line for each changed surface.",
            ],
            beside: |t| {
                t.done(
                    "human",
                    Request::WriteSection {
                        item: "T0002".into(),
                        name: "Result".into(),
                        write: WriteSection {
                            version: None,
                            text: "Public surface: none\n".into(),
                        },
                    },
                );
                None
            },
        },
    ]
}

/// Times stand as `?` in the messages above.
fn without_times(message: &str) -> String {
    let is_time = |w: &[u8]| {
        w.len() == 5 && w[2] == b':' && [0, 1, 3, 4].iter().all(|i| w[*i].is_ascii_digit())
    };
    let (bytes, mut found, mut at) = (message.as_bytes(), Vec::new(), 0);
    while at < bytes.len() {
        if bytes.get(at..at + 5).is_some_and(is_time) {
            found.push(b'?');
            at += 5;
        } else {
            found.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(found).unwrap()
}

#[test]
fn each_rule_refuses_and_does_not_beside_it() {
    let mut seen: BTreeSet<Code> = BTreeSet::new();
    for case in cases() {
        let mut test = Test::with_issue();
        (case.make)(&mut test);
        let refused = test.refused(case.user, case.request.clone());
        let what = format!("{} {:?}", case.user, case.request);
        assert_eq!(
            (refused.error, without_times(&refused.message).as_str()),
            (case.code, case.message),
            "{what}"
        );
        assert_eq!(refused.details, case.details, "{what}");
        let (user, request) = (case.beside)(&mut test).unwrap_or((case.user, case.request));
        let done = test
            .change(user, &request)
            .unwrap_or_else(|r| panic!("beside {what}: {r}"));
        assert!(done.change.is_some(), "beside {what}: nothing was changed");
        test.tables();
        seen.insert(case.code);
    }
    // The first three: changes.rs; the others have tests of their own below.
    let elsewhere = [
        Code::BadRequest,
        Code::NotFound,
        Code::Internal,
        Code::OwnWork,
        Code::RoleConflict,
        // ledger.rs
        Code::Mirror,
        // change.rs
        Code::Flagged,
        Code::SummaryMissing,
        // people.rs
        Code::NobodyFree,
        Code::PersonInvalid,
        Code::AgentTaken,
        // planning.rs
        Code::SprintScope,
        Code::GoalFixed,
        Code::DeliveryOpen,
        Code::CarriedAlready,
        Code::NotThrough,
        Code::DeliveryUnfinished,
        Code::ConfirmMissing,
        Code::RedMissing,
        // files.rs
        Code::TooLarge,
        Code::WrongKind,
        Code::FilesFull,
        // chat.rs
        Code::ThreadOnly,
        Code::TooFast,
        Code::TooLong,
    ];
    let missing: Vec<_> = Code::ALL
        .iter()
        .filter(|c| !seen.contains(c) && !elsewhere.contains(c))
        .collect();
    assert!(missing.is_empty(), "no row for {missing:?}");
}

/// The checker of studies writes a design, and designs are reviewed by checkers too.
fn checkers_review_designs() -> Test {
    let mut test = Test::new();
    let text = TEMPLATE.replace(
        r#"reviewer = ["design-reviewer"]"#,
        r#"reviewer = ["design-reviewer", "feasibility-checker"]"#,
    );
    test.done("server", Request::LoadTemplate { text });
    test.add_issue(json!({}));
    test
}

#[test]
fn nobody_reviews_the_own_work() {
    let mut test = checkers_review_designs();
    test.through("T0001", 1);
    test.write("T0001-2", "feasibility-checker"); // check-a, who checked the study
    test.done(
        "pm",
        Request::Withdraw {
            task: "T0001-2".into(),
            user: Some("check-a".into()),
            why: None,
        },
    );
    let refused = test.refused("pm", dispatch_to("T0001-2", "check-a"));
    assert_eq!(
        (refused.error, refused.message.as_str()),
        (Code::OwnWork, "check-a wrote T0001-2 and cannot review it.")
    );
    // Without a name another one is taken.
    let answer = test.done("pm", dispatch_as("T0001-2", "feasibility-checker"));
    assert_eq!(answer.more["user"], "check-b");
    // Only the human exempts from it.
    test.done(
        "pm",
        Request::Withdraw {
            task: "T0001-2".into(),
            user: None,
            why: None,
        },
    );
    test.done("human", waive("T0001-2", Code::OwnWork));
    let refused = test.refused("pm", dispatch_to("T0001-2", "check-a"));
    assert_eq!(
        refused.error,
        Code::RoleConflict,
        "the study it checked still stands against it"
    );
    test.done("human", waive("T0001", Code::RoleConflict));
    test.done("pm", dispatch_to("T0001-2", "check-a"));
    test.done("check-a", pass("T0001-2"));
}

#[test]
fn duties_which_the_template_keeps_apart() {
    // design:author and code:author, by one role, so that only the user counts.
    let text = TEMPLATE.replace(
        r#"author = ["internal-designer", "feasibility-checker"]"#,
        r#"author = ["runtime-engineer"]"#,
    );
    for small in [false, true] {
        let mut test = Test::new();
        test.done("server", Request::LoadTemplate { text: text.clone() });
        test.add_issue(json!({ "small": small }));
        if !small {
            test.through("T0001", 1);
        }
        assert_eq!(test.write("T0001-2", "runtime-engineer"), "runtime-a");
        test.review("T0001-2");
        if small {
            assert_eq!(
                test.done("pm", dispatch_as("T0001-3", "runtime-engineer"))
                    .more["user"],
                "runtime-a"
            );
            continue;
        }
        let refused = test.refused("pm", dispatch_to("T0001-3", "runtime-a"));
        assert_eq!(
            (refused.error, refused.message.as_str()),
            (
                Code::RoleConflict,
                "runtime-a wrote the design of T0001; the code needs another author."
            )
        );
        // It stays so after a retirement: the user is what counts.
        test.done(
            "pm",
            Request::RetirePerson {
                person: "runtime-a".into(),
                version: None,
                why: "a".into(),
            },
        );
        test.done(
            "pm",
            Request::ActivatePerson {
                person: "runtime-a".into(),
                version: None,
                why: "back".into(),
            },
        );
        assert_eq!(
            test.refused("pm", dispatch_to("T0001-3", "runtime-a"))
                .error,
            Code::RoleConflict
        );
        assert_eq!(
            test.done("pm", dispatch_as("T0001-3", "runtime-engineer"))
                .more["user"],
            "runtime-b"
        );
    }
}

#[test]
fn an_exemption_is_for_one_rule_and_one_issue() {
    let mut test = Test::with_issue();
    test.add_issue(json!({}));
    for issue in ["T0001", "T0002"] {
        test.done(
            "pm",
            set(issue, json!({ "version": 2, "estimate_h": null })),
        );
    }
    test.done("pm", waive("T0001", Code::EstimateMissing));
    assert_eq!(
        test.refused("pm", dispatch("T0002-1")).error,
        Code::EstimateMissing
    );
    test.done("pm", depend("T0001", "T0002"));
    assert_eq!(
        test.refused("pm", dispatch("T0001-1")).error,
        Code::DependsOpen
    );
    test.done(
        "pm",
        Request::RemoveDepend {
            item: "T0001".into(),
            on: "T0002".into(),
        },
    );
    test.done("pm", dispatch("T0001-1"));
}

#[test]
fn a_check_counts_only_for_the_task_as_it_was() {
    let mut test = Test::with_issue();
    before_code(&mut test);
    test.done("pm", dispatch_as("T0001-3", "runtime-engineer"));
    test.done("runtime-a", start("T0001-3"));
    let who = test.actor("runtime-a");
    let refused = test
        .store
        .change(&who, None, &submit("T0001-3"), None)
        .unwrap_err();
    assert_eq!(
        (refused.error, refused.message.as_str()),
        (Code::CheckFailed, "The checks of T0001-3 were not run.")
    );
    let proof = test
        .store
        .checks(&who, &submit("T0001-3"))
        .unwrap()
        .unwrap()
        .run();
    test.done("pm", set("T0001-3", json!({ "version": 2, "title": "b" })));
    let refused = test
        .store
        .change(&who, None, &submit("T0001-3"), Some(&proof))
        .unwrap_err();
    assert_eq!(
        refused.message,
        "T0001-3 was changed while it was checked: try again."
    );
    test.done("runtime-a", submit("T0001-3"));
    // Another connection to the same file sees the same.
    assert_eq!(
        Store::open(&test.path)
            .unwrap()
            .reader()
            .unwrap()
            .item("T0001-3", &[])
            .unwrap()["state"],
        "review"
    );
}
