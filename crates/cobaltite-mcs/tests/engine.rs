//! What requests do with queues, terminals and destinations.

use std::path::Path;

use cobaltite_mcs::{
    Advance, Answer, Change, Configuration, Data, End, Engine, From, Message, Moment, Names, Outcome, Paths, Position, Receipt, Request, Segment, Spot, To,
};

const ALL: &str = "format = 1
queues = [
  { name = ['Q', 'A', 'X'], key = 'KQ' },
  { name = ['Q', 'A', 'Y'], key = 'KQ' },
  { name = ['Q', 'B'], key = 'KB' },
  { name = 'OFF', enabled = false },
]
terminals = [{ name = 'T1', key = 'KT' }, { name = 'T2' }]
destinations = [
  { name = 'D1', key = 'K1' },
  { name = 'D2', key = 'K2', enabled = false },
  { name = 'BACK', queue = ['Q', 'B'], source = 'T1' },
]
";

fn configuration(text: &str) -> Configuration {
    Configuration::parse(text, "mcs.toml", Path::new("")).unwrap()
}

fn engine() -> Engine {
    Engine::new(&configuration(ALL))
}

fn queue(names: &[&str]) -> Names {
    let mut out = Names::default();
    out.iter_mut().zip(names).for_each(|(to, n)| *to = n.to_string());
    out
}

fn now(time: u32) -> Moment {
    Moment { date: 260102, time }
}

#[track_caller]
fn done(e: &mut Engine, unit: u64, request: Request) -> Answer {
    match e.ask(unit, &request, now(9)) {
        Outcome::Done(answer) => answer,
        Outcome::Waits => panic!("it waits"),
    }
}

fn receive(names: &[&str], segment: bool, size: usize) -> Request {
    Request::Receive { from: From::Queue(queue(names)), segment, size, waits: false }
}

/// The text and the END KEY.
#[track_caller]
fn receipt(e: &mut Engine, unit: u64, request: Request) -> (String, u8) {
    match done(e, unit, request).data {
        Data::Receipt(r) => (String::from_utf8(r.text).unwrap(), r.end),
        other => panic!("{other:?}"),
    }
}

fn put(names: &[&str], source: &str, segments: &[&str], ends_group: bool) -> Request {
    let segments = segments.iter().map(|s| s.as_bytes().to_vec()).collect();
    Request::Put { to: From::Queue(queue(names)), source: source.into(), segments, ends_group }
}

fn to(names: &[&str]) -> To {
    To::Destinations(names.iter().map(|n| n.to_string()).collect())
}

fn send(names: &[&str], text: &str, end: End) -> Request {
    Request::Send { to: to(names), text: Some(text.into()), too_long: false, end, position: Position::default() }
}

fn switch(on: bool, paths: Paths, key: &str) -> Request {
    Request::Switch { on, paths, key: key.into() }
}

fn take(name: &str) -> Request {
    Request::Take { from: to(&[name]), waits: false }
}

fn taken(answer: Answer) -> Vec<String> {
    match answer.data {
        Data::Message(m) => m.segments.into_iter().map(|s| String::from_utf8(s.text).unwrap()).collect(),
        Data::NoData => Vec::new(),
        other => panic!("{other:?}"),
    }
}

fn failed(status: u8, keys: &[u8]) -> Answer {
    Answer { status, keys: keys.to_vec(), data: Data::Nothing }
}

#[test]
fn messages_come_in_parts() {
    let e = &mut engine();
    for _ in 0..2 {
        assert_eq!(done(e, 1, put(&["Q", "B"], "T1", &["abcde", "fg"], true)).status, 0);
    }
    let answer = done(e, 1, receive(&["Q", "B"], false, 3));
    let first = Receipt { queue: queue(&["Q", "B"]), arrived: now(9), source: "T1".into(), text: b"abc".to_vec(), end: 0 };
    assert_eq!(answer, Answer { data: Data::Receipt(first), ..Answer::default() });
    // Where the segment ends does not matter for a message.
    assert_eq!(receipt(e, 1, receive(&["Q", "B"], false, 100)), ("defg".into(), 3));
    assert_eq!(receipt(e, 1, receive(&["Q", "B"], true, 3)), ("abc".into(), 0));
    assert_eq!(receipt(e, 1, receive(&["Q", "B"], true, 3)), ("de".into(), 1));
    assert_eq!(receipt(e, 1, receive(&["Q", "B"], true, 2)), ("fg".into(), 3));
    assert_eq!(done(e, 1, receive(&["Q", "B"], true, 2)).data, Data::NoData);
    let waits = Request::Receive { from: From::Queue(queue(&["Q"])), segment: false, size: 1, waits: true };
    assert_eq!(e.ask(1, &waits, now(9)), Outcome::Waits);
}

#[test]
fn queues_with_levels() {
    let e = &mut engine();
    for names in [&["Q", "B"][..], &["Q", "A", "Y"], &["Q", "A", "X"]] {
        done(e, 1, put(names, "", &[names.last().unwrap()], false));
    }
    let count = |e: &mut Engine, unit, names: &[&str]| done(e, unit, Request::Count { queue: queue(names) });
    assert_eq!(count(e, 1, &["Q"]).data, Data::Count(3));
    assert_eq!(count(e, 1, &["Q", "A"]).data, Data::Count(2));
    assert_eq!(count(e, 1, &["OFF"]).data, Data::Count(0));
    // The first ones of the configuration come first.
    assert_eq!(receipt(e, 1, receive(&["Q"], false, 9)), ("X".into(), 2));
    assert_eq!(receipt(e, 1, receive(&["Q", "B"], false, 0)), ("".into(), 0));
    // What was begun goes on, and only for who has begun it.
    assert_eq!(count(e, 1, &["Q", "B"]).data, Data::Count(1));
    assert_eq!(count(e, 2, &["Q", "B"]).data, Data::Count(0));
    assert_eq!(receipt(e, 2, receive(&["Q"], false, 9)), ("Y".into(), 2));
    assert_eq!(receipt(e, 1, receive(&["Q"], false, 9)), ("B".into(), 2));
    for names in [&["R"][..], &[], &["Q", "C"], &["Q", "", "X"], &["Q", "A", "X", "Z"]] {
        assert_eq!(done(e, 1, receive(names, false, 1)), failed(20, &[]), "{names:?}");
        assert_eq!(count(e, 1, names), failed(20, &[]), "{names:?}");
    }
}

#[test]
fn incomplete_messages_are_not_there() {
    let e = &mut engine();
    done(e, 1, send(&["BACK"], "one ", End::Nothing));
    done(e, 1, send(&["BACK"], "two", End::Segment));
    done(e, 1, send(&["BACK"], "three", End::Nothing));
    assert_eq!(done(e, 2, Request::Count { queue: queue(&["Q"]) }).data, Data::Count(0));
    assert_eq!(done(e, 2, receive(&["Q"], false, 9)).data, Data::NoData);
    // Somebody else has a message of its own.
    done(e, 2, send(&["BACK"], "another", End::Group));
    let end = Request::Send { to: to(&["BACK"]), text: None, too_long: false, end: End::Message, position: Position::default() };
    assert_eq!(done(e, 1, end.clone()), failed(0, &[0]));
    assert_eq!(receipt(e, 2, receive(&["Q"], true, 9)), ("another".into(), 3));
    assert_eq!(receipt(e, 2, receive(&["Q"], true, 9)), ("one two".into(), 1));
    assert_eq!(receipt(e, 2, receive(&["Q"], true, 9)), ("three".into(), 2));
    // After ESI the end makes no other segment, and alone an empty message.
    done(e, 1, send(&["D1"], "x", End::Segment));
    done(e, 1, end.clone());
    let end_of = |name| Request::Send { to: to(&[name]), text: None, too_long: false, end: End::Message, position: Position::default() };
    done(e, 1, end_of("D1"));
    done(e, 1, end_of("D1"));
    assert_eq!(taken(done(e, 2, take("D1"))), ["x"]);
    assert_eq!(taken(done(e, 2, take("D1"))), [""]);
    assert_eq!(taken(done(e, 2, take("D1"))), [""; 0]);
}

#[test]
fn who_leaves() {
    let e = &mut engine();
    done(e, 1, put(&["Q", "B"], "", &["read by 1"], false));
    done(e, 1, put(&["Q", "B"], "", &["second"], false));
    receipt(e, 1, receive(&["Q"], false, 2));
    done(e, 1, send(&["D1"], "not complete", End::Segment));
    done(e, 1, send(&["D1"], "", End::Group));
    done(e, 1, send(&["D1"], "also not", End::Segment));
    e.leave(1);
    assert_eq!(receipt(e, 1, receive(&["Q"], false, 9)), ("second".into(), 2));
    assert_eq!(done(e, 1, Request::Purge { to: to(&["D1"]) }), failed(70, &[4]));
    assert_eq!(taken(done(e, 1, take("D1"))), ["not complete"]);
    assert_eq!(taken(done(e, 1, take("D1"))), [""; 0]);
}

#[test]
fn what_is_wrong_with_sending() {
    let e = &mut engine();
    let text = |names: &[&str], text: Option<&str>, too_long, end| Request::Send {
        to: to(names), text: text.map(|t| t.into()), too_long, end, position: Position::default(),
    };
    assert_eq!(done(e, 1, send(&["D1", "BACK"], "a", End::Message)), failed(0, &[0, 0]));
    assert_eq!(done(e, 1, send(&["D1", "D2"], "a", End::Message)), failed(10, &[0, 2]));
    assert_eq!(done(e, 1, send(&["D9", "D1"], "a", End::Message)), failed(20, &[1, 0]));
    assert_eq!(done(e, 1, send(&["D9", "D2", "D1", "D1"], "a", End::Message)), failed(80, &[1, 2, 0, 0]));
    assert_eq!(done(e, 1, send(&[], "a", End::Message)), failed(30, &[]));
    assert_eq!(done(e, 1, text(&["D1"], None, true, End::Message)), failed(50, &[0]));
    assert_eq!(done(e, 1, text(&["D1"], None, false, End::Nothing)), failed(60, &[0]));
    assert_eq!(done(e, 1, text(&["D1"], Some(""), false, End::Nothing)), failed(60, &[0]));
    // All but those which were not known got it, and once.
    let mut n = 0;
    while !taken(done(e, 1, take("D1"))).is_empty() {
        n += 1;
    }
    assert_eq!(n, 4);
    // Those for D2 wait until it is enabled.
    assert_eq!(taken(done(e, 1, take("D2"))), [""; 0]);
    done(e, 1, switch(true, Paths::Destinations(vec!["D2".into()]), "K2"));
    assert_eq!(taken(done(e, 1, take("D2"))), ["a"]);
}

#[test]
fn purging() {
    let e = &mut engine();
    let purge = |names: &[&str]| Request::Purge { to: to(names) };
    assert_eq!(done(e, 1, purge(&["D1"])), failed(70, &[4]));
    done(e, 1, send(&["D1", "D2"], "gone", End::Segment));
    assert_eq!(done(e, 1, purge(&["D1", "D2", "BACK", "D9"])), failed(70, &[0, 2, 4, 1]));
    assert_eq!(done(e, 1, purge(&[])), failed(30, &[]));
    done(e, 1, send(&["D1"], "stays", End::Message));
    assert_eq!(done(e, 1, purge(&["D1"])), failed(70, &[4]));
    assert_eq!(taken(done(e, 1, take("D1"))), ["stays"]);
}

#[test]
fn enabling() {
    let e = &mut engine();
    let q = |names: &[&str]| Paths::Queue(queue(names));
    assert_eq!(done(e, 1, switch(false, q(&["Q", "B"]), "WRONG")), failed(40, &[]));
    assert_eq!(done(e, 1, switch(false, q(&["Q", "B"]), "KB   ")), failed(0, &[]));
    assert_eq!(done(e, 1, switch(false, q(&["Q", "B"]), "KB")), failed(15, &[]));
    assert_eq!(done(e, 1, switch(false, q(&["Z"]), "WRONG")), failed(20, &[]));
    // Nothing happens if the key is not that of all.
    assert_eq!(done(e, 1, switch(false, q(&["Q"]), "KQ")), failed(40, &[]));
    // A message waits for its queue, and arrives when that is enabled.
    done(e, 1, put(&["Q", "B"], "T1", &["waits"], false));
    assert_eq!(done(e, 1, receive(&["Q"], false, 9)).data, Data::NoData);
    assert_eq!(e.ask(1, &switch(true, q(&["Q", "B"]), "KB"), now(77)), Outcome::Done(failed(0, &[])));
    let Data::Receipt(r) = done(e, 1, receive(&["Q"], false, 9)).data else { panic!() };
    assert_eq!((r.text, r.arrived), (b"waits".to_vec(), now(77)));
    // Those which are in the queue can be received when it is disabled.
    done(e, 1, put(&["Q", "B"], "", &["is in"], false));
    done(e, 1, switch(false, q(&["Q", "B"]), "KB"));
    assert_eq!(receipt(e, 1, receive(&["Q"], false, 9)).0, "is in");

    let t = |name: &str| Paths::Source(name.into());
    assert_eq!(done(e, 1, switch(false, t("T9"), "KT")), failed(21, &[]));
    assert_eq!(done(e, 1, switch(false, t("T1"), "K")), failed(40, &[]));
    assert_eq!(done(e, 1, switch(false, t("T1"), "KT")), failed(0, &[]));
    done(e, 1, put(&["Q", "A", "X"], "T1", &["from 1"], false));
    done(e, 1, put(&["Q", "A", "X"], "T2", &["from 2"], false));
    assert_eq!(receipt(e, 1, receive(&["Q"], false, 9)).0, "from 2");
    assert_eq!(done(e, 1, receive(&["Q"], false, 9)).data, Data::NoData);
    // Without a key in the configuration any will do.
    assert_eq!(done(e, 1, switch(true, t("T2"), "ANY")), failed(15, &[]));
    done(e, 1, switch(true, t("T1"), "KT"));
    assert_eq!(receipt(e, 1, receive(&["Q"], false, 9)).0, "from 1");

    let d = |names: &[&str]| Paths::Destinations(names.iter().map(|n| n.to_string()).collect());
    assert_eq!(done(e, 1, switch(true, d(&["D1"]), "K1")), failed(15, &[5]));
    assert_eq!(done(e, 1, switch(true, d(&["D1", "D9"]), "K1")), failed(80, &[5, 1]));
    assert_eq!(done(e, 1, switch(true, d(&["D1", "D2"]), "K1")), failed(40, &[0, 0]));
    assert_eq!(done(e, 1, switch(true, d(&["D2"]), "K2")), failed(0, &[0]));
    assert_eq!(done(e, 1, switch(true, d(&[]), "K2")), failed(30, &[]));
}

#[test]
fn terminals() {
    let e = &mut engine();
    let t = || To::Terminal("T1".into());
    let to_program = Request::Put { to: From::Terminal("T1".into()), source: String::new(), segments: vec![b"in".to_vec()], ends_group: false };
    done(e, 1, to_program.clone());
    let receive = |name: &str| Request::Receive { from: From::Terminal(name.into()), segment: false, size: 9, waits: false };
    assert_eq!(receipt(e, 1, receive("T1")), ("in".into(), 2));
    assert_eq!(done(e, 1, receive("T9")), failed(21, &[]));
    let send = |to: To| Request::Send { to, text: Some(b"out".to_vec()), too_long: false, end: End::Message, position: Position::default() };
    assert_eq!(done(e, 1, send(t())), failed(0, &[]));
    assert_eq!(done(e, 1, send(To::Terminal("T9".into()))), failed(20, &[]));
    assert_eq!(taken(done(e, 2, Request::Take { from: t(), waits: false })), ["out"]);
    assert_eq!(done(e, 1, switch(false, Paths::Terminal("T1".into()), "KT")), failed(0, &[]));
    assert_eq!(done(e, 1, send(t())), failed(10, &[]));
    done(e, 1, to_program);
    assert_eq!(done(e, 1, receive("T1")).data, Data::NoData);
    assert_eq!(done(e, 1, switch(true, Paths::Terminal("T1".into()), "KT")), failed(0, &[]));
    assert_eq!(receipt(e, 1, receive("T1")).0, "in");
}

#[test]
fn no_more_room() {
    let e = &mut Engine::new(&configuration(&format!("{ALL}capacity = 2")));
    for _ in 0..2 {
        assert_eq!(done(e, 1, send(&["D1"], "a", End::Message)).status, 0);
        assert_eq!(done(e, 1, put(&["Q", "B"], "", &["a"], false)).status, 0);
    }
    assert_eq!(done(e, 1, send(&["D1"], "a", End::Message)), failed(65, &[6]));
    assert_eq!(done(e, 1, send(&["BACK", "D2"], "a", End::Message)), failed(65, &[6, 2]));
    assert_eq!(done(e, 1, put(&["Q", "B"], "", &["a"], false)).data, Data::Refused("there are already 2 messages".into()));
    receipt(e, 1, receive(&["Q"], false, 9));
    assert_eq!(done(e, 1, send(&["BACK"], "a", End::Message)).status, 0);
    // A message which gets too long.
    let long = "x".repeat(9000);
    let status = (0..200).map(|_| done(e, 1, send(&["D2"], &long, End::Nothing)).status).find(|s| *s == 65);
    assert_eq!(status, Some(65));
}

#[test]
fn what_terminals_cannot_do() {
    let e = &mut engine();
    let refused = |e: &mut Engine, r| match done(e, 1, r).data {
        Data::Refused(why) => why,
        other => panic!("{other:?}"),
    };
    assert_eq!(refused(e, put(&["Q"], "", &["a"], false)), "there is no queue Q");
    assert_eq!(refused(e, put(&["Q", "B"], "T9", &["a"], false)), "there is no terminal T9");
    assert_eq!(refused(e, put(&["Q", "B"], "", &[], false)), "a message has at least one segment");
    assert_eq!(refused(e, put(&["Q", "B"], "", &[&"x".repeat((1 << 20) + 1)], false)), "a message can have 1048576 characters at most");
    assert_eq!(refused(e, take("D9")), "there is no destination D9");
    assert_eq!(refused(e, take("BACK")), "what is sent to BACK goes to a queue");
}

#[test]
fn changes_bring_everything_back() {
    let mut e = engine();
    e.record();
    let mut all: Vec<Change> = Vec::new();
    let position = Position { before: true, advance: Advance::Page, replaces: true };
    for r in [
        put(&["Q", "B"], "T1", &["a", "b"], true),
        put(&["OFF"], "", &["waits"], false),
        put(&["Q", "B"], "", &["second"], false),
        send(&["D2", "BACK"], "sent", End::Message),
        Request::Send { to: To::Terminal("T2".into()), text: Some(b"t".to_vec()), too_long: false, end: End::Message, position },
        send(&["D1"], "not complete", End::Nothing),
        // It is gone although it is not read to the end.
        receive(&["Q"], false, 1),
    ] {
        done(&mut e, 1, r);
        all.extend(e.changes());
    }
    let mut kept: Vec<(u64, Spot, Message)> = Vec::new();
    for c in all {
        let (Change::Put { id, .. } | Change::Moved { id, .. } | Change::Gone { id }) = &c;
        let old = kept.iter().position(|k| k.0 == *id).map(|i| kept.remove(i));
        match (c, old) {
            (Change::Put { id, spot, message }, None) => kept.push((id, spot, message)),
            (Change::Moved { id, spot, source, arrived }, Some((_, _, m))) => kept.push((id, spot, Message { source, arrived, ..m })),
            (Change::Gone { .. }, Some(_)) => {}
            (c, _) => panic!("{c:?}"),
        }
    }
    let of = |e: &Engine| {
        let mut all: Vec<(u64, Spot, Message)> = e.messages().into_iter().map(|(id, s, m)| (id, s, m.clone())).collect();
        all.sort_by_key(|m| m.0);
        all
    };
    let mut again = engine();
    for (id, spot, message) in kept {
        again.restore(id, &spot, message).unwrap();
    }
    assert_eq!(of(&again), of(&e));
    assert_eq!(of(&again).len(), 5);
    assert!(of(&again).iter().any(|m| m.2.segments == [Segment { text: b"t".to_vec(), position }]));
    // New ones do not get the number of one which is there.
    done(&mut again, 1, put(&["Q", "B"], "", &["new"], false));
    assert_eq!(of(&again).len(), 6);
    let mut small = Engine::new(&configuration("format = 1"));
    let error = small.restore(1, &Spot::Queue(queue(&["Q", "B"])), Message::default()).unwrap_err();
    assert_eq!(error, "there is a message for the queue Q/B, which the configuration does not have");
}
