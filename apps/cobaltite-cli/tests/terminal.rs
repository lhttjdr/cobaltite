//! `cobaltite run` in a terminal, as the desktop application runs programs, and
//! with the settings of a project; and the screen of a compiled program.

mod native;

use std::path::{Path, PathBuf};
use std::process::Output;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::time::{Duration, Instant};

use cobaltite_terminal::{Command, End, Event, Size, Terminal};

const PATIENCE: Duration = Duration::from_secs(60);

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, &[u8])]) -> Folder {
        let root = std::env::temp_dir().join(format!("cobaltite-terminal-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (path, text) in files {
            let file = root.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        Folder(root)
    }

    /// Without a terminal.
    fn run(&self, arguments: &[&str]) -> Output {
        std::process::Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).current_dir(&self.0).output().unwrap()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Free format, with GnuCOBOL's rules.
const PROJECT: &[u8] = b"[source]\nformat = \"free\"\ndialect = \"gc\"\n";

fn program(name: &str, data: &str, statements: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION.\nMAIN.\n{statements}\n"
    )
}

struct Session {
    terminal: Arc<Terminal>,
    events: Receiver<Event>,
    shown: Vec<u8>,
}

impl Session {
    fn new(folder: &Path, arguments: &[&str]) -> Session {
        Session::of(env!("CARGO_BIN_EXE_cobaltite").into(), folder, arguments)
    }

    fn of(program: PathBuf, folder: &Path, arguments: &[&str]) -> Session {
        let command = Command {
            program,
            arguments: arguments.iter().map(Into::into).collect(),
            folder: folder.to_path_buf(),
        };
        let (tell, events) = channel();
        let size = Size { columns: 100, rows: 30 };
        let terminal = Terminal::start(command, size, move |e| drop(tell.send(e))).unwrap();
        Session { terminal: Arc::new(terminal), events, shown: Vec::new() }
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.shown).into_owned()
    }

    fn take(&mut self, output: Vec<u8>) {
        self.terminal.seen(output.len());
        // ConPTY asks where the cursor is, and waits for the answer.
        if output.windows(4).any(|w| w == b"\x1b[6n") {
            self.terminal.write(b"\x1b[1;1R").unwrap();
        }
        self.shown.extend(output);
    }

    fn wait_for(&mut self, text: &str) {
        let until = Instant::now() + PATIENCE;
        while !self.text().contains(text) {
            match self.events.recv_timeout(until.saturating_duration_since(Instant::now())) {
                Ok(Event::Output(o)) => self.take(o),
                other => panic!("{other:?} instead of {text:?} after {:?}", self.text()),
            }
        }
    }

    fn end(&mut self) -> End {
        let until = Instant::now() + PATIENCE;
        loop {
            match self.events.recv_timeout(until.saturating_duration_since(Instant::now())) {
                Ok(Event::Output(o)) => self.take(o),
                Ok(Event::Ended(end)) => return end,
                Err(e) => panic!("{e} after {:?}", self.text()),
            }
        }
    }
}

const LOOP: &str = "PERFORM UNTIL 1 = 2\n CONTINUE\nEND-PERFORM.\nSTOP RUN.";

#[test]
fn asks_and_answers() {
    let ask = program("ASK", "01 N PIC X(10).", "DISPLAY \"名前は?\".\nACCEPT N.\nDISPLAY \"[\" N \"]\".\nMOVE 5 TO RETURN-CODE.\nSTOP RUN.");
    let f = Folder::new("ask", &[("cobaltite.toml", PROJECT), ("ASK.cbl", ask.as_bytes())]);
    let mut s = Session::new(&f.0, &["run", "--project", ".", "ASK.cbl"]);
    s.wait_for("名前は?");
    // The system corrects it.
    s.terminal.write("中文X\x7f\r".as_bytes()).unwrap();
    s.wait_for("[中文    ]");
    assert_eq!(s.end(), End::Code(5));
}

#[test]
fn stops() {
    let f = Folder::new("stop", &[("cobaltite.toml", PROJECT), ("L.cbl", program("L", "", &format!("DISPLAY \"GO\".\n{LOOP}")).as_bytes())]);
    for with_key in [false, true] {
        let mut s = Session::new(&f.0, &["run", "--project", ".", "L.cbl"]);
        s.wait_for("GO");
        match with_key {
            true => s.terminal.write(b"\x03").unwrap(),
            false => s.terminal.stop(),
        }
        assert_eq!(s.end(), End::Stopped, "with Ctrl+C: {with_key}");
        // There is nobody to give it to.
        s.terminal.write(b"x").unwrap();
        s.terminal.stop();
    }
}

#[test]
fn waits_until_it_was_shown() {
    let endless = program("E", "", "PERFORM UNTIL 1 = 2\n DISPLAY \"0123456789012345678901234567890123456789\"\nEND-PERFORM.\nSTOP RUN.");
    let f = Folder::new("endless", &[("cobaltite.toml", PROJECT), ("E.cbl", endless.as_bytes())]);
    let mut s = Session::new(&f.0, &["run", "--project", ".", "E.cbl"]);
    s.wait_for("0123456789");
    // Nothing is told to be seen from here on.
    let mut unseen = 0;
    loop {
        match s.events.recv_timeout(Duration::from_secs(5)) {
            Ok(Event::Output(o)) => unseen += o.len(),
            Err(RecvTimeoutError::Timeout) => break,
            other => panic!("{other:?}"),
        }
        assert!(unseen < 1024 * 1024, "it goes on");
    }
    assert!(unseen > 0);
    s.terminal.stop();
    assert_eq!(s.end(), End::Stopped);
}

#[test]
fn shows_any_bytes_and_errors_in_red() {
    let odd = program("ODD", "01 X PIC X VALUE X\"FF\".\n01 T PIC X(3) VALUE \"abc\".\n01 N REDEFINES T PIC 9(3).\n01 Z PIC 9 VALUE 0.", "DISPLAY \"<\" X \">\".\nCALL \"NOWHERE\".\nSTOP RUN.");
    let f = Folder::new("odd", &[("cobaltite.toml", PROJECT), ("ODD.cbl", odd.as_bytes())]);
    let mut s = Session::new(&f.0, &["run", "--project", ".", "ODD.cbl"]);
    s.wait_for("<\u{FFFD}>");
    assert_eq!(s.end(), End::Code(3));
    let text = s.text();
    assert!(text.contains("\x1b[31m") && text.contains("ODD.cbl:"), "{text:?}");
    // A file gets them as they are, without colours.
    let out = f.run(&["run", "--project", ".", "ODD.cbl"]);
    assert!(out.stdout.starts_with(b"<\xFF>"), "{out:?}");
    assert!(!out.stderr.contains(&0x1b), "{out:?}");
}

#[test]
fn settings_of_the_project() {
    let config = b"[source]\nformat = \"auto\"\ndialect = \"gc\"\n[copybooks]\npaths = [\"copy\"]\nextensions = [\"inc\"]\n\
                   [[override]]\nfiles = \"sub/**\"\nformat = \"fixed\"\nencoding = \"Shift_JIS\"\n";
    let main = program("MAIN", "COPY TEXTS.", "DISPLAY T.\nCALL \"SUB\".\nSTOP RUN.");
    let sub = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. SUB.\n       PROCEDURE DIVISION.\n      * \u{65E5}\n           DISPLAY \"SUB\".\n           GOBACK.\n";
    // That of Shift_JIS.
    let sub: Vec<u8> = sub.chars().flat_map(|c| if c.is_ascii() { vec![c as u8] } else { vec![0x93, 0xFA] }).collect();
    let files: &[(&str, &[u8])] =
        &[("cobaltite.toml", config), ("MAIN.cbl", main.as_bytes()), ("sub/SUB.cbl", &sub), ("copy/TEXTS.inc", b"01 T PIC X(4) VALUE \"COPY\".\n")];
    let f = Folder::new("settings", files);
    let out = f.run(&["run", "--project", ".", "MAIN.cbl", "sub/SUB.cbl"]);
    assert_eq!(String::from_utf8_lossy(&out.stdout).replace('\r', ""), "COPY\nSUB\n", "{out:?}");
    assert_eq!(out.status.code(), Some(0));

    std::fs::write(f.0.join("copy/TEXTS.inc"), "01 T PIC X(4) VALUE \"COPY\".\n01 P POINTER-32 OCCURS.\n").unwrap();
    let out = f.run(&["run", "--project", ".", "MAIN.cbl"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");

    let text = |o: Output| String::from_utf8(o.stderr).unwrap();
    let both = text(f.run(&["run", "--project", ".", "--dialect", "IBM", "MAIN.cbl"]));
    assert!(both.starts_with("--dialect cannot be used together with --project"), "{both}");
    assert!(text(f.run(&["parse", "--project", ".", "MAIN.cbl"])).starts_with("--project is only for"));
    // Java translates each file by its own settings, as `run` reads it (T0372): SUB in fixed format and
    // Shift_JIS, whose literal has the bytes of 日 there (X'93FA', octal escapes in Java), and MAIN in UTF-8.
    std::fs::write(f.0.join("copy/TEXTS.inc"), "01 T PIC X(4) VALUE \"COPY\".\n").unwrap();
    let shown = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. SUB.\n       PROCEDURE DIVISION.\n           DISPLAY \"\u{65E5}\".\n           GOBACK.\n";
    let shown: Vec<u8> = shown.chars().flat_map(|c| if c.is_ascii() { vec![c as u8] } else { vec![0x93, 0xFA] }).collect();
    std::fs::write(f.0.join("sub/SUB.cbl"), shown).unwrap();
    let out = f.run(&["java", "--project", ".", "-o", "mixed", "MAIN.cbl", "sub/SUB.cbl"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(std::fs::read_to_string(f.0.join("mixed/Sub.java")).unwrap().contains("\\223\\372"));
    assert!(std::fs::read_to_string(f.0.join("mixed/Main.java")).unwrap().contains("COPY"));
    // Two encodings other than UTF-8: GBK for the project, whose 中 is X'D6D0', and Shift_JIS for SUB; the literals
    // of each have the bytes of its own.
    let gbk = String::from_utf8_lossy(config).replace("dialect = \"gc\"\n", "dialect = \"gc\"\nencoding = \"GBK\"\n");
    std::fs::write(f.0.join("cobaltite.toml"), gbk).unwrap();
    let wide = program("WIDE", "", "DISPLAY \"\u{4E2D}\".\nCALL \"SUB\".\nSTOP RUN.");
    let wide: Vec<u8> = wide.chars().flat_map(|c| if c.is_ascii() { vec![c as u8] } else { vec![0xD6, 0xD0] }).collect();
    std::fs::write(f.0.join("WIDE.cbl"), wide).unwrap();
    let out = f.run(&["java", "--project", ".", "-o", "two", "WIDE.cbl", "sub/SUB.cbl"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(std::fs::read_to_string(f.0.join("two/Wide.java")).unwrap().contains("\\326\\320"));
    assert!(std::fs::read_to_string(f.0.join("two/Sub.java")).unwrap().contains("\\223\\372"));
    std::fs::write(f.0.join("sub/SUB.cbl"), program("SUB", "", "DISPLAY \"SUB\".\nGOBACK.")).unwrap();
    std::fs::write(f.0.join("cobaltite.toml"), "[source]\nformat = \"free\"\ndialect = \"gc\"\n[copybooks]\npaths = [\"copy\"]\nextensions = [\"inc\"]\n").unwrap();
    let out = f.run(&["java", "--project", ".", "-o", "java", "MAIN.cbl", "sub/SUB.cbl"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(std::fs::read_to_string(f.0.join("java/Main.java")).unwrap().contains("COPY"));
    std::fs::write(f.0.join("cobaltite.toml"), "[source]\nformat = \"round\"\n").unwrap();
    let wrong = text(f.run(&["run", "--project", ".", "MAIN.cbl"]));
    assert!(wrong.contains("cobaltite.toml: line 2"), "{wrong}");
}

/// Each dialect which programs can be executed for, by its name in the settings.
#[test]
fn dialects_of_the_project() {
    // Only the size of a binary item tells them apart here.
    let sizes = program("S", "01 B PIC S9(2) COMP.\n01 N PIC 9(4).", "MOVE FUNCTION LENGTH(B) TO N.\nDISPLAY N.\nSTOP RUN.");
    let plain = program("S", "01 N PIC 9(4) VALUE 7.", "ADD 1 TO N.\nDISPLAY N.\nSTOP RUN.");
    for (dialect, source, expected) in [("ibm", &sizes, "0002"), ("gc", &sizes, "0001"), ("mf", &sizes, "0001"), ("iso:1985", &plain, "0008")] {
        let config = format!("[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n");
        let f = Folder::new(&format!("dialect-{}", dialect.replace(':', "")), &[("cobaltite.toml", config.as_bytes()), ("S.cbl", source.as_bytes())]);
        let out = f.run(&["run", "--project", ".", "S.cbl"]);
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim_end(), expected, "{dialect}: {out:?}");
        // With arguments, and with a description.
        assert_eq!(f.run(&["run", "--project", ".", "S.cbl", "--", "a b"]).status.code(), Some(0));
        std::fs::write(f.0.join("in.toml"), "format = 1\n").unwrap();
        assert_eq!(f.run(&["run", "--project", ".", "--input", "in.toml", "S.cbl"]).stdout, out.stdout);
    }
}

/// ACCEPT and DISPLAY on the screen of the terminal, by the rules of Micro Focus: with
/// `cobaltite run`, and the same as a compiled program, when there is clang to compile it.
#[test]
fn the_screen() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. SCR.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n\
                  SPECIAL-NAMES.\nCRT STATUS IS S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC X(5).\n\
                  01 S.\n 05 S1 PIC X.\n 05 S2 PIC 99 COMP-X.\n 05 S3 PIC X.\n01 K PIC 99.\n01 F PIC 99 COMP-X VALUE 1.\n01 G.\n 05 G1 PIC 99 COMP-X VALUE 1.\n 05 G2 PIC X VALUE \"1\".\n 05 G3 PIC 99 COMP-X VALUE 0.\n 05 G4 PIC 99 COMP-X VALUE 11.\nPROCEDURE DIVISION.\n\
                  DISPLAY \"Name:\" AT 0203 WITH HIGHLIGHT.\nACCEPT N AT 0210.\nDISPLAY \"[\" AT 0401 N \"]\".\n\
                  CALL X\"AF\" USING F G.\n\
                  DISPLAY \"Key:\" AT 0501.\nACCEPT N AT 0510.\nMOVE S2 TO K.\nDISPLAY \"<\" AT 0601 S1 K \">\".\nMOVE 4 TO RETURN-CODE.\nSTOP RUN.\n";
    let config = b"[source]\nformat = \"free\"\ndialect = \"mf\"\n";
    let f = Folder::new("screen", &[("cobaltite.toml", config), ("SCR.cbl", source.as_bytes())]);
    let program = f.0.join(if cfg!(windows) { "scr.exe" } else { "scr" });
    let mut sessions = vec![("run", Session::new(&f.0, &["run", "--project", ".", "SCR.cbl"]))];
    match native::options() {
        Ok(options) => {
            let mut compile = vec!["compile"];
            compile.extend(options.iter().map(String::as_str));
            compile.extend(["--project", ".", "SCR.cbl", "-o", program.to_str().unwrap()]);
            let out = f.run(&compile);
            assert_eq!(out.status.code(), Some(0), "{out:?}");
            sessions.push(("compiled", Session::of(program, &f.0, &[])));
        }
        Err(why) => eprintln!("Only run: {why}."),
    }
    for (what, mut s) in sessions {
        s.wait_for("Name:");
        s.terminal.write(b"ab\r").unwrap();
        s.wait_for("[ab   ]");
        s.wait_for("Key:");
        // F3, as xterm sends it.
        s.terminal.write(b"c\x1bOR").unwrap();
        s.wait_for("<103>");
        assert_eq!(s.end(), End::Code(4), "{what}: {:?}", s.text());
    }
}
