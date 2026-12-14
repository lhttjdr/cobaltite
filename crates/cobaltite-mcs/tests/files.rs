//! The configuration, and the files which stand for devices.

use std::path::Path;

use cobaltite_mcs::{Advance, Configuration, Control, End, From, Local, Message, Moment, Names, Page, Position, Request, Route, Segment, To};

#[track_caller]
fn wrong(text: &str, expected: &str) {
    let error = Configuration::parse(&format!("format = 1\n{text}"), "m.toml", Path::new("")).unwrap_err();
    assert_eq!(error.to_string(), format!("m.toml, {expected}"));
}

#[test]
fn configuration() {
    // Both ways to write a list, and destinations before what they name.
    let text = "format = 1\n[[destinations]]\nname = 'D'\nqueue = ['Q', 'A']\nsource = 'T'\n[[destinations]]\nname = 'P'\nfile = 'p.txt'\n\
                [[queues]]\nname = ['Q', 'A']\nkey = 'SECRET'\n[[terminals]]\nname = 'T'\nenabled = false\n";
    let c = Configuration::parse(text, "m.toml", Path::new("folder")).unwrap();
    assert_eq!(c.destinations[0].route, Route::Queue { queue: 0, source: "T".into() });
    assert_eq!(c.destinations[1].route, Route::File { path: Path::new("folder").join("p.txt"), width: 80 });
    assert!(c.queues[0].enabled && !c.terminals[0].enabled);
    assert!(c.queues[0].key.as_ref().is_some_and(|k| k.is("SECRET    ") && !k.is("secret")));
    // Keys do not get into what is shown.
    assert!(!format!("{c:?}").contains("SECRET"));
}

#[test]
fn what_is_wrong_with_it() {
    wrong("queues = 1", "line 2: queues must be a list of tables: [[queues]]");
    wrong("queues = [{ key = 'K' }]", "line 2: a queue must have a name");
    wrong("queues = [{ name = 'LONGER THAN 12' }]", "line 2: name must be a text of 1 to 12 characters of ASCII");
    wrong("queues = [{ name = ['A', 'B', 'C', 'D', 'E'] }]", "line 2: name must have 1 to 4 names");
    wrong("queues = [{ name = 'Q' }, { name = ['Q'] }]", "line 2: there are two queues Q");
    wrong("queues = [{ name = 'Q', key = 'ELEVEN CHAR' }]", "line 2: key must be a text of 1 to 10 characters");
    wrong("queues = [{ name = 'Q', file = 'x' }]", "line 2: file is not something which a queue has");
    wrong("terminals = [{ name = 'T', enabled = 1 }]", "line 2: enabled must be true or false");
    wrong("destinations = [{ name = 'D', queue = 'Q' }]", "line 2: there is no queue Q");
    wrong("queues = [{ name = 'Q' }]\ndestinations = [{ name = 'D', queue = 'Q', file = 'f' }]", "line 3: D cannot have both a queue and a file");
    wrong("queues = [{ name = 'Q' }]\ndestinations = [{ name = 'D', queue = 'Q', source = 'T' }]", "line 3: there is no terminal T");
    wrong("destinations = [{ name = 'D', width = 80 }]", "line 2: width is only for a destination with file");
    wrong("capacity = 0", "line 2: capacity must be a number from 1 to 1000000");
    wrong("passwords = 1", "line 2: passwords is not something which a message control system has");
}

fn message(text: &str, position: Position) -> Message {
    Message { segments: vec![Segment { text: text.into(), position }], ..Message::default() }
}

#[test]
fn pages() {
    let at = |before, advance, replaces| Position { before, advance, replaces };
    let mut page = Page::new(10);
    let mut out = String::new();
    for (text, position) in [
        ("first", Position::default()),
        // Over what is there; its spaces leave that to be seen.
        ("  X", at(false, Advance::Lines(0), false)),
        ("new", at(false, Advance::Lines(0), true)),
        ("two", at(false, Advance::Lines(2), false)),
        ("before", at(true, Advance::Page, false)),
        ("longer than a line", at(true, Advance::Lines(1), false)),
    ] {
        out += &String::from_utf8(page.show(&message(text, position))).unwrap();
        if text == "  X" {
            assert_eq!(page.line(), b"fiXst");
        }
    }
    assert_eq!((out.as_str(), page.line()), ("\nnew\n\nbefore\n\x0Clonger tha\nn a line\n", &b""[..]));
}

#[test]
fn files_and_what_is_left() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("files");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let text = "format = 1\nqueues = [{ name = 'Q' }]\ndestinations = [{ name = 'P', file = 'p.txt' }, { name = 'OFF', file = 'off.txt', enabled = false }, { name = 'D' }]";
    let c = Configuration::parse(text, "m.toml", &folder).unwrap();
    let mut l = Local::new(&c, Moment::default(), None).unwrap();
    let q = Names::from(["Q", "", "", ""].map(String::from));
    l.put(From::Queue(q), "", vec![b"nobody receives it".to_vec()], false).unwrap();
    let mut send = |to: &str, text: &str, advance, replaces| {
        let position = Position { before: false, advance, replaces };
        let to = To::Destinations(vec![to.into()]);
        l.ask(Request::Send { to, text: Some(text.into()), too_long: false, end: End::Message, position }).unwrap();
    };
    send("P", "one", Advance::Lines(0), false);
    send("P", "a longer one", Advance::Lines(1), false);
    // The line in the file gets shorter.
    send("P", "short", Advance::Lines(0), true);
    send("OFF", "x", Advance::Lines(1), false);
    send("D", "x", Advance::Lines(1), false);
    send("D", "x", Advance::Lines(1), false);
    assert_eq!(std::fs::read_to_string(folder.join("p.txt")).unwrap(), "one\nshort");
    assert_eq!(l.left(), [
        "1 message in the queue Q, which the program did not receive",
        "1 message sent to OFF, which nobody took",
        "2 messages sent to D, which nobody took",
    ]);
}
