//! The chat of the board (DESIGN.md, 16; PC1-PC65 where they reach the core).

mod support;

use pm_api::board::Head;
use pm_api::chat::*;
use pm_api::*;
use pm_core::chat as chat_api;
use pm_core::{Agents, Config, Places, Spool, Store};
use serde_json::{Value, json};
use support::*;

fn head(test: &Test) -> Head {
    let r = test.store.reader().unwrap();
    chat_api::default_head(r.connection(), test.now.load(std::sync::atomic::Ordering::SeqCst), None, None).unwrap()
}

fn post(channel: Option<&str>, to: Option<&str>, thread: Option<&str>, text: &str) -> Request {
    Request::ChatMessage {
        post: PostMessage {
            channel: channel.map(str::to_owned),
            to: to.map(str::to_owned),
            thread: thread.map(str::to_owned),
            text: text.into(),
            ask: None,
        },
    }
}

fn post_ask(channel: &str, text: &str) -> Request {
    Request::ChatMessage {
        post: PostMessage {
            channel: Some(channel.into()),
            to: None,
            thread: None,
            text: text.into(),
            ask: Some(ChatAsk { options: Some(vec!["yes".into(), "no".into()]), recommend: Some("yes".into()) }),
        },
    }
}

fn read_channel(channel: &str) -> Request {
    Request::ChatRead {
        read: ReadChat { channel: Some(channel.into()), ..Default::default() },
    }
}

fn answer(test: &mut Test, user: &str, request: Request) -> Value {
    serde_json::to_value(test.done(user, request)).unwrap()
}

#[test]
fn conductor_user_and_old_hello() {
    let test = Test::empty();
    let r = test.store.reader().unwrap();
    let c: Value = serde_json::from_value(chat_api::channels_answer(r.connection(), "human", None, false, test.now.load(std::sync::atomic::Ordering::SeqCst), head(&test)).map(|a| serde_json::to_value(a).unwrap()).unwrap()).unwrap();
    assert!(c["head"].is_object());
    let rows = r.connection().query_row("SELECT id || ' ' || name || ' ' || kind || ' ' || coalesce(role, '') FROM user WHERE id = 'conductor'", [], |x| x.get::<_, String>(0)).unwrap();
    assert_eq!(rows, "conductor 调度器 system ");
    let changes: i64 = r.connection().query_row("SELECT count(*) FROM change WHERE verb = 'conductor_user' AND user = 'server'", [], |x| x.get(0)).unwrap();
    assert_eq!(changes, 1);
    // No member was made by the open step and the conductor got no run or token.
    let members: i64 = r.connection().query_row("SELECT count(*) FROM user WHERE kind = 'agent'", [], |x| x.get(0)).unwrap();
    assert_eq!(members, 0, "the open step made a member");
    let runs: i64 = r.connection().query_row("SELECT count(*) FROM run WHERE user = 'conductor'", [], |x| x.get(0)).unwrap();
    assert_eq!(runs, 0, "the conductor got a run");
    let form: i64 = r.connection().query_row("PRAGMA user_version", [], |x| x.get(0)).unwrap();
    assert_eq!(form, 9, "chat takes the next free form after roles 0006, files 0007 and notices 0008");
    drop(r);
    // A second open adds nothing.
    let again = Store::open(&test.path).unwrap();
    drop(again);
    let r = test.store.reader().unwrap();
    let changes: i64 = r.connection().query_row("SELECT count(*) FROM change WHERE verb = 'conductor_user'", [], |x| x.get(0)).unwrap();
    assert_eq!(changes, 1);
    drop(r);
    // Hello stores the PM session id, an old Hello stores none.
    let mut test = Test::empty();
    test.done("server", load_roles());
    test.done("server", load_people());
    let a = test.done("pm", Request::Hello { take_over: false, session: Some("sess-abc".into()) });
    let run = a.more["run"].as_str().unwrap().to_owned();
    let r = test.store.reader().unwrap();
    let agent: Option<String> = r.connection().query_row("SELECT agent_id FROM run WHERE id = ?1", [&run], |x| x.get(0)).unwrap();
    assert_eq!(agent.as_deref(), Some("sess-abc"));
    drop(r);
    let old = test.done("pm", Request::Hello { take_over: true, session: None });
    let run = old.more["run"].as_str().unwrap().to_owned();
    let r = test.store.reader().unwrap();
    let agent: Option<String> = r.connection().query_row("SELECT agent_id FROM run WHERE id = ?1", [&run], |x| x.get(0)).unwrap();
    assert_eq!(agent, None);
}

fn human_chan(test: &Test, id: &str, now: i64) -> Result<ChannelAnswer, Refusal> {
    let r = test.store.reader().unwrap();
    chat_api::channel_answer(r.connection(), "human", id, now, head(test))
}

#[test]
fn channels_and_their_ids() {
    let mut test = Test::with_issue();
    let now = test.now.load(std::sync::atomic::Ordering::SeqCst);
    test.done("pm", state("T0001", IssueState::Doing, None));
    let today = "2026-12-31";
    let c = human_chan(&test, &format!("sprint:{today}"), now).unwrap().channel;
    assert_eq!(c.kind, "sprint");
    assert!(c.title.starts_with("Sprint 12-31"), "{}", c.title);
    let c = human_chan(&test, "sprint:2027-01-01", now).unwrap().channel;
    assert_eq!(c.state.as_deref(), Some("planned"));
    assert!(!c.closed);
    assert_eq!(c.title, "Sprint 01-01");
    let c = human_chan(&test, "issue:T0001", now).unwrap().channel;
    assert_eq!(c.title, "T0001 Threads");
    assert_eq!(c.kind, "issue");
    let c = human_chan(&test, "task:T0001-1", now).unwrap().channel;
    assert!(c.title.starts_with("T0001-1 Study："), "{}", c.title);
    let c = human_chan(&test, "direct:chief:human", now).unwrap().channel;
    assert_eq!(c.kind, "direct");
    assert!(c.title.contains("chief") || c.title.contains("项目经理"), "{}", c.title);
    assert!(!c.closed);
    // A direct of the human and a member, and between two members: computed with no row.
    let c = human_chan(&test, "direct:designer-a:human", now).unwrap().channel;
    assert_eq!((c.kind.as_str(), c.closed, c.state.is_none()), ("direct", false, true));
    assert!(c.title.contains("设计师甲"), "{}", c.title);
    let c = human_chan(&test, "direct:designer-a:study-a", now).unwrap().channel;
    assert_eq!((c.kind.as_str(), c.closed), ("direct", false));
    assert!(c.title.contains("设计师甲") && c.title.contains("调查员甲"), "{}", c.title);
    // An open issue, a dropped issue, an open task and a skipped task: closed flags.
    let c = human_chan(&test, "issue:T0001", now).unwrap().channel;
    assert_eq!((c.state.as_deref(), c.closed), (Some("doing"), false));
    let c = human_chan(&test, "task:T0001-1", now).unwrap().channel;
    assert_eq!((c.state.as_deref(), c.closed), (Some("todo"), false));
    // A closed sprint row (cancelled) and tomorrow with a row.
    test.done("human", Request::SetGoal { sprint: "2027-01-02".into(), goal: "old".into(), told: None, told_from: None, version: None });
    test.done("human", Request::CancelSprint { sprint: "2027-01-02".into(), why: "holiday".into(), told: None, told_from: None });
    let c = human_chan(&test, "sprint:2027-01-02", now).unwrap().channel;
    assert_eq!((c.kind.as_str(), c.state.as_deref(), c.closed), ("sprint", Some("cancelled"), true));
    test.done("human", Request::SetGoal { sprint: "2027-01-01".into(), goal: "next".into(), told: None, told_from: None, version: None });
    let c = human_chan(&test, "sprint:2027-01-01", now).unwrap().channel;
    assert_eq!((c.state.as_deref(), c.closed, c.title.as_str()), (Some("planned"), false, "Sprint 01-01 · 目标：next"));
    for bad in ["direct:human", "direct:human:human", "direct:chief:chief", "direct:study-a:chief", "direct:study-a:designer-a", "direct:designer-a:nobody", "foo:1", "issue:T0001-1", "delivery:T0001", "task:T0001", "issue:T9999", "sprint:2020-01-01", "sprint:2026-12-29"] {
        let e = human_chan(&test, bad, now).unwrap_err();
        assert_eq!(e.error, Code::NotFound, "{bad}");
        assert_eq!(e.message, format!("There is no chat channel #{bad}."));
    }
    let list = {
        let r = test.store.reader().unwrap();
        chat_api::channels_answer(r.connection(), "human", None, false, now, head(&test)).unwrap()
    };
    assert_eq!(list.direct[0].id, "direct:chief:human");
    assert!(list.issues.iter().any(|i| i.channel.id == "issue:T0001" && i.tasks.len() >= 4));
    // A dropped issue and a skipped task are closed; a cancelled sprint is closed.
    let dropped = test.add_issue(json!({ "title": "Dropped" }));
    test.done("human", state(&dropped, IssueState::Dropped, Some("no")));
    let c = human_chan(&test, &format!("issue:{dropped}"), now).unwrap().channel;
    assert_eq!((c.state.as_deref(), c.closed), (Some("dropped"), true));
    test.done("human", Request::Skip { task: "T0001-1".into(), why: "done already".into() });
    let c = human_chan(&test, "task:T0001-1", now).unwrap().channel;
    assert_eq!((c.state.as_deref(), c.closed), (Some("skipped"), true));
    // A delivery channel: open, then given up (closed); its title has the item's title.
    let mut t2 = Test::with_issue();
    t2.ready("T0001");
    t2.done("pm", Request::OpenDelivery { open: OpenDelivery::default() });
    let n2 = Test::now(&t2);
    {
        let c = human_chan(&t2, "delivery:B001", n2).unwrap().channel;
        assert_eq!((c.kind.as_str(), c.state.as_deref(), c.closed), ("delivery", Some("open"), false));
        assert_eq!(c.title, "B001 交付：Delivery 1");
    }
    t2.done("pm", Request::GiveUpDelivery { delivery: "B001".into(), why: "stop".into() });
    let c = human_chan(&t2, "delivery:B001", n2).unwrap().channel;
    assert_eq!((c.state.as_deref(), c.closed), (Some("given_up"), true));
}

#[test]
fn the_channel_list_orders_filters_and_caps() {
    // Groups, directs and q on a small world.
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let now = Test::now(&test);
    test.done("human", Request::SetGoal { sprint: "2026-12-31".into(), goal: "today".into(), told: None, told_from: None, version: None });
    test.done("human", Request::ChooseIssue { sprint: "2026-12-31".into(), issue: "T0001".into(), why: None, version: None });
    test.done("human", Request::StartSprint { sprint: "2026-12-31".into(), version: None });
    test.done("human", Request::SetGoal { sprint: "2027-01-01".into(), goal: "tomorrow".into(), told: None, told_from: None, version: None });
    test.done("human", Request::SetGoal { sprint: "2027-01-02".into(), goal: "gone".into(), told: None, told_from: None, version: None });
    test.done("human", Request::CancelSprint { sprint: "2027-01-02".into(), why: "holiday".into(), told: None, told_from: None });
    // Deliveries: B001 open, B002 given up.
    let second = test.add_issue(json!({ "title": "Second" }));
    test.ready(&second);
    test.done("pm", Request::OpenDelivery { open: OpenDelivery::default() });
    let third = test.add_issue(json!({ "title": "Third" }));
    test.ready(&third);
    test.done("pm", Request::OpenDelivery { open: OpenDelivery::default() });
    test.done("pm", Request::GiveUpDelivery { delivery: "B002".into(), why: "later".into() });
    // Directs: human-study-a, human-designer-a, designer-a-study-a; the PM direct has no row.
    test.done("human", post(None, Some("study-a"), None, "to study"));
    test.done("human", post(None, Some("designer-a"), None, "to designer"));
    test.done("study-a", post(None, Some("designer-a"), None, "to designer too"));
    // A closed issue found by q.
    let zebra = test.add_issue(json!({ "title": "Zebra Closed" }));
    test.done("human", state(&zebra, IssueState::Dropped, Some("no")));
    let list = |test: &Test, reader: &str, q: Option<&str>, all: bool| -> ChannelsAnswer {
        let r = test.store.reader().unwrap();
        chat_api::channels_answer(r.connection(), reader, q, all, now, head(test)).unwrap()
    };
    let human = list(&test, "human", None, false);
    assert_eq!(human.head.mode, "mirror");
    assert_eq!(human.head.read_at, now);
    assert!(human.head.change > 0);
    assert_eq!(human.direct[0].id, "direct:chief:human");
    for id in ["direct:human:study-a", "direct:designer-a:human", "direct:designer-a:study-a"] {
        assert!(human.direct.iter().any(|c| c.id == id), "missing direct {id}: {:?}", human.direct.iter().map(|c| &c.id).collect::<Vec<_>>());
    }
    assert_eq!(human.sprint.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["sprint:2026-12-31", "sprint:2027-01-01", "sprint:2027-01-02"]);
    assert_eq!(human.delivery.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["delivery:B001", "delivery:B002"]);
    // A member token sees every non-direct channel and only its own direct rows.
    let member = list(&test, "study-a", None, false);
    assert!(member.direct.iter().any(|c| c.id == "direct:human:study-a"));
    assert!(member.direct.iter().any(|c| c.id == "direct:designer-a:study-a"));
    assert!(!member.direct.iter().any(|c| c.id == "direct:chief:human"));
    assert!(!member.direct.iter().any(|c| c.id == "direct:designer-a:human"));
    assert_eq!(member.direct[0].id, "direct:designer-a:study-a");
    assert!(member.issues.iter().any(|i| i.channel.id == "issue:T0001"));
    assert!(member.issues.iter().any(|i| i.channel.id == "issue:T0002"));
    // q filters directs by participant id, name and role label.
    let by_name = list(&test, "human", Some("设计师"), false);
    let names: Vec<&str> = by_name.direct.iter().map(|c| c.id.as_str()).collect();
    assert!(names.contains(&"direct:designer-a:human") && names.contains(&"direct:designer-a:study-a"), "{names:?}");
    assert!(!names.contains(&"direct:chief:human") && !names.contains(&"direct:human:study-a"), "{names:?}");
    let by_id = list(&test, "human", Some("study-a"), false);
    let ids: Vec<&str> = by_id.direct.iter().map(|c| c.id.as_str()).collect();
    assert!(ids.contains(&"direct:human:study-a") && ids.contains(&"direct:designer-a:study-a"), "{ids:?}");
    assert!(!ids.contains(&"direct:designer-a:human"), "{ids:?}");
    let by_role = list(&test, "human", Some("task-investigator"), false);
    assert!(by_role.direct.iter().all(|c| c.id.contains("study-a")), "{:?}", by_role.direct.iter().map(|c| &c.id).collect::<Vec<_>>());
    assert!(by_role.direct.iter().any(|c| c.id == "direct:human:study-a"));
    // q on issues: id, title, open-assignment member id/name/role, and closed issues; trimmed and case-insensitive.
    let q_title = list(&test, "human", Some("  THREADS "), false);
    assert_eq!(q_title.issues.iter().map(|i| i.channel.id.as_str()).collect::<Vec<_>>(), ["issue:T0001"]);
    let q_id = list(&test, "human", Some("T0001"), false);
    assert!(q_id.issues.iter().any(|i| i.channel.id == "issue:T0001"));
    let q_closed = list(&test, "human", Some("zebra"), false);
    assert_eq!(q_closed.issues.iter().map(|i| i.channel.id.clone()).collect::<Vec<_>>(), vec![format!("issue:{zebra}")]);
    for q in ["study-a", "调查员甲", "调查员", "task-investigator"] {
        let found = list(&test, "human", Some(q), false);
        assert!(found.issues.iter().any(|i| i.channel.id == "issue:T0001"), "q {q} missed T0001: {:?}", found.issues.iter().map(|i| &i.channel.id).collect::<Vec<_>>());
    }
    let none = list(&test, "human", Some("no such thing"), false);
    assert!(none.issues.is_empty(), "{:?}", none.issues.iter().map(|i| &i.channel.id).collect::<Vec<_>>());
    assert!(none.direct.is_empty());

    // Issue ranking for the human: mentions/asks, then unread, running sprint, in work or recent chat; ordinary omitted.
    let mut t = Test::new();
    let mention = t.add_issue(json!({ "title": "Mention" }));
    let ask = t.add_issue(json!({ "title": "Ask" }));
    let unread = t.add_issue(json!({ "title": "Unread" }));
    let in_sprint = t.add_issue(json!({ "title": "In sprint" }));
    let working = t.add_issue(json!({ "title": "Working" }));
    let recent = t.add_issue(json!({ "title": "Recent" }));
    let ordinary = t.add_issue(json!({ "title": "Ordinary" }));
    let t_helper = t.add_issue(json!({ "title": "Helper" }));
    t.done("pm", dispatch_to(&format!("{t_helper}-1"), "study-a"));
    t.done("pm", post(Some(&format!("issue:{mention}")), None, None, "for @user"));
    let a = answer(&mut t, "study-a", post_ask(&format!("issue:{ask}"), "which?"));
    t.done("pm", Request::ChatGive { give: GiveMention { key: a["key"].as_str().unwrap().to_owned(), to: "user".into() } });
    t.done("study-a", post(Some(&format!("issue:{unread}")), None, None, "plain member words"));
    t.done("human", Request::SetGoal { sprint: "2026-12-31".into(), goal: "ship".into(), told: None, told_from: None, version: None });
    t.done("human", Request::ChooseIssue { sprint: "2026-12-31".into(), issue: in_sprint.clone(), why: None, version: None });
    t.done("human", Request::StartSprint { sprint: "2026-12-31".into(), version: None });
    t.done("human", state(&working, IssueState::Doing, None));
    t.done("human", post(Some(&format!("issue:{recent}")), None, None, "hello there"));
    let n_t = Test::now(&t);
    let ranked = {
        let r = t.store.reader().unwrap();
        chat_api::channels_answer(r.connection(), "human", None, false, n_t, head(&t)).unwrap()
    };
    let order: Vec<String> = ranked.issues.iter().map(|i| i.channel.item.clone().unwrap()).collect();
    assert_eq!(order, [mention.clone(), ask.clone(), unread.clone(), in_sprint.clone(), working.clone(), recent.clone(), t_helper.clone()]);
    assert!(!order.contains(&ordinary), "ordinary issue listed: {order:?}");
    assert!(!ranked.more);
    assert_eq!(ranked.issues[0].tasks.len(), 4, "tasks folded under the issue");
    // The PM: an ask not passed on comes first, then unread owed words, then in work; an old member's plain talk is omitted.
    let mut p = Test::new();
    let p_plain = p.add_issue(json!({ "title": "Plain talk" }));
    let p_helper = p.add_issue(json!({ "title": "Helper" }));
    p.done("pm", dispatch_to(&format!("{p_helper}-1"), "study-a"));
    p.done("study-a", post(Some(&format!("issue:{p_plain}")), None, None, "plain chatter"));
    p.later(25 * 3600);
    let p_ask = p.add_issue(json!({ "title": "Member ask" }));
    let p_user = p.add_issue(json!({ "title": "User word" }));
    let p_work = p.add_issue(json!({ "title": "In work" }));
    p.done("study-a", post_ask(&format!("issue:{p_ask}"), "may I?"));
    p.done("human", post(Some(&format!("issue:{p_user}")), None, None, "word for the PM"));
    p.done("human", state(&p_work, IssueState::Doing, None));
    let n_p = Test::now(&p);
    let pm_list = {
        let r = p.store.reader().unwrap();
        chat_api::channels_answer(r.connection(), "chief", None, false, n_p, head(&p)).unwrap()
    };
    let p_order: Vec<String> = pm_list.issues.iter().map(|i| i.channel.item.clone().unwrap()).collect();
    assert_eq!(p_order, [p_ask.clone(), p_user.clone(), p_helper.clone(), p_work.clone()]);
    assert!(!p_order.contains(&p_plain), "old member plain talk listed for the PM: {p_order:?}");

    // The cap: 50 issue channels with more, in the plain list, with q, and with all=1.
    let mut big = Test::new();
    for i in 1..=52 {
        let id = big.done("pm", Request::NewIssue { issue: from(json!({ "title": format!("Cap {i}"), "template": "plain" })) }).id;
        big.done("human", state(&id, IssueState::Doing, None));
    }
    let n_big = Test::now(&big);
    let listing = |q: Option<&str>, all: bool| -> ChannelsAnswer {
        let r = big.store.reader().unwrap();
        chat_api::channels_answer(r.connection(), "human", q, all, n_big, head(&big)).unwrap()
    };
    let plain = listing(None, false);
    assert_eq!(plain.issues.len(), 50);
    assert!(plain.more, "more must be true with 52 issues");
    assert_eq!(plain.head.mode, "mirror");
    assert!(plain.head.change > 0);
    let cap_q = listing(Some("cap"), false);
    assert_eq!(cap_q.issues.len(), 50);
    assert!(cap_q.more);
    let all = listing(None, true);
    assert_eq!(all.issues.len(), 50);
    assert!(all.more);
    let one = listing(Some("Cap 52"), false);
    assert_eq!(one.issues.len(), 1);
    assert!(!one.more);

    // The 7-day cutoffs: a closed sprint before today-7 and a given-up delivery opened before now-7 are dropped;
    // a closed sprint on the cutoff day and an open delivery stay.
    let mut old = Test::with_issue();
    old.done("human", Request::SetGoal { sprint: "2026-12-31".into(), goal: "closing".into(), told: None, told_from: None, version: None });
    old.done("human", Request::ChooseIssue { sprint: "2026-12-31".into(), issue: "T0001".into(), why: None, version: None });
    old.done("human", Request::StartSprint { sprint: "2026-12-31".into(), version: None });
    old.done("human", Request::EndSprint { sprint: "2026-12-31".into(), reached: true, why: None, version: None });
    old.done("human", Request::SetGoal { sprint: "2027-01-01".into(), goal: "edge".into(), told: None, told_from: None, version: None });
    let a1 = old.add_issue(json!({ "title": "Delivery one" }));
    old.ready(&a1);
    old.done("pm", Request::OpenDelivery { open: OpenDelivery::default() });
    old.done("pm", Request::GiveUpDelivery { delivery: "B001".into(), why: "old".into() });
    let a2 = old.add_issue(json!({ "title": "Delivery two" }));
    old.ready(&a2);
    old.done("pm", Request::OpenDelivery { open: OpenDelivery::default() });
    let a3 = old.add_issue(json!({ "title": "Delivery three" }));
    old.ready(&a3);
    old.later(8 * 86400);
    old.done("server", Request::Clock {});
    old.done("pm", Request::OpenDelivery { open: OpenDelivery::default() });
    old.done("pm", Request::GiveUpDelivery { delivery: "B003".into(), why: "new".into() });
    let n_old = Test::now(&old);
    let aged = {
        let r = old.store.reader().unwrap();
        chat_api::channels_answer(r.connection(), "human", None, false, n_old, head(&old)).unwrap()
    };
    assert_eq!(aged.sprint.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["sprint:2027-01-08", "sprint:2027-01-09", "sprint:2027-01-01"]);
    assert_eq!(aged.delivery.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["delivery:B002", "delivery:B003"]);
}

#[test]
fn a_message_is_posted_and_threads() {
    let mut test = Test::with_issue();
    let a = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "hello @study-a"));
    assert_eq!(a["key"], "m1");
    assert_eq!(a["channel"], "issue:T0001");
    // Mention delivery to study-a.
    let r = test.store.reader().unwrap();
    let n: i64 = r.connection().query_row("SELECT count(*) FROM chat_delivery WHERE message = 1 AND to_user = 'study-a' AND reason = 'mention'", [], |x| x.get(0)).unwrap();
    assert_eq!(n, 1);
    let text: String = r.connection().query_row("SELECT text FROM chat_message WHERE number = 1", [], |x| x.get(0)).unwrap();
    assert_eq!(text, "hello @study-a");
    drop(r);
    // Thread reply by human.
    let a = answer(&mut test, "human", post(None, None, Some("m1"), "in thread"));
    assert_eq!(a["thread"], "m1");
    // thread_only on a channel set so by the PM
    test.done("pm", Request::ChatSettings { settings: ChatSettings { channel: "issue:T0001".into(), thread_only: Some(Some(true)), slow_seconds: None } });
    let e = test.refused("human", post(Some("issue:T0001"), None, None, "top"));
    assert_eq!(e.error, Code::ThreadOnly);
    assert_eq!(e.message, "#issue:T0001 takes replies in threads only: give the thread of a message you answer.");
    test.done("human", post(None, None, Some("m1"), "reply ok"));
    // Empty text
    let e = test.refused("human", post(Some("issue:T0001"), None, None, "  "));
    assert_eq!(e.message, "The message is empty.");
    // Too long
    let long = "a".repeat(4001);
    let e = test.refused("human", post(Some("issue:T0001"), None, None, &long));
    assert_eq!(e.error, Code::TooLong);
    assert_eq!(e.message, "A chat message is at most 4000 characters; this one has 4001.");
    // Unknown member in to
    let e = test.refused("human", post(None, Some("nobody"), None, "hi"));
    assert_eq!(e.message, "There is no member nobody.");
    // self direct
    let e = test.refused("human", post(None, Some("user"), None, "hi"));
    assert_eq!(e.message, "You cannot open a direct channel with yourself.");
    // channel and to
    let mut bad = PostMessage { channel: Some("issue:T0001".into()), to: Some("study-a".into()), thread: None, text: "x".into(), ask: None };
    let e = test.refused("human", Request::ChatMessage { post: bad.clone() });
    assert_eq!(e.message, "Give a channel or to whom it goes, not both.");
    bad.channel = None; bad.to = None;
    let e = test.refused("human", Request::ChatMessage { post: bad });
    assert_eq!(e.message, "Give a channel or to whom it goes: channel or to.");
}

#[test]
fn thread_view_and_withdraw_edit() {
    let mut test = Test::with_issue();
    answer(&mut test, "human", post(Some("issue:T0001"), None, None, "root"));
    answer(&mut test, "human", post(None, None, Some("m1"), "reply"));
    let r = test.store.reader().unwrap();
    let now = test.now.load(std::sync::atomic::Ordering::SeqCst);
    let t = chat_api::thread_answer(r.connection(), "human", "m1", now, head(&test)).unwrap();
    assert_eq!(t.root.key, "m1");
    assert_eq!(t.root.replies.count, 1);
    assert_eq!(t.replies.len(), 1);
    assert_eq!(t.replies[0].key, "m2");
    assert_eq!(t.replies[0].root.as_deref(), Some("m1"));
    drop(r);
    // Wrong version conflict.
    let mut edit = EditMessage { key: "m1".into(), text: "new".into(), version: 2 };
    let e = test.refused("human", Request::ChatEdit { edit: edit.clone() });
    assert_eq!(e.error, Code::VersionConflict);
    assert_eq!(e.message, "Chat message m1 was changed (version 1, yours 2).");
    edit.version = 1;
    test.done("human", Request::ChatEdit { edit });
    let r = test.store.reader().unwrap();
    let row = r.connection().query_row("SELECT text, version, edited IS NOT NULL FROM chat_message WHERE number = 1", [], |x| Ok((x.get::<_, String>(0)?, x.get::<_, i64>(1)?, x.get::<_, i64>(2)?))).unwrap();
    assert_eq!(row, ("new".to_string(), 2, 1));
    let old: String = r.connection().query_row("SELECT text FROM chat_edit WHERE message = 1", [], |x| x.get(0)).unwrap();
    assert_eq!(old, "root");
    drop(r);
    // Another member cannot edit.
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let e = test.refused("study-a", Request::ChatEdit { edit: EditMessage { key: "m1".into(), text: "x".into(), version: 2 } });
    assert_eq!(e.message, "m1 is of human: write your own.");
    // Withdraw
    test.done("human", Request::ChatWithdraw { withdraw: WithdrawMessage { key: "m1".into(), version: 2 } });
    let r = test.store.reader().unwrap();
    let w: Option<i64> = r.connection().query_row("SELECT withdrawn FROM chat_message WHERE number = 1", [], |x| x.get(0)).unwrap();
    assert!(w.is_some());
    drop(r);
    let e = test.refused("human", post(None, None, Some("m1"), "again"));
    assert_eq!(e.message, "m1 was withdrawn: start a new message.");
}

#[test]
fn an_ask_and_a_decision_and_give() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let a = answer(&mut test, "study-a", post_ask("issue:T0001", "may I?"));
    let key = a["key"].as_str().unwrap().to_owned();
    let r = test.store.reader().unwrap();
    let passed: Option<i64> = r.connection().query_row("SELECT passed_on FROM chat_message WHERE number = ?1", [a["number"].as_i64().unwrap()], |x| x.get(0)).unwrap();
    assert!(passed.is_none());
    let n: i64 = r.connection().query_row("SELECT count(*) FROM chat_delivery WHERE to_user = 'chief' AND reason = 'ask'", [], |x| x.get(0)).unwrap();
    assert_eq!(n, 1);
    drop(r);
    // Decide before passed on -> 403
    let e = test.refused("human", Request::ChatDecide { decide: DecideMessage { key: key.clone(), option: Some(0), words: None } });
    assert_eq!(e.message, format!("{key} waits for the PM: only the PM passes it to the user."));
    // Member cannot give
    let e = test.refused("study-a", Request::ChatGive { give: GiveMention { key: key.clone(), to: "user".into() } });
    assert_eq!(e.message, "study-a (task-investigator) may not do \"chat_give\": the PM does.");
    test.done("pm", Request::ChatGive { give: GiveMention { key: key.clone(), to: "user".into() } });
    // Decide now
    let d = answer(&mut test, "human", Request::ChatDecide { decide: DecideMessage { key: key.clone(), option: Some(0), words: None } });
    assert_eq!(d["answers"], key);
    let r = test.store.reader().unwrap();
    let row = r.connection().query_row("SELECT kind, user, answers, option, told, text FROM chat_message WHERE kind = 'decision'", [], |x| Ok((x.get::<_, String>(0)?, x.get::<_, String>(1)?, x.get::<_, i64>(2)?, x.get::<_, i64>(3)?, x.get::<_, i64>(4)?, x.get::<_, String>(5)?))).unwrap();
    assert_eq!(row, ("decision".into(), "human".into(), a["number"].as_i64().unwrap(), 0, 1, "yes".into()));
    let n: i64 = r.connection().query_row("SELECT count(*) FROM chat_delivery WHERE to_user = 'study-a' AND reason = 'answer'", [], |x| x.get(0)).unwrap();
    assert_eq!(n, 1);
    drop(r);
    // Second decide refused
    let e = test.refused("human", Request::ChatDecide { decide: DecideMessage { key: key.clone(), option: Some(1), words: None } });
    assert!(e.message.starts_with(&format!("{key} is answered: m")));
    // Not a question
    test.done("human", post(Some("issue:T0001"), None, None, "plain"));
    let e = test.refused("human", Request::ChatDecide { decide: DecideMessage { key: "m3".into(), option: Some(0), words: None } });
    assert_eq!(e.message, "m3 is not a question.");
}

#[test]
fn unread_and_read_and_fence() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let first = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "hello"));
    let second = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "again"));
    let _ = (first, second);
    let (total, _m) = {
        let r = test.store.reader().unwrap();
        let now = test.now.load(std::sync::atomic::Ordering::SeqCst);
        (chat_api::unread_total(r.connection(), "study-a", now).unwrap(), 0)
    };
    // study-a watches issue:T0001 because of the open assignment.
    assert_eq!(total, 2);
    let a = answer(&mut test, "study-a", read_channel("issue:T0001"));
    assert_eq!(a["marked"], 2);
    assert_eq!(a["unread"], 0);
    // A message at the fence: first comment did not exclude the new one.
    let r = test.store.reader().unwrap();
    let row = r.connection().query_row("SELECT first_chat, first_entry FROM chat_channel WHERE id = 'issue:T0001'", [], |x| Ok((x.get::<_, i64>(0)?, x.get::<_, i64>(1)?))).unwrap();
    assert_eq!(row, (0, 0));
    drop(r);
    // Key read moves one cursor only.
    let third = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "third"));
    let third_key = third["key"].as_str().unwrap().to_owned();
    let third_num = third["number"].as_i64().unwrap();
    let now = test.now.load(std::sync::atomic::Ordering::SeqCst);
    let a = answer(&mut test, "study-a", Request::ChatRead { read: ReadChat { keys: Some(vec![third_key.clone()]), ..Default::default() } });
    let _ = a;
    let r = test.store.reader().unwrap();
    let n: i64 = r.connection().query_row("SELECT last_chat FROM chat_read WHERE channel = 'issue:T0001' AND user = 'study-a'", [], |x| x.get(0)).unwrap();
    assert_eq!(n, third_num);
    let unread = chat_api::unread_total(r.connection(), "study-a", now).unwrap();
    assert_eq!(unread, 0);
    // Invalid read forms
    let e = test.refused("study-a", Request::ChatRead { read: ReadChat { following: Some(true), ..Default::default() } });
    assert_eq!(e.message, "Following is of a thread.");
    let e = test.refused("study-a", Request::ChatRead { read: ReadChat { up_to_chat: Some(3), ..Default::default() } });
    assert_eq!(e.message, "Up to chat needs a channel.");
    let e = test.refused("study-a", Request::ChatRead { read: ReadChat { keys: Some(vec![]), ..Default::default() } });
    assert_eq!(e.message, "No key is named.");
}

#[test]
fn permissions_and_directs() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    // Member cannot use settings, move, delivery
    let e = test.refused("study-a", Request::ChatSettings { settings: ChatSettings { channel: "issue:T0001".into(), thread_only: Some(Some(true)), slow_seconds: None } });
    assert_eq!(e.message, "study-a (task-investigator) may not do \"chat_settings\": the PM does.");
    let e = test.refused("study-a", Request::ChatMove { r#move: MoveMessage { key: "m1".into(), channel: "issue:T0001".into() } });
    assert_eq!(e.message, "study-a (task-investigator) may not do \"chat_move\": the PM does.");
    // Non-PM member cannot write directly to the user
    let e = test.refused("study-a", post(None, Some("user"), None, "hi"));
    assert_eq!(e.message, "Only the PM writes to the user directly: ask the PM to pass it on.");
    // Human direct to PM works
    let a = answer(&mut test, "human", post(None, Some("pm"), None, "hi PM"));
    assert!(a["channel"].as_str().unwrap().starts_with("direct:"));
    // Member cannot read another's direct
    let e = test.refused("study-a", read_channel(a["channel"].as_str().unwrap()));
    assert_eq!(e.error, Code::NotAllowed);
    assert!(e.message.contains("is between"), "{}", e.message);
    // Human reads all directs
    let now = test.now.load(std::sync::atomic::Ordering::SeqCst);
    let r = test.store.reader().unwrap();
    let c = chat_api::channel_answer(r.connection(), "human", a["channel"].as_str().unwrap(), now, head(&test)).unwrap();
    assert_eq!(c.channel.unread, 0);
}

#[test]
fn notices_of_changes() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let r = test.store.reader().unwrap();
    let text: String = r.connection().query_row("SELECT text FROM chat_message WHERE kind = 'notice' AND channel = 'task:T0001-1' ORDER BY number DESC LIMIT 1", [], |x| x.get(0)).unwrap();
    assert_eq!(text, "调查员甲（调查员）接手 T0001-1 Study，运行 R0002");
    let user: String = r.connection().query_row("SELECT user FROM chat_message WHERE kind = 'notice' ORDER BY number DESC LIMIT 1", [], |x| x.get(0)).unwrap();
    assert_eq!(user, "server");
    drop(r);
    // A flag has a notice; Block does not add a notice beyond its log.
    test.done("human", Request::SetFlag { item: "T0001".into(), set: pm_api::change::SetFlag { why: Some("waiting".into()), r#for: None } });
    let r = test.store.reader().unwrap();
    let text: String = r.connection().query_row("SELECT text FROM chat_message WHERE kind = 'notice' AND channel = 'issue:T0001' ORDER BY number DESC LIMIT 1", [], |x| x.get(0)).unwrap();
    assert_eq!(text, "T0001 受阻：waiting");
}


#[test]
fn notice_inputs_and_no_notice() {
    // Start, Submit and Return (round and first line of the points).
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    test.done("study-a", start("T0001-1"));
    let texts = |test: &Test, chan: &str| -> Vec<String> {
        let r = test.store.reader().unwrap();
        r.connection()
            .prepare("SELECT text FROM chat_message WHERE kind = 'notice' AND channel = ?1 ORDER BY number")
            .unwrap()
            .query_map([chan], |x| x.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    assert!(texts(&test, "task:T0001-1").contains(&"T0001-1 Study：待办 → 进行中（调查员甲）".to_owned()), "{:?}", texts(&test, "task:T0001-1"));
    test.done("study-a", submit("T0001-1"));
    assert!(texts(&test, "task:T0001-1").contains(&"T0001-1 Study：进行中 → 评审中（调查员甲）".to_owned()), "{:?}", texts(&test, "task:T0001-1"));
    let reviewer = test.done("pm", dispatch("T0001-1")).more["user"].as_str().unwrap().to_owned();
    test.done(&reviewer, give_back("T0001-1", None));
    let back = texts(&test, "task:T0001-1");
    let returned: Vec<&String> = back.iter().filter(|t| t.contains("第 2 轮")).collect();
    assert_eq!(returned.len(), 1, "{back:?}");
    assert_eq!(returned[0], "T0001-1 Study：评审中 → 进行中（可行性审查员甲）；第 2 轮：row 3 is wrong");

    // Block writes no notice; Pass and Reopen; Skip (Leave out) by the user.
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    test.done("study-a", start("T0001-1"));
    let before = texts(&test, "task:T0001-1").len();
    test.done("study-a", Request::Block { task: "T0001-1".into(), why: "no manual".into() });
    assert_eq!(texts(&test, "task:T0001-1").len(), before, "Block wrote a notice");
    test.done("human", Request::TakeFlag { item: "T0001-1".into(), why: None });
    test.done("study-a", submit("T0001-1"));
    let reviewer = test.done("pm", dispatch("T0001-1")).more["user"].as_str().unwrap().to_owned();
    test.done(&reviewer, pass("T0001-1"));
    let passed = texts(&test, "task:T0001-1");
    assert!(passed.contains(&"T0001-1 Study：评审中 → 完成（可行性审查员甲）".to_owned()), "{passed:?}");
    test.done("pm", Request::Reopen { task: "T0001-1".into(), why: "again".into() });
    let reopened = texts(&test, "task:T0001-1");
    assert!(reopened.contains(&"T0001-1 Study：完成 → 进行中（项目经理）".to_owned()), "{reopened:?}");
    test.done("human", Request::Skip { task: "T0001-2".into(), why: "known already".into() });
    let skipped = texts(&test, "task:T0001-2");
    assert!(skipped.contains(&"T0001-2 Design：待办 → 不做（您）".to_owned()), "{skipped:?}");

    // A flag with `for` and its lifting.
    test.done("human", Request::SetFlag { item: "T0001".into(), set: pm_api::change::SetFlag { why: Some("waiting".into()), r#for: Some("T0001-1".into()) } });
    let flagged = texts(&test, "issue:T0001");
    assert!(flagged.contains(&"T0001 受阻：waiting（等 T0001-1）".to_owned()), "{flagged:?}");
    test.done("human", Request::TakeFlag { item: "T0001".into(), why: None });
    let lifted = texts(&test, "issue:T0001");
    assert!(lifted.contains(&"T0001 解除受阻".to_owned()), "{lifted:?}");

    // The clock ends one day's sprint and begins the next: two notices.
    let mut test = Test::with_issue();
    for (day, goal) in [("2026-12-31", "今天"), ("2027-01-01", "明天")] {
        test.done("human", Request::SetGoal { sprint: day.into(), goal: goal.into(), told: None, told_from: None, version: None });
    }
    test.later(24 * 3600);
    test.done("server", Request::Clock {});
    let ended = texts(&test, "sprint:2026-12-31");
    let begun = texts(&test, "sprint:2027-01-01");
    assert!(ended.contains(&"Sprint 12-31 结束：未达到目标".to_owned()), "{ended:?}");
    assert!(begun.contains(&"Sprint 01-01 开始，目标：明天".to_owned()), "{begun:?}");

    // A push through the push task of a delivery writes only the delivery notice.
    let mut test = Test::with_issue();
    test.ready("T0001");
    let repo = test.folder.path().join("repository");
    std::fs::create_dir_all(&repo).unwrap();
    for words in [vec!["init", "-q", "-b", "main"], vec!["commit", "-q", "--allow-empty", "-m", "a"]] {
        let out = std::process::Command::new("git")
            .arg("-C").arg(&repo).args(["-c", "user.name=t", "-c", "user.email=t@example.com"]).args(&words).output().unwrap();
        assert!(out.status.success(), "{words:?}: {}", String::from_utf8_lossy(&out.stderr));
    }
    test.done("pm", Request::OpenDelivery { open: OpenDelivery::default() });
    for n in 1..=4 {
        test.done("human", Request::Move { task: format!("B001-{n}"), by: pm_api::change::Move { transition: "leave_out".into(), why: Some("leave out".into()), ..Default::default() } });
    }
    test.done("human", Request::Move {
        task: "B001-5".into(),
        by: pm_api::change::Move { transition: "push".into(), commit: Some("abc1234".into()), confirm: vec!["docs-read".into(), "precheck-clean".into()], ..Default::default() },
    });
    let pushed = texts(&test, "delivery:B001");
    assert!(pushed.contains(&"交付 B001 推送完成 abc1234".to_owned()), "{pushed:?}");
    assert!(!pushed.iter().any(|t| t.contains("B001-5")), "a Transition notice beside the push notice: {pushed:?}");
}

#[test]
fn notices_of_every_kind_and_no_notice() {
    let texts = |test: &Test, chan: &str| -> Vec<String> {
        let r = test.store.reader().unwrap();
        r.connection()
            .prepare("SELECT text FROM chat_message WHERE kind = 'notice' AND channel = ?1 ORDER BY number")
            .unwrap()
            .query_map([chan], |x| x.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    let notice_count = |test: &Test| -> i64 {
        let r = test.store.reader().unwrap();
        r.connection().query_row("SELECT count(*) FROM chat_message WHERE kind = 'notice'", [], |x| x.get(0)).unwrap()
    };
    let last_change_fields = |test: &Test| -> Value {
        let r = test.store.reader().unwrap();
        let seq = r.connection().query_row("SELECT max(seq) FROM change", [], |x| x.get::<_, i64>(0)).unwrap();
        let text: String = r.connection().query_row("SELECT fields FROM change WHERE seq = ?1", [seq], |x| x.get(0)).unwrap();
        serde_json::from_str(&text).unwrap()
    };
    let change_notice_rows = |fields: &Value| -> Vec<String> {
        fields
            .as_array()
            .into_iter()
            .flatten()
            .filter(|f| f["table"] == "chat_message")
            .filter_map(|f| f["after"]["text"].as_str().map(str::to_owned))
            .collect()
    };
    // Flags, states and their change rows; notices are not unread and make no delivery.
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    test.done("human", Request::SetFlag { item: "T0001".into(), set: pm_api::change::SetFlag { why: Some("waiting".into()), r#for: None } });
    assert!(texts(&test, "issue:T0001").contains(&"T0001 受阻：waiting".to_owned()), "{:?}", texts(&test, "issue:T0001"));
    let fields = last_change_fields(&test);
    assert_eq!(change_notice_rows(&fields), ["T0001 受阻：waiting"], "the notice is in the same change row");
    test.done("human", Request::TakeFlag { item: "T0001".into(), why: None });
    assert!(texts(&test, "issue:T0001").contains(&"T0001 解除受阻".to_owned()));
    test.done("human", Request::SetFlag { item: "T0001".into(), set: pm_api::change::SetFlag { why: Some("hold".into()), r#for: Some("  ".into()) } });
    assert_eq!(texts(&test, "issue:T0001").last().unwrap(), "T0001 受阻：hold");
    test.done("human", Request::TakeFlag { item: "T0001".into(), why: None });
    test.done("human", Request::SetFlag { item: "T0001-1".into(), set: pm_api::change::SetFlag { why: Some("wait".into()), r#for: Some("T0001".into()) } });
    assert!(texts(&test, "task:T0001-1").contains(&"T0001-1 受阻：wait（等 T0001）".to_owned()), "{:?}", texts(&test, "task:T0001-1"));
    test.done("human", Request::TakeFlag { item: "T0001-1".into(), why: None });
    assert!(texts(&test, "task:T0001-1").contains(&"T0001-1 解除受阻".to_owned()));
    // The notice is not unread for a member watching the channel and makes no delivery.
    {
        let r = test.store.reader().unwrap();
        let now = Test::now(&test);
        let u = chat_api::unread_answer(r.connection(), "study-a", now, head(&test)).unwrap();
        let delivering: i64 = r.connection().query_row("SELECT count(*) FROM chat_delivery d JOIN chat_message m ON m.number = d.message WHERE m.kind = 'notice'", [], |x| x.get(0)).unwrap();
        assert_eq!((u.total, delivering), (0, 0), "{u:?}");
    }
    test.done("human", state("T0001", IssueState::Blocked, Some("later")));
    assert_eq!(texts(&test, "issue:T0001").last().unwrap(), "T0001 → blocked（later）");
    test.done("human", state("T0001", IssueState::Doing, None));
    assert_eq!(texts(&test, "issue:T0001").last().unwrap(), "T0001 → 进行中");
    // A retry with the same Idempotency-Key adds no notice; one row stays.
    let who = test.actor("human");
    let flag = Request::SetFlag { item: "T0001".into(), set: pm_api::change::SetFlag { why: Some("once".into()), r#for: None } };
    let before = notice_count(&test);
    let first = test.send(&who, Some("notice-key"), &flag).unwrap();
    assert_eq!(notice_count(&test), before + 1);
    let again = test.send(&who, Some("notice-key"), &flag).unwrap();
    assert_eq!((again.change, notice_count(&test)), (first.change, before + 1));
    assert_eq!(texts(&test, "issue:T0001").iter().filter(|t| t.as_str() == "T0001 受阻：once").count(), 1);
    test.done("human", Request::TakeFlag { item: "T0001".into(), why: None });
    // No notice for the other verbs.
    let version = test.item("T0001", &[])["version"].as_i64().unwrap();
    for (user, request) in [
        ("pm", set("T0001", json!({ "priority": "high", "version": version }))),
        ("pm", Request::SetMark { item: "T0001".into(), mark: from(json!({ "c": 6, "m": 2, "r": 6, "g": 0, "u": 6, "ground": "p. 31" })) }),
        ("human", Request::SetFirst { item: "T0001".into(), words: Some("this first".into()), told: None, told_from: None }),
        ("pm", claim("T0001", "crates/extra/**")),
        ("pm", Request::RemoveClaim { item: "T0001".into(), pattern: "crates/extra/**".into() }),
        ("pm", Request::AddLink { item: "T0001".into(), link: from(json!({ "kind": "page", "target": "p. 31", "label": "p" })) }),
        ("pm", Request::RemoveLink { item: "T0001".into(), link: from(json!({ "kind": "page", "target": "p. 31" })) }),
        ("pm", Request::Waive { item: "T0001".into(), rule: Code::ClaimMissing, why: "only docs".into() }),
        ("pm", Request::WriteSection { item: "T0001".into(), name: "Brief".into(), write: WriteSection { version: None, text: "new brief".into() } }),
        ("pm", Request::AppendSection { item: "T0001".into(), name: "Brief".into(), text: " more".into() }),
        ("human", Request::Log { item: "T0001".into(), text: "a line".into() }),
        ("human", Request::Comment { item: "T0001".into(), text: "a comment".into() }),
        ("human", Request::AddPerson { person: NewPerson { id: "new-a".into(), name: "New A".into(), role: "java-engineer".into(), good_at: vec![] }, why: "more work".into() }),
        ("human", Request::SetPerson { person: "new-a".into(), set: SetPerson { name: Some("New B".into()), ..Default::default() }, why: "a name".into() }),
        ("human", post(Some("issue:T0001"), None, None, "a chat message")),
        ("human", Request::ChatRead { read: ReadChat::default() }),
        ("human", Request::ChatSettings { settings: ChatSettings { channel: "issue:T0001".into(), thread_only: Some(Some(false)), slow_seconds: None } }),
    ] {
        let before = notice_count(&test);
        test.done(user, request);
        assert_eq!(notice_count(&test), before, "{user} wrote a notice");
    }
    // No notice for the other chat verbs either: a chat ask, give, decide, edit, withdraw, a mirror and its move,
    // and every delivery act.
    let mut c = Test::with_issue();
    c.done("pm", dispatch_to("T0001-1", "study-a"));
    let keep = |test: &mut Test, user: &str, request: Request| {
        let before = notice_count(test);
        test.done(user, request);
        assert_eq!(notice_count(test), before, "{user} wrote a notice");
    };
    let base = notice_count(&c);
    let ask = answer(&mut c, "study-a", post_ask("issue:T0001", "which?"));
    let ask_key = ask["key"].as_str().unwrap().to_owned();
    assert_eq!(notice_count(&c), base, "a chat ask wrote a notice");
    keep(&mut c, "pm", Request::ChatGive { give: GiveMention { key: ask_key.clone(), to: "user".into() } });
    keep(&mut c, "human", Request::ChatDecide { decide: DecideMessage { key: ask_key, option: Some(0), words: None } });
    let own = answer(&mut c, "human", post(Some("issue:T0001"), None, None, "to edit"));
    let own_key = own["key"].as_str().unwrap().to_owned();
    keep(&mut c, "human", Request::ChatEdit { edit: EditMessage { key: own_key.clone(), text: "edited".into(), version: 1 } });
    keep(&mut c, "human", Request::ChatWithdraw { withdraw: WithdrawMessage { key: own_key, version: 2 } });
    let hook = pm_api::ChatHook { at: Some(Test::now(&c)), tool_use_id: Some("toolu_notice".into()), agent_id: None, session_id: Some("nnnnnnnn".into()), to: Some("pm".into()), message: "unplaced mirror".into() };
    let mirror = c.done("server", Request::ChatHook { hook }).more["key"].as_str().unwrap().to_owned();
    assert_eq!(notice_count(&c), base, "a mirror wrote a notice");
    keep(&mut c, "pm", Request::ChatMove { r#move: MoveMessage { key: mirror, channel: "issue:T0001".into() } });
    let d1 = answer(&mut c, "human", post(None, Some("study-a"), None, "delivery one"));
    let k1 = d1["key"].as_str().unwrap().to_owned();
    let d2 = answer(&mut c, "human", post(None, Some("study-a"), None, "delivery two"));
    let k2 = d2["key"].as_str().unwrap().to_owned();
    assert_eq!(notice_count(&c), base, "a direct message wrote a notice");
    keep(&mut c, "pm", Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: Some("study-a".into()), keys: None, how: None, why: None } });
    keep(&mut c, "pm", Request::ChatDelivery { delivery: DeliveryAct { act: "failed".into(), user: None, keys: Some(vec![k1.clone()]), how: None, why: Some("no answer".into()) } });
    keep(&mut c, "pm", Request::ChatDelivery { delivery: DeliveryAct { act: "retry".into(), user: None, keys: Some(vec![k1.clone()]), how: None, why: None } });
    keep(&mut c, "pm", Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: Some("study-a".into()), keys: None, how: None, why: None } });
    keep(&mut c, "pm", Request::ChatDelivery { delivery: DeliveryAct { act: "sent".into(), user: None, keys: Some(vec![k1]), how: Some(How::Manual), why: None } });
    keep(&mut c, "pm", Request::ChatDelivery { delivery: DeliveryAct { act: "drop".into(), user: None, keys: Some(vec![k2]), how: None, why: Some("not needed".into()) } });
    // Block writes no notice; Join writes none (its own change row has no chat_message).
    let mut blk = Test::with_issue();
    blk.done("pm", dispatch_to("T0001-1", "study-a"));
    blk.done("study-a", start("T0001-1"));
    let before = notice_count(&blk);
    blk.done("study-a", Request::Block { task: "T0001-1".into(), why: "no manual".into() });
    assert_eq!(notice_count(&blk), before);
    assert!(change_notice_rows(&last_change_fields(&blk)).is_empty());
    {
        let r = blk.store.reader().unwrap();
        let seq: i64 = r.connection().query_row("SELECT max(seq) FROM change", [], |x| x.get(0)).unwrap();
        let verb: String = r.connection().query_row("SELECT verb FROM change WHERE seq = ?1", [seq], |x| x.get(0)).unwrap();
        assert_eq!(verb, "block");
    }
    let mut j = Test::with_issue();
    j.ready("T0001");
    {
        let r = j.store.reader().unwrap();
        let seq: i64 = r.connection().query_row("SELECT max(seq) FROM change", [], |x| x.get(0)).unwrap();
        let (verb, fields): (String, String) = r.connection().query_row("SELECT verb, fields FROM change WHERE seq = ?1", [seq], |x| Ok((x.get(0)?, x.get(1)?))).unwrap();
        assert_eq!(verb, "join");
        assert!(!fields.contains("chat_message"), "join wrote a notice: {fields}");
    }

    // Sprints: goal, choose, unchoose, start, end, cancel, set_reached (no notice), and clock start with no goal.
    let mut s = Test::with_issue();
    s.done("human", Request::SetGoal { sprint: "2026-12-31".into(), goal: "ship".into(), told: None, told_from: None, version: None });
    assert_eq!(texts(&s, "sprint:2026-12-31").last().unwrap(), "Sprint 12-31 目标改为：ship");
    s.done("human", Request::ChooseIssue { sprint: "2026-12-31".into(), issue: "T0001".into(), why: Some("small".into()), version: None });
    assert_eq!(texts(&s, "sprint:2026-12-31").last().unwrap(), "Sprint 12-31 加入 T0001（small）");
    s.done("human", Request::UnchooseIssue { sprint: "2026-12-31".into(), issue: "T0001".into(), why: Some("too big".into()), version: None });
    assert_eq!(texts(&s, "sprint:2026-12-31").last().unwrap(), "Sprint 12-31 移出 T0001（too big）");
    s.done("human", Request::ChooseIssue { sprint: "2026-12-31".into(), issue: "T0001".into(), why: None, version: None });
    assert_eq!(texts(&s, "sprint:2026-12-31").last().unwrap(), "Sprint 12-31 加入 T0001");
    s.done("human", Request::StartSprint { sprint: "2026-12-31".into(), version: None });
    assert_eq!(texts(&s, "sprint:2026-12-31").last().unwrap(), "Sprint 12-31 开始，目标：ship");
    s.done("human", Request::EndSprint { sprint: "2026-12-31".into(), reached: true, why: Some("done".into()), version: None });
    assert_eq!(texts(&s, "sprint:2026-12-31").last().unwrap(), "Sprint 12-31 结束：达到目标（done）");
    let before = notice_count(&s);
    s.done("human", Request::SetReached { sprint: "2026-12-31".into(), reached: false, why: Some("late".into()) });
    assert_eq!(notice_count(&s), before, "SetReached wrote a notice");
    assert!(change_notice_rows(&last_change_fields(&s)).is_empty());
    let mut s2 = Test::with_issue();
    s2.done("human", Request::SetGoal { sprint: "2026-12-31".into(), goal: "ship".into(), told: None, told_from: None, version: None });
    s2.done("human", Request::ChooseIssue { sprint: "2026-12-31".into(), issue: "T0001".into(), why: None, version: None });
    s2.done("human", Request::StartSprint { sprint: "2026-12-31".into(), version: None });
    s2.done("human", Request::EndSprint { sprint: "2026-12-31".into(), reached: false, why: None, version: None });
    assert_eq!(texts(&s2, "sprint:2026-12-31").last().unwrap(), "Sprint 12-31 结束：未达到目标");
    let mut s3 = Test::with_issue();
    s3.done("human", Request::SetGoal { sprint: "2027-01-02".into(), goal: "x".into(), told: None, told_from: None, version: None });
    s3.done("human", Request::CancelSprint { sprint: "2027-01-02".into(), why: "holiday".into(), told: None, told_from: None });
    assert_eq!(texts(&s3, "sprint:2027-01-02").last().unwrap(), "Sprint 01-02 取消（holiday）");
    let mut clk = Test::with_issue();
    clk.done("human", Request::SetGoal { sprint: "2026-12-31".into(), goal: "today".into(), told: None, told_from: None, version: None });
    clk.later(24 * 3600);
    clk.done("server", Request::Clock {});
    assert!(texts(&clk, "sprint:2026-12-31").contains(&"Sprint 12-31 结束：未达到目标".to_owned()), "{:?}", texts(&clk, "sprint:2026-12-31"));
    assert!(texts(&clk, "sprint:2027-01-01").contains(&"Sprint 01-01 开始（还没有目标）".to_owned()), "{:?}", texts(&clk, "sprint:2027-01-01"));

    // Deliveries: open, add and take out (two channels each), push and give up.
    let mut d = Test::with_issue();
    d.ready("T0001");
    d.done("pm", Request::OpenDelivery { open: OpenDelivery::default() });
    assert_eq!(texts(&d, "delivery:B001").last().unwrap(), "交付 B001 开始");
    let extra = d.add_issue(json!({ "title": "Extra" }));
    d.ready(&extra);
    d.done("pm", Request::AddToDelivery { delivery: "B001".into(), issue: extra.clone() });
    let added = format!("{extra} 加入交付 B001");
    assert!(texts(&d, "delivery:B001").contains(&added));
    assert!(texts(&d, &format!("issue:{extra}")).contains(&added));
    let fields = last_change_fields(&d);
    assert_eq!(change_notice_rows(&fields).iter().filter(|t| *t == &added).count(), 2, "add writes two notices in one change");
    d.done("pm", Request::TakeOutOfDelivery { delivery: "B001".into(), issue: extra.clone(), taken: TakenOut { red: "red".into(), cause: "cause".into(), repeat: "repeat".into() } });
    let taken = format!("{extra} 移出交付 B001（red）");
    assert!(texts(&d, "delivery:B001").contains(&taken));
    assert!(texts(&d, &format!("issue:{extra}")).contains(&taken));
    let fields = last_change_fields(&d);
    assert_eq!(change_notice_rows(&fields).iter().filter(|t| *t == &taken).count(), 2, "take out writes two notices in one change");
    for n in 1..=4 {
        d.done("human", Request::Move { task: format!("B001-{n}"), by: pm_api::change::Move { transition: "leave_out".into(), why: Some("skip".into()), ..Default::default() } });
    }
    d.done("human", Request::PushDelivery { delivery: "B001".into(), commit: "abc1234".into(), confirm: vec!["docs-read".into(), "precheck-clean".into()] });
    assert_eq!(texts(&d, "delivery:B001").last().unwrap(), "交付 B001 推送完成 abc1234");
    let mut g = Test::with_issue();
    g.ready("T0001");
    g.done("pm", Request::OpenDelivery { open: OpenDelivery::default() });
    g.done("pm", Request::GiveUpDelivery { delivery: "B001".into(), why: "not needed".into() });
    assert_eq!(texts(&g, "delivery:B001").last().unwrap(), "交付 B001 放弃：not needed");

    // A notice bypasses thread-only and is not counted in a member's flood limit; a member flood of notices is none.
    let mut l = Test::with_issue();
    l.done("pm", dispatch_to("T0001-1", "study-a"));
    for i in 0..19 {
        l.done("study-a", post(Some("issue:T0001"), None, None, &format!("m{i}")));
    }
    l.done("human", Request::SetFlag { item: "T0001".into(), set: pm_api::change::SetFlag { why: Some("note".into()), r#for: None } });
    l.done("study-a", post(Some("issue:T0001"), None, None, "m19"));
    let e = l.refused("study-a", post(Some("issue:T0001"), None, None, "over"));
    assert_eq!(e.message, "Too fast in #issue:T0001: wait 60 seconds (more than 20 messages a minute).");
    l.done("human", Request::TakeFlag { item: "T0001".into(), why: None });
    l.done("human", Request::ChatSettings { settings: ChatSettings { channel: "issue:T0001".into(), thread_only: Some(Some(true)), slow_seconds: None } });
    let before = texts(&l, "issue:T0001").len();
    l.done("human", Request::SetFlag { item: "T0001".into(), set: pm_api::change::SetFlag { why: Some("thread only".into()), r#for: None } });
    assert_eq!(texts(&l, "issue:T0001").len(), before + 1, "a notice is written in a thread-only channel");
}

#[test]
fn told_from_a_message_of_the_user() {
    let mut test = Test::with_issue();
    let m1 = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "make it high"));
    assert_eq!(m1["key"], "m1");
    let ver = |t: &Test| t.item("T0001", &[])["version"].as_i64().unwrap();
    let mut set: SetFields = from(json!({ "priority": "high", "version": ver(&test) }));
    set.told_from = Some("m1".into());
    let a = test.done("pm", Request::SetFields { item: "T0001".into(), set });
    assert_eq!(a.more["told_from"], "m1");
    {
        let r = test.store.reader().unwrap();
        let told: Option<String> = r.connection().query_row("SELECT priority_told FROM issue WHERE item = 'T0001'", [], |x| x.get(0)).unwrap();
        assert_eq!(told.as_deref(), Some("make it high"));
    }
    let e = test.refused("pm", Request::SetFields { item: "T0001".into(), set: { let mut s: SetFields = from(json!({ "priority": "high", "version": ver(&test) })); s.told_from = Some("m9".into()); s } });
    assert_eq!(e.message, "There is no message m9.");
    // SetFirst keeps the words in change.reason; the answer and history carry told_from.
    test.done("pm", Request::SetFirst { item: "T0001".into(), words: Some("first words".into()), told: None, told_from: Some("m1".into()) });
    {
        let found = test.store.reader().unwrap().last_changes(Some("T0001"), None, 10).unwrap();
        let row = found["changes"].as_array().unwrap().iter().rfind(|c| c["verb"] == "set_first").cloned().expect("a set_first change");
        assert_eq!(row["reason"], "told to the PM: make it high");
        assert_eq!(row["told_from"], "m1");
    }
    // A comment and a decision of the user are his words too.
    test.done("human", Request::Comment { item: "T0001".into(), text: "user comment words".into() });
    let e1 = {
        let r = test.store.reader().unwrap();
        let n: i64 = r.connection().query_row("SELECT max(number) FROM entry WHERE item = 'T0001' AND kind = 'comment'", [], |x| x.get(0)).unwrap();
        format!("e{n}")
    };
    let mut set2: SetFields = from(json!({ "priority": "low", "version": ver(&test) }));
    set2.told_from = Some(e1.clone());
    let a = test.done("pm", Request::SetFields { item: "T0001".into(), set: set2 });
    assert_eq!(a.more["told_from"], e1.as_str());
    {
        let r = test.store.reader().unwrap();
        let told: Option<String> = r.connection().query_row("SELECT priority_told FROM issue WHERE item = 'T0001'", [], |x| x.get(0)).unwrap();
        assert_eq!(told.as_deref(), Some("user comment words"));
    }
    let ask = answer(&mut test, "pm", post_ask("issue:T0001", "ask?"));
    let d = answer(&mut test, "human", Request::ChatDecide { decide: DecideMessage { key: ask["key"].as_str().unwrap().to_owned(), option: Some(0), words: None } });
    let dk = d["key"].as_str().unwrap().to_owned();
    let mut set3: SetFields = from(json!({ "priority": "medium", "version": ver(&test) }));
    set3.told_from = Some(dk.clone());
    let a = test.done("pm", Request::SetFields { item: "T0001".into(), set: set3 });
    assert_eq!(a.more["told_from"], dk.as_str());
    {
        let r = test.store.reader().unwrap();
        let told: Option<String> = r.connection().query_row("SELECT priority_told FROM issue WHERE item = 'T0001'", [], |x| x.get(0)).unwrap();
        assert_eq!(told.as_deref(), Some("yes"));
    }
    // With both --told and --told-from: the words must stand as one contiguous piece of the message.
    let e = test.refused("pm", Request::SetFields { item: "T0001".into(), set: { let mut s: SetFields = from(json!({ "priority": "high", "version": ver(&test) })); s.told = Some("high it".into()); s.told_from = Some("m1".into()); s } });
    assert_eq!((e.error, e.message.as_str()), (Code::BadRequest, "--told \"high it\" is not the words of m1: the message says \"make it high\"."));
    let mut ok: SetFields = from(json!({ "priority": "high", "version": ver(&test) }));
    ok.told = Some("it high".into());
    ok.told_from = Some("m1".into());
    test.done("pm", Request::SetFields { item: "T0001".into(), set: ok });
    {
        let r = test.store.reader().unwrap();
        let told: Option<String> = r.connection().query_row("SELECT priority_told FROM issue WHERE item = 'T0001'", [], |x| x.get(0)).unwrap();
        assert_eq!(told.as_deref(), Some("it high"));
    }
    // An agent's message or a notice is not the user's word.
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let ag = answer(&mut test, "study-a", post(Some("issue:T0001"), None, None, "agent words"));
    let agk = ag["key"].as_str().unwrap().to_owned();
    let e = test.refused("pm", Request::SetFields { item: "T0001".into(), set: { let mut s: SetFields = from(json!({ "priority": "medium", "version": ver(&test) })); s.told_from = Some(agk); s } });
    assert_eq!(e.message, format!("{} is not a message of the user.", ag["key"].as_str().unwrap()));
    let e = test.refused("pm", Request::SetFields { item: "T0001".into(), set: { let mut s: SetFields = from(json!({ "priority": "medium", "version": ver(&test) })); s.told_from = Some("m2".into()); s } });
    assert_eq!(e.message, "m2 is not a message of the user.");
    // A withdrawn message cannot be quoted.
    let w = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "to be withdrawn"));
    let wk = w["key"].as_str().unwrap().to_owned();
    test.done("human", Request::ChatWithdraw { withdraw: WithdrawMessage { key: wk.clone(), version: 1 } });
    let e = test.refused("pm", Request::SetFields { item: "T0001".into(), set: { let mut s: SetFields = from(json!({ "priority": "medium", "version": ver(&test) })); s.told_from = Some(wk.clone()); s } });
    assert_eq!((e.error, e.message.clone()), (Code::BadTransition, format!("{wk} was withdrawn: its words cannot be told.")));
    // resolve_told runs before the permission: a member with an unknown key gets 404, not 403.
    let e = test.refused("study-a", Request::SetFields { item: "T0001".into(), set: { let mut s: SetFields = from(json!({ "priority": "medium", "version": ver(&test) })); s.told_from = Some("m9".into()); s } });
    assert_eq!((e.error, e.message.as_str()), (Code::NotFound, "There is no message m9."));
    // SetGoal and CancelSprint keep the words in change.reason.
    test.done("human", Request::ChooseIssue { sprint: "2026-12-31".into(), issue: "T0001".into(), why: None, version: None });
    test.done("human", Request::StartSprint { sprint: "2026-12-31".into(), version: None });
    test.done("human", Request::SetGoal { sprint: "2026-12-31".into(), goal: "ship".into(), told: None, told_from: Some("m1".into()), version: None });
    {
        let changes = test.store.reader().unwrap().last_changes(Some("2026-12-31"), None, 20).unwrap();
        let row = changes["changes"].as_array().unwrap().iter().rfind(|c| c["verb"] == "set_goal").cloned().expect("a set_goal change");
        assert_eq!(row["reason"], "told to the PM: make it high");
        assert_eq!(row["told_from"], "m1");
    }
    test.done("human", Request::CancelSprint { sprint: "2026-12-31".into(), why: "stop".into(), told: None, told_from: Some("m1".into()) });
    {
        let changes = test.store.reader().unwrap().last_changes(Some("2026-12-31"), None, 20).unwrap();
        let row = changes["changes"].as_array().unwrap().iter().rfind(|c| c["verb"] == "cancel_sprint").cloned().expect("a cancel_sprint change");
        assert_eq!(row["reason"], "stop (told to the PM: make it high)");
        assert_eq!(row["told_from"], "m1");
    }
    // --told alone works as before.
    let mut plain: SetFields = from(json!({ "priority": "high", "version": ver(&test) }));
    plain.told = Some("said elsewhere".into());
    test.done("pm", Request::SetFields { item: "T0001".into(), set: plain });
    let told: Option<String> = test.store.reader().unwrap().connection().query_row("SELECT priority_told FROM issue WHERE item = 'T0001'", [], |x| x.get(0)).unwrap();
    assert_eq!(told.as_deref(), Some("said elsewhere"));
}

#[test]
fn take_hook_mirror_and_move() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let run_id = test.actor("study-a").run.unwrap();
    test.done("pm", Request::LinkRun { run: run_id, agent: "agent-1".into() });
    let hook = pm_api::ChatHook {
        at: Some(Test::now(&test)),
        tool_use_id: Some("toolu_1".into()),
        agent_id: Some("agent-1".into()),
        session_id: None,
        to: Some("pm".into()),
        message: "hello @chief from study".into(),
    };
    let a = test.done("server", Request::ChatHook { hook: hook.clone() });
    assert!(a.more["key"].as_str().unwrap().starts_with('m'));
    // Same tool_use_id twice: one row, no writes.
    let _ = test.done("server", Request::ChatHook { hook });
    let r = test.store.reader().unwrap();
    let n: i64 = r.connection().query_row("SELECT count(*) FROM chat_message WHERE source_ref = 'sendmessage:toolu_1'", [], |x| x.get(0)).unwrap();
    assert_eq!(n, 1);
    let row = r.connection().query_row("SELECT kind, source, channel, to_label FROM chat_message WHERE source_ref = 'sendmessage:toolu_1'", [], |x| Ok((x.get::<_, String>(0)?, x.get::<_, String>(1)?, x.get::<_, Option<String>>(2)?, x.get::<_, Option<String>>(3)?))).unwrap();
    assert_eq!(row.0, "sendmessage");
    assert_eq!(row.1, "hook");
    assert_eq!(row.2.as_deref(), Some("direct:chief:study-a"));
    assert_eq!(row.3.as_deref(), Some("chief"));
    drop(r);
    // Unlinked top-level agent: unplaced, moved by PM.
    let home = test.folder.path().join("projects");
    let session = home.join("-home-demo-Workspaces-koopa-rs/sess/subagents");
    std::fs::create_dir_all(&session).unwrap();
    std::fs::write(session.join("agent-top1.meta.json"), r#"{"spawnDepth":1}"#).unwrap();
    std::fs::write(session.join("agent-top1.jsonl"), "{}").unwrap();
    let hook = pm_api::ChatHook { at: None, tool_use_id: Some("toolu_2".into()), agent_id: Some("top1".into()), session_id: None, to: Some("unknown".into()), message: "unplaced text".into() };
    let a = test.done("server", Request::ChatHook { hook });
    let key = a.more["key"].as_str().unwrap().to_owned();
    let r = test.store.reader().unwrap();
    let ch: Option<String> = r.connection().query_row("SELECT channel FROM chat_message WHERE source_ref = 'sendmessage:toolu_2'", [], |x| x.get(0)).unwrap();
    assert!(ch.is_none());
    drop(r);
    // PM reads, then moves; masked_ack stays null until the PM reads the key.
    test.done("pm", Request::ChatMove { r#move: MoveMessage { key: key.clone(), channel: "issue:T0001".into() } });
    let r = test.store.reader().unwrap();
    let ch: Option<String> = r.connection().query_row("SELECT channel FROM chat_message WHERE source_ref = 'sendmessage:toolu_2'", [], |x| x.get(0)).unwrap();
    assert_eq!(ch.as_deref(), Some("issue:T0001"));
}

impl Test {
    fn now(test: &Test) -> i64 {
        test.now.load(std::sync::atomic::Ordering::SeqCst)
    }
}

#[test]
fn entries_are_shown_and_not_copied() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    test.done("human", Request::Comment { item: "T0001".into(), text: "a comment".into() });
    test.done("human", Request::Log { item: "T0001".into(), text: "a log".into() });
    let now = test.now.load(std::sync::atomic::Ordering::SeqCst);
    {
        let r = test.store.reader().unwrap();
        let a = chat_api::messages_answer(r.connection(), "human", "issue:T0001", None, None, None, None, 50, now, head(&test)).unwrap();
        assert_eq!(a.messages.len(), 2);
        assert_eq!((a.messages[0].key.as_str(), a.messages[0].kind.as_str()), ("e1", "comment"));
        assert_eq!((a.messages[1].key.as_str(), a.messages[1].kind.as_str()), ("e2", "log"));
        assert_eq!(a.messages[0].channel, "issue:T0001");
        assert_eq!((a.messages[0].source.as_str(), a.messages[0].author.kind.as_str(), a.messages[0].author.name.as_str()), ("entry", "human", "您"));
        assert_eq!((a.messages[0].file.as_deref(), a.messages[1].file.as_deref()), (None, None), "an entry without a file showed one");
        // A log is shown but not unread: the comment is the one unread entry of the issue.
        let c = chat_api::channel_answer(r.connection(), "study-a", "issue:T0001", now, head(&test)).unwrap().channel;
        assert_eq!(c.unread, 1, "the log or the notice counted as unread");
    }
    // A task's entry is not in the issue channel.
    test.done("human", Request::Comment { item: "T0001-1".into(), text: "task note".into() });
    {
        let r = test.store.reader().unwrap();
        let a = chat_api::messages_answer(r.connection(), "human", "issue:T0001", None, None, None, None, 50, now, head(&test)).unwrap();
        assert_eq!(a.messages.len(), 2);
        let t = chat_api::messages_answer(r.connection(), "human", "task:T0001-1", None, None, None, None, 50, now, head(&test)).unwrap();
        let entries: Vec<&ChatMessage> = t.messages.iter().filter(|m| m.source == "entry").collect();
        assert_eq!(entries.len(), 1, "{:?}", t.messages.iter().map(|m| (&m.key, &m.source)).collect::<Vec<_>>());
        assert_eq!(entries[0].key, "e3");
    }
    // Edits and withdrawals of the entry show at once, without a chat row; an old word of the ledger is a plain agent.
    {
        let own = rusqlite::Connection::open(&test.path).unwrap();
        own.execute("UPDATE entry SET text = 'changed', edited = ?1, version = 2 WHERE number = 1", [now]).unwrap();
        own.execute("INSERT INTO user (id, kind, name, role, active, created) VALUES ('old-ledger-word', 'old', '老账本', NULL, 1, 0)", []).unwrap();
        own.execute("UPDATE entry SET user = 'old-ledger-word' WHERE number = 2", []).unwrap();
        own.execute(
            "INSERT INTO file (number, item, kind, name, size, sha256, type, utf8, user, at, made) VALUES (7, 'T0001', 'log', 'a.log', 1, 'a', 'text/plain', 1, 'human', ?1, ?1), (9, 'T0001', 'log', 'b.log', 1, 'b', 'text/plain', 1, 'human', ?1, ?1)",
            [now],
        )
        .unwrap();
        own.execute("UPDATE entry SET file = 7 WHERE number = 3", []).unwrap();
        own.execute_batch("PRAGMA ignore_check_constraints = ON").unwrap();
        let next: i64 = own.query_row("SELECT coalesce(max(number), 0) + 1 FROM entry", [], |x| x.get(0)).unwrap();
        own.execute(
            "INSERT INTO entry (number, item, at, user, kind, text, version, file) VALUES (?1, 'T0001', ?2, 'human', 'report', 'a report', 1, 9)",
            rusqlite::params![next, now],
        )
        .unwrap();
        own.execute_batch("PRAGMA ignore_check_constraints = OFF").unwrap();
    }
    {
        let r = test.store.reader().unwrap();
        let a = chat_api::messages_answer(r.connection(), "human", "issue:T0001", None, None, None, None, 50, now, head(&test)).unwrap();
        assert_eq!(a.messages.len(), 3, "{:?}", a.messages.iter().map(|m| &m.key).collect::<Vec<_>>());
        let e1 = a.messages.iter().find(|m| m.key == "e1").unwrap();
        assert_eq!((e1.text.as_str(), e1.edited, e1.version), ("changed", Some(now), 2));
        let e2 = a.messages.iter().find(|m| m.key == "e2").unwrap();
        assert_eq!((e2.author.kind.as_str(), e2.author.name.as_str(), e2.author.role.is_none()), ("agent", "old-ledger-word", true));
        assert_eq!((e1.file.as_deref(), e2.file.as_deref()), (None, None), "an entry without a file showed one");
        let report = a.messages.iter().find(|m| m.kind == "report").expect("the report entry");
        assert_eq!((report.kind.as_str(), report.file.as_deref()), ("report", Some("D0009")));
        let task = chat_api::messages_answer(r.connection(), "human", "task:T0001-1", None, None, None, None, 50, now, head(&test)).unwrap();
        let task_entry = task.messages.iter().find(|m| m.key == "e3").unwrap();
        assert_eq!(task_entry.file.as_deref(), Some("D0007"));
        // No chat row was made for any of these entry changes.
        let rows: i64 = r.connection().query_row("SELECT count(*) FROM chat_message WHERE channel = 'issue:T0001' AND kind <> 'notice'", [], |x| x.get(0)).unwrap();
        assert_eq!(rows, 0);
    }
    // An entry is never edited or withdrawn from the chat.
    let e = test.change("human", &Request::ChatEdit { edit: EditMessage { key: "e1".into(), text: "x".into(), version: 2 } }).unwrap_err();
    assert_eq!((e.error, e.message.as_str()), (Code::BadRequest, "e1 is an entry: it is not a chat message."));
    let e = test.change("human", &Request::ChatWithdraw { withdraw: WithdrawMessage { key: "e1".into(), version: 2 } }).unwrap_err();
    assert_eq!((e.error, e.message.as_str()), (Code::BadRequest, "e1 is an entry: it is not a chat message."));
    {
        let own = rusqlite::Connection::open(&test.path).unwrap();
        own.execute("UPDATE entry SET withdrawn = ?1 WHERE number = 1", [now]).unwrap();
    }
    {
        let r = test.store.reader().unwrap();
        let a = chat_api::messages_answer(r.connection(), "human", "issue:T0001", None, None, None, None, 50, now, head(&test)).unwrap();
        let e1 = a.messages.iter().find(|m| m.key == "e1").unwrap();
        assert_eq!(e1.withdrawn, Some(now));
        assert_eq!(a.messages.len(), 3, "a withdrawn entry keeps its place");
    }
    // Entries of a sprint and of a delivery show in their own channels; a member's comment shows its role pair.
    let mut s = Test::with_issue();
    s.done("human", Request::SetGoal { sprint: "2026-12-31".into(), goal: "ship".into(), told: None, told_from: None, version: None });
    s.done("human", Request::Comment { item: "2026-12-31".into(), text: "sprint note".into() });
    s.ready("T0001");
    s.done("pm", Request::OpenDelivery { open: OpenDelivery::default() });
    let s_other = s.add_issue(json!({ "title": "Other" }));
    s.done("pm", dispatch_to(&format!("{s_other}-1"), "study-a"));
    s.done("study-a", Request::Comment { item: "B001".into(), text: "delivery note".into() });
    let n_s = Test::now(&s);
    {
        let r = s.store.reader().unwrap();
        let sp = chat_api::messages_answer(r.connection(), "human", "sprint:2026-12-31", None, None, None, None, 50, n_s, head(&s)).unwrap();
        assert!(sp.messages.iter().any(|m| m.text == "sprint note"), "{:?}", sp.messages.iter().map(|m| &m.text).collect::<Vec<_>>());
        let de = chat_api::messages_answer(r.connection(), "human", "delivery:B001", None, None, None, None, 50, n_s, head(&s)).unwrap();
        let note = de.messages.iter().find(|m| m.text == "delivery note").expect("delivery entry");
        assert_eq!((note.author.kind.as_str(), note.author.id.as_str(), note.author.role.as_ref().map(|r| r.label.as_str())), ("member", "study-a", Some("调查员")));
        let issue = chat_api::messages_answer(r.connection(), "human", "issue:T0001", None, None, None, None, 50, n_s, head(&s)).unwrap();
        assert!(!issue.messages.iter().any(|m| m.text == "delivery note"));
    }
}

#[test]
fn too_fast_and_slow_seconds() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let sprint = "sprint:2026-12-31";
    test.done("study-a", post(Some(sprint), None, None, "one"));
    let e = test.refused("study-a", post(Some(sprint), None, None, "two"));
    assert_eq!(e.error, Code::TooFast);
    assert_eq!(e.message, "Too fast in #sprint:2026-12-31: wait 5 seconds.");
    assert_eq!(e.retry_after, Some(5));
    test.later(5);
    test.done("study-a", post(Some(sprint), None, None, "two"));
    // Per-kind limit on issue:T0001: 20 a minute, slow 0.
    for i in 0..20 {
        test.done("study-a", post(Some("issue:T0001"), None, None, &format!("m{i}")));
    }
    let e = test.refused("study-a", post(Some("issue:T0001"), None, None, "over"));
    assert_eq!(e.error, Code::TooFast);
    assert_eq!(e.message, "Too fast in #issue:T0001: wait 60 seconds (more than 20 messages a minute).");
    assert_eq!(e.retry_after, Some(60));
    {
        let r = test.store.reader().unwrap();
        let written: i64 = r.connection().query_row("SELECT count(*) FROM chat_message WHERE text = 'over'", [], |x| x.get(0)).unwrap();
        let deliveries: i64 = r.connection().query_row("SELECT count(*) FROM chat_delivery d JOIN chat_message m ON m.number = d.message WHERE m.text = 'over'", [], |x| x.get(0)).unwrap();
        assert_eq!((written, deliveries), (0, 0), "a refused message wrote a row or a delivery");
    }
    // The human is not throttled.
    for i in 0..25 {
        test.done("human", post(Some("issue:T0001"), None, None, &format!("h{i}")));
    }
}

#[test]
fn outbox_digest_and_wake() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    test.done("human", post(Some("issue:T0001"), None, None, "plain to PM"));
    let now = test.now.load(std::sync::atomic::Ordering::SeqCst);
    let r = test.store.reader().unwrap();
    let groups = chat_api::outbox_answer(r.connection(), now, head(&test)).unwrap().groups;
    let g = groups.iter().find(|g| g.user.id == "chief").expect("PM group");
    assert!(!g.ready);
    assert_eq!(g.why_not.as_deref(), Some("digest"));
    assert!(g.ready_at.is_some_and(|at| at >= now + 600));
    drop(r);
    test.later(600);
    let now = test.now.load(std::sync::atomic::Ordering::SeqCst);
    let r = test.store.reader().unwrap();
    let groups = chat_api::outbox_answer(r.connection(), now, head(&test)).unwrap().groups;
    let g = groups.iter().find(|g| g.user.id == "chief").expect("PM group");
    assert!(g.ready);
    assert_eq!(g.why_not, None);
    drop(r);
    // A human reply to the PM's own root is ready at once.
    let pm_msg = answer(&mut test, "pm", post(Some("issue:T0001"), None, None, "PM root"));
    let pk = pm_msg["key"].as_str().unwrap().to_owned();
    test.done("human", post(None, None, Some(&pk), "answers PM"));
    let now = test.now.load(std::sync::atomic::Ordering::SeqCst);
    let r = test.store.reader().unwrap();
    let groups = chat_api::outbox_answer(r.connection(), now, head(&test)).unwrap().groups;
    let g = groups.iter().find(|g| g.user.id == "chief").expect("PM group");
    assert!(g.ready, "why_not={:?}", g.why_not);
    drop(r);
    // A direct message to a member is ready at once; after a wake sent, the next wait 60 s.
    test.done("human", post(None, Some("study-a"), None, "direct one"));
    let now = test.now.load(std::sync::atomic::Ordering::SeqCst);
    let r = test.store.reader().unwrap();
    let groups = chat_api::outbox_answer(r.connection(), now, head(&test)).unwrap().groups;
    let g = groups.iter().find(|g| g.user.id == "study-a").expect("study-a group");
    assert!(g.ready);
    assert_eq!(g.messages[0].reason, "direct");
    drop(r);
    let key = g_messages_first(&mut test, "study-a");
    let claim = answer(&mut test, "pm", Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: Some("study-a".into()), keys: None, how: None, why: None } });
    let claimed_key = claim["claimed"][0].as_str().unwrap().to_owned();
    let _ = key;
    test.done("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "sent".into(), user: None, keys: Some(vec![claimed_key]), how: Some(How::Wake), why: None } });
    test.done("human", post(None, Some("study-a"), None, "direct two"));
    let now = test.now.load(std::sync::atomic::Ordering::SeqCst);
    let r = test.store.reader().unwrap();
    let groups = chat_api::outbox_answer(r.connection(), now, head(&test)).unwrap().groups;
    let g = groups.iter().find(|g| g.user.id == "study-a").expect("study-a group");
    assert!(!g.ready);
    assert_eq!(g.why_not.as_deref(), Some("wake"));
    drop(r);
    test.later(60);
    let now = test.now.load(std::sync::atomic::Ordering::SeqCst);
    let r = test.store.reader().unwrap();
    let groups = chat_api::outbox_answer(r.connection(), now, head(&test)).unwrap().groups;
    let g = groups.iter().find(|g| g.user.id == "study-a").expect("study-a group");
    assert!(g.ready);
}

fn g_messages_first(test: &mut Test, user: &str) -> String {
    let now = test.now.load(std::sync::atomic::Ordering::SeqCst);
    let r = test.store.reader().unwrap();
    let groups = chat_api::outbox_answer(r.connection(), now, head(test)).unwrap().groups;
    groups.iter().find(|g| g.user.id == user).and_then(|g| g.messages.first()).map(|m| m.key.clone()).unwrap_or_default()
}


impl Test {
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

    fn wake_lines(&self, kind: &str) -> Vec<String> {
        self.wake()["lines"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|l| l["kind"] == kind)
            .map(|l| l["text"].as_str().unwrap().to_owned())
            .collect()
    }
}

#[test]
fn the_tables_and_their_migration() {
    let test = Test::with_issue();
    let r = test.store.reader().unwrap();
    let conn = r.connection();
    let form: i64 = conn.query_row("PRAGMA user_version", [], |x| x.get(0)).unwrap();
    assert_eq!(form, 9, "0009 is the chat migration on this tree");
    let mut names: Vec<String> = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name LIKE 'chat_%' ORDER BY name")
        .unwrap()
        .query_map([], |x| x.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    names.sort();
    assert_eq!(
        names,
        ["chat_channel", "chat_delivery", "chat_edit", "chat_mention", "chat_message", "chat_read", "chat_thread_read"]
    );
    let indexes: Vec<String> = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'index' AND name LIKE 'chat_%' ORDER BY name")
        .unwrap()
        .query_map([], |x| x.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    for index in [
        "chat_message_channel",
        "chat_message_root",
        "chat_message_entry",
        "chat_message_user",
        "chat_mention_message",
        "chat_mention_given",
        "chat_delivery_open",
    ] {
        assert!(indexes.iter().any(|i| i == index), "missing index {index}: {indexes:?}");
    }
    let table_cols = |table: &str| -> Vec<String> {
        conn.prepare(&format!("SELECT name FROM pragma_table_info('{table}')"))
            .unwrap()
            .query_map([], |x| x.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    for (table, expected) in [
        (
            "chat_channel",
            vec!["id", "kind", "a", "b", "created", "first_chat", "first_entry", "thread_only", "slow_seconds"],
        ),
        (
            "chat_message",
            vec![
                "number", "channel", "root", "entry", "at", "user", "agent", "run", "kind", "text",
                "source", "source_ref", "to_label", "edited", "withdrawn", "version", "asks",
                "passed_on", "answers", "option", "told", "hidden", "masked_ack", "truncated",
            ],
        ),
        ("chat_mention", vec!["number", "message", "word", "user", "role", "given_to", "by", "read_at"]),
        ("chat_read", vec!["channel", "user", "last_chat", "last_entry", "muted"]),
        ("chat_thread_read", vec!["root", "user", "last_chat", "last_entry", "following"]),
        (
            "chat_delivery",
            vec![
                "number", "message", "to_user", "reason", "state", "claimed_by", "claimed_at",
                "sent_at", "how", "seen_at", "tries", "why", "created",
            ],
        ),
        ("chat_edit", vec!["number", "message", "at", "text"]),
    ] {
        let cols = table_cols(table);
        for col in expected {
            assert!(cols.iter().any(|c| c == col), "{table} has {col}: {cols:?}");
        }
    }
    // The migration is 0009 after roles 0006, files 0007 and notices 0008.
    for n in ["0003", "0004", "0005", "0006", "0007", "0008", "0009"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("migrations/{n}.sql"));
        assert!(path.is_file(), "missing migration {}", path.display());
    }
    let migration = include_str!("../migrations/0009.sql");
    for table in ["chat_channel", "chat_message", "chat_mention", "chat_read", "chat_thread_read", "chat_delivery", "chat_edit"] {
        assert!(migration.contains(&format!("CREATE TABLE {table}")), "0009.sql lacks {table}");
    }
    // Every CHECK and UNIQUE constraint of 0009.sql is in the table SQLite stored (16.3): 25 CHECKs and 2 UNIQUEs.
    let sql_of = |table: &str| -> String {
        conn.query_row("SELECT sql FROM sqlite_master WHERE type = 'table' AND name = ?1", [table], |x| x.get(0)).unwrap()
    };
    let mut current: Option<String> = None;
    let mut checks = 0;
    let mut constraints = 0;
    for raw in migration.lines() {
        let line = raw.split("--").next().unwrap_or("").trim();
        if let Some(rest) = line.strip_prefix("CREATE TABLE ") {
            current = Some(rest.split_whitespace().next().unwrap_or("").to_owned());
            continue;
        }
        if line.starts_with(')') {
            current = None;
        }
        let Some(table) = current.as_deref() else { continue };
        let at = line.find("CHECK (").or_else(|| line.find("UNIQUE"));
        let Some(at) = at else { continue };
        if line[at..].starts_with("CHECK (") {
            checks += 1;
        }
        let clause = line[at..].trim_end_matches(',').trim_end();
        assert!(sql_of(table).contains(clause), "{table} lacks {clause}");
        constraints += 1;
    }
    assert_eq!((checks, constraints), (25, 27), "0009.sql has {checks} CHECKs and {constraints} CHECK and UNIQUE constraints checked");
    assert!(sql_of("chat_read").contains("PRIMARY KEY (channel, user)"));
    assert!(sql_of("chat_thread_read").contains("PRIMARY KEY (root, user)"));
    // The seven tables are in TABLES with item None; the list has 37.
    assert_eq!(pm_core::TABLES.len(), 37);
    for name in ["chat_channel", "chat_message", "chat_mention", "chat_read", "chat_thread_read", "chat_delivery", "chat_edit"] {
        let t = pm_core::TABLES
            .iter()
            .find(|t| t.name == name)
            .unwrap_or_else(|| panic!("TABLES names {name}"));
        assert!(t.item.is_none(), "{name} has no item");
    }
    // No table of before got a chat column.
    let item_cols: Vec<String> = conn
        .prepare("SELECT name FROM pragma_table_info('item')")
        .unwrap()
        .query_map([], |x| x.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert!(!item_cols.iter().any(|c| c.starts_with("chat_")));
    drop(r);
    // The history replays into the same rows.
    let _ = test.tables();
}

#[test]
fn channels_start_at_a_fence() {
    let mut test = Test::with_issue();
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        let conn = r.connection();
        assert!(chat_api::channel_answer(conn, "human", "issue:T0001", now, head(&test)).is_ok());
        assert!(chat_api::messages_answer(conn, "human", "issue:T0001", None, None, None, None, 50, now, head(&test)).is_ok());
        let rows: i64 = conn.query_row("SELECT count(*) FROM chat_channel", [], |x| x.get(0)).unwrap();
        assert_eq!(rows, 0, "a GET never writes a channel row");
        let reads: i64 = conn.query_row("SELECT count(*) FROM chat_read", [], |x| x.get(0)).unwrap();
        assert_eq!(reads, 0);
        let list = chat_api::channels_answer(conn, "human", None, false, now, head(&test)).unwrap();
        assert_eq!(list.direct[0].id, "direct:chief:human");
        let c = chat_api::channel_answer(conn, "human", "direct:chief:human", now, head(&test)).unwrap().channel;
        assert_eq!((c.unread, c.mentions_unread), (0, 0));
        let rows: i64 = conn.query_row("SELECT count(*) FROM chat_channel", [], |x| x.get(0)).unwrap();
        assert_eq!(rows, 0);
    }
    // The first write makes the row with its fences: a comment on T0001 makes issue:T0001 with first_entry 0.
    test.done("human", Request::Comment { item: "T0001".into(), text: "old one".into() });
    {
        let r = test.store.reader().unwrap();
        let row: (i64, i64) = r
            .connection()
            .query_row("SELECT first_chat, first_entry FROM chat_channel WHERE id = 'issue:T0001'", [], |x| Ok((x.get(0)?, x.get(1)?)))
            .unwrap();
        assert_eq!(row, (0, 0));
    }
    // A member with the open assignment watches the issue and its task: the comment is unread, a notice is not.
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        assert_eq!(chat_api::unread_total(r.connection(), "study-a", now).unwrap(), 1);
        let rows: i64 = r.connection().query_row("SELECT count(*) FROM chat_channel WHERE id = 'task:T0001-1'", [], |x| x.get(0)).unwrap();
        assert_eq!(rows, 1);
    }
    test.done("human", post(Some("issue:T0001"), None, None, "new one"));
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        assert_eq!(chat_api::unread_total(r.connection(), "study-a", now).unwrap(), 2);
    }
    // Reading by a top-level entry key makes the channel row first when missing.
    let second = test.add_issue(json!({ "title": "Second" }));
    test.done("human", Request::Comment { item: second.clone(), text: "c".into() });
    let entry_n = {
        let r = test.store.reader().unwrap();
        r.connection().query_row("SELECT max(number) FROM entry WHERE item = ?1", [&second], |x| x.get(0)).unwrap()
    };
    let key = format!("e{entry_n}");
    test.done("human", Request::ChatRead { read: ReadChat { keys: Some(vec![key.clone()]), ..Default::default() } });
    {
        let r = test.store.reader().unwrap();
        let row: (Option<i64>, i64) = r
            .connection()
            .query_row(
                "SELECT chat_read.last_entry, chat_channel.first_entry FROM chat_read JOIN chat_channel ON chat_channel.id = chat_read.channel WHERE chat_read.channel = ?1 AND chat_read.user = 'human'",
                [&format!("issue:{second}")],
                |x| Ok((x.get(0)?, x.get(1)?)),
            )
            .unwrap();
        assert_eq!(row, (Some(entry_n), 0));
    }
    // A direct row is made at the first message.
    test.done("human", post(None, Some("designer-a"), None, "hello"));
    {
        let r = test.store.reader().unwrap();
        let rows: i64 = r.connection().query_row("SELECT count(*) FROM chat_channel WHERE id = 'direct:designer-a:human'", [], |x| x.get(0)).unwrap();
        assert_eq!(rows, 1);
    }
    // A direct row is also made at a read mark and at a settings change; before them the channel is computed.
    {
        let r = test.store.reader().unwrap();
        assert!(chat_api::channel_answer(r.connection(), "human", "direct:human:study-a", Test::now(&test), head(&test)).is_ok());
        assert!(chat_api::channel_answer(r.connection(), "human", "direct:designer-a:study-a", Test::now(&test), head(&test)).is_ok());
    }
    test.done("human", Request::ChatRead { read: ReadChat { channel: Some("direct:human:study-a".into()), ..Default::default() } });
    test.done("human", Request::ChatSettings { settings: ChatSettings { channel: "direct:designer-a:study-a".into(), thread_only: None, slow_seconds: Some(Some(2)) } });
    {
        let r = test.store.reader().unwrap();
        for id in ["direct:human:study-a", "direct:designer-a:study-a"] {
            let row: (i64, i64) = r.connection().query_row("SELECT first_chat, first_entry FROM chat_channel WHERE id = ?1", [id], |x| Ok((x.get(0)?, x.get(1)?))).unwrap();
            assert_eq!(row, (0, 0), "{id}");
        }
    }
    // An item with old entries and no chat row: its old comments are not unread, a new comment is; a key read makes the
    // row with first_entry = highest entry before it, and last_entry = the greater of first_entry and the key.
    let old_no_row = test.add_issue(json!({ "title": "Old entries" }));
    test.done("pm", dispatch_to(&format!("{old_no_row}-1"), "study-b"));
    let (o1, o2) = {
        let own = rusqlite::Connection::open(&test.path).unwrap();
        let next: i64 = own.query_row("SELECT coalesce(max(number), 0) + 1 FROM entry", [], |x| x.get(0)).unwrap();
        for (i, text) in [(0, "old comment one"), (1, "old comment two")] {
            own.execute(
                "INSERT INTO entry (number, item, at, user, kind, text, version) VALUES (?1, ?2, ?3, 'human', 'comment', ?4, 1)",
                rusqlite::params![next + i, old_no_row, Test::now(&test), text],
            )
            .unwrap();
        }
        (next, next + 1)
    };
    {
        let r = test.store.reader().unwrap();
        let c = chat_api::channel_answer(r.connection(), "study-b", &format!("issue:{old_no_row}"), Test::now(&test), head(&test)).unwrap().channel;
        assert_eq!((c.unread, c.mentions_unread), (0, 0), "an old comment became unread before any channel row");
        let rows: i64 = r.connection().query_row("SELECT count(*) FROM chat_channel WHERE id = ?1", [&format!("issue:{old_no_row}")], |x| x.get(0)).unwrap();
        assert_eq!(rows, 0);
    }
    test.done("human", Request::ChatRead { read: ReadChat { keys: Some(vec![format!("e{o1}")]), ..Default::default() } });
    {
        let r = test.store.reader().unwrap();
        let row: (i64, Option<i64>) = r
            .connection()
            .query_row(
                "SELECT chat_channel.first_entry, chat_read.last_entry FROM chat_channel JOIN chat_read ON chat_read.channel = chat_channel.id WHERE chat_channel.id = ?1 AND chat_read.user = 'human'",
                [&format!("issue:{old_no_row}")],
                |x| Ok((x.get(0)?, x.get(1)?)),
            )
            .unwrap();
        assert_eq!(row, (o2, Some(o2)), "key read on a channel with no row takes first_entry and last_entry");
    }
    test.done("human", Request::Comment { item: old_no_row.clone(), text: "new comment".into() });
    {
        let r = test.store.reader().unwrap();
        let c = chat_api::channel_answer(r.connection(), "study-b", &format!("issue:{old_no_row}"), Test::now(&test), head(&test)).unwrap().channel;
        assert_eq!(c.unread, 1, "the new comment is unread and the old ones are not");
        let row: (i64, i64) = r.connection().query_row("SELECT first_entry, (SELECT max(number) FROM entry WHERE item = ?2) FROM chat_channel WHERE id = ?1", rusqlite::params![format!("issue:{old_no_row}"), old_no_row], |x| Ok((x.get(0)?, x.get(1)?))).unwrap();
        assert_eq!(row.0, o2, "first_entry stays the highest old entry");
        assert!(row.1 > o2);
    }
    // A key read of a top-level entry on a channel whose row exists (the comment made it) moves last_entry as before.
    // An item with no old entries: the comment makes its row with first_entry 0, and the key read sets last_entry to the key.
    let new_no_row = test.add_issue(json!({ "title": "No old entries" }));
    test.done("human", Request::Comment { item: new_no_row.clone(), text: "first comment".into() });
    let en = {
        let r = test.store.reader().unwrap();
        r.connection().query_row("SELECT max(number) FROM entry WHERE item = ?1", [&new_no_row], |x| x.get::<_, i64>(0)).unwrap()
    };
    test.done("human", Request::ChatRead { read: ReadChat { keys: Some(vec![format!("e{en}")]), ..Default::default() } });
    {
        let r = test.store.reader().unwrap();
        let row: (i64, Option<i64>) = r
            .connection()
            .query_row(
                "SELECT chat_channel.first_entry, chat_read.last_entry FROM chat_channel JOIN chat_read ON chat_read.channel = chat_channel.id WHERE chat_channel.id = ?1 AND chat_read.user = 'human'",
                [&format!("issue:{new_no_row}")],
                |x| Ok((x.get(0)?, x.get(1)?)),
            )
            .unwrap();
        assert_eq!(row, (0, Some(en)));
    }
}

#[test]
fn threads_and_their_roots() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    // m1 is the dispatch notice in task:T0001-1.
    let root = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "root"));
    assert_eq!(root["key"], "m2");
    let reply = answer(&mut test, "human", post(None, None, Some("m2"), "a reply"));
    assert_eq!(reply["key"], "m3");
    assert_eq!(reply["thread"], "m2");
    let again = answer(&mut test, "human", post(None, None, Some("m3"), "reply to a reply"));
    assert_eq!(again["key"], "m4");
    assert_eq!(again["thread"], "m2");
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        let conn = r.connection();
        let t = chat_api::thread_answer(conn, "human", "m2", now, head(&test)).unwrap();
        assert_eq!(t.root.key, "m2");
        assert_eq!(t.replies.iter().map(|m| m.key.as_str()).collect::<Vec<_>>(), ["m3", "m4"]);
        let t3 = chat_api::thread_answer(conn, "human", "m3", now, head(&test)).unwrap();
        assert_eq!(t3.root.key, "m2");
        assert_eq!(t3.replies.len(), 2);
        let msgs = chat_api::messages_answer(conn, "human", "issue:T0001", None, None, None, None, 50, now, head(&test)).unwrap();
        assert_eq!(msgs.messages.len(), 1);
        assert_eq!(msgs.messages[0].replies.count, 2);
    }
    // A notice may be a root.
    let a = answer(&mut test, "human", post(None, None, Some("m1"), "under the notice"));
    assert_eq!(a["thread"], "m1");
    // A root in another channel is refused.
    let other = answer(&mut test, "human", post(Some("sprint:2026-12-31"), None, None, "in the sprint"));
    let ok = other["key"].as_str().unwrap().to_owned();
    let e = test.refused("human", post(Some("issue:T0001"), None, Some(&ok), "wrong"));
    assert_eq!(e.message, format!("{ok} is in #sprint:2026-12-31, not #issue:T0001."));
    // An entry root: reply to it and reply to that reply stay in its thread.
    test.done("human", Request::Comment { item: "T0001".into(), text: "comment".into() });
    let er = answer(&mut test, "human", post(None, None, Some("e1"), "reply to entry"));
    let er_key = er["key"].as_str().unwrap().to_owned();
    assert_eq!(er["thread"], "e1");
    let er2 = answer(&mut test, "human", post(None, None, Some(&er_key), "reply to the reply of the entry"));
    assert_eq!(er2["thread"], "e1");
    {
        let r = test.store.reader().unwrap();
        let t = chat_api::thread_answer(r.connection(), "human", "e1", now, head(&test)).unwrap();
        assert_eq!(t.root.key, "e1");
        let keys: Vec<_> = t.replies.iter().map(|m| m.key.clone()).collect();
        assert_eq!(keys, vec![er_key.clone(), er2["key"].as_str().unwrap().to_owned()]);
        assert_eq!(t.cursor.entry, 1);
    }
    // A withdrawn root refuses a reply, also by a reply key of its thread.
    test.done("human", Request::ChatWithdraw { withdraw: WithdrawMessage { key: "m2".into(), version: 1 } });
    let e = test.refused("human", post(None, None, Some("m2"), "late"));
    assert_eq!((e.error, e.message.as_str()), (Code::BadTransition, "m2 was withdrawn: start a new message."));
    let e = test.refused("human", post(None, None, Some("m3"), "under a withdrawn root"));
    assert_eq!((e.error, e.message.as_str()), (Code::BadTransition, "m2 was withdrawn: start a new message."));
    // An unplaced mirror refuses as unplaced on the thread view, read {thread} and reply; then the PM places it.
    let hook = pm_api::ChatHook {
        at: Some(Test::now(&test)),
        tool_use_id: Some("toolu_unp".into()),
        agent_id: None,
        session_id: Some("zzzzzzzz".into()),
        to: Some("pm".into()),
        message: "unplaced words".into(),
    };
    let a = test.done("server", Request::ChatHook { hook });
    let unp = a.more["key"].as_str().unwrap().to_owned();
    let remedy = format!("{unp} is not in a channel: pm chat move {unp} <channel> first.");
    {
        let r = test.store.reader().unwrap();
        let e = chat_api::thread_answer(r.connection(), "human", &unp, now, head(&test)).unwrap_err();
        assert_eq!((e.error, e.message.clone()), (Code::BadRequest, remedy.clone()));
    }
    let e = test.refused("human", Request::ChatRead { read: ReadChat { thread: Some(unp.clone()), ..Default::default() } });
    assert_eq!((e.error, e.message.clone()), (Code::BadRequest, remedy.clone()));
    let e = test.refused("human", post(None, None, Some(&unp), "reply"));
    assert_eq!((e.error, e.message.clone()), (Code::BadRequest, remedy.clone()));
    let e = test.refused("pm", Request::ChatRead { read: ReadChat { keys: Some(vec![unp.clone()]), ..Default::default() } });
    assert_eq!((e.error, e.message.clone()), (Code::BadRequest, remedy.clone()));
    test.done("pm", Request::ChatMove { r#move: MoveMessage { key: unp.clone(), channel: "issue:T0001".into() } });
    {
        let r = test.store.reader().unwrap();
        let t = chat_api::thread_answer(r.connection(), "human", &unp, now, head(&test)).unwrap();
        assert_eq!(t.root.key, unp);
        assert_eq!(t.channel.id, "issue:T0001");
    }
    let a = answer(&mut test, "human", post(None, None, Some(&unp), "now placed"));
    assert_eq!(a["thread"], unp);
    // A thread read: last_chat is the latest chat in the thread, last_entry 0, following as asked.
    test.done("human", Request::ChatRead { read: ReadChat { thread: Some("m2".into()), following: Some(true), ..Default::default() } });
    {
        let r = test.store.reader().unwrap();
        let row: (i64, i64, i64) = r
            .connection()
            .query_row(
                "SELECT last_chat, last_entry, following FROM chat_thread_read WHERE root = 'm2' AND user = 'human'",
                [],
                |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?)),
            )
            .unwrap();
        assert_eq!(row, (4, 0, 1));
    }
    // An entry that answers the entry root shows among the replies; the thread keeps chat and entry counters apart.
    let (entry_reply, entry_reply_key) = {
        let own = rusqlite::Connection::open(&test.path).unwrap();
        let next: i64 = own.query_row("SELECT coalesce(max(number), 0) + 1 FROM entry", [], |x| x.get(0)).unwrap();
        own.execute(
            "INSERT INTO entry (number, item, at, user, kind, text, version, answers) VALUES (?1, 'T0001', ?2, 'human', 'comment', 'entry reply', 1, 1)",
            rusqlite::params![next, Test::now(&test)],
        )
        .unwrap();
        (next, format!("e{next}"))
    };
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        let t = chat_api::thread_answer(r.connection(), "human", "e1", now, head(&test)).unwrap();
        let keys: Vec<&str> = t.replies.iter().map(|m| m.key.as_str()).collect();
        assert!(keys.contains(&entry_reply_key.as_str()), "{keys:?}");
        assert_eq!(t.cursor.entry, entry_reply, "the entry reply moves last_entry");
        assert_eq!(t.cursor.chat, 8, "the chat replies keep last_chat");
    }
    test.done("human", Request::ChatRead { read: ReadChat { thread: Some("e1".into()), following: Some(true), ..Default::default() } });
    {
        let r = test.store.reader().unwrap();
        let row: (i64, i64) = r
            .connection()
            .query_row(
                "SELECT last_chat, last_entry FROM chat_thread_read WHERE root = 'e1' AND user = 'human'",
                [],
                |x| Ok((x.get(0)?, x.get(1)?)),
            )
            .unwrap();
        assert_eq!(row, (8, entry_reply));
    }
    // An entry root of a group has no channel: 400 on a reply, on read {thread} and on the thread view, before permission.
    let (group_entry_key, _) = {
        let own = rusqlite::Connection::open(&test.path).unwrap();
        let next: i64 = own.query_row("SELECT coalesce(max(number), 0) + 1 FROM entry", [], |x| x.get(0)).unwrap();
        own.execute_batch("INSERT INTO item (id, kind, position, title, state) VALUES ('G0001', 'group', 99, 'A group', 'todo')").unwrap();
        own.execute(
            "INSERT INTO entry (number, item, at, user, kind, text, version) VALUES (?1, 'G0001', ?2, 'human', 'comment', 'group note', 1)",
            rusqlite::params![next, Test::now(&test)],
        )
        .unwrap();
        (format!("e{next}"), ())
    };
    let remedy = format!("{group_entry_key} is not in a channel.");
    let e = test.change("human", &post(None, None, Some(&group_entry_key), "reply")).unwrap_err();
    assert_eq!((e.error, e.message.clone()), (Code::BadRequest, remedy.clone()));
    let e = test.change("human", &Request::ChatRead { read: ReadChat { thread: Some(group_entry_key.clone()), ..Default::default() } }).unwrap_err();
    assert_eq!((e.error, e.message.clone()), (Code::BadRequest, remedy.clone()));
    {
        let r = test.store.reader().unwrap();
        let e = chat_api::thread_answer(r.connection(), "human", &group_entry_key, now, head(&test)).unwrap_err();
        assert_eq!((e.error, e.message.clone()), (Code::BadRequest, remedy.clone()));
    }
}

#[test]
fn direct_channels_and_their_two_people() {
    let mut test = Test::with_issue();
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        let c = chat_api::channel_answer(r.connection(), "human", "direct:designer-a:human", now, head(&test)).unwrap().channel;
        assert_eq!(c.kind, "direct");
        assert_eq!(c.unread, 0);
        let e = chat_api::channel_answer(r.connection(), "study-a", "direct:designer-a:human", now, head(&test)).unwrap_err();
        assert_eq!((e.error, e.message.as_str()), (Code::NotAllowed, "#direct:designer-a:human is between designer-a and human."));
    }
    let a = answer(&mut test, "human", post(None, Some("study-a"), None, "hello study"));
    assert_eq!(a["channel"], "direct:human:study-a");
    let b = answer(&mut test, "human", post(Some("direct:human:study-a"), None, None, "again"));
    assert_eq!(b["channel"], a["channel"]);
    {
        let r = test.store.reader().unwrap();
        let n: i64 = r.connection().query_row("SELECT count(*) FROM chat_message WHERE channel = 'direct:human:study-a'", [], |x| x.get(0)).unwrap();
        assert_eq!(n, 2);
    }
    // An unsorted direct id is no channel.
    let e = test.refused("human", post(Some("direct:study-a:human"), None, None, "unsorted"));
    assert_eq!((e.error, e.message.as_str()), (Code::NotFound, "There is no chat channel #direct:study-a:human."));
    // Self direct refused.
    let e = test.refused("human", post(None, Some("user"), None, "to myself"));
    assert_eq!(e.message, "You cannot open a direct channel with yourself.");
    // The human's direct with the PM; another member cannot post or read it and does not list it.
    let pm_direct = answer(&mut test, "human", post(None, Some("pm"), None, "hi pm"));
    let cid = pm_direct["channel"].as_str().unwrap().to_owned();
    assert_eq!(cid, "direct:chief:human");
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let e = test.refused("study-a", post(Some(&cid), None, None, "intrude"));
    assert_eq!((e.error, e.message.as_str()), (Code::NotAllowed, "#direct:chief:human is between chief and human."));
    let e = test.refused("study-a", read_channel(&cid));
    assert_eq!(e.message, "#direct:chief:human is between chief and human.");
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        let list = chat_api::channels_answer(r.connection(), "study-a", None, false, now, head(&test)).unwrap();
        assert!(!list.direct.iter().any(|c| c.id == cid));
        let list = chat_api::channels_answer(r.connection(), "human", None, false, now, head(&test)).unwrap();
        assert!(list.direct.iter().any(|c| c.id == cid));
    }
    // Non-PM member cannot open a direct with the user.
    let e = test.refused("study-a", post(None, Some("user"), None, "hi user"));
    assert_eq!(e.message, "Only the PM writes to the user directly: ask the PM to pass it on.");
    // A retired participant: the direct stays readable, a post is refused.
    test.done("human", post(None, Some("designer-a"), None, "hi designer"));
    test.done("pm", Request::RetirePerson { person: "designer-a".into(), version: None, why: "left".into() });
    let e = test.refused("human", post(Some("direct:designer-a:human"), None, None, "still there?"));
    assert_eq!((e.error, e.message.as_str()), (Code::UserRetired, "designer-a has left: the direct channel stays readable."));
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        assert!(chat_api::channel_answer(r.connection(), "human", "direct:designer-a:human", now, head(&test)).is_ok());
    }
}

#[test]
fn a_message_is_posted() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let a = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "hi @调查员甲"));
    let n = a["number"].as_i64().unwrap();
    let key = a["key"].as_str().unwrap().to_owned();
    assert_eq!(key, format!("m{n}"));
    assert_eq!(a["at"], json!(Test::now(&test)));
    {
        let r = test.store.reader().unwrap();
        let conn = r.connection();
        let row: (String, String, String, String) = conn
            .query_row("SELECT user, kind, source, text FROM chat_message WHERE number = ?1", [n], |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?, x.get(3)?)))
            .unwrap();
        assert_eq!(row, ("human".into(), "message".into(), "chat".into(), "hi @study-a".into()));
        let cursor: i64 = conn.query_row("SELECT last_chat FROM chat_read WHERE channel = 'issue:T0001' AND user = 'human'", [], |x| x.get(0)).unwrap();
        assert_eq!(cursor, n);
        let m: i64 = conn.query_row("SELECT count(*) FROM chat_mention WHERE message = ?1 AND user = 'study-a' AND given_to = 'study-a'", [n], |x| x.get(0)).unwrap();
        assert_eq!(m, 1);
        let d: i64 = conn.query_row("SELECT count(*) FROM chat_delivery WHERE message = ?1 AND to_user = 'study-a' AND reason = 'mention'", [n], |x| x.get(0)).unwrap();
        assert_eq!(d, 1);
    }
    // The same Idempotency-Key twice: one message, the first answer again.
    let who = test.actor("human");
    let req = post(Some("issue:T0001"), None, None, "once");
    let first = test.send(&who, Some("idem-1"), &req).unwrap();
    let second = test.send(&who, Some("idem-1"), &req).unwrap();
    assert_eq!(first.more["key"], second.more["key"]);
    {
        let r = test.store.reader().unwrap();
        let c: i64 = r.connection().query_row("SELECT count(*) FROM chat_message WHERE text = 'once'", [], |x| x.get(0)).unwrap();
        assert_eq!(c, 1);
    }
    // A member replies to a root by thread alone: same channel, root set.
    let m = answer(&mut test, "study-a", post(None, None, Some(&key), "from study"));
    assert_eq!(m["channel"], "issue:T0001");
    assert_eq!(m["thread"], key);
    assert!(answer(&mut test, "pm", post(Some("issue:T0001"), None, None, "from pm"))["key"].is_string());
    // Destination rules in prepare.
    let mut bad = PostMessage { channel: Some("issue:T0001".into()), to: Some("study-a".into()), thread: None, text: "x".into(), ask: None };
    let e = test.refused("human", Request::ChatMessage { post: bad.clone() });
    assert_eq!(e.message, "Give a channel or to whom it goes, not both.");
    bad.channel = None;
    bad.thread = Some(key.clone());
    let e = test.refused("human", Request::ChatMessage { post: bad.clone() });
    assert_eq!(e.message, "Give a channel or a thread, not both.");
    bad.to = None;
    bad.thread = None;
    let e = test.refused("human", Request::ChatMessage { post: bad });
    assert_eq!(e.message, "Give a channel or to whom it goes: channel or to.");
    let e = test.refused("human", post(Some("task:T0001-1"), None, Some(&key), "wrong channel"));
    assert_eq!(e.message, format!("{key} is in #issue:T0001, not #task:T0001-1."));
    // The system set has no Comment: the conductor cannot post.
    let e = test.refused("conductor", post(Some("issue:T0001"), None, None, "as conductor"));
    assert_eq!(e.error, Code::NotAllowed);
    assert!(e.message.contains("may not comment"), "{}", e.message);
    // A role of many does not open a direct; an unknown member is 404.
    let e = test.refused("human", post(None, Some("java-engineer"), None, "hi role"));
    assert_eq!((e.error, e.message.as_str()), (Code::BadRequest, "Give a member or a channel: @java-engineer in a message asks the PM to give it."));
    let e = test.refused("human", post(None, Some("nobody"), None, "hi"));
    assert_eq!((e.error, e.message.as_str()), (Code::NotFound, "There is no member nobody."));
}

#[test]
fn the_length_and_the_limits_of_text() {
    let mut test = Test::with_issue();
    let four = "a".repeat(4000);
    assert!(answer(&mut test, "human", post(Some("issue:T0001"), None, None, &four))["key"].is_string());
    let e = test.refused("human", post(Some("issue:T0001"), None, None, &"a".repeat(4001)));
    assert_eq!((e.error, e.message.as_str()), (Code::TooLong, "A chat message is at most 4000 characters; this one has 4001."));
    let emoji = "😀".repeat(4000);
    assert!(answer(&mut test, "human", post(Some("issue:T0001"), None, None, &emoji))["key"].is_string());
    let e = test.refused("human", post(Some("issue:T0001"), None, None, &"😀".repeat(4001)));
    assert_eq!(e.message, "A chat message is at most 4000 characters; this one has 4001.");
    let raw = vec!["@调查员甲"; 460].join(" ");
    assert_eq!(raw.chars().count(), 2759);
    let e = test.refused("human", post(Some("issue:T0001"), None, None, &raw));
    assert_eq!((e.error, e.message.as_str()), (Code::TooLong, "A chat message is at most 4000 characters; this one has 4139."));
    let key = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "short"))["key"].as_str().unwrap().to_owned();
    let e = test.refused("human", Request::ChatEdit { edit: EditMessage { key: key.clone(), text: "a".repeat(4001), version: 1 } });
    assert_eq!(e.message, "A chat message is at most 4000 characters; this one has 4001.");
    let e = test.refused("human", Request::ChatEdit { edit: EditMessage { key: key.clone(), text: raw, version: 1 } });
    assert_eq!(e.message, "A chat message is at most 4000 characters; this one has 4139.");
    let e = test.refused("human", post(Some("issue:T0001"), None, None, "   "));
    assert_eq!((e.error, e.message.as_str()), (Code::BadRequest, "The message is empty."));
    let e = test.refused("human", Request::ChatEdit { edit: EditMessage { key, text: " ".into(), version: 1 } });
    assert_eq!(e.message, "The message is empty.");
    {
        let r = test.store.reader().unwrap();
        let (text, edited): (String, Option<i64>) = r
            .connection()
            .query_row("SELECT text, edited FROM chat_message WHERE text = 'short'", [], |x| Ok((x.get(0)?, x.get(1)?)))
            .unwrap();
        assert_eq!((text.as_str(), edited), ("short", None));
        let edits: i64 = r.connection().query_row("SELECT count(*) FROM chat_edit", [], |x| x.get(0)).unwrap();
        assert_eq!(edits, 0);
    }
}

#[test]
fn changing_and_withdrawing_a_message() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let reader = test.member("task-investigator");
    let a = answer(&mut test, "study-a", post(Some("issue:T0001"), None, None, "hi @designer-a"));
    let key = a["key"].as_str().unwrap().to_owned();
    let n = a["number"].as_i64().unwrap();
    assert_eq!(key, "m2");
    // Edit: text, version, old text in chat_edit; removed mention row deleted and its delivery dropped; added mention row and delivery.
    let e = answer(&mut test, "study-a", Request::ChatEdit { edit: EditMessage { key: key.clone(), text: format!("hi @{reader}"), version: 1 } });
    assert_eq!(e["version"], 2);
    {
        let r = test.store.reader().unwrap();
        let conn = r.connection();
        let row: (String, i64, Option<i64>) = conn.query_row("SELECT text, version, edited FROM chat_message WHERE number = ?1", [n], |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?))).unwrap();
        assert_eq!(row.0, format!("hi @{reader}"));
        assert_eq!(row.1, 2);
        assert!(row.2.is_some());
        let old: String = conn.query_row("SELECT text FROM chat_edit WHERE message = ?1 ORDER BY number LIMIT 1", [n], |x| x.get(0)).unwrap();
        assert_eq!(old, "hi @designer-a");
        let rows: Vec<(String, Option<String>)> = conn
            .prepare("SELECT coalesce(user, role), given_to FROM chat_mention WHERE message = ?1 ORDER BY number")
            .unwrap()
            .query_map([n], |x| Ok((x.get(0)?, x.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(rows, [(reader.clone(), Some(reader.clone()))]);
        let dropped: (String, Option<String>) = conn
            .query_row("SELECT state, why FROM chat_delivery WHERE message = ?1 AND to_user = 'designer-a' AND reason = 'mention'", [n], |x| Ok((x.get(0)?, x.get(1)?)))
            .unwrap();
        assert_eq!((dropped.0.as_str(), dropped.1.as_deref()), ("dropped", Some("mention removed")));
        let added: i64 = conn.query_row(&format!("SELECT count(*) FROM chat_delivery WHERE message = ?1 AND to_user = '{reader}' AND reason = 'mention' AND state = 'pending'"), [n], |x| x.get(0)).unwrap();
        assert_eq!(added, 1);
    }
    // The reader reads the channel: the mention is read. A kept mention is unread again after an edit.
    let other = test.add_issue(json!({ "title": "Another" }));
    test.done("pm", dispatch_to(&format!("{other}-1"), &reader));
    test.done(&reader, read_channel("issue:T0001"));
    {
        let r = test.store.reader().unwrap();
        let read: Option<i64> = r.connection().query_row(&format!("SELECT read_at FROM chat_mention WHERE message = ?1 AND given_to = '{reader}'"), [n], |x| x.get(0)).unwrap();
        assert!(read.is_some());
    }
    test.done("study-a", Request::ChatEdit { edit: EditMessage { key: key.clone(), text: format!("again @{reader}"), version: 2 } });
    {
        let r = test.store.reader().unwrap();
        let read: Option<i64> = r.connection().query_row(&format!("SELECT read_at FROM chat_mention WHERE message = ?1 AND given_to = '{reader}'"), [n], |x| x.get(0)).unwrap();
        assert!(read.is_none(), "kept mention is unread again");
        let version: i64 = r.connection().query_row("SELECT version FROM chat_message WHERE number = ?1", [n], |x| x.get(0)).unwrap();
        assert_eq!(version, 3);
    }
    // Wrong version: 409 with the text now.
    let e = test.refused("study-a", Request::ChatEdit { edit: EditMessage { key: key.clone(), text: "x".into(), version: 1 } });
    assert_eq!((e.error, e.message.as_str()), (Code::VersionConflict, "Chat message m2 was changed (version 3, yours 1)."));
    assert_eq!(e.current.as_ref().unwrap()["text"], format!("again @{reader}"));
    assert_eq!(e.current.as_ref().unwrap()["version"], 3);
    // Another member cannot edit or withdraw.
    let e = test.refused(&reader, Request::ChatEdit { edit: EditMessage { key: key.clone(), text: "x".into(), version: 3 } });
    assert_eq!((e.error, e.message.as_str()), (Code::NotAllowed, "m2 is of study-a: write your own."));
    let e = test.refused(&reader, Request::ChatWithdraw { withdraw: WithdrawMessage { key: key.clone(), version: 3 } });
    assert_eq!(e.message, "m2 is of study-a: write your own.");
    // A notice and an entry are no chat messages.
    let e = test.refused("study-a", Request::ChatEdit { edit: EditMessage { key: "m1".into(), text: "x".into(), version: 1 } });
    assert_eq!((e.error, e.message.as_str()), (Code::BadRequest, "m1 is not a chat message."));
    let e = test.refused("study-a", Request::ChatWithdraw { withdraw: WithdrawMessage { key: "m1".into(), version: 1 } });
    assert_eq!(e.message, "m1 is not a chat message.");
    test.done("human", Request::Comment { item: "T0001".into(), text: "a comment".into() });
    let entry_key = {
        let r = test.store.reader().unwrap();
        let e: i64 = r.connection().query_row("SELECT number FROM entry WHERE kind = 'comment' ORDER BY number DESC LIMIT 1", [], |x| x.get(0)).unwrap();
        format!("e{e}")
    };
    let e = test.refused("study-a", Request::ChatEdit { edit: EditMessage { key: entry_key.clone(), text: "x".into(), version: 1 } });
    assert_eq!((e.error, e.message.clone()), (Code::BadRequest, format!("{entry_key} is an entry: it is not a chat message.")));
    let e = test.refused("study-a", Request::ChatWithdraw { withdraw: WithdrawMessage { key: entry_key.clone(), version: 1 } });
    assert_eq!(e.message, format!("{entry_key} is an entry: it is not a chat message."));
    // Withdraw m2: the row and its place stay, mentions are gone, a second withdraw is refused.
    test.done("study-a", Request::ChatWithdraw { withdraw: WithdrawMessage { key: key.clone(), version: 3 } });
    {
        let r = test.store.reader().unwrap();
        let row: (Option<i64>, i64, String) = r.connection().query_row("SELECT withdrawn, version, text FROM chat_message WHERE number = ?1", [n], |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?))).unwrap();
        assert!(row.0.is_some());
        assert_eq!(row.1, 4);
        assert_eq!(row.2, format!("again @{reader}"));
        let mentions: i64 = r.connection().query_row("SELECT count(*) FROM chat_mention WHERE message = ?1", [n], |x| x.get(0)).unwrap();
        assert_eq!(mentions, 0);
        let still: i64 = r.connection().query_row(&format!("SELECT count(*) FROM chat_delivery WHERE message = ?1 AND to_user = '{reader}'"), [n], |x| x.get(0)).unwrap();
        assert_eq!(still, 1);
    }
    let e = test.refused("study-a", Request::ChatWithdraw { withdraw: WithdrawMessage { key: key.clone(), version: 4 } });
    assert_eq!((e.error, e.message.as_str()), (Code::BadTransition, "m2 was withdrawn."));
    let e = test.refused("study-a", post(None, None, Some(&key), "no"));
    assert_eq!(e.message, "m2 was withdrawn: start a new message.");
    // A decision or a notice cannot be withdrawn; an answered ask cannot either.
    let ask = answer(&mut test, "pm", post_ask("issue:T0001", "which?"));
    let ask_key = ask["key"].as_str().unwrap().to_owned();
    let d = answer(&mut test, "human", Request::ChatDecide { decide: DecideMessage { key: ask_key.clone(), option: Some(0), words: None } });
    let dec_key = d["key"].as_str().unwrap().to_owned();
    let e = test.refused("human", Request::ChatWithdraw { withdraw: WithdrawMessage { key: dec_key.clone(), version: 1 } });
    assert_eq!(e.message, format!("{dec_key} is not a chat message."));
    let e = test.refused("pm", Request::ChatWithdraw { withdraw: WithdrawMessage { key: ask_key.clone(), version: 1 } });
    assert_eq!((e.error, e.message.clone()), (Code::BadTransition, format!("{ask_key} is answered: {dec_key}.")));
    // Withdrawing an unanswered ask of a member sets the PM's ask delivery seen.
    let member_ask = Request::ChatMessage {
        post: PostMessage {
            channel: Some("issue:T0001".into()),
            to: None,
            thread: None,
            text: "may I?".into(),
            ask: Some(ChatAsk { options: Some(vec!["yes".into()]), recommend: None }),
        },
    };
    let ma = answer(&mut test, "study-a", member_ask);
    let mak = ma["key"].as_str().unwrap().to_owned();
    let man = ma["number"].as_i64().unwrap();
    {
        let r = test.store.reader().unwrap();
        let state: String = r.connection().query_row("SELECT state FROM chat_delivery WHERE message = ?1 AND to_user = 'chief' AND reason = 'ask'", [man], |x| x.get(0)).unwrap();
        assert_eq!(state, "pending");
    }
    test.done("study-a", Request::ChatWithdraw { withdraw: WithdrawMessage { key: mak.clone(), version: 1 } });
    {
        let r = test.store.reader().unwrap();
        let row: (String, Option<i64>) = r.connection().query_row("SELECT state, seen_at FROM chat_delivery WHERE message = ?1 AND to_user = 'chief' AND reason = 'ask'", [man], |x| Ok((x.get(0)?, x.get(1)?))).unwrap();
        assert_eq!((row.0.as_str(), row.1.is_some()), ("seen", true));
    }
}

#[test]
fn thread_only_channels() {
    let mut test = Test::with_issue();
    let root = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "top"));
    let root_key = root["key"].as_str().unwrap().to_owned();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let e = test.refused("study-a", Request::ChatSettings { settings: ChatSettings { channel: "issue:T0001".into(), thread_only: Some(Some(true)), slow_seconds: None } });
    assert_eq!((e.error, e.message.as_str()), (Code::NotAllowed, "study-a (task-investigator) may not do \"chat_settings\": the PM does."));
    test.done("human", Request::ChatSettings { settings: ChatSettings { channel: "issue:T0001".into(), thread_only: Some(Some(true)), slow_seconds: None } });
    let e = test.refused("human", post(Some("issue:T0001"), None, None, "top again"));
    assert_eq!((e.error, e.message.as_str()), (Code::ThreadOnly, "#issue:T0001 takes replies in threads only: give the thread of a message you answer."));
    assert!(answer(&mut test, "human", post(None, None, Some(&root_key), "reply"))["key"].is_string());
    // Notices bypass thread-only.
    test.done("human", Request::SetFlag { item: "T0001".into(), set: pm_api::change::SetFlag { why: Some("waiting".into()), r#for: None } });
    {
        let r = test.store.reader().unwrap();
        let n: i64 = r.connection().query_row("SELECT count(*) FROM chat_message WHERE channel = 'issue:T0001' AND kind = 'notice'", [], |x| x.get(0)).unwrap();
        assert_eq!(n, 1);
    }
    // Default returns to the default (false on an open issue).
    let a = answer(&mut test, "human", Request::ChatSettings { settings: ChatSettings { channel: "issue:T0001".into(), thread_only: Some(None), slow_seconds: None } });
    assert_eq!(a["thread_only"], false);
    assert!(answer(&mut test, "human", post(Some("issue:T0001"), None, None, "top is back"))["key"].is_string());
    // A direct is never thread-only.
    test.done("human", post(None, Some("designer-a"), None, "hi"));
    test.done("human", Request::ChatSettings { settings: ChatSettings { channel: "direct:designer-a:human".into(), thread_only: Some(Some(true)), slow_seconds: None } });
    let a = answer(&mut test, "human", Request::ChatSettings { settings: ChatSettings { channel: "direct:designer-a:human".into(), thread_only: None, slow_seconds: None } });
    assert_eq!(a["thread_only"], false);
    assert!(answer(&mut test, "human", post(Some("direct:designer-a:human"), None, None, "top in direct"))["key"].is_string());
    // A closed issue is thread-only by default.
    let closed = test.add_issue(json!({ "title": "Closed one" }));
    test.done("human", state(&closed, IssueState::Dropped, Some("not needed")));
    let e = test.refused("human", post(Some(&format!("issue:{closed}")), None, None, "top in closed"));
    assert_eq!((e.error, e.message.clone()), (Code::ThreadOnly, format!("#issue:{closed} takes replies in threads only: give the thread of a message you answer.")));
}

#[test]
fn chat_settings_absent_null_and_value() {
    let mut test = Test::with_issue();
    let body = |json_text: &str| serde_json::from_str::<ChatSettings>(json_text).unwrap();
    assert_eq!((body(r#"{"channel":"issue:T0001"}"#).thread_only, body(r#"{"channel":"issue:T0001"}"#).slow_seconds), (None, None));
    let s = body(r#"{"channel":"issue:T0001","thread_only":null,"slow_seconds":null}"#);
    assert_eq!((s.thread_only, s.slow_seconds), (Some(None), Some(None)));
    let s = body(r#"{"channel":"issue:T0001","thread_only":true,"slow_seconds":3}"#);
    assert_eq!((s.thread_only, s.slow_seconds), (Some(Some(true)), Some(Some(3))));
    assert!(serde_json::from_str::<ChatSettings>(r#"{"channel":"issue:T0001","for":1}"#).is_err());
    // A channel without a row gets one with its fence.
    let a = answer(&mut test, "human", Request::ChatSettings { settings: ChatSettings { channel: "issue:T0001".into(), thread_only: Some(Some(true)), slow_seconds: Some(Some(3)) } });
    assert_eq!((a["thread_only"].clone(), a["slow_seconds"].clone()), (json!(true), json!(3)));
    {
        let r = test.store.reader().unwrap();
        let rows: i64 = r.connection().query_row("SELECT count(*) FROM chat_channel WHERE id = 'issue:T0001'", [], |x| x.get(0)).unwrap();
        assert_eq!(rows, 1);
    }
    // Absent leaves the stored value.
    let a = answer(&mut test, "human", Request::ChatSettings { settings: ChatSettings { channel: "issue:T0001".into(), thread_only: None, slow_seconds: None } });
    assert_eq!((a["thread_only"].clone(), a["slow_seconds"].clone()), (json!(true), json!(3)));
    // null takes the default again (thread_only false on an open issue; slow 0 for issue).
    let a = answer(&mut test, "human", Request::ChatSettings { settings: ChatSettings { channel: "issue:T0001".into(), thread_only: Some(None), slow_seconds: Some(None) } });
    assert_eq!((a["thread_only"].clone(), a["slow_seconds"].clone()), (json!(false), json!(0)));
    // A negative slow is refused 400 and writes nothing.
    let e = test.refused("human", Request::ChatSettings { settings: ChatSettings { channel: "issue:T0001".into(), thread_only: Some(Some(true)), slow_seconds: Some(Some(-1)) } });
    assert_eq!((e.error, e.message.as_str()), (Code::BadRequest, "slow_seconds is a number, 0 or more."));
    {
        let r = test.store.reader().unwrap();
        let count: i64 = r.connection().query_row("SELECT count(*) FROM chat_channel WHERE id <> 'issue:T0001'", [], |x| x.get(0)).unwrap();
        assert_eq!(count, 0);
    }
}

#[test]
fn unread_and_read() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    // m1 is the dispatch notice (not unread). Human posts m2 and a comment: two unread for study-a.
    answer(&mut test, "human", post(Some("issue:T0001"), None, None, "one"));
    test.done("human", Request::Log { item: "T0001".into(), text: "a log".into() });
    test.done("human", Request::Comment { item: "T0001".into(), text: "a comment".into() });
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        let conn = r.connection();
        assert_eq!(chat_api::unread_total(conn, "study-a", now).unwrap(), 2);
        let u = chat_api::unread_answer(conn, "study-a", now, head(&test)).unwrap();
        assert_eq!(u.total, 2);
        assert_eq!(u.channels.iter().find(|c| c.id == "issue:T0001").unwrap().unread, 2);
        // The human's read does not clear a member's unread.
        assert_eq!(chat_api::unread_total(conn, "human", now).unwrap(), 0);
    }
    // Thread: a reply counts for the root's author; reading the thread clears it in the channel.
    let root = answer(&mut test, "study-a", post(Some("issue:T0001"), None, None, "study root"));
    let root_key = root["key"].as_str().unwrap().to_owned();
    assert_eq!(root_key, "m3");
    test.done("human", post(None, None, Some(&root_key), "reply for study"));
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        assert_eq!(chat_api::unread_total(r.connection(), "study-a", now).unwrap(), 2);
        let t = chat_api::thread_answer(r.connection(), "study-a", &root_key, now, head(&test)).unwrap();
        assert_eq!(t.root.replies.unread, 1);
    }
    test.done("study-a", Request::ChatRead { read: ReadChat { thread: Some(root_key.clone()), following: Some(true), ..Default::default() } });
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        assert_eq!(chat_api::unread_total(r.connection(), "study-a", now).unwrap(), 1);
        let row: (i64, i64, i64) = r
            .connection()
            .query_row("SELECT last_chat, last_entry, following FROM chat_thread_read WHERE root = ?1 AND user = 'study-a'", [&root_key], |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?)))
            .unwrap();
        assert_eq!(row, (4, 0, 1));
    }
    // Read the channel: marked = unread total before minus after, all read.
    let a = answer(&mut test, "study-a", read_channel("issue:T0001"));
    assert_eq!((a["unread"].clone(), a["marked"].clone()), (json!(0), json!(1)));
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        assert_eq!(chat_api::unread_total(r.connection(), "study-a", now).unwrap(), 0);
    }
    // Own top-level message is not unread (sender cursor moves).
    answer(&mut test, "study-a", post(Some("issue:T0001"), None, None, "self note"));
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        assert_eq!(chat_api::unread_total(r.connection(), "study-a", now).unwrap(), 0);
    }
    // Read forms refused in prepare with their words.
    for (read, words) in [
        (ReadChat { following: Some(true), ..Default::default() }, "Following is of a thread."),
        (ReadChat { up_to_chat: Some(3), ..Default::default() }, "Up to chat needs a channel."),
        (ReadChat { up_to_entry: Some(3), ..Default::default() }, "Up to entry needs a channel."),
        (ReadChat { muted: Some(true), ..Default::default() }, "Muting needs a channel."),
        (ReadChat { keys: Some(vec![]), ..Default::default() }, "No key is named."),
        (ReadChat { keys: Some(vec!["m2".into()]), channel: Some("issue:T0001".into()), ..Default::default() }, "Give keys, or a channel or a thread, not both."),
        (ReadChat { channel: Some("issue:T0001".into()), thread: Some("m2".into()), ..Default::default() }, "Give a channel or a thread, not both."),
        (ReadChat { thread: Some("m2".into()), up_to_chat: Some(3), ..Default::default() }, "A thread read knows only following."),
        (ReadChat { channel: Some("issue:T0001".into()), following: Some(true), ..Default::default() }, "Following is of a thread."),
    ] {
        let e = test.refused("study-a", Request::ChatRead { read });
        assert_eq!(e.message, words);
    }
    let e = test.refused("study-a", Request::ChatRead { read: ReadChat { keys: Some(vec!["m99".into()]), ..Default::default() } });
    assert_eq!((e.error, e.message.as_str()), (Code::NotFound, "There is no message m99."));
    // A member's unread only takes from its watched set: a post in another issue is not counted.
    let other = test.add_issue(json!({ "title": "Elsewhere" }));
    test.done("human", post(Some(&format!("issue:{other}")), None, None, "not watched"));
    // A log is not counted; a mention gives unread mention by given_to, not by user.
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        let conn = r.connection();
        let u = chat_api::unread_answer(conn, "study-a", now, head(&test)).unwrap();
        assert_eq!(u.total, chat_api::unread_total(conn, "study-a", now).unwrap());
        assert!(!u.channels.iter().any(|c| c.id == format!("issue:{other}")), "non-watched channel in unread: {:?}", u.channels);
        assert_eq!(u.total, 0);
    }
    // A muted channel: unread 0, mentions kept and counted in the total.
    test.done("study-a", Request::ChatRead { read: ReadChat { channel: Some("issue:T0001".into()), muted: Some(true), ..Default::default() } });
    test.done("human", post(Some("issue:T0001"), None, None, "ping @study-a"));
    
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        let conn = r.connection();
        let c = chat_api::channel_answer(conn, "study-a", "issue:T0001", now, head(&test)).unwrap().channel;
        assert_eq!((c.unread, c.mentions_unread, c.muted), (0, 1, true));
        let u = chat_api::unread_answer(conn, "study-a", now, head(&test)).unwrap();
        assert_eq!((u.total, u.mentions), (1, 1));
        assert_eq!(u.total, chat_api::unread_total(conn, "study-a", now).unwrap());
    }
    // An @user of a non-PM member is not a mention of the human until the PM gives it.
    let poster = test.member("task-investigator");
    test.done("pm", dispatch_to(&format!("{other}-1"), &poster));
    test.done(&poster, post(Some(&format!("issue:{other}")), None, None, "ask @user about it"));
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        let u = chat_api::unread_answer(r.connection(), "human", now, head(&test)).unwrap();
        // the human sees the channel's unread (non-direct), but mentions come only from given_to = human.
        assert_eq!(u.mentions, 0);
    }
    // The human in a direct of two agents counts nothing until he wrote, is named, or an ask is open to him.
    test.done("study-a", post(None, Some("designer-a"), None, "agent to agent"));
    let root_agent = answer(&mut test, "study-a", post(Some("direct:designer-a:study-a"), None, None, "root in the direct"));
    let root_agent_key = root_agent["key"].as_str().unwrap().to_owned();
    test.done("study-a", post(None, None, Some(&root_agent_key), "a reply between agents"));
    let now = Test::now(&test);
    let (unread_direct, replies_unread) = {
        let r = test.store.reader().unwrap();
        let conn = r.connection();
        let c = chat_api::channel_answer(conn, "human", "direct:designer-a:study-a", now, head(&test)).unwrap().channel;
        let t = chat_api::thread_answer(conn, "human", &root_agent_key, now, head(&test)).unwrap();
        (c.unread, t.root.replies.unread)
    };
    assert_eq!((unread_direct, replies_unread), (0, 0));
    // An ask there passed on to the human is open to him and counts top-level.
    let ask = answer(
        &mut test,
        "study-a",
        Request::ChatMessage {
            post: PostMessage { channel: Some("direct:designer-a:study-a".into()), to: None, thread: None, text: "for the user?".into(), ask: Some(ChatAsk { options: Some(vec!["yes".into(), "no".into()]), recommend: None }) },
        },
    );
    let ask_key = ask["key"].as_str().unwrap().to_owned();
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        let c = chat_api::channel_answer(r.connection(), "human", "direct:designer-a:study-a", now, head(&test)).unwrap().channel;
        assert_eq!(c.unread, 0, "an ask not yet passed on is not open to the human");
    }
    test.done("pm", Request::ChatGive { give: GiveMention { key: ask_key, to: "user".into() } });
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        let c = chat_api::channel_answer(r.connection(), "human", "direct:designer-a:study-a", now, head(&test)).unwrap().channel;
        assert_eq!(c.unread, 1);
    }
}


#[test]
fn private_words_and_secrets() {
    let mut test = Test::with_issue();
    test.done("server", Request::LoadWords { text: "hushword\n".into() });
    let e = test.refused("human", post(Some("issue:T0001"), None, None, "this is a hushword here"));
    assert_eq!(e.error, Code::PrivateText);
    assert!(e.message.contains("hushword"), "{}", e.message);
    let e = test.refused("human", post(Some("issue:T0001"), None, None, "token R0412.abcdefghijklmnopqrstuvwx"));
    assert_eq!(e.error, Code::PrivateText);
    let e = test.refused("human", post(Some("issue:T0001"), None, None, "a ▇▇▇ sign"));
    assert_eq!(e.error, Code::PrivateText);
    let key = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "plain"))["key"].as_str().unwrap().to_owned();
    let e = test.refused("human", Request::ChatEdit { edit: EditMessage { key, text: "a hushword".into(), version: 1 } });
    assert_eq!(e.error, Code::PrivateText);
    {
        let r = test.store.reader().unwrap();
        let c: i64 = r.connection().query_row("SELECT count(*) FROM chat_message WHERE kind = 'message'", [], |x| x.get(0)).unwrap();
        assert_eq!(c, 1);
        let edits: i64 = r.connection().query_row("SELECT count(*) FROM chat_edit", [], |x| x.get(0)).unwrap();
        assert_eq!(edits, 0);
    }
    // A mirror is never refused: private words are masked and counted; the wake line follows masked_ack.
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let run_id = test.actor("study-a").run.unwrap();
    test.done("pm", Request::LinkRun { run: run_id, agent: "agent-1".into() });
    let hook = pm_api::ChatHook { at: Some(Test::now(&test)), tool_use_id: Some("toolu_mask".into()), agent_id: Some("agent-1".into()), session_id: None, to: Some("pm".into()), message: "hushword and hushword".into() };
    let a = test.done("server", Request::ChatHook { hook });
    let mk = a.more["key"].as_str().unwrap().to_owned();
    let mn: i64 = mk[1..].parse().unwrap();
    {
        let r = test.store.reader().unwrap();
        let row: (String, i64, Option<i64>) = r.connection().query_row("SELECT text, hidden, masked_ack FROM chat_message WHERE number = ?1", [mn], |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?))).unwrap();
        assert_eq!((row.0.as_str(), row.1, row.2), ("▇▇▇ and ▇▇▇", 2, None));
    }
    let masked = |t: &Test| t.wake_lines("CHAT").into_iter().filter(|l| l.contains("mirrored messages had a private word")).collect::<Vec<_>>();
    assert_eq!(masked(&test), [format!("CHAT 1 mirrored messages had a private word, masked: pm chat read {mk}")]);
    // No reader but the PM sets masked_ack: not by a channel read, not by a key read.
    let channel: String = {
        let r = test.store.reader().unwrap();
        r.connection().query_row("SELECT channel FROM chat_message WHERE number = ?1", [mn], |x| x.get(0)).unwrap()
    };
    test.done("study-a", read_channel(&channel));
    test.done("study-a", Request::ChatRead { read: ReadChat { keys: Some(vec![mk.clone()]), ..Default::default() } });
    {
        let r = test.store.reader().unwrap();
        let ack: Option<i64> = r.connection().query_row("SELECT masked_ack FROM chat_message WHERE number = ?1", [mn], |x| x.get(0)).unwrap();
        assert!(ack.is_none(), "a non-PM read set masked_ack");
    }
    test.done("pm", Request::ChatRead { read: ReadChat { keys: Some(vec![mk.clone()]), ..Default::default() } });
    {
        let r = test.store.reader().unwrap();
        let ack: Option<i64> = r.connection().query_row("SELECT masked_ack FROM chat_message WHERE number = ?1", [mn], |x| x.get(0)).unwrap();
        assert!(ack.is_some());
    }
    assert!(masked(&test).is_empty());
    // Unplaced masked mirror: CHAT-UNPLACED; read refused with the move remedy; after a channel read past its number and a move it stands under the masked line, masked_ack still null.
    let hook = pm_api::ChatHook { at: Some(Test::now(&test)), tool_use_id: Some("toolu_unp2".into()), agent_id: None, session_id: Some("qqqqqqqq".into()), to: Some("pm".into()), message: "hushword".into() };
    let a = test.done("server", Request::ChatHook { hook });
    let uk = a.more["key"].as_str().unwrap().to_owned();
    assert!(test.wake_lines("CHAT-UNPLACED").iter().any(|l| l.contains("pm chat move") && l.contains(&uk)));
    let e = test.refused("pm", Request::ChatRead { read: ReadChat { keys: Some(vec![uk.clone()]), ..Default::default() } });
    assert_eq!((e.error, e.message.clone()), (Code::BadRequest, format!("{uk} is not in a channel: pm chat move {uk} <channel> first.")));
    test.done("human", post(Some("issue:T0001"), None, None, "later one"));
    test.done("pm", read_channel("issue:T0001"));
    let cursor_before: i64 = {
        let r = test.store.reader().unwrap();
        r.connection().query_row("SELECT last_chat FROM chat_read WHERE channel = 'issue:T0001' AND user = 'chief'", [], |x| x.get(0)).unwrap()
    };
    test.done("pm", Request::ChatMove { r#move: MoveMessage { key: uk.clone(), channel: "issue:T0001".into() } });
    assert!(masked(&test).iter().any(|l| l.contains(&uk)));
    let marked = answer(&mut test, "pm", Request::ChatRead { read: ReadChat { keys: Some(vec![uk.clone()]), ..Default::default() } });
    assert_eq!(marked["marked"], 0);
    {
        let r = test.store.reader().unwrap();
        let ack: Option<i64> = r.connection().query_row("SELECT masked_ack FROM chat_message WHERE source_ref = 'sendmessage:toolu_unp2'", [], |x| x.get(0)).unwrap();
        assert!(ack.is_some());
        let cursor: i64 = r.connection().query_row("SELECT last_chat FROM chat_read WHERE channel = 'issue:T0001' AND user = 'chief'", [], |x| x.get(0)).unwrap();
        assert_eq!(cursor, cursor_before, "the cursor does not move back");
    }
    assert!(masked(&test).is_empty());
}

#[test]
fn reads_work_in_mirror_mode_and_writes_do_not() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let ask = answer(&mut test, "pm", post_ask("issue:T0001", "which?"));
    let ask_key = ask["key"].as_str().unwrap().to_owned();
    let root = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "before mirror"));
    let root_key = root["key"].as_str().unwrap().to_owned();
    let hook = pm_api::ChatHook { at: Some(Test::now(&test)), tool_use_id: Some("toolu_mir".into()), agent_id: None, session_id: Some("mmmmmmmm".into()), to: Some("pm".into()), message: "unplaced".into() };
    let unplaced = test.done("server", Request::ChatHook { hook }).more["key"].as_str().unwrap().to_owned();
    test.done("human", Request::SetMode { mode: Mode::Mirror });
    let words = "The files of .claude/ledger still rule, and this service only follows them: change the file, as before.";
    let is_mirror = |e: &Refusal| (e.error == Code::Mirror, e.message.clone());
    // Every chat change is 423 with the ledger's words.
    let e = test.refused("human", post(Some("issue:T0001"), None, None, "in mirror"));
    assert_eq!(is_mirror(&e), (true, words.to_string()));
    let e = test.refused("human", Request::ChatEdit { edit: EditMessage { key: root_key.clone(), text: "x".into(), version: 1 } });
    assert_eq!(e.error, Code::Mirror);
    let e = test.refused("human", Request::ChatWithdraw { withdraw: WithdrawMessage { key: root_key.clone(), version: 1 } });
    assert_eq!(e.error, Code::Mirror);
    let e = test.refused("human", Request::ChatDecide { decide: DecideMessage { key: ask_key.clone(), option: Some(0), words: None } });
    assert_eq!(e.error, Code::Mirror);
    let e = test.refused("pm", Request::ChatGive { give: GiveMention { key: ask_key.clone(), to: "user".into() } });
    assert_eq!(e.error, Code::Mirror);
    let e = test.refused("human", read_channel("issue:T0001"));
    assert_eq!(e.error, Code::Mirror);
    let e = test.refused("pm", Request::ChatRead { read: ReadChat { keys: Some(vec![root_key.clone()]), ..Default::default() } });
    assert_eq!(e.error, Code::Mirror);
    let e = test.refused("human", Request::ChatRead { read: ReadChat { thread: Some(root_key.clone()), following: Some(true), ..Default::default() } });
    assert_eq!(e.error, Code::Mirror);
    let e = test.refused("human", Request::ChatRead { read: ReadChat::default() });
    assert_eq!(e.error, Code::Mirror);
    let e = test.refused("human", Request::ChatSettings { settings: ChatSettings { channel: "issue:T0001".into(), thread_only: Some(Some(true)), slow_seconds: None } });
    assert_eq!(e.error, Code::Mirror);
    let e = test.refused("pm", Request::ChatMove { r#move: MoveMessage { key: unplaced.clone(), channel: "issue:T0001".into() } });
    assert_eq!(e.error, Code::Mirror);
    let e = test.refused("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: Some("study-a".into()), keys: None, how: None, why: None } });
    assert_eq!(e.error, Code::Mirror);
    let e = test.refused("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "sent".into(), user: None, keys: Some(vec![root_key.clone()]), how: Some(How::Wake), why: None } });
    assert_eq!(e.error, Code::Mirror);
    let hook = pm_api::ChatHook { at: Some(Test::now(&test)), tool_use_id: Some("toolu_mir2".into()), agent_id: None, session_id: Some("mmmmmmmm".into()), to: Some("pm".into()), message: "x".into() };
    let e = test.refused("server", Request::ChatHook { hook });
    assert_eq!(e.error, Code::Mirror);
    // A permission or prepare refusal stands before the mirror refusal.
    let e = test.refused("study-a", Request::ChatSettings { settings: ChatSettings { channel: "issue:T0001".into(), thread_only: Some(Some(true)), slow_seconds: None } });
    assert_eq!(e.error, Code::NotAllowed);
    let e = test.refused("study-a", Request::ChatDecide { decide: DecideMessage { key: ask_key.clone(), option: Some(0), words: None } });
    assert_eq!(e.message, "Only the user answers a question to him.");
    let e = test.refused("pm", Request::ChatRead { read: ReadChat { keys: Some(vec![unplaced.clone()]), ..Default::default() } });
    assert_eq!(e.error, Code::BadRequest);
    let e = test.refused("pm", Request::ChatSettings { settings: ChatSettings { channel: "nope:1".into(), thread_only: None, slow_seconds: None } });
    assert_eq!(e.error, Code::NotFound);
    // Reads work in mirror mode and say so in head.mode; no chat_read is written.
    let now = Test::now(&test);
    let (reads_before, reads_after) = {
        let r = test.store.reader().unwrap();
        let before: i64 = r.connection().query_row("SELECT count(*) FROM chat_read", [], |x| x.get(0)).unwrap();
        let h = head(&test);
        assert_eq!(h.mode, "mirror");
        let channels = chat_api::channels_answer(r.connection(), "human", None, false, now, h.clone()).unwrap();
        assert_eq!(channels.head.mode, "mirror");
        assert!(chat_api::channel_answer(r.connection(), "human", "issue:T0001", now, h.clone()).is_ok());
        assert!(chat_api::messages_answer(r.connection(), "human", "issue:T0001", None, None, None, None, 50, now, h.clone()).is_ok());
        assert!(chat_api::thread_answer(r.connection(), "human", &root_key, now, h.clone()).is_ok());
        assert!(chat_api::unread_answer(r.connection(), "study-a", now, h.clone()).is_ok());
        assert!(chat_api::inbox_answer(r.connection(), "study-a", false, now, h.clone()).is_ok());
        assert!(chat_api::outbox_answer(r.connection(), now, h.clone()).is_ok());
        assert_eq!(chat_api::unplaced_answer(r.connection(), "chief", now, h.clone()).unwrap().messages.len(), 1);
        let after: i64 = r.connection().query_row("SELECT count(*) FROM chat_read", [], |x| x.get(0)).unwrap();
        (before, after)
    };
    assert_eq!(reads_before, reads_after);
}

#[test]
fn mentions_name_as_in_a_comment() {
    let mut test = Test::with_issue();
    let a = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "hi @调查员甲 @Java 工程师 @项目经理 @user @T0001 `@nobody`\n> @nobody @designer-a"));
    let n = a["number"].as_i64().unwrap();
    {
        let r = test.store.reader().unwrap();
        let text: String = r.connection().query_row("SELECT text FROM chat_message WHERE number = ?1", [n], |x| x.get(0)).unwrap();
        assert!(text.contains("@study-a @java-engineer @chief @user @T0001"), "{text}");
        let rows: Vec<String> = r.connection().prepare("SELECT coalesce(user, role) FROM chat_mention WHERE message = ?1 ORDER BY number").unwrap().query_map([n], |x| x.get(0)).unwrap().map(Result::unwrap).collect();
        assert_eq!(rows, ["study-a", "java-engineer", "chief", "human"]);
        // A mention of the writer itself is given to itself, with no delivery.
        assert_eq!(r.connection().query_row::<i64, _, _>("SELECT count(*) FROM chat_delivery WHERE message = ?1 AND to_user = 'human'", [n], |x| x.get(0)).unwrap(), 0);
    }
    let e = test.refused("human", post(Some("issue:T0001"), None, None, "hi @nobody"));
    assert_eq!((e.error, e.message.as_str()), (Code::NotFound, "Nobody is called @nobody. Named are members, roles, issues and tasks, @pm and @user; what is code stands between backticks."));
    let e = test.refused("human", post(Some("issue:T0001"), None, None, "see @T9999"));
    assert_eq!((e.error, e.message.as_str()), (Code::NotFound, "@T9999: there is no T9999."));
    test.done("pm", Request::RetirePerson { person: "designer-a".into(), version: None, why: "left".into() });
    let e = test.refused("human", post(Some("issue:T0001"), None, None, "hi @设计师甲"));
    assert_eq!(e.error, Code::UserRetired);
    assert!(e.message.contains("has left."), "{}", e.message);
}

#[test]
fn mentions_give_deliveries() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    // A mention of a member by someone else: row given to the member, one delivery mention pending.
    let a = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "hi @study-a"));
    let n = a["number"].as_i64().unwrap();
    {
        let r = test.store.reader().unwrap();
        let m: (String, String) = r.connection().query_row("SELECT given_to, by FROM chat_mention WHERE message = ?1 AND user = 'study-a'", [n], |x| Ok((x.get(0)?, x.get(1)?))).unwrap();
        assert_eq!(m, ("study-a".into(), "human".into()));
        let d: i64 = r.connection().query_row("SELECT count(*) FROM chat_delivery WHERE message = ?1 AND to_user = 'study-a' AND reason = 'mention' AND state = 'pending'", [n], |x| x.get(0)).unwrap();
        assert_eq!(d, 1);
        // The member's inbox and unread count it.
    }
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        let answer_ = chat_api::inbox_answer(r.connection(), "study-a", true, now, head(&test)).unwrap();
        assert!(answer_.messages.iter().any(|m| m.number == Some(n)));
        assert_eq!(chat_api::unread_answer(r.connection(), "study-a", now, head(&test)).unwrap().mentions, 1);
    }
    // Naming itself: row given to itself, no delivery.
    let b = answer(&mut test, "study-a", post(Some("issue:T0001"), None, None, "note @study-a"));
    let bn = b["number"].as_i64().unwrap();
    {
        let r = test.store.reader().unwrap();
        let d: i64 = r.connection().query_row("SELECT count(*) FROM chat_delivery WHERE message = ?1 AND to_user = 'study-a'", [bn], |x| x.get(0)).unwrap();
        assert_eq!(d, 0);
    }
    // Read clears read_at; the mention is unread again after an edit; withdrawal drops the delivery.
    test.done("study-a", read_channel("issue:T0001"));
    {
        let r = test.store.reader().unwrap();
        let read: Option<i64> = r.connection().query_row("SELECT read_at FROM chat_mention WHERE message = ?1 AND user = 'study-a'", [n], |x| x.get(0)).unwrap();
        assert!(read.is_some());
    }
    test.done("human", Request::ChatEdit { edit: EditMessage { key: a["key"].as_str().unwrap().to_owned(), text: "again @study-a".into(), version: 1 } });
    {
        let r = test.store.reader().unwrap();
        let read: Option<i64> = r.connection().query_row("SELECT read_at FROM chat_mention WHERE message = ?1 AND user = 'study-a'", [n], |x| x.get(0)).unwrap();
        assert!(read.is_none());
    }
    test.done("human", Request::ChatWithdraw { withdraw: WithdrawMessage { key: a["key"].as_str().unwrap().to_owned(), version: 2 } });
    {
        let r = test.store.reader().unwrap();
        let mentions: i64 = r.connection().query_row("SELECT count(*) FROM chat_mention WHERE message = ?1", [n], |x| x.get(0)).unwrap();
        assert_eq!(mentions, 0);
        let row: (String, Option<String>) = r.connection().query_row("SELECT state, why FROM chat_delivery WHERE message = ?1 AND to_user = 'study-a' AND reason = 'mention'", [n], |x| Ok((x.get(0)?, x.get(1)?))).unwrap();
        assert_eq!((row.0.as_str(), row.1.as_deref()), ("dropped", Some("mention removed")));
    }
}

#[test]
fn a_role_mention_goes_through_the_pm() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let a = answer(&mut test, "study-a", post(Some("issue:T0001"), None, None, "need @java-engineer"));
    let key = a["key"].as_str().unwrap().to_owned();
    assert!(test.wake_lines("CHAT").iter().any(|l| l.contains(&format!("CHAT #{key} names a Java 工程师: pm chat give {key} <member>"))), "{:?}", test.wake_lines("CHAT"));
    {
        let r = test.store.reader().unwrap();
        let row: (Option<String>, String) = r.connection().query_row("SELECT given_to, role FROM chat_mention WHERE message = ?1", [a["number"].as_i64().unwrap()], |x| Ok((x.get(0)?, x.get(1)?))).unwrap();
        assert_eq!(row, (None, "java-engineer".into()));
    }
    // Wrong role, retired member, no role at all.
    let e = test.refused("pm", Request::ChatGive { give: GiveMention { key: key.clone(), to: "runtime-a".into() } });
    assert_eq!((e.error, e.message.clone()), (Code::BadRequest, format!("{key} names java-engineer: runtime-a has none of these roles.")));
    test.done("pm", Request::RetirePerson { person: "java-b".into(), version: None, why: "left".into() });
    let e = test.refused("pm", Request::ChatGive { give: GiveMention { key: key.clone(), to: "java-b".into() } });
    assert_eq!((e.error, e.message.as_str()), (Code::UserRetired, "java-b is retired."));
    let e = test.refused("pm", Request::ChatGive { give: GiveMention { key: key.clone(), to: "user".into() } });
    assert_eq!(e.message, format!("{key} names no user."));
    // Give to a member of the role: given_to, by, one delivery mention; twice unchanged; the line goes.
    test.done("pm", Request::ChatGive { give: GiveMention { key: key.clone(), to: "java-a".into() } });
    test.done("pm", Request::ChatGive { give: GiveMention { key: key.clone(), to: "java-a".into() } });
    {
        let r = test.store.reader().unwrap();
        let conn = r.connection();
        let row: (String, String) = conn.query_row("SELECT given_to, by FROM chat_mention WHERE message = ?1", [a["number"].as_i64().unwrap()], |x| Ok((x.get(0)?, x.get(1)?))).unwrap();
        assert_eq!(row, ("java-a".into(), "chief".into()));
        let d: i64 = conn.query_row("SELECT count(*) FROM chat_delivery WHERE message = ?1 AND to_user = 'java-a' AND reason = 'mention'", [a["number"].as_i64().unwrap()], |x| x.get(0)).unwrap();
        assert_eq!(d, 1);
    }
    assert!(!test.wake_lines("CHAT").iter().any(|l| l.contains(&format!("names a Java 工程师"))));
    // A plain message names no role.
    let b = answer(&mut test, "study-a", post(Some("issue:T0001"), None, None, "plain"));
    let bk = b["key"].as_str().unwrap().to_owned();
    let e = test.refused("pm", Request::ChatGive { give: GiveMention { key: bk, to: "java-a".into() } });
    assert_eq!(e.message, format!("{} names no role: java-a has none of these roles.", b["key"].as_str().unwrap()));
    // Two role mentions in one message: each give fills its own row.
    let c = answer(&mut test, "study-a", post(Some("issue:T0001"), None, None, "need @java-engineer and @runtime-engineer"));
    let ck = c["key"].as_str().unwrap().to_owned();
    test.done("pm", Request::ChatGive { give: GiveMention { key: ck.clone(), to: "java-a".into() } });
    test.done("pm", Request::ChatGive { give: GiveMention { key: ck.clone(), to: "runtime-a".into() } });
    {
        let r = test.store.reader().unwrap();
        let rows: Vec<String> = r.connection().prepare("SELECT given_to || ':' || role FROM chat_mention WHERE message = ?1 ORDER BY number").unwrap().query_map([c["number"].as_i64().unwrap()], |x| x.get(0)).unwrap().map(Result::unwrap).collect();
        assert_eq!(rows, ["java-a:java-engineer", "runtime-a:runtime-engineer"]);
    }
    // A role mention already read by the member it was given to cannot be moved to another: write a new message.
    let study_b = test.member("task-investigator");
    let d = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "need @task-investigator now"));
    let dk = d["key"].as_str().unwrap().to_owned();
    test.done("pm", Request::ChatGive { give: GiveMention { key: dk.clone(), to: "study-a".into() } });
    test.done("study-a", read_channel("issue:T0001"));
    let e = test.refused("pm", Request::ChatGive { give: GiveMention { key: dk.clone(), to: study_b } });
    assert_eq!((e.error, e.message.clone()), (Code::BadTransition, format!("{dk} was read by study-a: write a new message.")));
}

#[test]
fn words_for_the_user_through_the_pm() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    // A non-PM member's @user waits for the PM; the human does not count it yet.
    let a = answer(&mut test, "study-a", post(Some("issue:T0001"), None, None, "for @user"));
    let key = a["key"].as_str().unwrap().to_owned();
    assert!(test.wake_lines("CHAT").iter().any(|l| l.contains(&format!("CHAT #{key} names the user: pm chat give {key} user"))));
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        assert_eq!(chat_api::unread_answer(r.connection(), "human", now, head(&test)).unwrap().mentions, 0);
    }
    test.done("pm", Request::ChatGive { give: GiveMention { key: key.clone(), to: "user".into() } });
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        let row: (String, String) = r.connection().query_row("SELECT given_to, by FROM chat_mention WHERE message = ?1 AND user = 'human'", [a["number"].as_i64().unwrap()], |x| Ok((x.get(0)?, x.get(1)?))).unwrap();
        assert_eq!(row, ("human".into(), "chief".into()));
        assert!(chat_api::unread_answer(r.connection(), "human", now, head(&test)).unwrap().mentions >= 1);
    }
    assert!(!test.wake_lines("CHAT").iter().any(|l| l.contains(&format!("names the user: pm chat give {key}"))));
    // The PM or the human writing @user gives it at once.
    let p = answer(&mut test, "pm", post(Some("issue:T0001"), None, None, "for @user too"));
    {
        let r = test.store.reader().unwrap();
        let g: Option<String> = r.connection().query_row("SELECT given_to FROM chat_mention WHERE message = ?1 AND user = 'human'", [p["number"].as_i64().unwrap()], |x| x.get(0)).unwrap();
        assert_eq!(g.as_deref(), Some("human"));
    }
    // An ask waiting for the user: give sets passed_on and the PM ask delivery seen, no mention row; decide then works.
    let ask = answer(&mut test, "study-a", post_ask("issue:T0001", "may I?"));
    let ak = ask["key"].as_str().unwrap().to_owned();
    let an = ask["number"].as_i64().unwrap();
    assert!(test.wake_lines("CHAT").iter().any(|l| l.contains(&format!("CHAT #{ak} asks the user: pm chat give {ak} user"))));
    let e = test.refused("human", Request::ChatDecide { decide: DecideMessage { key: ak.clone(), option: Some(0), words: None } });
    assert_eq!(e.message, format!("{ak} waits for the PM: only the PM passes it to the user."));
    test.done("pm", Request::ChatGive { give: GiveMention { key: ak.clone(), to: "user".into() } });
    {
        let r = test.store.reader().unwrap();
        let conn = r.connection();
        let passed: Option<i64> = conn.query_row("SELECT passed_on FROM chat_message WHERE number = ?1", [an], |x| x.get(0)).unwrap();
        assert!(passed.is_some());
        let mentions: i64 = conn.query_row("SELECT count(*) FROM chat_mention WHERE message = ?1", [an], |x| x.get(0)).unwrap();
        assert_eq!(mentions, 0, "an ask is not a mention");
        let row: (String, Option<i64>) = conn.query_row("SELECT state, seen_at FROM chat_delivery WHERE message = ?1 AND to_user = 'chief' AND reason = 'ask'", [an], |x| Ok((x.get(0)?, x.get(1)?))).unwrap();
        assert_eq!((row.0.as_str(), row.1.is_some()), ("seen", true));
    }
    assert!(answer(&mut test, "human", Request::ChatDecide { decide: DecideMessage { key: ak.clone(), option: Some(0), words: None } })["answers"].is_string());
    // A plain message without user mention or ask: names no user.
    let plain = answer(&mut test, "study-a", post(Some("issue:T0001"), None, None, "nothing here"));
    let e = test.refused("pm", Request::ChatGive { give: GiveMention { key: plain["key"].as_str().unwrap().to_owned(), to: "user".into() } });
    assert_eq!(e.message, format!("{} names no user.", plain["key"].as_str().unwrap()));
    // No delivery is ever made to the human.
    {
        let r = test.store.reader().unwrap();
        let n: i64 = r.connection().query_row("SELECT count(*) FROM chat_delivery WHERE to_user = 'human'", [], |x| x.get(0)).unwrap();
        assert_eq!(n, 0);
    }
}

#[test]
fn a_mirror_names_loosely() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let run_id = test.actor("study-a").run.unwrap();
    test.done("pm", Request::LinkRun { run: run_id, agent: "agent-1".into() });
    test.done("pm", Request::RetirePerson { person: "designer-a".into(), version: None, why: "left".into() });
    let hook = pm_api::ChatHook {
        at: Some(Test::now(&test)),
        tool_use_id: Some("toolu_loose".into()),
        agent_id: Some("agent-1".into()),
        session_id: None,
        to: Some("pm".into()),
        message: "hi @nobody @调查员甲 @designer-a @T9999 `@java-a`\n> @runtime-a".into(),
    };
    let a = test.done("server", Request::ChatHook { hook });
    let n = a.number.unwrap();
    {
        let r = test.store.reader().unwrap();
        let conn = r.connection();
        let (text, kind, source): (String, String, String) = conn.query_row("SELECT text, kind, source FROM chat_message WHERE number = ?1", [n], |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?))).unwrap();
        assert_eq!((kind.as_str(), source.as_str()), ("sendmessage", "hook"));
        assert!(text.contains("@study-a"), "{text}");
        assert!(text.contains("@nobody") && text.contains("@designer-a") && text.contains("@T9999"), "{text}");
        assert!(text.contains("@java-a") && text.contains("@runtime-a"), "{text}");
        let rows: Vec<String> = conn.prepare("SELECT coalesce(user, role) FROM chat_mention WHERE message = ?1 ORDER BY number").unwrap().query_map([n], |x| x.get(0)).unwrap().map(Result::unwrap).collect();
        assert_eq!(rows, ["study-a"], "only the known member, not the recipient nor the unknown");
        // The mention of the recipient-sender itself makes no delivery; none to anyone here.
        let d: i64 = conn.query_row("SELECT count(*) FROM chat_delivery WHERE message = ?1", [n], |x| x.get(0)).unwrap();
        assert_eq!(d, 0);
    }
}

#[test]
fn a_mirror_is_not_a_message_of_chat() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let run_id = test.actor("study-a").run.unwrap();
    test.done("pm", Request::LinkRun { run: run_id, agent: "agent-1".into() });
    let hook = pm_api::ChatHook {
        at: Some(Test::now(&test)),
        tool_use_id: Some("toolu_29".into()),
        agent_id: Some("agent-1".into()),
        session_id: None,
        to: Some("pm".into()),
        message: "hello @pm @designer-a".into(),
    };
    let a = test.done("server", Request::ChatHook { hook });
    let key = a.more["key"].as_str().unwrap().to_owned();
    let n = a.number.unwrap();
    {
        let r = test.store.reader().unwrap();
        let conn = r.connection();
        let row: (String, String, Option<String>, Option<i64>, Option<i64>) = conn.query_row("SELECT kind, source, channel, root, entry FROM chat_message WHERE number = ?1", [n], |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?, x.get(3)?, x.get(4)?))).unwrap();
        assert_eq!(row.0, "sendmessage");
        assert_eq!(row.1, "hook");
        assert_eq!(row.2.as_deref(), Some("direct:chief:study-a"));
        assert_eq!((row.3, row.4), (None, None));
        // No delivery to the recipient (the harness delivered); a mention of another member makes one; of the recipient only a row.
        let to_chief: i64 = conn.query_row("SELECT count(*) FROM chat_delivery WHERE message = ?1 AND to_user = 'chief'", [n], |x| x.get(0)).unwrap();
        assert_eq!(to_chief, 0);
        let to_designer: i64 = conn.query_row("SELECT count(*) FROM chat_delivery WHERE message = ?1 AND to_user = 'designer-a' AND reason = 'mention'", [n], |x| x.get(0)).unwrap();
        assert_eq!(to_designer, 1);
    }
    // It is never edited, withdrawn or decided.
    let e = test.refused("study-a", Request::ChatEdit { edit: EditMessage { key: key.clone(), text: "x".into(), version: 1 } });
    assert_eq!(e.message, format!("{key} is not a chat message."));
    let e = test.refused("study-a", Request::ChatWithdraw { withdraw: WithdrawMessage { key: key.clone(), version: 1 } });
    assert_eq!(e.message, format!("{key} is not a chat message."));
    let e = test.refused("human", Request::ChatDecide { decide: DecideMessage { key: key.clone(), option: Some(0), words: None } });
    assert_eq!(e.message, format!("{key} is not a question."));
    // Move of a placed one, of a non-mirror, to an unknown channel.
    let e = test.refused("pm", Request::ChatMove { r#move: MoveMessage { key: key.clone(), channel: "issue:T0001".into() } });
    assert_eq!((e.error, e.message.clone()), (Code::BadTransition, format!("{key} is in #direct:chief:study-a: not unplaced.")));
    let root = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "a message"));
    let e = test.refused("pm", Request::ChatMove { r#move: MoveMessage { key: root["key"].as_str().unwrap().to_owned(), channel: "issue:T0001".into() } });
    assert_eq!(e.message, format!("{} is not a mirror.", root["key"].as_str().unwrap()));
    // Long text is cut at 16,000 with truncated = 1.
    let long = pm_api::ChatHook { at: Some(Test::now(&test)), tool_use_id: Some("toolu_long".into()), agent_id: Some("agent-1".into()), session_id: None, to: Some("pm".into()), message: "a".repeat(16001) };
    let l = test.done("server", Request::ChatHook { hook: long });
    {
        let r = test.store.reader().unwrap();
        let (len, trunc): (i64, i64) = r.connection().query_row("SELECT length(text), truncated FROM chat_message WHERE number = ?1", [l.number.unwrap()], |x| Ok((x.get(0)?, x.get(1)?))).unwrap();
        assert_eq!((len, trunc), (16000, 1));
    }
    // An unplaced row makes no delivery; moving it places it, makes the channel row with its fence and the delivery of another member.
    let hook = pm_api::ChatHook { at: Some(Test::now(&test)), tool_use_id: Some("toolu_unp".into()), agent_id: None, session_id: Some("uuuuuuuu".into()), to: Some("someone".into()), message: "for @designer-a".into() };
    let u = test.done("server", Request::ChatHook { hook });
    let uk = u.more["key"].as_str().unwrap().to_owned();
    let un = u.number.unwrap();
    {
        let r = test.store.reader().unwrap();
        let ch: Option<String> = r.connection().query_row("SELECT channel FROM chat_message WHERE number = ?1", [un], |x| x.get(0)).unwrap();
        assert!(ch.is_none());
        let d: i64 = r.connection().query_row("SELECT count(*) FROM chat_delivery WHERE message = ?1", [un], |x| x.get(0)).unwrap();
        assert_eq!(d, 0);
        let label: String = r.connection().query_row("SELECT to_label FROM chat_message WHERE number = ?1", [un], |x| x.get(0)).unwrap();
        assert_eq!(label, "someone");
    }
    test.done("pm", Request::ChatMove { r#move: MoveMessage { key: uk.clone(), channel: "issue:T0001".into() } });
    {
        let r = test.store.reader().unwrap();
        let conn = r.connection();
        let (ch, first): (String, i64) = conn.query_row("SELECT channel, (SELECT first_chat FROM chat_channel WHERE id = 'issue:T0001') FROM chat_message WHERE number = ?1", [un], |x| Ok((x.get(0)?, x.get(1)?))).unwrap();
        assert_eq!(ch, "issue:T0001");
        let _ = first;
        let d: i64 = conn.query_row("SELECT count(*) FROM chat_delivery WHERE message = ?1 AND to_user = 'designer-a' AND reason = 'mention'", [un], |x| x.get(0)).unwrap();
        assert_eq!(d, 1);
    }
}

#[test]
fn who_the_user_reaches() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    // Direct: the other participant only, the PM not told.
    let d = answer(&mut test, "human", post(None, Some("study-a"), None, "direct"));
    let dn = d["number"].as_i64().unwrap();
    {
        let r = test.store.reader().unwrap();
        let rows: Vec<(String, String)> = r.connection().prepare("SELECT to_user, reason FROM chat_delivery WHERE message = ?1 ORDER BY to_user").unwrap().query_map([dn], |x| Ok((x.get(0)?, x.get(1)?))).unwrap().map(Result::unwrap).collect();
        assert_eq!(rows, vec![("study-a".to_string(), "direct".to_string())]);
    }
    // Non-direct with a member mention: only the named member.
    let m = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "hi @study-a"));
    {
        let r = test.store.reader().unwrap();
        let rows: Vec<(String, String)> = r.connection().prepare("SELECT to_user, reason FROM chat_delivery WHERE message = ?1 ORDER BY to_user").unwrap().query_map([m["number"].as_i64().unwrap()], |x| Ok((x.get(0)?, x.get(1)?))).unwrap().map(Result::unwrap).collect();
        assert_eq!(rows, vec![("study-a".to_string(), "mention".to_string())]);
    }
    // Non-direct no mention: the PM, reason user, waiting for the digest.
    let u = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "plain words"));
    {
        let r = test.store.reader().unwrap();
        let rows: Vec<(String, String)> = r.connection().prepare("SELECT to_user, reason FROM chat_delivery WHERE message = ?1 ORDER BY to_user").unwrap().query_map([u["number"].as_i64().unwrap()], |x| Ok((x.get(0)?, x.get(1)?))).unwrap().map(Result::unwrap).collect();
        assert_eq!(rows, vec![("chief".to_string(), "user".to_string())]);
        let now = Test::now(&test);
        let groups = chat_api::outbox_answer(r.connection(), now, head(&test)).unwrap().groups;
        let g = groups.iter().find(|g| g.user.id == "chief").unwrap();
        assert_eq!(g.why_not.as_deref(), Some("digest"));
    }
    // A human reply to a member's root: reply to that member at once and user to the PM (digest).
    let root = answer(&mut test, "study-a", post(Some("issue:T0001"), None, None, "member root"));
    let rk = root["key"].as_str().unwrap().to_owned();
    let rep = answer(&mut test, "human", post(None, None, Some(&rk), "human reply"));
    {
        let r = test.store.reader().unwrap();
        let rows: Vec<(String, String)> = r.connection().prepare("SELECT to_user, reason FROM chat_delivery WHERE message = ?1 ORDER BY to_user").unwrap().query_map([rep["number"].as_i64().unwrap()], |x| Ok((x.get(0)?, x.get(1)?))).unwrap().map(Result::unwrap).collect();
        assert_eq!(rows, vec![("chief".to_string(), "user".to_string()), ("study-a".to_string(), "reply".to_string())]);
    }
    // A human reply answering the PM's own root: user at once, no reply row.
    let pm_root = answer(&mut test, "pm", post(Some("issue:T0001"), None, None, "PM root"));
    let pk = pm_root["key"].as_str().unwrap().to_owned();
    let ans = answer(&mut test, "human", post(None, None, Some(&pk), "answering PM"));
    {
        let r = test.store.reader().unwrap();
        let rows: Vec<(String, String)> = r.connection().prepare("SELECT to_user, reason FROM chat_delivery WHERE message = ?1 ORDER BY to_user").unwrap().query_map([ans["number"].as_i64().unwrap()], |x| Ok((x.get(0)?, x.get(1)?))).unwrap().map(Result::unwrap).collect();
        assert_eq!(rows, vec![("chief".to_string(), "user".to_string())]);
        let now = Test::now(&test);
        let groups = chat_api::outbox_answer(r.connection(), now, head(&test)).unwrap().groups;
        // A fresh test would have digest; here ready is checked in outbox test.
        let _ = groups;
    }
    // A role mention makes no delivery (the PM reads the wake line).
    let role = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "for @java-engineer"));
    {
        let r = test.store.reader().unwrap();
        let n: i64 = r.connection().query_row("SELECT count(*) FROM chat_delivery WHERE message = ?1", [role["number"].as_i64().unwrap()], |x| x.get(0)).unwrap();
        assert_eq!(n, 0);
    }
    // Never a delivery to the human.
    {
        let r = test.store.reader().unwrap();
        let n: i64 = r.connection().query_row("SELECT count(*) FROM chat_delivery WHERE to_user = 'human'", [], |x| x.get(0)).unwrap();
        assert_eq!(n, 0);
    }
}

#[test]
fn who_an_agent_reaches() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    // A mention of another member: delivery mention.
    let a = answer(&mut test, "study-a", post(Some("issue:T0001"), None, None, "hi @designer-a"));
    {
        let r = test.store.reader().unwrap();
        let rows: Vec<(String, String)> = r.connection().prepare("SELECT to_user, reason FROM chat_delivery WHERE message = ?1 ORDER BY to_user").unwrap().query_map([a["number"].as_i64().unwrap()], |x| Ok((x.get(0)?, x.get(1)?))).unwrap().map(Result::unwrap).collect();
        assert_eq!(rows, vec![("designer-a".to_string(), "mention".to_string())]);
    }
    // A plain message: nobody (not in the PM's inbox either).
    let p = answer(&mut test, "study-a", post(Some("issue:T0001"), None, None, "plain note"));
    {
        let r = test.store.reader().unwrap();
        let n: i64 = r.connection().query_row("SELECT count(*) FROM chat_delivery WHERE message = ?1", [p["number"].as_i64().unwrap()], |x| x.get(0)).unwrap();
        assert_eq!(n, 0);
        let now = Test::now(&test);
        let inbox = chat_api::inbox_answer(r.connection(), "chief", true, now, head(&test)).unwrap();
        assert!(!inbox.messages.iter().any(|m| m.number == Some(p["number"].as_i64().unwrap())));
    }
    // In a channel where the PM is owed a delivery, another's plain message still stays out of its inbox and unread (16.5).
    let user_word = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "for the PM"));
    let plain_again = answer(&mut test, "study-a", post(Some("issue:T0001"), None, None, "another plain"));
    {
        let r = test.store.reader().unwrap();
        let now = Test::now(&test);
        let inbox = chat_api::inbox_answer(r.connection(), "chief", true, now, head(&test)).unwrap();
        let numbers: Vec<i64> = inbox.messages.iter().filter_map(|m| m.number).collect();
        assert!(numbers.contains(&user_word["number"].as_i64().unwrap()), "{numbers:?}");
        assert!(!numbers.contains(&plain_again["number"].as_i64().unwrap()), "plain member message in PM inbox: {numbers:?}");
        assert!(!numbers.contains(&p["number"].as_i64().unwrap()), "{numbers:?}");
        let unread = chat_api::unread_answer(r.connection(), "chief", now, head(&test)).unwrap();
        assert_eq!(unread.total, 1, "{unread:?}");
        assert_eq!(pm_core::chat::unread_total(r.connection(), "chief", now).unwrap(), 1);
    }
    // A reply in a non-direct thread goes to the root's author (the PM).
    let root = answer(&mut test, "pm", post(Some("issue:T0001"), None, None, "pm root"));
    let rk = root["key"].as_str().unwrap().to_owned();
    let rep = answer(&mut test, "study-a", post(None, None, Some(&rk), "replying"));
    {
        let r = test.store.reader().unwrap();
        let d: i64 = r.connection().query_row("SELECT count(*) FROM chat_delivery WHERE message = ?1 AND to_user = 'chief' AND reason = 'reply'", [rep["number"].as_i64().unwrap()], |x| x.get(0)).unwrap();
        assert_eq!(d, 1);
        // The owed reply is in the PM's inbox and unread.
        let now = Test::now(&test);
        let inbox = chat_api::inbox_answer(r.connection(), "chief", true, now, head(&test)).unwrap();
        assert!(inbox.messages.iter().any(|m| m.number == rep["number"].as_i64()), "owed reply missing: {inbox:?}");
        // The PM's own top-level root moved its cursor past the human word; the owed reply is unread.
        assert_eq!(chat_api::unread_answer(r.connection(), "chief", now, head(&test)).unwrap().total, 1);
    }
    // The PM is delivered only when named, in a direct, or asked.
    let named = answer(&mut test, "study-a", post(Some("issue:T0001"), None, None, "hey @pm"));
    {
        let r = test.store.reader().unwrap();
        let d: i64 = r.connection().query_row("SELECT count(*) FROM chat_delivery WHERE message = ?1 AND to_user = 'chief' AND reason = 'mention'", [named["number"].as_i64().unwrap()], |x| x.get(0)).unwrap();
        assert_eq!(d, 1);
    }
    let dir = answer(&mut test, "study-a", post(None, Some("pm"), None, "in the direct"));
    {
        let r = test.store.reader().unwrap();
        let d: i64 = r.connection().query_row("SELECT count(*) FROM chat_delivery WHERE message = ?1 AND to_user = 'chief' AND reason = 'direct'", [dir["number"].as_i64().unwrap()], |x| x.get(0)).unwrap();
        assert_eq!(d, 1);
    }
    let ask = answer(&mut test, "study-a", post_ask("issue:T0001", "pm may I?"));
    {
        let r = test.store.reader().unwrap();
        let d: i64 = r.connection().query_row("SELECT count(*) FROM chat_delivery WHERE message = ?1 AND to_user = 'chief' AND reason = 'ask'", [ask["number"].as_i64().unwrap()], |x| x.get(0)).unwrap();
        assert_eq!(d, 1);
    }
    test.done("pm", Request::ChatGive { give: GiveMention { key: ask["key"].as_str().unwrap().to_owned(), to: "user".into() } });
    // A decision answers the asker (member or PM).
    let dec = answer(&mut test, "human", Request::ChatDecide { decide: DecideMessage { key: ask["key"].as_str().unwrap().to_owned(), option: Some(0), words: None } });
    {
        let r = test.store.reader().unwrap();
        let d: i64 = r.connection().query_row("SELECT count(*) FROM chat_delivery WHERE message = ?1 AND to_user = 'study-a' AND reason = 'answer'", [dec["number"].as_i64().unwrap()], |x| x.get(0)).unwrap();
        assert_eq!(d, 1);
    }
}

#[test]
fn pm_skips_entries_in_a_channel_owed_a_delivery() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    // The human's word in issue:T0001 owes the PM a delivery; the channel is non-direct.
    let word = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "word for the PM"));
    let wk = word["key"].as_str().unwrap().to_owned();
    // Comment entries in the same channel are mirrors of the item's entries, not owed to the PM (16.5).
    test.done("study-a", Request::Comment { item: "T0001".into(), text: "member comment in an owed channel".into() });
    test.done("human", Request::Comment { item: "T0001".into(), text: "human comment in an owed channel".into() });
    let r = test.store.reader().unwrap();
    let entries: i64 = r.connection().query_row("SELECT count(*) FROM entry WHERE item = 'T0001' AND kind = 'comment'", [], |x| x.get(0)).unwrap();
    assert_eq!(entries, 2, "the two comment entries were written");
    let now = Test::now(&test);
    let inbox = chat_api::inbox_answer(r.connection(), "chief", true, now, head(&test)).unwrap();
    let keys: Vec<&str> = inbox.messages.iter().map(|m| m.key.as_str()).collect();
    assert!(keys.contains(&wk.as_str()), "the delivered word is missing: {keys:?}");
    assert!(inbox.messages.iter().all(|m| m.entry.is_none()), "an entry mirror entered the PM inbox: {keys:?}");
    assert!(!inbox.messages.iter().any(|m| m.text.contains("in an owed channel")), "comment text in the PM inbox: {keys:?}");
    let unread = chat_api::unread_answer(r.connection(), "chief", now, head(&test)).unwrap();
    assert_eq!(unread.total, 1, "{unread:?}");
    assert!(unread.channels.iter().any(|c| c.id == "issue:T0001" && c.unread == 1), "{unread:?}");
    assert_eq!(pm_core::chat::unread_total(r.connection(), "chief", now).unwrap(), 1);
    let (total, brief, count, _) = chat_api::brief_chat(r.connection(), "chief", now).unwrap();
    assert_eq!((total, count), (1, 1));
    let brief_keys: Vec<&str> = brief.iter().map(|m| m.key.as_str()).collect();
    assert_eq!(brief_keys, vec![wk.as_str()], "entries in the PM brief: {brief_keys:?}");
}

#[test]
fn an_ask_and_a_decision() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    // 8 options accepted, 9 refused; an empty option refused; recommend trimmed, empty recommend none; unknown field refused.
    let many: Vec<String> = (0..8).map(|i| format!("o{i}")).collect();
    let body = |opts: Vec<String>, rec: Option<&str>| Request::ChatMessage {
        post: PostMessage { channel: Some("issue:T0001".into()), to: None, thread: None, text: "pick".into(), ask: Some(ChatAsk { options: Some(opts), recommend: rec.map(str::to_owned) }) },
    };
    let a = answer(&mut test, "human", body(many.clone(), Some("  ")));
    assert_eq!(a["number"].is_i64(), true);
    let e = test.refused("human", body((0..9).map(|i| format!("o{i}")).collect(), None));
    assert_eq!((e.error, e.message.as_str()), (Code::BadRequest, "At most 8 options."));
    let e = test.refused("human", body(vec!["ok".into(), "  ".into()], None));
    assert_eq!(e.message, "An option is a text.");
    assert!(serde_json::from_str::<PostMessage>(r#"{"channel":"issue:T0001","text":"x","ask":{"for":"user"}}"#).is_err());
    {
        let r = test.store.reader().unwrap();
        let (asks, passed): (String, Option<i64>) = r.connection().query_row("SELECT asks, passed_on FROM chat_message WHERE number = ?1", [a["number"].as_i64().unwrap()], |x| Ok((x.get(0)?, x.get(1)?))).unwrap();
        assert!(asks.contains("\"options\":[\"o0\""), "{asks}");
        assert!(!asks.contains("recommend"), "an empty recommend is none: {asks}");
        assert!(passed.is_some(), "the human asks at once");
    }
    // An ask in a reply is allowed.
    let root = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "root"));
    let rk = root["key"].as_str().unwrap().to_owned();
    let rask = Request::ChatMessage { post: PostMessage { channel: None, to: None, thread: Some(rk.clone()), text: "in thread".into(), ask: Some(ChatAsk { options: Some(vec!["yes".into()]), recommend: Some("yes".into()) }) } };
    let ra = answer(&mut test, "human", rask);
    assert!(ra["key"].is_string());
    // A non-PM member's ask: passed_on null, delivery ask to the PM, wake line.
    let ask = answer(&mut test, "study-a", post_ask("issue:T0001", "may I?"));
    let ak = ask["key"].as_str().unwrap().to_owned();
    let an = ask["number"].as_i64().unwrap();
    assert!(test.wake_lines("CHAT").iter().any(|l| l.contains(&format!("CHAT #{ak} asks the user: pm chat give {ak} user"))));
    {
        let r = test.store.reader().unwrap();
        let passed: Option<i64> = r.connection().query_row("SELECT passed_on FROM chat_message WHERE number = ?1", [an], |x| x.get(0)).unwrap();
        assert!(passed.is_none());
        let d: i64 = r.connection().query_row("SELECT count(*) FROM chat_delivery WHERE message = ?1 AND to_user = 'chief' AND reason = 'ask'", [an], |x| x.get(0)).unwrap();
        assert_eq!(d, 1);
    }
    // Decide refusals.
    let e = test.refused("pm", Request::ChatDecide { decide: DecideMessage { key: ak.clone(), option: Some(0), words: None } });
    assert_eq!((e.error, e.message.as_str()), (Code::NotAllowed, "Only the user answers a question to him."));
    let e = test.refused("human", Request::ChatDecide { decide: DecideMessage { key: ak.clone(), option: Some(0), words: None } });
    assert_eq!((e.error, e.message.as_str()), (Code::NotAllowed, format!("{ak} waits for the PM: only the PM passes it to the user.").as_str()));
    let e = test.refused("human", Request::ChatDecide { decide: DecideMessage { key: "m1".into(), option: Some(0), words: None } });
    assert_eq!(e.message, "m1 is not a question.");
    // Passed on, out of range / no options / neither.
    test.done("pm", Request::ChatGive { give: GiveMention { key: ak.clone(), to: "user".into() } });
    let e = test.refused("human", Request::ChatDecide { decide: DecideMessage { key: ak.clone(), option: Some(2), words: None } });
    assert_eq!((e.error, e.message.as_str()), (Code::BadRequest, format!("{ak} has 2 options: give 0 to 1, or words.").as_str()));
    let e = test.refused("human", Request::ChatDecide { decide: DecideMessage { key: ak.clone(), option: None, words: Some("  ".into()) } });
    assert_eq!(e.message, "Choose an option or write an answer.");
    let no_opts = answer(&mut test, "pm", Request::ChatMessage { post: PostMessage { channel: Some("issue:T0001".into()), to: None, thread: None, text: "no opts?".into(), ask: Some(ChatAsk { options: None, recommend: None }) } });
    let e = test.refused("human", Request::ChatDecide { decide: DecideMessage { key: no_opts["key"].as_str().unwrap().to_owned(), option: Some(0), words: None } });
    assert_eq!(e.message, format!("{} has no options: write an answer.", no_opts["key"].as_str().unwrap()));
    // Decide with an option: decision row, answer delivery to the asker, ask answered.
    let before = test.item("T0001", &[]);
    let d = answer(&mut test, "human", Request::ChatDecide { decide: DecideMessage { key: ak.clone(), option: Some(0), words: None } });
    let dk = d["key"].as_str().unwrap().to_owned();
    {
        let r = test.store.reader().unwrap();
        let conn = r.connection();
        let row: (String, String, String, i64, i64, i64) = conn.query_row("SELECT kind, user, source, answers, option, told FROM chat_message WHERE number = ?1", [d["number"].as_i64().unwrap()], |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?, x.get(3)?, x.get(4)?, x.get(5)?))).unwrap();
        assert_eq!(row, ("decision".into(), "human".into(), "chat".into(), an, 0, 1));
        let text: String = conn.query_row("SELECT text FROM chat_message WHERE number = ?1", [d["number"].as_i64().unwrap()], |x| x.get(0)).unwrap();
        assert_eq!(text, "yes");
        let dd: i64 = conn.query_row("SELECT count(*) FROM chat_delivery WHERE message = ?1 AND to_user = 'study-a' AND reason = 'answer'", [d["number"].as_i64().unwrap()], |x| x.get(0)).unwrap();
        assert_eq!(dd, 1);
        let st: (String, Option<i64>) = conn.query_row("SELECT state, seen_at FROM chat_delivery WHERE message = ?1 AND to_user = 'chief' AND reason = 'ask'", [an], |x| Ok((x.get(0)?, x.get(1)?))).unwrap();
        assert_eq!((st.0.as_str(), st.1.is_some()), ("seen", true));
    }
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        let msgs = chat_api::messages_answer(r.connection(), "human", "issue:T0001", None, None, None, None, 50, now, head(&test)).unwrap();
        let ask_view = msgs.messages.iter().find(|m| m.key == ak).unwrap().ask.clone().unwrap();
        assert_eq!((ask_view.state.as_str(), ask_view.answer.as_deref(), ask_view.chosen, ask_view.chosen_text.as_deref()), ("answered", Some(dk.as_str()), Some(0), Some("yes")));
    }
    let e = test.refused("human", Request::ChatDecide { decide: DecideMessage { key: ak.clone(), option: Some(1), words: None } });
    assert_eq!((e.error, e.message.clone()), (Code::BadTransition, format!("{ak} is answered: {dk}.")));
    // No field of the item changed.
    let after = test.item("T0001", &[]);
    assert_eq!(before["state"], after["state"]);
    assert_eq!(before["priority"], after["priority"]);
    // An ask of the human decided by the human makes no answer delivery to anyone but fills words.
    let own = answer(&mut test, "human", post_ask("issue:T0001", "mine?"));
    let od = answer(&mut test, "human", Request::ChatDecide { decide: DecideMessage { key: own["key"].as_str().unwrap().to_owned(), option: None, words: Some("my words".into()) } });
    {
        let r = test.store.reader().unwrap();
        let n: i64 = r.connection().query_row("SELECT count(*) FROM chat_delivery WHERE message = ?1", [od["number"].as_i64().unwrap()], |x| x.get(0)).unwrap();
        assert_eq!(n, 0);
        let (text, opt): (String, Option<i64>) = r.connection().query_row("SELECT text, option FROM chat_message WHERE number = ?1", [od["number"].as_i64().unwrap()], |x| Ok((x.get(0)?, x.get(1)?))).unwrap();
        assert_eq!((text.as_str(), opt), ("my words", None));
    }
}


#[test]
fn an_ask_waits_for_the_pm() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    // A role mention waiting: line and give; the line goes.
    let role = answer(&mut test, "study-a", post(Some("issue:T0001"), None, None, "need @java-engineer"));
    let rk = role["key"].as_str().unwrap().to_owned();
    assert!(test.wake_lines("CHAT").iter().any(|l| l.contains(&format!("CHAT #{rk} names a Java 工程师: pm chat give {rk} <member>"))));
    test.done("pm", Request::ChatGive { give: GiveMention { key: rk.clone(), to: "java-a".into() } });
    assert!(!test.wake_lines("CHAT").iter().any(|l| l.contains(&format!("names a Java 工程师"))));
    // An @user waiting: line and give.
    let user = answer(&mut test, "study-a", post(Some("issue:T0001"), None, None, "for @user"));
    let uk = user["key"].as_str().unwrap().to_owned();
    assert!(test.wake_lines("CHAT").iter().any(|l| l.contains(&format!("CHAT #{uk} names the user: pm chat give {uk} user"))));
    test.done("pm", Request::ChatGive { give: GiveMention { key: uk.clone(), to: "user".into() } });
    assert!(!test.wake_lines("CHAT").iter().any(|l| l.contains(&format!("names the user: pm chat give {uk}"))));
    // An ask waiting: line; give clears; a second ask withdrawn clears; a third answered clears.
    let ask = answer(&mut test, "study-a", post_ask("issue:T0001", "may I?"));
    let ak = ask["key"].as_str().unwrap().to_owned();
    assert!(test.wake_lines("CHAT").iter().any(|l| l.contains(&format!("CHAT #{ak} asks the user: pm chat give {ak} user"))));
    test.done("pm", Request::ChatGive { give: GiveMention { key: ak.clone(), to: "user".into() } });
    assert!(!test.wake_lines("CHAT").iter().any(|l| l.contains(&format!("CHAT #{ak} asks the user"))));
    let ask2 = answer(&mut test, "study-a", post_ask("issue:T0001", "withdraw me?"));
    let a2 = ask2["key"].as_str().unwrap().to_owned();
    assert!(test.wake_lines("CHAT").iter().any(|l| l.contains(&format!("CHAT #{a2} asks the user"))));
    test.done("study-a", Request::ChatWithdraw { withdraw: WithdrawMessage { key: a2.clone(), version: 1 } });
    assert!(!test.wake_lines("CHAT").iter().any(|l| l.contains(&format!("CHAT #{a2} asks the user"))));
    let ask3 = answer(&mut test, "study-a", post_ask("issue:T0001", "answer me?"));
    let a3 = ask3["key"].as_str().unwrap().to_owned();
    assert!(test.wake_lines("CHAT").iter().any(|l| l.contains(&format!("CHAT #{a3} asks the user"))));
    test.done("pm", Request::ChatGive { give: GiveMention { key: a3.clone(), to: "user".into() } });
    test.done("human", Request::ChatDecide { decide: DecideMessage { key: a3.clone(), option: Some(0), words: None } });
    assert!(!test.wake_lines("CHAT").iter().any(|l| l.contains(&format!("CHAT #{a3} asks the user"))));
}

#[test]
fn the_user_word_in_wake() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let m = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "please fix"));
    assert_eq!(test.wake_lines("CHAT").into_iter().filter(|l| l.contains("from the user")).collect::<Vec<_>>(), ["CHAT 1 from the user in #T0001: please fix; pm chat show issue:T0001"]);
    // Reading does not clear the line.
    test.done("pm", read_channel("issue:T0001"));
    assert!(test.wake_lines("CHAT").iter().any(|l| l.contains("from the user")));
    // A PM message in the channel clears it.
    test.later(1);
    test.done("pm", post(Some("issue:T0001"), None, None, "heard"));
    assert!(!test.wake_lines("CHAT").iter().any(|l| l.contains("from the user")));
    // A PM change at the item clears it.
    test.later(1);
    answer(&mut test, "human", post(Some("issue:T0001"), None, None, "second"));
    assert!(test.wake_lines("CHAT").iter().any(|l| l.contains("second")));
    test.later(1);
    test.done("pm", set("T0001", json!({ "priority": "high", "version": 2 })));
    assert!(!test.wake_lines("CHAT").iter().any(|l| l.contains("from the user")));
    // A PM change at another item whose answer quotes it (told_from) clears it.
    let other = test.add_issue(json!({ "title": "Other" }));
    test.later(1);
    let third = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "third word"));
    let third_key = third["key"].as_str().unwrap().to_owned();
    assert!(test.wake_lines("CHAT").iter().any(|l| l.contains("third word")));
    test.later(1);
    let mut s: SetFields = from(json!({ "priority": "medium", "version": 2 }));
    s.told_from = Some(third_key);
    test.done("pm", Request::SetFields { item: other, set: s });
    assert!(!test.wake_lines("CHAT").iter().any(|l| l.contains("from the user")), "{:?}", test.wake_lines("CHAT"));
    // A direct message makes no user-word line.
    let _ = m;
    answer(&mut test, "human", post(None, Some("pm"), None, "in private"));
    assert!(!test.wake_lines("CHAT").iter().any(|l| l.contains("from the user")));
}

#[test]
fn the_outbox_and_its_delivery() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let d = answer(&mut test, "human", post(None, Some("study-a"), None, "direct one"));
    let k = d["key"].as_str().unwrap().to_owned();
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        let g = chat_api::outbox_answer(r.connection(), now, head(&test)).unwrap().groups.into_iter().find(|g| g.user.id == "study-a").unwrap();
        assert!(g.ready);
        assert_eq!((g.count, g.messages.len()), (1, 1));
    }
    // A how in the body of claim, failed, retry or drop is ignored: only sent records the way of delivery (16.5, 16.10).
    let claim = answer(&mut test, "pm", Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: Some("study-a".into()), keys: None, how: Some(How::Wake), why: None } });
    assert_eq!(claim["claimed"], json!([k]));
    {
        let r = test.store.reader().unwrap();
        let row: (String, Option<String>) = r.connection().query_row("SELECT state, how FROM chat_delivery WHERE message = (SELECT number FROM chat_message WHERE text = 'direct one') AND to_user = 'study-a'", [], |x| Ok((x.get(0)?, x.get(1)?))).unwrap();
        assert_eq!((row.0.as_str(), row.1.as_deref()), ("claimed", None), "claim recorded how");
    }
    let e = test.refused("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: Some("study-a".into()), keys: None, how: None, why: None } });
    assert_eq!((e.error, e.message.as_str()), (Code::BadTransition, "No pending delivery for study-a."));
    let e = test.refused("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: None, keys: None, how: None, why: None } });
    assert_eq!((e.error, e.message.as_str()), (Code::BadRequest, "Claim needs a user."));
    let e = test.refused("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: Some("  ".into()), keys: None, how: None, why: None } });
    assert_eq!((e.error, e.message.as_str()), (Code::BadRequest, "Claim needs a user."));
    let e = test.refused("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "sent".into(), user: None, keys: Some(vec![k.clone()]), how: None, why: None } });
    assert_eq!(e.message, "Give how: session, wake or manual.");
    let e = test.refused("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "failed".into(), user: None, keys: Some(vec![k.clone()]), how: None, why: Some(" ".into()) } });
    assert_eq!(e.message, "The reason is empty.");
    test.done("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "failed".into(), user: None, keys: Some(vec![k.clone()]), how: Some(How::Wake), why: Some("no answer".into()) } });
    {
        let r = test.store.reader().unwrap();
        let row: (String, i64, Option<String>, Option<String>) = r.connection().query_row("SELECT state, tries, why, how FROM chat_delivery WHERE message = (SELECT number FROM chat_message WHERE text = 'direct one') AND to_user = 'study-a'", [], |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?, x.get(3)?))).unwrap();
        assert_eq!((row.0.as_str(), row.1, row.2.as_deref(), row.3.as_deref()), ("failed", 1, Some("no answer"), None), "failed recorded how");
    }
    test.done("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "retry".into(), user: None, keys: Some(vec![k.clone()]), how: Some(How::Manual), why: None } });
    {
        let r = test.store.reader().unwrap();
        let row: (String, Option<String>, Option<String>) = r.connection().query_row("SELECT state, how, why FROM chat_delivery WHERE message = (SELECT number FROM chat_message WHERE text = 'direct one') AND to_user = 'study-a'", [], |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?))).unwrap();
        assert_eq!((row.0.as_str(), row.1.as_deref(), row.2.as_deref()), ("pending", None, None), "retry recorded how or kept why");
    }
    let e = test.refused("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "drop".into(), user: None, keys: Some(vec![k.clone()]), how: Some(How::Manual), why: Some("".into()) } });
    assert_eq!(e.message, "The reason is empty.");
    test.done("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "drop".into(), user: None, keys: Some(vec![k.clone()]), how: Some(How::Manual), why: Some("not needed".into()) } });
    {
        let r = test.store.reader().unwrap();
        let row: (String, Option<String>, Option<String>) = r.connection().query_row("SELECT state, how, why FROM chat_delivery WHERE message = (SELECT number FROM chat_message WHERE text = 'direct one') AND to_user = 'study-a'", [], |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?))).unwrap();
        assert_eq!((row.0.as_str(), row.1.as_deref(), row.2.as_deref()), ("dropped", None, Some("not needed")), "drop recorded how");
    }
    // Refusals of the states: retry of a dropped one is not failed, sent/failed of it are not claimed.
    let e = test.refused("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "retry".into(), user: None, keys: Some(vec![k.clone()]), how: None, why: None } });
    assert_eq!((e.error, e.message.clone()), (Code::BadTransition, format!("{k} is not failed.")));
    let e = test.refused("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "sent".into(), user: None, keys: Some(vec![k.clone()]), how: Some(How::Wake), why: None } });
    assert_eq!((e.error, e.message.clone()), (Code::BadTransition, format!("{k} is not claimed.")));
    let e = test.refused("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "failed".into(), user: None, keys: Some(vec![k.clone()]), how: None, why: Some("x".into()) } });
    assert_eq!((e.error, e.message.clone()), (Code::BadTransition, format!("{k} is not claimed.")));
    // A claim older than 300 s is free again; a sent on it is refused; claim again and send with a way.
    let d2 = answer(&mut test, "human", post(None, Some("study-a"), None, "direct two"));
    let k2 = d2["key"].as_str().unwrap().to_owned();
    test.done("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: Some("study-a".into()), keys: None, how: None, why: None } });
    test.later(301);
    let e = test.refused("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "sent".into(), user: None, keys: Some(vec![k2.clone()]), how: Some(How::Wake), why: None } });
    assert_eq!((e.error, e.message.clone()), (Code::BadTransition, format!("The claim of {k2} expired: claim again.")));
    test.done("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: Some("study-a".into()), keys: None, how: None, why: None } });
    test.done("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "sent".into(), user: None, keys: Some(vec![k2.clone()]), how: Some(How::Manual), why: None } });
    {
        let r = test.store.reader().unwrap();
        let row: (String, Option<String>, i64) = r.connection().query_row("SELECT state, how, tries FROM chat_delivery WHERE message = (SELECT number FROM chat_message WHERE text = 'direct two')", [], |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?))).unwrap();
        assert_eq!((row.0.as_str(), row.1.as_deref(), row.2), ("sent", Some("manual"), 1));
    }
    // A sent or seen delivery cannot be dropped.
    let e = test.refused("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "drop".into(), user: None, keys: Some(vec![k2.clone()]), how: None, why: Some("x".into()) } });
    assert_eq!((e.error, e.message.clone()), (Code::BadTransition, format!("{k2} was already sent.")));
    let channel = d2["channel"].as_str().unwrap().to_owned();
    test.done("study-a", read_channel(&channel));
    {
        let r = test.store.reader().unwrap();
        let state: String = r.connection().query_row("SELECT state FROM chat_delivery WHERE message = (SELECT number FROM chat_message WHERE text = 'direct two')", [], |x| x.get(0)).unwrap();
        assert_eq!(state, "seen");
    }
    let e = test.refused("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "drop".into(), user: None, keys: Some(vec![k2.clone()]), how: None, why: Some("x".into()) } });
    assert_eq!((e.error, e.message.clone()), (Code::BadTransition, format!("{k2} was already sent.")));
    // Group: at most 20 messages and 10,000 characters; the rest stay pending.
    let mut t2 = Test::with_issue();
    t2.done("pm", dispatch_to("T0001-1", "study-a"));
    for i in 0..21 {
        t2.done("human", post(None, Some("study-a"), None, &format!("m{i}")));
    }
    let now = Test::now(&t2);
    {
        let r = t2.store.reader().unwrap();
        let g = chat_api::outbox_answer(r.connection(), now, head(&t2)).unwrap().groups.into_iter().find(|g| g.user.id == "study-a").unwrap();
        assert_eq!((g.count, g.messages.len()), (21, 20));
    }
    let mut t3 = Test::with_issue();
    t3.done("pm", dispatch_to("T0001-1", "study-a"));
    for _ in 0..3 {
        t3.done("human", post(None, Some("study-a"), None, &"x".repeat(4000)));
    }
    let now = Test::now(&t3);
    {
        let r = t3.store.reader().unwrap();
        let g = chat_api::outbox_answer(r.connection(), now, head(&t3)).unwrap().groups.into_iter().find(|g| g.user.id == "study-a").unwrap();
        assert_eq!((g.count, g.messages.len()), (3, 2));
    }
}

#[test]
fn retire_and_deliveries() {
    let mut test = Test::with_issue();
    for i in 0..3 {
        answer(&mut test, "human", post(Some("issue:T0001"), None, None, &format!("hi @check-a {i}")));
    }
    let claim = answer(&mut test, "pm", Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: Some("check-a".into()), keys: None, how: None, why: None } });
    let keys: Vec<String> = claim["claimed"].as_array().unwrap().iter().map(|k| k.as_str().unwrap().to_owned()).collect();
    assert_eq!(keys.len(), 3);
    test.done("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "sent".into(), user: None, keys: Some(vec![keys[0].clone()]), how: Some(How::Manual), why: None } });
    answer(&mut test, "human", post(Some("issue:T0001"), None, None, "hi @check-a pending"));
    test.done("pm", Request::RetirePerson { person: "check-a".into(), version: None, why: "left".into() });
    {
        let r = test.store.reader().unwrap();
        let conn = r.connection();
        let rows: Vec<(String, String, Option<String>)> = conn
            .prepare("SELECT state, reason, why FROM chat_delivery WHERE to_user = 'check-a' ORDER BY number")
            .unwrap()
            .query_map([], |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0].0, "sent", "a sent delivery stays sent");
        for row in &rows[1..] {
            assert_eq!((row.0.as_str(), row.2.as_deref()), ("failed", Some("check-a has left")), "{row:?}");
        }
        let verb: String = conn.query_row("SELECT verb FROM change ORDER BY seq DESC LIMIT 1", [], |x| x.get(0)).unwrap();
        assert_eq!(verb, "retire_person");
    }
    let before = (test.tables(), test.last_change());
    let e = test.refused("pm", Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: Some("check-a".into()), keys: None, how: None, why: None } });
    assert_eq!((e.error, e.message.as_str()), (Code::UserRetired, "check-a is retired."));
    assert_eq!((test.tables(), test.last_change()), before);
}

#[test]
fn the_permissions_of_chat() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let hd = answer(&mut test, "human", post(None, Some("designer-a"), None, "human to designer"));
    let hdc = hd["channel"].as_str().unwrap().to_owned();
    let hd_key = hd["key"].as_str().unwrap().to_owned();
    // A member reads non-direct channels and its own direct; not another's direct, also by a key (the one read check).
    test.done("study-a", read_channel("issue:T0001"));
    let e = test.refused("study-a", read_channel(&hdc));
    assert_eq!((e.error, e.message.as_str()), (Code::NotAllowed, format!("#{hdc} is between designer-a and human.").as_str()));
    let e = test.refused("study-a", Request::ChatRead { read: ReadChat { keys: Some(vec![hd_key]), ..Default::default() } });
    assert_eq!((e.error, e.message.as_str()), (Code::NotAllowed, format!("#{hdc} is between designer-a and human.").as_str()));
    // The human reads every direct.
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        assert!(chat_api::channel_answer(r.connection(), "human", &hdc, now, head(&test)).is_ok());
    }
    // Admin actions of a member.
    for (req, verb) in [
        (Request::ChatSettings { settings: ChatSettings { channel: "issue:T0001".into(), thread_only: Some(Some(true)), slow_seconds: None } }, "chat_settings"),
        (Request::ChatMove { r#move: MoveMessage { key: "m1".into(), channel: "issue:T0001".into() } }, "chat_move"),
        (Request::ChatGive { give: GiveMention { key: "m1".into(), to: "user".into() } }, "chat_give"),
        (Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: Some("study-a".into()), keys: None, how: None, why: None } }, "chat_delivery"),
        (Request::ChatRead { read: ReadChat { channel: Some(hdc.clone()), ..Default::default() } }, "chat_read"),
    ] {
        let e = test.refused("study-a", req);
        assert_eq!(e.error, Code::NotAllowed, "{verb}: {}", e.message);
        if verb != "chat_read" {
            assert_eq!(e.message, format!("study-a (task-investigator) may not do \"{verb}\": the PM does."));
        }
    }
    let e = test.refused("study-a", Request::ChatDecide { decide: DecideMessage { key: "m1".into(), option: Some(0), words: None } });
    assert_eq!(e.message, "Only the user answers a question to him.");
    // Human may set settings; not move.
    test.done("human", Request::ChatSettings { settings: ChatSettings { channel: "issue:T0001".into(), thread_only: Some(Some(false)), slow_seconds: None } });
    let e = test.refused("human", Request::ChatMove { r#move: MoveMessage { key: "m1".into(), channel: "issue:T0001".into() } });
    assert_eq!((e.error, e.message.as_str()), (Code::NotAllowed, "human may not do \"chat_move\": the PM does."));
    // The conductor: delivery acts only; cannot post or read. The system set has no Comment; the refusal is exact.
    let e = test.refused("conductor", post(Some("issue:T0001"), None, None, "as conductor"));
    assert_eq!((e.error, e.message.as_str()), (Code::NotAllowed, "conductor may not comment: ask the PM."));
    let e = test.refused("conductor", read_channel("issue:T0001"));
    assert_eq!((e.error, e.message.as_str()), (Code::NotAllowed, "conductor may not do \"chat_read\": the PM does."));
    let e = test.refused("conductor", Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: Some("study-a".into()), keys: None, how: None, why: None } });
    assert_eq!((e.error, e.message.as_str()), (Code::BadTransition, "No pending delivery for study-a."));
    // Server writes hooks only, not messages or deliveries.
    let e = test.refused("server", post(Some("issue:T0001"), None, None, "as server"));
    assert_eq!((e.error, e.message.as_str()), (Code::NotAllowed, "server may not comment: ask the PM."));
    let e = test.refused("server", Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: Some("study-a".into()), keys: None, how: None, why: None } });
    assert_eq!((e.error, e.message.as_str()), (Code::NotAllowed, "server may not do \"chat_delivery\": the PM does."));
    let hook = pm_api::ChatHook { at: Some(Test::now(&test)), tool_use_id: None, agent_id: None, session_id: None, to: None, message: "x".into() };
    let _ = test.done("server", Request::ChatHook { hook });
    // The pool is a real system user and does nothing in the chat.
    let e = test.refused("pool", post(Some("issue:T0001"), None, None, "as pool"));
    assert_eq!((e.error, e.message.as_str()), (Code::NotAllowed, "pool may not comment: ask the PM."));
    let e = test.refused("pool", read_channel("issue:T0001"));
    assert_eq!((e.error, e.message.as_str()), (Code::NotAllowed, "pool may not do \"chat_read\": the PM does."));
    let e = test.refused("pool", Request::ChatSettings { settings: ChatSettings { channel: "issue:T0001".into(), thread_only: Some(Some(true)), slow_seconds: None } });
    assert_eq!((e.error, e.message.as_str()), (Code::NotAllowed, "pool may not do \"chat_settings\": the PM does."));
    let e = test.refused("pool", Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: Some("study-a".into()), keys: None, how: None, why: None } });
    assert_eq!((e.error, e.message.as_str()), (Code::NotAllowed, "pool may not do \"chat_delivery\": the PM does."));
    // A retired member cannot act; an unlinked agent needs the token of its run.
    test.done("pm", Request::RetirePerson { person: "designer-a".into(), version: None, why: "left".into() });
    let e = test.refused("designer-a", post(Some("issue:T0001"), None, None, "still here"));
    assert_eq!((e.error, e.message.as_str()), (Code::NoUser, "designer-a is retired."));
    let e = test.refused("designer-b", post(Some("issue:T0001"), None, None, "no run"));
    assert_eq!((e.error, e.message.as_str()), (Code::NoUser, "designer-b acts only with the token of its run."));
}

#[test]
fn the_conductor_delivery_acts_in_process() {
    let conductor = Actor { user: "conductor".into(), run: None };
    let mut test = Test::with_issue();
    let members_before: i64 = {
        let r = test.store.reader().unwrap();
        r.connection().query_row("SELECT count(*) FROM user WHERE kind = 'agent'", [], |x| x.get(0)).unwrap()
    };
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    let d1 = answer(&mut test, "human", post(None, Some("study-a"), None, "one"));
    let k1 = d1["key"].as_str().unwrap().to_owned();
    let d2 = answer(&mut test, "human", post(None, Some("study-a"), None, "two"));
    let k2 = d2["key"].as_str().unwrap().to_owned();
    // The outbox is read in-process; the conductor reads only that.
    {
        let r = test.store.reader().unwrap();
        let groups = chat_api::outbox_answer(r.connection(), Test::now(&test), head(&test)).unwrap().groups;
        assert!(groups.iter().any(|g| g.user.id == "study-a" && g.count == 2), "{:?}", groups.iter().map(|g| &g.user.id).collect::<Vec<_>>());
    }
    let change_user = |test: &Test, change: Option<i64>| -> (String, String) {
        let r = test.store.reader().unwrap();
        r.connection().query_row("SELECT user, verb FROM change WHERE seq = ?1", [change.unwrap()], |x| Ok((x.get(0)?, x.get(1)?))).unwrap()
    };
    // claim, then sent with how manual.
    let claim = test.send(&conductor, None, &Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: Some("study-a".into()), keys: None, how: None, why: None } }).unwrap();
    assert_eq!(claim.more["claimed"], json!([k1.clone(), k2.clone()]));
    assert_eq!(change_user(&test, claim.change), ("conductor".into(), "chat_delivery".into()));
    let sent = test.send(&conductor, None, &Request::ChatDelivery { delivery: DeliveryAct { act: "sent".into(), user: None, keys: Some(vec![k1.clone()]), how: Some(How::Manual), why: None } }).unwrap();
    assert_eq!(change_user(&test, sent.change), ("conductor".into(), "chat_delivery".into()));
    // failed, retry, failed again, drop: each a change by the conductor.
    let failed = test.send(&conductor, None, &Request::ChatDelivery { delivery: DeliveryAct { act: "failed".into(), user: None, keys: Some(vec![k2.clone()]), how: None, why: Some("no answer".into()) } }).unwrap();
    assert_eq!(change_user(&test, failed.change), ("conductor".into(), "chat_delivery".into()));
    let retry = test.send(&conductor, None, &Request::ChatDelivery { delivery: DeliveryAct { act: "retry".into(), user: None, keys: Some(vec![k2.clone()]), how: None, why: None } }).unwrap();
    assert_eq!(change_user(&test, retry.change), ("conductor".into(), "chat_delivery".into()));
    let claim2 = test.send(&conductor, None, &Request::ChatDelivery { delivery: DeliveryAct { act: "claim".into(), user: Some("study-a".into()), keys: None, how: None, why: None } }).unwrap();
    assert_eq!(claim2.more["claimed"], json!([k2.clone()]));
    let failed2 = test.send(&conductor, None, &Request::ChatDelivery { delivery: DeliveryAct { act: "failed".into(), user: None, keys: Some(vec![k2.clone()]), how: None, why: Some("still no".into()) } }).unwrap();
    assert_eq!(change_user(&test, failed2.change), ("conductor".into(), "chat_delivery".into()));
    let drop = test.send(&conductor, None, &Request::ChatDelivery { delivery: DeliveryAct { act: "drop".into(), user: None, keys: Some(vec![k2.clone()]), how: None, why: Some("done".into()) } }).unwrap();
    assert_eq!(change_user(&test, drop.change), ("conductor".into(), "chat_delivery".into()));
    {
        let r = test.store.reader().unwrap();
        let rows: Vec<(String, Option<String>, i64)> = r
            .connection()
            .prepare("SELECT state, how, tries FROM chat_delivery ORDER BY number")
            .unwrap()
            .query_map([], |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(rows[0], ("sent".into(), Some("manual".into()), 1));
        assert_eq!(rows[1].0, "dropped");
        // The conductor wrote no token and made no member.
        let runs: i64 = r.connection().query_row("SELECT count(*) FROM run WHERE user = 'conductor'", [], |x| x.get(0)).unwrap();
        let members: i64 = r.connection().query_row("SELECT count(*) FROM user WHERE kind = 'agent'", [], |x| x.get(0)).unwrap();
        assert_eq!((runs, members), (0, members_before));
    }
}

/// Every `m<digits>` chat message key standing as a word of its own in text or bytes (16.3).
fn chat_keys_in(bytes: &[u8]) -> Vec<String> {
    let edge = |b: Option<u8>| match b {
        Some(c) => !(c.is_ascii_alphanumeric() || c == b'_'),
        None => true,
    };
    let mut keys = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'm' && edge(i.checked_sub(1).map(|p| bytes[p])) {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j > i + 1 && edge(bytes.get(j).copied()) {
                keys.push(String::from_utf8_lossy(&bytes[i..j]).into_owned());
                i = j;
                continue;
            }
        }
        i += 1;
    }
    keys
}

#[test]
fn chat_never_leaves_the_database() {
    // A ledger taken over from a git repository, so that the export and its commit can be read.
    let mut test = Test::new();
    let repo = test.folder.path().join("repository");
    std::fs::create_dir_all(repo.join(".claude/ledger/tasks/done")).unwrap();
    std::fs::write(repo.join(".claude/ledger/README.md"), "The rules.\n").unwrap();
    let git = |words: &[&str]| -> String {
        let out = std::process::Command::new("git")
            .arg("-C").arg(&repo)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(words)
            .output()
            .unwrap();
        assert!(out.status.success(), "{words:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["add", "-A"]);
    git(&["commit", "-qm", "a"]);
    let places = Places {
        files: Default::default(),
        ledger: repo.join(".claude/ledger"),
        repository: repo.clone(),
        programs: test.folder.path().join("checks"),
    };
    let clock = test.now.clone();
    let store = Store::open_with_clock(
        &test.path,
        Box::new(move || clock.load(std::sync::atomic::Ordering::SeqCst)),
    )
    .unwrap()
    .with(Config { places: places.clone(), agents: Agents(test.folder.path().join("projects")) });
    test.store = store;
    assert!(test.store.mirror().unwrap().is_some(), "the ledger was not taken over");
    test.later(60);
    test.done("human", Request::SetMode { mode: Mode::Service });
    test.add_issue(json!({}));
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    test.done("human", post(Some("issue:T0001"), None, None, "zzyzxchaton in a chat message @study-a"));
    test.done("human", Request::Comment { item: "T0001".into(), text: "zzyzxcomment in a comment".into() });
    test.done("human", Request::SetFlag { item: "T0001".into(), set: pm_api::change::SetFlag { why: Some("zzyzxflag".into()), r#for: None } });
    let ask = answer(&mut test, "pm", Request::ChatMessage { post: PostMessage { channel: Some("issue:T0001".into()), to: None, thread: None, text: "zzyzxask?".into(), ask: Some(ChatAsk { options: None, recommend: None }) } });
    test.done("human", Request::ChatDecide { decide: DecideMessage { key: ask["key"].as_str().unwrap().to_owned(), option: None, words: Some("zzyzxdecision".into()) } });
    let hook = pm_api::ChatHook { at: Some(Test::now(&test)), tool_use_id: Some("toolu_priv".into()), agent_id: None, session_id: Some("pppppppp".into()), to: Some("pm".into()), message: "zzyzxmirror in a mirror".into() };
    test.done("server", Request::ChatHook { hook });
    test.store.export().unwrap();
    let committed = test.store.commit_export().unwrap();
    assert!(committed.is_ok(), "export not committed: {committed:?}");
    // The search index of the same ledger and database.
    let search = pm_core::search::Search::open(&test.folder.path().join("search.db"), &test.path, places, "main").unwrap();
    search.renew(true).unwrap();
    let needles = ["zzyzxchaton", "zzyzxask", "zzyzxdecision", "zzyzxmirror", "chat_"];
    fn files_of(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let p = entry.path();
            if p.is_dir() { files_of(&p, out); } else { out.push(p); }
        }
    }
    let mut files = Vec::new();
    files_of(&repo.join(".claude/ledger"), &mut files);
    assert!(files.iter().any(|p| p.to_string_lossy().contains("/tasks/")), "{files:?}");
    assert!(files.iter().any(|p| p.to_string_lossy().contains("/pm/")), "{files:?}");
    for file in &files {
        let raw = std::fs::read(file).unwrap();
        let text = String::from_utf8_lossy(&raw).to_owned();
        for needle in needles {
            assert!(!text.contains(needle), "{needle} in exported {}", file.display());
        }
        let keys = chat_keys_in(&raw);
        assert!(keys.is_empty(), "chat message key(s) {keys:?} in exported {}", file.display());
    }
    let history = git(&["log", "--all", "-p"]);
    for needle in needles {
        assert!(!history.contains(needle), "{needle} in an export commit");
    }
    let keys = chat_keys_in(history.as_bytes());
    assert!(keys.is_empty(), "chat message key(s) {keys:?} in an export commit");
    let db = std::fs::read(test.folder.path().join("search.db")).unwrap();
    for needle in needles {
        assert!(db.windows(needle.len()).all(|w| w != needle.as_bytes()), "{needle} in the search database");
    }
    let keys = chat_keys_in(&db);
    assert!(keys.is_empty(), "chat message key(s) {keys:?} in the search database");
    let named = search.named("zzyzxchaton", 200).unwrap_err();
    assert!(named.message.contains("not known"), "{}", named.message);
    // An hourly backup carries the database with the chat.
    let backups = test.folder.path().join("backups");
    let made = test.store.backup(&backups).unwrap();
    let path = made.expect("a backup");
    assert!(path.is_file());
    let bytes = std::fs::read(&path).unwrap();
    assert!(bytes.windows(9).any(|w| w == b"chat_read"));
}

#[test]
fn the_rows_look_alike() {
    let mut test = Test::with_issue();
    // A comment stays an entry mirror in its channel and is no chat row.
    test.done("human", Request::Comment { item: "T0001".into(), text: "a comment".into() });
    let now = Test::now(&test);
    {
        let r = test.store.reader().unwrap();
        let m = chat_api::messages_answer(r.connection(), "human", "issue:T0001", None, None, None, None, 50, now, head(&test)).unwrap();
        assert_eq!(m.messages.len(), 1);
        assert_eq!((m.messages[0].source.as_str(), m.messages[0].kind.as_str()), ("entry", "comment"));
        let chat_rows: i64 = r.connection().query_row("SELECT count(*) FROM chat_message WHERE kind IN ('message', 'sendmessage')", [], |x| x.get(0)).unwrap();
        assert_eq!(chat_rows, 0);
    }
    // --told without --told-from works as before.
    let mut s: SetFields = from(json!({ "priority": "high", "version": 2 }));
    s.told = Some("the user said so".into());
    test.done("pm", Request::SetFields { item: "T0001".into(), set: s });
    let told: Option<String> = test
        .store
        .reader()
        .unwrap()
        .connection()
        .query_row("SELECT priority_told FROM issue WHERE item = 'T0001'", [], |x| x.get(0))
        .unwrap();
    assert_eq!(told.as_deref(), Some("the user said so"));
    // A reply to a reply is accepted (thread joins the root).
    let root = answer(&mut test, "human", post(Some("issue:T0001"), None, None, "root"));
    let rk = root["key"].as_str().unwrap().to_owned();
    let rep = answer(&mut test, "human", post(None, None, Some(&rk), "reply"));
    let rep_k = rep["key"].as_str().unwrap().to_owned();
    assert!(answer(&mut test, "human", post(None, None, Some(&rep_k), "reply of reply"))["key"].is_string());
    // A notice in a thread-only channel is still written.
    test.done("human", Request::ChatSettings { settings: ChatSettings { channel: "issue:T0001".into(), thread_only: Some(Some(true)), slow_seconds: None } });
    test.done("human", Request::SetFlag { item: "T0001".into(), set: pm_api::change::SetFlag { why: Some("wait".into()), r#for: None } });
    {
        let r = test.store.reader().unwrap();
        let n: i64 = r.connection().query_row("SELECT count(*) FROM chat_message WHERE kind = 'notice' AND channel = 'issue:T0001'", [], |x| x.get(0)).unwrap();
        assert_eq!(n, 1);
    }
}

#[test]
fn flood_of_each_kind_and_mirrors() {
    let mut test = Test::with_issue();
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    // Sprint: 12 a minute; slow seconds off to reach the count.
    test.done("pm", Request::ChatSettings { settings: ChatSettings { channel: "sprint:2026-12-31".into(), thread_only: None, slow_seconds: Some(Some(0)) } });
    for i in 0..12 {
        test.done("study-a", post(Some("sprint:2026-12-31"), None, None, &format!("s{i}")));
    }
    let e = test.refused("study-a", post(Some("sprint:2026-12-31"), None, None, "over"));
    assert_eq!((e.error, e.retry_after), (Code::TooFast, Some(60)));
    assert_eq!(e.message, "Too fast in #sprint:2026-12-31: wait 60 seconds (more than 12 messages a minute).");
    // Direct: 30 a minute.
    for i in 0..30 {
        test.done("study-a", post(None, Some("pm"), None, &format!("d{i}")));
    }
    let e = test.refused("study-a", post(None, Some("pm"), None, "over direct"));
    assert_eq!(e.message, "Too fast in #direct:chief:study-a: wait 60 seconds (more than 30 messages a minute).");
    // At 42 messages, 18 more in an issue reach 60; the 61st is the all-channel limit.
    for i in 0..18 {
        test.done("study-a", post(Some("issue:T0001"), None, None, &format!("i{i}")));
    }
    let e = test.refused("study-a", post(Some("issue:T0001"), None, None, "sixty one"));
    assert_eq!((e.error, e.retry_after), (Code::TooFast, Some(60)));
    assert_eq!(e.message, "Too fast: wait 60 seconds (more than 60 messages a minute).");
    // A member's flood of mirrors is never refused: stored, and one wake line.
    let mut t2 = Test::with_issue();
    t2.done("pm", dispatch_to("T0001-1", "study-a"));
    let run_id = t2.actor("study-a").run.unwrap();
    t2.done("pm", Request::LinkRun { run: run_id, agent: "agent-1".into() });
    for i in 0..31 {
        let hook = pm_api::ChatHook { at: Some(Test::now(&t2)), tool_use_id: Some(format!("toolu_f{i}")), agent_id: Some("agent-1".into()), session_id: None, to: Some("pm".into()), message: format!("mirror {i}") };
        t2.done("server", Request::ChatHook { hook });
    }
    assert!(t2.wake_lines("CHAT").iter().any(|l| l == "CHAT study-a sent 31 messages in a minute in #direct:chief:study-a"), "{:?}", t2.wake_lines("CHAT"));
    // The human is not throttled.
    let mut t3 = Test::with_issue();
    for i in 0..25 {
        t3.done("human", post(Some("issue:T0001"), None, None, &format!("h{i}")));
    }
}


#[test]
fn the_limits_of_delivery_and_task_and_the_wait_formula() {
    // Delivery and task: 20 messages a minute each.
    let mut task = Test::with_issue();
    task.done("pm", dispatch_to("T0001-1", "study-a"));
    for i in 0..20 {
        task.done("study-a", post(Some("task:T0001-1"), None, None, &format!("t{i}")));
    }
    let e = task.refused("study-a", post(Some("task:T0001-1"), None, None, "over"));
    assert_eq!((e.error, e.retry_after), (Code::TooFast, Some(60)));
    assert_eq!(e.message, "Too fast in #task:T0001-1: wait 60 seconds (more than 20 messages a minute).");
    let mut del = Test::with_issue();
    del.ready("T0001");
    del.done("pm", Request::OpenDelivery { open: OpenDelivery::default() });
    let other = del.add_issue(json!({ "title": "Other" }));
    del.done("pm", dispatch_to(&format!("{other}-1"), "study-a"));
    for i in 0..20 {
        del.done("study-a", post(Some("delivery:B001"), None, None, &format!("d{i}")));
    }
    let e = del.refused("study-a", post(Some("delivery:B001"), None, None, "over"));
    assert_eq!((e.error, e.retry_after), (Code::TooFast, Some(60)));
    assert_eq!(e.message, "Too fast in #delivery:B001: wait 60 seconds (more than 20 messages a minute).");

    // N = oldest counted message that must expire + 60 - now (not always 60).
    let mut old = Test::with_issue();
    old.done("pm", dispatch_to("T0001-1", "study-a"));
    for i in 0..20 {
        old.done("study-a", post(Some("issue:T0001"), None, None, &format!("o{i}")));
    }
    old.later(20);
    let e = old.refused("study-a", post(Some("issue:T0001"), None, None, "over-old"));
    assert_eq!((e.error, e.retry_after), (Code::TooFast, Some(40)));
    assert_eq!(e.message, "Too fast in #issue:T0001: wait 40 seconds (more than 20 messages a minute).");
    {
        let r = old.store.reader().unwrap();
        let written: i64 = r.connection().query_row("SELECT count(*) FROM chat_message WHERE text = 'over-old'", [], |x| x.get(0)).unwrap();
        assert_eq!(written, 0, "a 429 wrote a row");
    }

    // Slow only: last + slow - now, without the count parenthesis; the channel override returns to the default.
    let mut slow = Test::with_issue();
    slow.done("pm", dispatch_to("T0001-1", "study-a"));
    slow.done("human", Request::ChatSettings { settings: ChatSettings { channel: "issue:T0001".into(), thread_only: None, slow_seconds: Some(Some(10)) } });
    slow.done("study-a", post(Some("issue:T0001"), None, None, "a"));
    slow.later(3);
    let e = slow.refused("study-a", post(Some("issue:T0001"), None, None, "b"));
    assert_eq!((e.error, e.retry_after), (Code::TooFast, Some(7)));
    assert_eq!(e.message, "Too fast in #issue:T0001: wait 7 seconds.");
    slow.done("human", Request::ChatSettings { settings: ChatSettings { channel: "issue:T0001".into(), thread_only: None, slow_seconds: Some(None) } });
    slow.done("study-a", post(Some("issue:T0001"), None, None, "b"));

    // Both a count and slow violated: the count's words carry the largest N (slow 80 - 20 = 60 over count 60 - 20 = 40).
    let mut both = Test::with_issue();
    both.done("pm", dispatch_to("T0001-1", "study-a"));
    for i in 0..20 {
        both.done("study-a", post(Some("issue:T0001"), None, None, &format!("b{i}")));
    }
    both.done("human", Request::ChatSettings { settings: ChatSettings { channel: "issue:T0001".into(), thread_only: None, slow_seconds: Some(Some(80)) } });
    both.later(20);
    let e = both.refused("study-a", post(Some("issue:T0001"), None, None, "over-both"));
    assert_eq!((e.error, e.retry_after), (Code::TooFast, Some(60)));
    assert_eq!(e.message, "Too fast in #issue:T0001: wait 60 seconds (more than 20 messages a minute).");

    // All channels: 60 messages across three channels; the wait counts from the oldest of them.
    let mut all = Test::with_issue();
    all.done("pm", dispatch_to("T0001-1", "study-a"));
    all.done("human", Request::ChatSettings { settings: ChatSettings { channel: "sprint:2026-12-31".into(), thread_only: None, slow_seconds: Some(Some(0)) } });
    for i in 0..12 {
        all.done("study-a", post(Some("sprint:2026-12-31"), None, None, &format!("s{i}")));
    }
    for i in 0..30 {
        all.done("study-a", post(None, Some("pm"), None, &format!("d{i}")));
    }
    for i in 0..18 {
        all.done("study-a", post(Some("issue:T0001"), None, None, &format!("i{i}")));
    }
    all.later(15);
    let e = all.refused("study-a", post(Some("issue:T0001"), None, None, "sixty-one"));
    assert_eq!((e.error, e.retry_after), (Code::TooFast, Some(45)));
    assert_eq!(e.message, "Too fast: wait 45 seconds (more than 60 messages a minute).");
}

#[test]
fn after_poll_stops_at_the_last_returned() {
    let mut test = Test::with_issue();
    for i in 0..60 {
        answer(&mut test, "human", post(Some("issue:T0001"), None, None, &format!("m{i}")));
    }
    let now = Test::now(&test);
    let first = {
        let r = test.store.reader().unwrap();
        chat_api::messages_answer(r.connection(), "human", "issue:T0001", Some(0), Some(0), None, None, 50, now, head(&test)).unwrap()
    };
    assert_eq!(first.messages.len(), 50);
    assert!(first.more, "more says some are left");
    assert_eq!(first.cursor.chat, 50, "the cursor stops at the last one returned");
    let second = {
        let r = test.store.reader().unwrap();
        chat_api::messages_answer(r.connection(), "human", "issue:T0001", Some(first.cursor.chat), Some(first.cursor.entry), None, None, 50, now, head(&test)).unwrap()
    };
    assert_eq!(second.messages.len(), 10, "the last 10 are not skipped");
    assert!(!second.more);
    assert_eq!(second.cursor.chat, 60);
    // An after poll with only after_chat returns chat rows only, not all entries.
    test.done("human", Request::Comment { item: "T0001".into(), text: "a comment".into() });
    let only_chat = {
        let r = test.store.reader().unwrap();
        chat_api::messages_answer(r.connection(), "human", "issue:T0001", Some(60), None, None, None, 50, now, head(&test)).unwrap()
    };
    assert_eq!(only_chat.messages.len(), 0);
}
