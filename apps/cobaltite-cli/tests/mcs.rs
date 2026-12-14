//! `mcs`: programs in different processes which exchange messages.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// Nothing takes as long as that, unless it hangs.
const LIMIT: Duration = Duration::from_secs(60);

struct Place(PathBuf);

impl Place {
    fn new(name: &str) -> Place {
        let folder = std::env::temp_dir().join(format!("cobaltite-mcs-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        Place(folder)
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    fn start(&self, arguments: &[&str]) -> Process {
        let mut command = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        command.args(arguments).current_dir(&self.0).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        Process(Some(command.spawn().unwrap()))
    }

    /// The exit status, and what it shows.
    fn run(&self, arguments: &[&str]) -> (i32, String, String) {
        self.start(arguments).end()
    }

    /// Starts one, for which any free port will do, and gives its address.
    fn service(&self) -> (Process, String) {
        let mut service = self.start(&["mcs", "--config", "mcs.toml", "--listen", "127.0.0.1:0"]);
        let out = service.0.as_mut().unwrap().stdout.take().unwrap();
        let (tell, told) = std::sync::mpsc::channel();
        thread::spawn(move || {
            let mut text = String::new();
            let _ = BufReader::new(out).read_line(&mut text);
            let _ = tell.send(text);
        });
        let line = told.recv_timeout(LIMIT).expect("it does not start");
        match line.trim().strip_prefix("Listening on ") {
            Some(address) => (service, address.to_string()),
            None => panic!("{line:?}: {}", service.stop()),
        }
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// One which does not outlive the test.
struct Process(Option<Child>);

impl Process {
    fn has_ended(&mut self) -> bool {
        self.0.as_mut().unwrap().try_wait().unwrap().is_some()
    }

    fn end(mut self) -> (i32, String, String) {
        self.0.as_mut().unwrap().stdin.take();
        let start = Instant::now();
        while !self.has_ended() {
            if start.elapsed() > LIMIT {
                panic!("it hangs: {}", self.stop());
            }
            thread::sleep(Duration::from_millis(10));
        }
        let Output { status, stdout, stderr } = self.0.take().unwrap().wait_with_output().unwrap();
        let text = |b: Vec<u8>| String::from_utf8(b).unwrap().replace("\r\n", "\n");
        (status.code().unwrap_or(-1), text(stdout), text(stderr))
    }

    /// Gives its messages.
    fn stop(&mut self) -> String {
        let Some(mut child) = self.0.take() else { return String::new() };
        let _ = child.kill();
        let _ = child.wait();
        let mut text = String::new();
        if let Some(mut e) = child.stderr.take() {
            let _ = e.read_to_string(&mut text);
        }
        text
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        self.stop();
    }
}

const MCS: &str = "format = 1
queues = [{ name = ['ORDERS', 'EAST'], key = 'TOPSECRET' }, { name = 'REPLIES' }]
terminals = [{ name = 'T1' }]
destinations = [
  { name = 'ORDERS', queue = ['ORDERS', 'EAST'], source = 'T1' },
  { name = 'ANSWER', queue = 'REPLIES' },
  { name = 'SCREEN' },
  { name = 'PRINTER', file = 'printer.txt' },
]
";

/// Waits for orders, and answers each of them until there is one with END.
const SERVER: &str = "IDENTIFICATION DIVISION.
PROGRAM-ID. SERVER.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC X(20).
01 GOT PIC X(4) VALUE 'GOT '.
COMMUNICATION SECTION.
CD I FOR INPUT SYMBOLIC QUEUE IS IQ SYMBOLIC SUB-QUEUE-1 IS IQ1 SYMBOLIC SOURCE IS ISRC TEXT LENGTH IS ILEN STATUS KEY IS ISTAT.
CD O FOR OUTPUT DESTINATION COUNT IS OCNT TEXT LENGTH IS OLEN STATUS KEY IS OSTAT DESTINATION TABLE OCCURS 2 TIMES SYMBOLIC DESTINATION IS ODEST.
PROCEDURE DIVISION.
MAIN SECTION.
    DISPLAY 'READY'.
    MOVE 2 TO OCNT. MOVE 'ANSWER' TO ODEST(1). MOVE 'PRINTER' TO ODEST(2).
    PERFORM ANSWERING UNTIL X = 'END'.
    STOP RUN.
ANSWERING SECTION.
    MOVE SPACES TO X. MOVE 'ORDERS' TO IQ. MOVE SPACES TO IQ1.
    RECEIVE I MESSAGE INTO X.
    DISPLAY ISTAT ' ' IQ1 ISRC X.
    MOVE 4 TO OLEN. SEND O FROM GOT.
    MOVE ILEN TO OLEN. SEND O FROM X WITH EMI.
";

const CLIENT: &str = "IDENTIFICATION DIVISION.
PROGRAM-ID. CLIENT.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 X PIC X(20).
COMMUNICATION SECTION.
CD I FOR INPUT SYMBOLIC QUEUE IS IQ SYMBOLIC SUB-QUEUE-1 IS IQ1 TEXT LENGTH IS ILEN STATUS KEY IS ISTAT.
CD O FOR OUTPUT DESTINATION COUNT IS OCNT TEXT LENGTH IS OLEN STATUS KEY IS OSTAT SYMBOLIC DESTINATION IS ODEST.
PROCEDURE DIVISION.
MAIN SECTION.
    MOVE 1 TO OCNT. MOVE 'ORDERS' TO ODEST.
    MOVE 'TEN APPLES' TO X. MOVE 10 TO OLEN. PERFORM ASKING.
    MOVE 'END' TO X. MOVE 3 TO OLEN. PERFORM ASKING.
    STOP RUN.
ASKING SECTION.
    SEND O FROM X WITH EMI.
    MOVE SPACES TO X. MOVE 'REPLIES' TO IQ. MOVE SPACES TO IQ1.
    RECEIVE I MESSAGE INTO X.
    DISPLAY ISTAT ' ' X.
";

#[test]
fn programs_in_two_processes() {
    let p = Place::new("two");
    p.write("mcs.toml", MCS);
    p.write("server.cob", SERVER);
    p.write("client.cob", CLIENT);
    let (mut service, address) = p.service();
    let start = |program| p.start(&["run", "--format", "FREE", "--dialect", "GC", "--mcs", &address, program]);
    // It really waits, as there is nothing yet.
    let mut server = start("server.cob");
    thread::sleep(Duration::from_millis(1500));
    assert!(!server.has_ended(), "{}", server.stop());
    let client = start("client.cob").end();
    assert_eq!(client, (0, "00 GOT TEN APPLES      \n00 GOT END             \n".into(), String::new()));
    let text = "READY\n00 EAST        T1          TEN APPLES          \n00 EAST        T1          END                 \n";
    assert_eq!(server.end(), (0, text.into(), String::new()));
    assert_eq!(std::fs::read_to_string(p.0.join("printer.txt")).unwrap(), "\nGOT TEN APPLES\nGOT END");
    // Two of them with the same messages would not do.
    let (code, _, messages) = p.run(&["mcs", "--config", "mcs.toml", "--listen", "127.0.0.1:0"]);
    assert!(code == 1 && messages.contains("another service uses this journal"), "{messages}");
    assert_eq!(service.stop(), "");
}

#[test]
fn terminals_and_a_restart() {
    let p = Place::new("restart");
    p.write("mcs.toml", MCS);
    let (mut service, address) = p.service();
    let send = |address: &str, arguments: &[&str]| p.run(&[&["mcs", "send", "--mcs", address][..], arguments].concat());
    let nothing = (0, String::new(), String::new());
    assert_eq!(send(&address, &["--queue", "ORDERS/EAST", "--source", "T1", "TEN ", "PEARS"]), nothing);
    let (_, _, messages) = send(&address, &["--queue", "ORDERS", "X"]);
    assert_eq!(messages, "The message was not accepted: there is no queue ORDERS\n");
    // Each line is a message.
    let mut lines = p.start(&["mcs", "send", "--mcs", &address, "--queue", "ORDERS/EAST"]);
    lines.0.as_mut().unwrap().stdin.as_mut().unwrap().write_all(b"ONE PLUM\r\nEND\n").unwrap();
    assert_eq!(lines.end(), nothing);
    // Without asking whether it is ready for that.
    service.stop();
    let (code, _, messages) = send(&address, &["--queue", "ORDERS/EAST", "LOST"]);
    assert!(code == 1 && messages.starts_with(&format!("no connection to the message control system at {address}: ")), "{messages}");

    // As if it had stopped while it wrote.
    let journal = p.0.join("mcs.toml.journal");
    std::fs::OpenOptions::new().append(true).open(&journal).unwrap().write_all(b"\0\0").unwrap();
    let (mut service, address) = p.service();
    p.write("server.cob", &SERVER.replace("SEND O FROM GOT.", "").replace("'PRINTER'", "'SCREEN'"));
    let (code, out, messages) = p.run(&["run", "--format", "FREE", "--dialect", "GC", "--mcs", &address, "server.cob"]);
    let text = "READY\n00 EAST        T1          TEN PEARS           \n00 EAST                    ONE PLUM            \n\
                00 EAST                    END                 \n";
    assert_eq!((code, out.as_str(), messages.as_str()), (0, text, ""));
    let receive = |to: &str| p.run(&["mcs", "receive", "--mcs", &address, "--destination", to, "--width", "5"]);
    assert_eq!(receive("SCREEN"), (0, "\nTEN P\nEARS\nONE P\nLUM\nEND\n".into(), String::new()));
    assert_eq!(receive("SCREEN"), nothing);
    assert_eq!(receive("ORDERS"), (1, String::new(), "what is sent to ORDERS goes to a queue\n".into()));
    let told = service.stop();
    assert!(told.contains("its last entry, of 2 bytes, is not complete"), "{told}");
    // Keys are nowhere but in the configuration.
    assert!(!told.contains("TOPSECRET") && !String::from_utf8_lossy(&std::fs::read(journal).unwrap()).contains("TOPSECRET"));
}

#[test]
fn what_is_wrong() {
    let p = Place::new("wrong");
    p.write("mcs.toml", MCS);
    p.write("client.cob", CLIENT);
    let error = |arguments: &[&str], expected: &str| {
        let (code, _, messages) = p.run(arguments);
        assert!(code == 2 && messages.contains(expected), "{arguments:?}: {code} {messages}");
    };
    error(&["mcs", "--listen", "127.0.0.1:0"], "mcs needs --config");
    error(&["mcs", "--config", "none.toml"], "none.toml: ");
    error(&["mcs", "start"], "start is not something which mcs can do");
    error(&["mcs", "send", "X"], "send needs either --queue or --terminal.");
    error(&["mcs", "receive", "--terminal", "T1", "--width", "0"], "--width must be a number of characters.");
    error(&["mcs", "receive", "--now"], "Unknown option: --now");
    error(&["run", "--started-by", "Q", "client.cob"], "--started-by needs --mcs.");
    let run = |mcs: &str, dialect: &str| p.run(&["run", "--format", "FREE", "--dialect", dialect, "--mcs", mcs, "client.cob"]);
    // In this process nobody answers.
    let (code, _, messages) = run("mcs.toml", "GC");
    assert!(code == 3 && messages.contains("the program waits for a message, but there is none"), "{messages}");
    assert!(messages.contains("not used: 1 message in the queue ORDERS/EAST, which the program did not receive"), "{messages}");
    let (_, _, messages) = run("127.0.0.1:1", "GC");
    assert!(messages.starts_with("no connection to the message control system at 127.0.0.1:1: "), "{messages}");
    let (_, _, messages) = run("mcs.toml", "IBM");
    assert!(messages.contains("does not have the communication module"), "{messages}");
}
