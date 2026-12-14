//! The service with its connections, and its journal.

use std::fs;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

use cobaltite_mcs::{
    Advance, Answer, Configuration, Control, Data, End, Engine, From, Journal, Message, Moment, Names, Outcome, Paths, Position, Remote, Request, Service, To,
};

const CONFIGURATION: &str = "format = 1
queues = [{ name = 'Q', key = 'KEY' }, { name = ['R', 'S'], enabled = false }]
terminals = [{ name = 'T' }]
destinations = [{ name = 'D' }, { name = 'Q', queue = 'Q', source = 'T' }, { name = 'P', file = 'p.txt' }]
";

/// Nothing here takes as long as that, unless it hangs.
const LIMIT: Duration = Duration::from_secs(30);

fn folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("service-{name}"));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

fn configuration(folder: &Path) -> Configuration {
    Configuration::parse(CONFIGURATION, "mcs.toml", folder).unwrap()
}

const NOW: Moment = Moment { date: 260102, time: 3040506 };

/// Starts one, which ends with the process. Gives its address.
fn service(name: &str) -> String {
    let folder = folder(name);
    let address = "127.0.0.1:0".parse().unwrap();
    let (service, told) = Service::new(&configuration(&folder), &folder.join("journal"), address, Box::new(|| NOW)).unwrap();
    assert_eq!(told, None);
    let address = service.address().unwrap().to_string();
    thread::spawn(|| service.run());
    address
}

fn q() -> Names {
    Names::from(["Q", "", "", ""].map(String::from))
}

fn put(text: &str) -> Request {
    Request::Put { to: From::Queue(q()), source: "T".into(), segments: vec![text.into()], ends_group: false }
}

fn receive(size: usize, waits: bool) -> Request {
    Request::Receive { from: From::Queue(q()), segment: false, size, waits }
}

fn to(names: &[&str]) -> To {
    To::Destinations(names.iter().map(|d| d.to_string()).collect())
}

fn send(names: &[&str], text: &str, end: End) -> Request {
    let position = Position { before: true, advance: Advance::Page, replaces: true };
    Request::Send { to: to(names), text: Some(text.into()), too_long: false, end, position }
}

#[track_caller]
fn text(answer: Result<Answer, String>) -> String {
    match answer.unwrap().data {
        Data::Receipt(r) => String::from_utf8(r.text).unwrap(),
        Data::Message(m) => String::from_utf8(m.segments.into_iter().flat_map(|s| s.text).collect()).unwrap(),
        Data::NoData => "nothing".into(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn several_at_once() {
    let address = service("several");
    let mut a = Remote::connect(&address, None).unwrap();
    let mut b = Remote::connect(&address, None).unwrap();
    assert_eq!(a.ask(send(&["Q", "D", "X"], "half ", End::Nothing)).unwrap(), Answer { status: 20, keys: vec![0, 0, 1], data: Data::Nothing });
    assert_eq!(text(b.ask(receive(100, false))), "nothing");
    a.ask(send(&["Q"], "whole", End::Group)).unwrap();
    let Data::Receipt(r) = b.ask(receive(100, false)).unwrap().data else { panic!() };
    assert_eq!((r.queue, r.arrived, r.source.as_str(), r.text, r.end), (q(), NOW, "T", b"half whole".to_vec(), 3));
    assert_eq!(b.ask(Request::Count { queue: q() }).unwrap().data, Data::Count(0));
    let switch = Request::Switch { on: true, paths: Paths::Queue(q()), key: "WRONG".into() };
    assert_eq!(b.ask(switch).unwrap().status, 40);
    // What was not complete is gone with the one who sent it.
    drop(a);
    let mut a = Remote::connect(&address, None).unwrap();
    a.ask(send(&["D"], "new", End::Message)).unwrap();
    assert_eq!(text(b.ask(Request::Take { from: to(&["D"]), waits: true })), "new");
    let refused = b.ask(Request::Take { from: to(&["P"]), waits: false }).unwrap().data;
    assert_eq!(refused, Data::Refused("what is sent to P goes to a file".into()));

    // Every message gets to exactly one of those who receive at the same time.
    let readers: Vec<_> = (0..4)
        .map(|_| {
            let mut r = Remote::connect(&address, None).unwrap();
            thread::spawn(move || (0..25).map(|_| text(r.ask(receive(100, true)))).collect::<Vec<_>>())
        })
        .collect();
    let writers: Vec<_> = (0..4)
        .map(|w| {
            let mut r = Remote::connect(&address, None).unwrap();
            thread::spawn(move || (0..25).for_each(|i| assert_eq!(r.ask(put(&format!("{w}-{i:02}"))).unwrap().status, 0)))
        })
        .collect();
    writers.into_iter().for_each(|w| w.join().unwrap());
    let mut all: Vec<String> = readers.into_iter().flat_map(|r| r.join().unwrap()).collect();
    all.sort();
    let expected: Vec<String> = (0..100).map(|i| format!("{}-{:02}", i / 25, i % 25)).collect();
    assert_eq!(all, expected);
}

const HELLO: &[u8] = b"COBALTITE-MCS\x01";

fn frame(mut to: &TcpStream, bytes: &[u8]) {
    to.write_all(&(bytes.len() as u32).to_be_bytes()).unwrap();
    to.write_all(bytes).unwrap();
}

/// Empty if the connection ends.
fn answer(mut from: &TcpStream) -> Vec<u8> {
    from.set_read_timeout(Some(LIMIT)).unwrap();
    let mut length = [0; 4];
    if let Err(e) = from.read_exact(&mut length) {
        assert!(!matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut), "it hangs");
        return Vec::new();
    }
    let mut out = vec![0; u32::from_be_bytes(length) as usize];
    from.read_exact(&mut out).unwrap();
    out
}

#[test]
fn waiting() {
    let address = service("waiting");
    // Somebody waits, and is gone before there is a message.
    let gone = TcpStream::connect(&address).unwrap();
    frame(&gone, HELLO);
    assert_eq!(answer(&gone), HELLO);
    // RECEIVE from the queue Q with no sub-queues, not SEGMENT, 100 characters, waits
    let mut request = vec![0, 0, 0, 0, 0, 1, b'Q'];
    request.extend([0; 12]);
    request.extend([0, 0, 0, 0, 100, 1]);
    frame(&gone, &request);
    thread::sleep(Duration::from_millis(200));
    gone.shutdown(Shutdown::Both).unwrap();
    drop(gone);
    thread::sleep(Duration::from_millis(1500));

    let (done, waits) = channel();
    let mut b = Remote::connect(&address, None).unwrap();
    thread::spawn(move || done.send(text(b.ask(receive(100, true)))));
    assert!(waits.recv_timeout(Duration::from_millis(700)).is_err());
    Remote::connect(&address, None).unwrap().ask(put("at last")).unwrap();
    assert_eq!(waits.recv_timeout(LIMIT).unwrap(), "at last");
}

#[test]
fn what_is_not_the_protocol() {
    let address = service("protocol");
    let connect = || TcpStream::connect(&address).unwrap();
    // Such as a browser.
    let mut c = connect();
    c.write_all(b"GET / HTTP/1.1\r\n\r\n").unwrap();
    assert_eq!(answer(&c), b"");
    let c = connect();
    frame(&c, b"COBALTITE-MCS\x09");
    assert_eq!(answer(&c), b"");
    let hello = || {
        let c = connect();
        frame(&c, HELLO);
        assert_eq!(answer(&c), HELLO);
        c
    };
    // Longer than anything can be; nobody makes room for it.
    let mut c = hello();
    c.write_all(&u32::MAX.to_be_bytes()).unwrap();
    assert_eq!(answer(&c), b"");
    for wrong in [&b""[..], b"\x09", b"\x01\0\0", b"\x03\x01\0\0\0\x01T!", b"\x03\0\xFF\xFF\xFF\xFF", b"\x03\x01\0\0\0\x01\xFF"] {
        let c = hello();
        frame(&c, wrong);
        let told = answer(&c);
        assert!(told[0] == 0 && String::from_utf8_lossy(&told).contains("the request cannot be read"), "{told:?}");
        assert_eq!(answer(&c), b"");
    }
    // The others do not notice.
    assert_eq!(text(Remote::connect(&address, None).unwrap().ask(receive(100, false))), "nothing");
    let error = Remote::connect("127.0.0.1:1", None).map(|_| ()).unwrap_err();
    assert!(error.starts_with("no connection to the message control system at 127.0.0.1:1: "), "{error}");
}

/// An engine with what is in a journal.
fn opened(path: &Path, c: &Configuration) -> Result<(Journal, Engine, Option<String>), String> {
    let mut engine = Engine::new(c);
    let (journal, told) = Journal::open(path, &mut engine)?;
    engine.record();
    Ok((journal, engine, told))
}

fn messages(e: &Engine) -> Vec<(String, Message)> {
    e.messages().into_iter().map(|(_, spot, m)| (format!("{spot:?}"), m.clone())).collect()
}

#[test]
fn journal() {
    let folder = folder("journal");
    let (c, path) = (configuration(&folder), folder.join("journal"));
    let (mut journal, mut engine, _) = opened(&path, &c).unwrap();
    let mut ask = |engine: &mut Engine, request: Request| {
        assert!(matches!(engine.ask(1, &request, NOW), Outcome::Done(_)));
        let changes = engine.changes();
        journal.add(&changes, engine).unwrap();
    };
    let terminal = |on| Request::Switch { on, paths: Paths::Source("T".into()), key: String::new() };
    // The second one gets into the queue before the first one.
    ask(&mut engine, terminal(false));
    ask(&mut engine, put("first"));
    let segments = vec![b"a".to_vec(), b"b".to_vec()];
    ask(&mut engine, Request::Put { to: From::Queue(q()), source: String::new(), segments, ends_group: true });
    ask(&mut engine, terminal(true));
    ask(&mut engine, send(&["D"], "to D", End::Message));
    ask(&mut engine, Request::Take { from: to(&["D"]), waits: false });
    ask(&mut engine, send(&["D"], "to D again", End::Message));
    ask(&mut engine, put("the last one in the queue"));
    ask(&mut engine, Request::Switch { on: false, paths: Paths::Queue(q()), key: "KEY".into() });
    ask(&mut engine, put("waits"));
    ask(&mut engine, send(&["D"], "not complete", End::Segment));
    let there = messages(&engine);
    assert_eq!(there.len(), 5);
    assert_eq!(there[1].1.segments.len(), 2);
    assert!(opened(&path, &c).map(|_| ()).unwrap_err().contains("another service uses this journal"));
    drop(journal);
    let before = fs::read(&path).unwrap();
    let (journal, engine, told) = opened(&path, &c).unwrap();
    assert_eq!((messages(&engine), told), (there.clone(), None));
    drop(journal);

    // Whatever is missing at the end, only the last entry is lost.
    let all = fs::read(&path).unwrap();
    assert!(all.len() < before.len());
    let last = last_entry(&all);
    for end in [last + 1, last + 11, last + 12, last + 40, all.len() - 1] {
        fs::write(&path, &all[..end]).unwrap();
        let (_, engine, told) = opened(&path, &c).unwrap();
        assert_eq!(messages(&engine), there[..4], "{end}");
        assert!(told.unwrap().contains(&format!("its last entry, of {} bytes, is not complete", end - last)));
    }
    let mut zeros = all.clone();
    zeros[last..].fill(0);
    fs::write(&path, &zeros).unwrap();
    assert_eq!(messages(&opened(&path, &c).unwrap().1), there[..4]);
    // It is whole again after that.
    assert_eq!(opened(&path, &c).unwrap().2, None);

    // Damage anywhere else is not taken for that, and the file stays as it is.
    for at in [0, 30, 40, 60, last - 1, last + 2] {
        let mut damaged = all.clone();
        damaged[at] ^= 0x55;
        fs::write(&path, &damaged).unwrap();
        let error = opened(&path, &c).map(|_| ()).unwrap_err();
        assert!(error.contains("it is damaged at byte") || error.contains("not a journal"), "{at}: {error}");
        assert_eq!(fs::read(&path).unwrap(), damaged);
    }
    fs::write(&path, &all).unwrap();
    let other = Configuration::parse("format = 1", "mcs.toml", &folder).unwrap();
    assert!(opened(&path, &other).map(|_| ()).unwrap_err().ends_with("which the configuration does not have"));
}

/// Where the last entry starts.
fn last_entry(journal: &[u8]) -> usize {
    let mut at = journal.iter().position(|b| *b == b'\n').unwrap() + 1;
    loop {
        let after = at + 12 + u32::from_be_bytes(journal[at..at + 4].try_into().unwrap()) as usize;
        if after == journal.len() {
            return at;
        }
        at = after;
    }
}

#[test]
fn a_journal_gets_short_again() {
    let folder = folder("short");
    let (c, path) = (configuration(&folder), folder.join("journal"));
    let (mut journal, mut engine, _) = opened(&path, &c).unwrap();
    let long = "x".repeat(1 << 20);
    for _ in 0..40 {
        for request in [put(&long), receive(1, false)] {
            assert!(matches!(engine.ask(1, &request, NOW), Outcome::Done(_)));
            engine.leave(1);
            let changes = engine.changes();
            journal.add(&changes, &engine).unwrap();
        }
    }
    assert!(fs::metadata(&path).unwrap().len() < 20 << 20);
    drop(journal);
    let _ = fs::remove_dir_all(&folder);
}
