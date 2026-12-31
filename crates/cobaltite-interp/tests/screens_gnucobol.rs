//! ACCEPT and DISPLAY on the screen by the rules of GnuCOBOL: each case of
//! `tools/screens/cases.txt` either shows what cobc 3.2 showed (`tools/screens/gnucobol.out`),
//! or is refused. Nothing here needs a terminal.

use std::collections::{BTreeMap, VecDeque};
use std::io;
use std::time::Duration;

use cobaltite_interp::{run_in, Failure, Terminal, Waited, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_runtime::screen::gnucobol::PLAIN;
use cobaltite_runtime::screen::{Key, Look, Screen};
use cobaltite_semantics::Dialect;

const CASES: &[u8] = include_bytes!("../../../tools/screens/cases.txt");
const RECORDS: &[u8] = include_bytes!("../../../tools/screens/gnucobol.out");

/// The parts of each, by their names.
fn parsed(file: &[u8]) -> Vec<(String, Vec<String>)> {
    let text = String::from_utf8_lossy(file).replace('\r', "");
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for line in text.lines() {
        match line.strip_prefix("## ") {
            Some(name) => out.push((name.trim().to_string(), Vec::new())),
            None => {
                if let Some(last) = out.last_mut() {
                    last.1.push(line.to_string());
                }
            }
        }
    }
    out
}

fn parts_of(lines: &[String]) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    let mut part = String::new();
    for line in lines {
        if let Some(rest) = line.strip_prefix('@') {
            let (name, text) = rest.split_once(' ').unwrap_or((rest, ""));
            part = name.to_string();
            out.insert(part.clone(), text.to_string());
        } else if !line.trim().is_empty() {
            out.get_mut(&part).expect("a part").push_str(&format!("\n{line}"));
        }
    }
    out
}

/// As `measure.py` makes it, but it ends at once.
fn source(c: &BTreeMap<String, String>) -> String {
    let mut text = String::from("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\n");
    if let Some(special) = c.get("special") {
        text += &format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n{special}.\n");
    }
    text += &format!("DATA DIVISION.\nWORKING-STORAGE SECTION.\n{}\n", c.get("data").map_or("", |d| d));
    if let Some(screen) = c.get("screen") {
        text += &format!("SCREEN SECTION.\n{screen}\n");
    }
    text + &format!("PROCEDURE DIVISION.\n{}\nSTOP RUN.\n", c["code"])
}

fn lowered(source: &str) -> Result<Vec<cobaltite_ir::Program>, String> {
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    }
    let results = PARSER.with(|p| p.parse_string(source));
    if !results.valid {
        return Err(format!("{:?}", results.errors));
    }
    let options = cobaltite_semantics::Options::of(Dialect::GnuCobol);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>().join("; "))
}

/// The keys of each stage, as `measure.py` takes them.
fn stages(keys: &str) -> Vec<Vec<Key>> {
    keys.split('|')
        .map(|stage| {
            let mut out = Vec::new();
            let mut rest = stage.trim_matches(' ');
            while let Some(c) = rest.chars().next() {
                if c != '{' {
                    out.push(Key::Character(c));
                    rest = &rest[c.len_utf8()..];
                    continue;
                }
                let end = rest.find('}').unwrap();
                let name = rest[1..end].to_lowercase();
                rest = &rest[end + 1..];
                out.push(match name.as_str() {
                    // As a terminal gives them (`key_of` of cobaltite-console).
                    "ctrlhome" | "ctrlend" => Key::Unused,
                    "ctrlt" => Key::InsertMode,
                    "enter" => Key::Enter,
                    "tab" => Key::Tab,
                    "backtab" => Key::BackTab,
                    "left" => Key::Left,
                    "right" => Key::Right,
                    "up" => Key::Up,
                    "down" => Key::Down,
                    "home" => Key::Home,
                    "end" => Key::End,
                    "backspace" => Key::Backspace,
                    "delete" => Key::Delete,
                    "insert" => Key::Insert,
                    "space" => Key::Character(' '),
                    "esc" => Key::Function(0),
                    "pgup" => Key::Function(53),
                    "pgdn" => Key::Function(54),
                    // By the numbers of Micro Focus, with which terminals give them.
                    f => match f[1..].parse::<u8>().unwrap() {
                        n @ 1..=10 => Key::Function(n),
                        n @ 11..=12 => Key::Function(n + 80),
                        n @ 13..=22 => Key::Function(n - 2),
                        n => Key::Function(n + 70),
                    },
                });
            }
            out
        })
        .collect()
}

fn colours(l: &Look) -> String {
    let marks = [(l.blinks, " blink"), (l.is_bold, " bold"), (l.is_dim, " dim"), (l.is_reverse, " reverse"), (l.is_underlined, " underline")];
    let marks: String = marks.iter().filter(|m| m.0).map(|m| m.1).collect();
    format!("{} on {}{marks}", l.foreground, l.background)
}

/// As `measure.py` writes it.
fn picture(screen: Option<&Screen>, stage: usize, bells: usize) -> String {
    let mut out = format!("--- {stage}{}\n", if bells > 0 { format!(" bell {bells}") } else { String::new() });
    let Some(screen) = screen else { return out + "cursor 1,1\n" };
    let columns = screen.columns();
    out += &format!("cursor {},{}\n", screen.cursor / columns + 1, screen.cursor % columns + 1);
    let mut rows: Vec<String> = screen.rows().map(|r| String::from_utf8_lossy(&r.iter().map(|c| c.byte).collect::<Vec<_>>()).trim_end().to_string()).collect();
    while rows.last().is_some_and(|r| r.is_empty()) {
        rows.pop();
    }
    rows.iter().for_each(|r| out += &format!("|{r}\n"));
    for (line, row) in screen.rows().enumerate() {
        let mut at = 0;
        for run in row.chunk_by(|a, b| a.look == b.look) {
            if run[0].look != PLAIN {
                out += &format!("{},{}-{}: {}\n", line + 1, at + 1, at + run.len(), colours(&run[0].look));
            }
            at += run.len();
        }
    }
    out
}

/// Types the keys of each stage, and takes a picture when they are all typed.
struct Recorder {
    stages: VecDeque<Vec<Key>>,
    keys: VecDeque<Key>,
    pictures: Vec<String>,
    screen: Option<Screen>,
    bells: usize,
    /// After the last stage, a TIMEOUT ends.
    waits: bool,
}

impl Recorder {
    fn take_picture(&mut self) {
        self.pictures.push(picture(self.screen.as_ref(), self.pictures.len(), self.bells));
        self.bells = 0;
    }
}

impl Terminal for Recorder {
    fn size(&self) -> io::Result<(usize, usize)> {
        Ok((25, 80))
    }

    fn show(&mut self, screen: &Screen) -> io::Result<()> {
        self.screen = Some(screen.clone());
        Ok(())
    }

    fn bell(&mut self) -> io::Result<()> {
        self.bells += 1;
        Ok(())
    }

    fn key(&mut self) -> io::Result<Option<Key>> {
        loop {
            if let Some(key) = self.keys.pop_front() {
                return Ok(Some(key));
            }
            self.take_picture();
            match self.stages.pop_front() {
                Some(keys) => self.keys = keys.into(),
                None => return Ok(None),
            }
        }
    }

    fn key_within(&mut self, _: Duration) -> io::Result<Waited> {
        if self.keys.is_empty() && self.stages.is_empty() && self.waits {
            return Ok(Waited::Late);
        }
        Ok(match self.key()? {
            Some(key) => Waited::Key(key),
            None => Waited::Over,
        })
    }
}

enum Outcome {
    Same,
    Refused(String),
    /// What cobc does depends on the environment.
    NotHere(&'static str),
    Wrong(String),
}

fn outcome(lines: &[String], record: &[String]) -> Outcome {
    let c = parts_of(lines);
    let expected: String = record.iter().filter(|l| !l.is_empty()).map(|l| format!("{l}\n")).collect();
    if c.contains_key("env") {
        return Outcome::NotHere("settings of the environment");
    }
    let programs = match lowered(&source(&c)) {
        Ok(p) => p,
        Err(e) => return Outcome::Refused(e),
    };
    if expected.starts_with("refused") {
        return Outcome::Wrong(format!("cobc refuses it, as {expected}"));
    }
    let stages: VecDeque<Vec<Key>> = c.get("keys").map_or_else(VecDeque::new, |k| stages(k).into());
    let count = stages.len() + 1;
    // Without the screen, what is typed is a line of the standard input, which the terminal shows.
    let typed: Option<Vec<String>> = stages
        .iter()
        .map(|keys| {
            keys.iter()
                .map(|k| match k {
                    Key::Character(c) => Some(c.to_string()),
                    Key::Enter => Some("\n".to_string()),
                    _ => None,
                })
                .collect()
        })
        .collect();
    let input = typed.as_ref().map_or(String::new(), |t| t.concat()).into_bytes();
    let mut input = &input[..];
    let mut recorder = Recorder { stages, keys: VecDeque::new(), pictures: Vec::new(), screen: None, bells: 0, waits: c.contains_key("wait") };
    let (mut out, mut errors) = (Vec::new(), Vec::new());
    let world = World {
        input: &mut input,
        out: &mut out,
        errors: &mut errors,
        now: &cobaltite_interp::now,
        switches: Vec::new(),
        arguments: Vec::new(),
        debugging: false,
        mcs: None,
        described: None,
        terminal: Some(&mut recorder),
    };
    match run_in(&programs, world) {
        Err(Failure::Program { text, .. }) if text.contains("not supported") => return Outcome::Refused(text),
        Err(Failure::Program { text, .. }) if text.contains("nothing more to ACCEPT") => {}
        Err(e) => return Outcome::Wrong(format!("{e}")),
        Ok(_) => {}
    }
    let mut got = String::new();
    if recorder.screen.is_none() {
        // What it writes and what is typed are on the terminal as they are.
        let written = String::from_utf8_lossy(&out).replace('\r', "");
        let typed = match typed {
            _ if count == 1 => Vec::new(),
            Some(t) if written.is_empty() => t,
            Some(_) => return Outcome::NotHere("in which order the terminal shows what is typed and what is written"),
            None => return Outcome::NotHere("keys which are no characters, for the standard input"),
        };
        for i in 0..count {
            let text = written.clone() + &typed[..i].concat();
            let last = text.rsplit('\n').next().unwrap_or("");
            got += &format!("--- {i}\ncursor {},{}\n", text.matches('\n').count() + 1, last.len() + 1);
            text.split_terminator('\n').for_each(|r| got += &format!("|{}\n", r.trim_end()));
        }
    } else {
        while recorder.pictures.len() < count {
            recorder.take_picture();
        }
        got = recorder.pictures.concat();
    }
    let errors = String::from_utf8_lossy(&errors).replace('\r', "");
    if !errors.trim_end().is_empty() {
        got += "---\n";
        errors.trim_end_matches('\n').lines().for_each(|l| got += &format!(">{l}\n"));
    }
    if got == expected { Outcome::Same } else { Outcome::Wrong(format!("expected:\n{expected}got:\n{got}")) }
}

#[test]
fn as_cobc_shows_them() {
    let records: BTreeMap<String, Vec<String>> = parsed(RECORDS).into_iter().collect();
    let (mut same, mut refused, mut not_here, mut wrong) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (name, lines) in parsed(CASES) {
        let record = &records[&name];
        match outcome(&lines, record) {
            Outcome::Same => same.push(name),
            Outcome::Refused(why) => refused.push(format!("{name}: {why}")),
            Outcome::NotHere(why) => not_here.push(format!("{name}: {why}")),
            Outcome::Wrong(text) => wrong.push(format!("## {name}\n{}\n{text}", parts_of(&lines).values().cloned().collect::<Vec<_>>().join("\n"))),
        }
    }
    println!("{} the same, {} refused, {} not here, {} wrong", same.len(), refused.len(), not_here.len(), wrong.len());
    refused.iter().chain(&not_here).for_each(|r| println!("{r}"));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // Not all is refused.
    assert!(same.len() > refused.len(), "{same:?}");
}

/// The rows of GnuCOBOL in docs/unspecified-inventory.tsv (USC001, 002, 006 to 014, 027 to 029), measured
/// with cobc 3.2 in the cases `u…` (2026-12-24). For GnuCOBOL a measured value is the evidence itself
/// (docs/unspecified-behaviour.md, "Allowed measurement sources"): what was measured and fits the
/// screen of the interpreter is executed as cobc did it; the rest stays refused, with the measurement
/// recorded for the day it is executed.
#[test]
fn measured_points_of_gnucobol_usc() {
    let records: BTreeMap<String, Vec<String>> = parsed(RECORDS).into_iter().collect();
    let cases: BTreeMap<String, Vec<String>> = parsed(CASES).into_iter().collect();
    let of = |name: &str| outcome(&cases[name], &records[name]);
    // USC007 BEFORE TIME in seconds, as TIMEOUT; USC009 UPDATE with SIZE; USC010 SECURE, NO ECHO, UPPER
    // and LOWER with digits; USC011 and USC012 how often BELL rings; USC014 BLANK and ERASE in ACCEPT;
    // USC027 Backspace and Delete in a number; USC028 and USC029 Left and Right at the ends.
    let executed = [
        "u01a", "u01b", "u01c", "u01d", "u02a", "u07a", "u07b", "u07c", "u07d", "u07e", "u09a", "u09b", "u09c", "u10a", "u10b", "u10c", "u10d",
        "u10e", "u11a", "u11b", "u12a", "u12b", "u12c", "u13b", "u13c", "u14a", "u14b", "u14c", "u14d", "u14e", "u14f", "u27a", "u27b", "u27c", "u27d", "u28a",
        "u28b", "u28c", "u28d", "u28e",
        // Clauses at a group which only Micro Focus refuses there (USC051, USC052).
        "v01a", "v01b", "v01c",
    ];
    for name in executed {
        assert!(matches!(of(name), Outcome::Same), "{name} is not as cobc shows it");
    }
    // USC006 ACCEPT OMITTED, USC008 BLANK WHEN ZERO with UPDATE, USC013 numeric-edited items typed into,
    // USC027 Backspace and Delete in a number with spaces in it, and a sign typed after digits (USC002):
    // measured, not yet executed.
    let refused = [
        ("u02b", "a sign which is not typed first"),
        ("u06a", "ACCEPT OMITTED"),
        ("u06b", "ACCEPT OMITTED"),
        ("u06c", "ACCEPT OMITTED"),
        ("u06d", "ACCEPT OMITTED"),
        ("u08a", "a picture other than an alphanumeric one"),
        ("u08b", "BLANK WHEN ZERO"),
        ("u08c", "BLANK WHEN ZERO"),
        ("u13a", "a picture other than an alphanumeric one"),
        ("u13d", "a picture other than an alphanumeric one"),
        ("u13e", "a picture other than an alphanumeric one"),
        ("u27e", "Backspace and Delete in a number with spaces in it"),
        ("u27f", "Backspace and Delete in a number with spaces in it"),
    ];
    for (name, why) in refused {
        match of(name) {
            Outcome::Refused(text) => assert!(text.contains(why), "{name}: {text}"),
            _ => panic!("{name} is no longer refused: add it to those executed"),
        }
    }
}

/// What is displayed with the keys of a description of the input, and why it ended early.
fn with_keys(code: &str, keys: &str) -> String {
    let c = BTreeMap::from([("data".to_string(), "01 A PIC X(5).".to_string()), ("code".to_string(), code.to_string())]);
    let programs = lowered(&source(&c)).unwrap();
    let description = cobaltite_interp::description::Description::parse(&format!("format = 1\nkeys = {keys}\n"), "keys.toml", &std::env::temp_dir()).unwrap();
    let mut described = cobaltite_interp::Described::new(description);
    let mut out = Vec::new();
    let world = World {
        input: &mut io::empty(),
        out: &mut out,
        errors: &mut Vec::new(),
        now: &cobaltite_interp::now,
        switches: Vec::new(),
        arguments: Vec::new(),
        debugging: false,
        mcs: None,
        described: Some(&mut described),
        terminal: None,
    };
    if let Err(e) = run_in(&programs, world) {
        out.extend(format!("error: {e}").bytes());
    }
    String::from_utf8(out).unwrap()
}

#[test]
fn keys_of_a_description() {
    let out = with_keys("DISPLAY 'x' AT 0101. ACCEPT A AT 0203. DISPLAY A AT 0301.", "['ab{Enter}']");
    let last = out.rsplit("--- screen ").next().unwrap();
    assert!(last.lines().any(|l| l.trim_end() == "  ab") && last.lines().any(|l| l.trim_end() == "ab"), "{out}");
    let out = with_keys("ACCEPT A AT 0203 TIMEOUT 5.", "['ab{Enter}']");
    assert!(out.contains("not supported: TIMEOUT with keys in a description of the input"), "{out}");
}

/// A key which only rings the bell starts the time of TIMEOUT again, as each key does: measured with cobc 3.2, `tools/screens/timeout-keys.out`, a key
/// 2.5 seconds after the start of an ACCEPT with TIMEOUT 4. The terminal has a clock of its own.
#[test]
fn keys_which_ring_start_the_time_again() {
    struct Clock {
        gone: Duration,
        key: Option<(Duration, Key)>,
        bells: usize,
    }
    impl Terminal for Clock {
        fn size(&self) -> io::Result<(usize, usize)> {
            Ok((25, 80))
        }
        fn show(&mut self, _: &Screen) -> io::Result<()> {
            Ok(())
        }
        fn bell(&mut self) -> io::Result<()> {
            self.bells += 1;
            Ok(())
        }
        fn key(&mut self) -> io::Result<Option<Key>> {
            Ok(None)
        }
        fn key_within(&mut self, limit: Duration) -> io::Result<Waited> {
            if let Some((at, key)) = self.key.take_if(|(at, _)| *at <= self.gone + limit) {
                self.gone = at;
                return Ok(Waited::Key(key));
            }
            self.gone += limit;
            Ok(Waited::Late)
        }
    }
    let part = |name: &str, text: &str| (name.to_string(), text.to_string());
    let field = BTreeMap::from([part("data", "01 A PIC X(5)."), part("code", "ACCEPT A AT 0101 TIMEOUT 4.")]);
    let screen = BTreeMap::from([part("data", "01 A PIC X(5)."), part("screen", "01 S. 05 LINE 1 COL 1 PIC X(5) TO A."), part("code", "ACCEPT S TIMEOUT 4.")]);
    for program in [field, screen] {
        let programs = lowered(&source(&program)).unwrap();
        for (key, ends, bells) in [(None, 4000, 0), (Some(Key::InsertMode), 6500, 1), (Some(Key::Unused), 6500, 1)] {
            let mut clock = Clock { gone: Duration::ZERO, key: key.map(|k| (Duration::from_millis(2500), k)), bells: 0 };
            let world = World {
                input: &mut io::empty(),
                out: &mut Vec::new(),
                errors: &mut Vec::new(),
                now: &cobaltite_interp::now,
                switches: Vec::new(),
                arguments: Vec::new(),
                debugging: false,
                mcs: None,
                described: None,
                terminal: Some(&mut clock),
            };
            assert!(run_in(&programs, world).is_ok(), "{key:?}");
            assert_eq!((clock.gone.as_millis(), clock.bells), (ends, bells), "{key:?} {}", program["code"]);
        }
    }
}

/// TIMEOUT below 1 of GnuCOBOL is refused at the statement, before the screen is written: it was not measured.
#[test]
fn timeout_below_1() {
    for time in ["0", "-1"] {
        let lines = ["@data 01 A PIC X(5).".to_string(), format!("@code ACCEPT A AT 0203 TIMEOUT {time}.")];
        match outcome(&lines, &[]) {
            Outcome::Refused(text) => assert!(text.contains("TIMEOUT has to be an integer from 1 on"), "{text}"),
            _ => panic!("TIMEOUT {time} is not refused"),
        }
    }
}
