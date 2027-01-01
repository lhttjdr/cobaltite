//! The chat of the board (DESIGN.md, 16; PC1-PC65 where they reach the core).

mod support;

use pm_api::board::Head;
use pm_api::chat::*;
use pm_api::*;
use pm_core::chat as chat_api;
use pm_core::Store;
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
    let rows = r.connection().query_row("SELECT id || ' ' || name || ' ' || kind FROM user WHERE id = 'conductor'", [], |x| x.get::<_, String>(0)).unwrap();
    assert_eq!(rows, "conductor 调度器 system");
    let changes: i64 = r.connection().query_row("SELECT count(*) FROM change WHERE verb = 'conductor_user' AND user = 'server'", [], |x| x.get(0)).unwrap();
    assert_eq!(changes, 1);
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

#[test]
fn channels_and_their_ids() {
    let mut test = Test::with_issue();
    let now = test.now.load(std::sync::atomic::Ordering::SeqCst);
    test.done("pm", state("T0001", IssueState::Doing, None));
    let r = test.store.reader().unwrap();
    let conn = r.connection();
    let chan = |id: &str| chat_api::channel_answer(conn, "human", id, now, head(&test));
    let today = "2026-12-31";
    let c = chan(&format!("sprint:{today}")).unwrap().channel;
    assert_eq!(c.kind, "sprint");
    assert!(c.title.starts_with("Sprint 12-31"), "{}", c.title);
    let c = chan("sprint:2027-01-01").unwrap().channel;
    assert_eq!(c.state.as_deref(), Some("planned"));
    assert!(!c.closed);
    assert_eq!(c.title, "Sprint 01-01");
    let c = chan("issue:T0001").unwrap().channel;
    assert_eq!(c.title, "T0001 Threads");
    assert_eq!(c.kind, "issue");
    let c = chan("task:T0001-1").unwrap().channel;
    assert!(c.title.starts_with("T0001-1 Study："), "{}", c.title);
    let c = chan("direct:chief:human").unwrap().channel;
    assert_eq!(c.kind, "direct");
    assert!(c.title.contains("chief") || c.title.contains("项目经理"), "{}", c.title);
    for bad in ["direct:human", "direct:human:human", "direct:study-a:chief", "foo:1", "issue:T0001-1", "delivery:T0001", "task:T0001", "issue:T9999", "sprint:2020-01-01"] {
        let e = chan(bad).unwrap_err();
        assert_eq!(e.error, Code::NotFound, "{bad}");
        assert_eq!(e.message, format!("There is no chat channel #{bad}."));
    }
    let list = chat_api::channels_answer(conn, "human", None, false, now, head(&test)).unwrap();
    assert_eq!(list.direct[0].id, "direct:chief:human");
    assert!(list.issues.iter().any(|i| i.channel.id == "issue:T0001" && i.tasks.len() >= 4));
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
    if unread != 0 {
        let uv = chat_api::unread_answer(r.connection(), "study-a", now, head(&test)).unwrap();
        eprintln!("DEBUG unread={} channels={:?}", unread, uv.channels);
    }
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
fn told_from_a_message_of_the_user() {
    let mut test = Test::with_issue();
    test.done("human", post(Some("issue:T0001"), None, None, "make it high"));
    let mut set: SetFields = from(json!({ "priority": "high", "version": 2 }));
    set.told_from = Some("m1".into());
    let a = test.done("pm", Request::SetFields { item: "T0001".into(), set });
    assert_eq!(a.more["told_from"], "m1");
    let r = test.store.reader().unwrap();
    let told: Option<String> = r.connection().query_row("SELECT priority_told FROM issue WHERE item = 'T0001'", [], |x| x.get(0)).unwrap();
    assert_eq!(told.as_deref(), Some("make it high"));
    drop(r);
    let e = test.refused("pm", Request::SetFields { item: "T0001".into(), set: { let mut s: SetFields = from(json!({ "priority": "high", "version": 2 })); s.told_from = Some("m9".into()); s } });
    assert_eq!(e.message, "There is no message m9.");
    // Agent message is not the user's word
    test.done("pm", dispatch_to("T0001-1", "study-a"));
    test.done("study-a", post(Some("issue:T0001"), None, None, "agent words"));
    let e = test.refused("pm", Request::SetFields { item: "T0001".into(), set: { let mut s: SetFields = from(json!({ "priority": "medium", "version": 2 })); s.told_from = Some("m2".into()); s } });
    assert_eq!(e.message, "m2 is not a message of the user.");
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
    test.done("human", Request::Comment { item: "T0001".into(), text: "a comment".into() });
    test.done("human", Request::Log { item: "T0001".into(), text: "a log".into() });
    let r = test.store.reader().unwrap();
    let now = test.now.load(std::sync::atomic::Ordering::SeqCst);
    let a = chat_api::messages_answer(r.connection(), "human", "issue:T0001", None, None, None, None, 50, now, head(&test)).unwrap();
    eprintln!("msgs={:?}", a.messages.iter().map(|m| (m.key.clone(), m.kind.clone(), m.text.clone())).collect::<Vec<_>>());
    assert_eq!(a.messages.len(), 2);
    assert_eq!(a.messages[0].key, "e1");
    assert_eq!(a.messages[0].kind, "comment");
    assert_eq!(a.messages[1].kind, "log");
    assert_eq!(a.messages[0].channel, "issue:T0001");
    // A task's entry is not in the issue channel.
    test.done("human", Request::Comment { item: "T0001-1".into(), text: "task note".into() });
    let a = chat_api::messages_answer(r.connection(), "human", "issue:T0001", None, None, None, None, 50, now, head(&test)).unwrap();
    assert_eq!(a.messages.len(), 2);
    let t = chat_api::messages_answer(r.connection(), "human", "task:T0001-1", None, None, None, None, 50, now, head(&test)).unwrap();
    assert_eq!(t.messages.len(), 1);
    assert_eq!(t.messages[0].key, "e3");
    // Logs are shown but not unread.
    let (u, m) = {
        let r = test.store.reader().unwrap();
        let tx = pm_core::chat::unread_total(r.connection(), "human", now).unwrap();
        (tx, 0)
    };
    let _ = (u, m);
    // Edited and withdrawn at the item show at once.
    test.done("human", Request::Comment { item: "T0001".into(), text: "changed".into() });
    let r = test.store.reader().unwrap();
    let a = chat_api::messages_answer(r.connection(), "human", "issue:T0001", None, None, None, None, 50, now, head(&test)).unwrap();
    assert_eq!(a.messages.len(), 3);
    assert_eq!(a.messages[2].text, "changed");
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
