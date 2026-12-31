//! TIME-OUT AFTER of ACCEPT on the screen for Micro Focus (HRLHLHPDF801 of Enterprise Developer 2.1; Select Time-out
//! Units and Time-out Reset Control in uiadis of Server Express 4.0 SP2). Cases: design/cases/accept-time-out.tsv.
//! The terminal of these tests has a clock of its own, which goes on only while a key is waited for.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use cobaltite_interp::description::Description;
use cobaltite_interp::{run_in, Described, Terminal, Waited, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_runtime::screen::{Key, Screen};
use cobaltite_semantics::{Dialect, Options};

/// Keys, each with when it is typed, in milliseconds from the start of the run.
type Typed = Vec<(u64, Key)>;

struct Clock {
    start: Instant,
    gone: Duration,
    keys: VecDeque<(Duration, Key)>,
    /// There are no more keys, and not only none for now.
    ends: bool,
    limits: Vec<Duration>,
    bells: usize,
    last: Option<Screen>,
}

impl Clock {
    fn new(keys: Typed) -> Clock {
        let keys = keys.into_iter().map(|(at, k)| (Duration::from_millis(at), k)).collect();
        Clock { start: Instant::now(), gone: Duration::ZERO, keys, ends: false, limits: Vec::new(), bells: 0, last: None }
    }
}

impl Terminal for Clock {
    fn size(&self) -> std::io::Result<(usize, usize)> {
        Ok((25, 80))
    }
    fn show(&mut self, screen: &Screen) -> std::io::Result<()> {
        self.last = Some(screen.clone());
        Ok(())
    }
    fn bell(&mut self) -> std::io::Result<()> {
        self.bells += 1;
        Ok(())
    }
    fn key(&mut self) -> std::io::Result<Option<Key>> {
        Ok(self.keys.pop_front().map(|(at, key)| {
            self.gone = self.gone.max(at);
            key
        }))
    }
    fn key_within(&mut self, limit: Duration) -> std::io::Result<Waited> {
        self.limits.push(limit);
        match self.keys.front() {
            Some((at, _)) if *at <= self.gone + limit => Ok(self.key()?.map_or(Waited::Over, Waited::Key)),
            None if self.ends => Ok(Waited::Over),
            _ => {
                self.gone += limit;
                Ok(Waited::Late)
            }
        }
    }
    fn now(&self) -> Instant {
        self.start + self.gone
    }
}

fn lowered(source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options::of(Dialect::MicroFocus));
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

fn source(special: &str, data: &str, procedure: &str) -> String {
    let special = if special.is_empty() { String::new() } else { format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n{special}.\n") };
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\n{special}DATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\nSTOP RUN.\n")
}

fn world<'a>(out: &'a mut Vec<u8>, errors: &'a mut Vec<u8>, input: &'a mut std::io::Empty) -> World<'a> {
    World {
        input,
        out,
        errors,
        now: &cobaltite_interp::now,
        switches: Vec::new(),
        arguments: Vec::new(),
        debugging: false,
        mcs: None,
        described: None,
        terminal: None,
    }
}

/// How a run ended, the lines of the last screen, the milliseconds which went by and the terminal.
struct Ran {
    result: Result<i32, String>,
    lines: Vec<String>,
    time: u128,
    clock: Clock,
}

#[track_caller]
fn run_source(source: &str, mut clock: Clock) -> Ran {
    let programs = lowered(source).unwrap_or_else(|e| panic!("{e:?}\n{source}"));
    let (mut out, mut errors, mut input) = (Vec::new(), Vec::new(), std::io::empty());
    let result = run_in(&programs, World { terminal: Some(&mut clock), ..world(&mut out, &mut errors, &mut input) }).map_err(|e| e.to_string());
    let text = clock.last.as_ref().map(|s| s.text()).unwrap_or_default();
    Ran { result, lines: text.lines().map(String::from).collect(), time: clock.gone.as_millis(), clock }
}

#[track_caller]
fn run(special: &str, data: &str, procedure: &str, keys: Typed) -> Ran {
    run_source(&source(special, data, procedure), Clock::new(keys))
}

fn text(at: u64, text: &str) -> Typed {
    text.chars().map(|c| (at, Key::Character(c))).collect()
}

/// Insert mode at a terminal of this system, and the key which is passed over: Insert is Adis key 23 on Windows and 16 on UNIX, where Ctrl+T is
/// 23 (BKCICIADISS042; uiadis of Server Express 4.0 SP2).
const INSERT_MODE: Key = if cfg!(unix) { Key::InsertMode } else { Key::Insert };
const PASSED_OVER: Key = if cfg!(unix) { Key::Insert } else { Key::InsertMode };

/// What ON EXCEPTION and NOT ON EXCEPTION show on line 5.
const ENDS: &str = "ON EXCEPTION DISPLAY 'EXCEPTION' AT 0501 NOT ON EXCEPTION DISPLAY 'NORMAL   ' AT 0501 END-ACCEPT";

/// The items of a call of X"AF" with the function 1.
const AF: &str = "01 F PIC 99 COMP-X VALUE 1.\n01 P.\n 03 P-SETTING PIC 99 COMP-X VALUE 1.\n 03 P-SECTION PIC X VALUE '6'.\n 03 P-NUMBER PIC 99 COMP-X.\n 03 P-LAST PIC 99 COMP-X VALUE 1.";

fn set(number: u8, setting: u8) -> String {
    format!("MOVE {number} TO P-NUMBER MOVE {setting} TO P-SETTING CALL X\"AF\" USING F P")
}

/// The example of the page, with CONSOLE IS CRT and, as Cobaltite takes any phrase of the screen for format 5, without
/// it: "a timeout would occur after 10 seconds had elapsed from the beginning of the ACCEPT, even if some characters
/// were entered after 5 seconds".
#[test]
fn example_of_the_page_hrlhlhpdf801() {
    for special in ["CONSOLE IS CRT", ""] {
        let ran = run(special, "01 INPUT-FIELD PIC X(3) VALUE 'abc'.", "ACCEPT INPUT-FIELD TIME-OUT AFTER +10.\nDISPLAY INPUT-FIELD AT 0301.", text(5000, "x"));
        assert_eq!((ran.result, ran.lines, ran.time), (Ok(0), vec!["xbc".into(), String::new(), "xbc".into()], 10_000), "{special}");
        assert_eq!(ran.clock.limits, [Duration::from_secs(10), Duration::from_secs(5)]);
    }
}

/// identifier-8 and integer-7 in each form, and the phrase beside others in any order (HRLHLHPDF801).
#[test]
fn values_and_places_hrlhlhpdf801() {
    let data = "78 TEN VALUE 10.\n01 A PIC X(3).\n01 N PIC S9(4) VALUE 10.\n01 G.\n 05 M PIC 99 VALUE 10.\n01 TT VALUE '071013'.\n 05 T PIC 99 OCCURS 3.\n\
                01 I PIC 9 VALUE 2.\n01 B PIC S9(4) COMP VALUE 10.\n01 C PIC S9(4) COMP-3 VALUE 10.\n01 D PIC S9(4) COMP-5 VALUE 10.\n01 X PIC X(2) VALUE '10'.\n01 R REDEFINES X PIC 99.";
    for phrase in ["10", "TEN", "N", "M OF G", "T(I)", "B", "C", "D", "R"] {
        let ran = run("", data, &format!("ACCEPT A AT 0101 WITH TIME-OUT AFTER {phrase} {ENDS}."), vec![]);
        assert_eq!((ran.result, ran.lines.last().map(String::as_str), ran.time), (Ok(0), Some("EXCEPTION"), 10_000), "{phrase}");
    }
    let statements = [
        "ACCEPT A AT 0101 TIMEOUT AFTER 10",
        "ACCEPT A AT 0101 TIMEOUT 10",
        "ACCEPT A FROM CRT WITH TIME-OUT AFTER 10",
        "ACCEPT G AT 0101 MODE IS BLOCK WITH TIME-OUT AFTER 10",
        "ACCEPT A AT 0101 WITH FULL TIME-OUT AFTER 10 REQUIRED UPPER",
        "ACCEPT A WITH TIME-OUT AFTER 10 AT 0101",
    ];
    for statement in statements {
        let ran = run("", data, &format!("{statement} {ENDS}."), vec![]);
        assert_eq!((ran.result, ran.lines.last().map(String::as_str), ran.time), (Ok(0), Some("EXCEPTION"), 10_000), "{statement}");
    }
    // An item of the LINKAGE SECTION.
    let sub = "IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X.\nLINKAGE SECTION.\n01 L PIC 99.\nPROCEDURE DIVISION USING L.\n\
               ACCEPT A AT 0101 TIME-OUT AFTER L.\nGOBACK.\nEND PROGRAM S.\n";
    let main = source("", "01 N PIC 99 VALUE 10.", "CALL 'S' USING N.") + "END PROGRAM T.\n" + sub;
    let ran = run_source(&main, Clock::new(vec![]));
    assert_eq!((ran.result, ran.time), (Ok(0), 10_000));
}

/// A subscript out of range ends the run before the screen is written (HRLHLHPDF801: the value is that at the start).
#[test]
fn subscript_out_of_range_hrlhlhpdf801() {
    let data = "01 A PIC X.\n01 TT.\n 05 T PIC 99 OCCURS 3 VALUE 1.\n01 I PIC 9 VALUE 4.";
    let ran = run("", data, "ACCEPT A AT 0101 WITH TIME-OUT AFTER T(I).", vec![]);
    assert!(ran.result.is_err() && ran.clock.last.is_none(), "{:?}", ran.result);
}

/// What is no integer, and the statements which do not have the phrase, are refused before anything runs (HRLHLHPDF801).
#[test]
fn refused_when_lowered_hrlhlhpdf801() {
    let data = "01 A PIC X.\n01 D PIC 9(2)V9 VALUE 1.\n01 X PIC X(2) VALUE '10'.\n01 F COMP-2 VALUE 10.\n01 N PIC 9(4) VALUE 10.\nSCREEN SECTION.\n01 S1.\n 05 LINE 2 COLUMN 3 PIC X USING A.";
    let refused = |statement: &str, expected: &str| {
        let errors = lowered(&source("", data, &format!("{statement}."))).map(|p| p[0].to_string()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{statement}: {errors:?}");
    };
    for item in ["D", "X", "F", "N(3:2)"] {
        refused(&format!("ACCEPT A AT 0101 WITH TIME-OUT AFTER {item}"), "TIME-OUT has to be an integer");
    }
    refused("DISPLAY A AT 0101 WITH TIME-OUT AFTER 10", "not supported: TIME-OUT in DISPLAY");
    refused("ACCEPT S1 TIME-OUT AFTER 10", "not supported: options for an item of the SCREEN SECTION in ACCEPT");
    let entry = "01 A PIC X.\nSCREEN SECTION.\n01 S1.\n 05 LINE 2 COLUMN 3 PIC X USING A TIME-OUT AFTER 10.";
    let errors = lowered(&source("", entry, "ACCEPT S1.")).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("not supported: TIME-OUT AFTER 10")), "{errors:?}");
    // integer-7 has no decimals, and an expression is no identifier.
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    for value in ["1.5", "N + 1"] {
        assert!(!parser.parse_string(&source("", data, &format!("ACCEPT A AT 0101 WITH TIME-OUT AFTER {value}."))).valid, "{value}");
    }
}

/// "If identifier-8 or integer-7 has a negative value ... no time-out exception should occur" (HRLHLHPDF801).
#[test]
fn negative_hrlhlhpdf801() {
    let data = "78 M1 VALUE -1.\n01 A PIC X.\n01 N PIC S99 VALUE -5.\n01 S PIC X(3).";
    for value in ["-1", "M1", "N"] {
        let ran = run("CRT STATUS IS S", data, &format!("ACCEPT A AT 0101 WITH TIME-OUT AFTER {value} {ENDS}."), vec![(2000, Key::Enter)]);
        assert_eq!((ran.result, ran.lines.last().map(String::as_str), ran.time), (Ok(0), Some("NORMAL"), 2000), "{value}");
        assert!(ran.clock.limits.is_empty(), "{value}");
    }
}

/// Zero: "no timeout occurs if characters are waiting ... if no characters are waiting, then a timeout occurs
/// immediately" (HRLHLHPDF801). Any key which waits counts.
#[test]
fn zero_hrlhlhpdf801() {
    let data = format!("01 A PIC X(3) VALUE 'abc'.\n{AF}");
    let f3 = "MOVE '1' TO P-SECTION MOVE 3 TO P-NUMBER CALL X\"AF\" USING F P";
    let zero = |before: &str, keys: Typed| run("", &data, &format!("{before} ACCEPT A AT 0101 WITH TIME-OUT AFTER 0 {ENDS}."), keys);
    let of = |ran: Ran| (ran.result, ran.lines[0].clone(), ran.lines.last().unwrap().clone(), ran.time);
    let is = |item: &str, how: &str, time: u128| (Ok(0), item.to_string(), how.to_string(), time);
    assert_eq!(of(zero("", [text(0, "x"), vec![(2000, Key::Enter)]].concat())), is("xbc", "NORMAL", 2000));
    assert_eq!(of(zero("", vec![])), is("abc", "EXCEPTION", 0));
    assert_eq!(of(zero("", text(1, "x"))), is("abc", "EXCEPTION", 0));
    assert_eq!(of(zero("", vec![(0, Key::Enter)])), is("abc", "NORMAL", 0));
    assert_eq!(of(zero(f3, vec![(0, Key::Function(3))])), is("abc", "EXCEPTION", 0));
    // The time which starts again changes nothing for it.
    assert_eq!(of(zero(&set(15, 1), vec![])), is("abc", "EXCEPTION", 0));
    let ran = run("", &data, &format!("{} ACCEPT A AT 0101 WITH TIME-OUT AFTER -1 {ENDS}.", set(15, 1)), vec![(2000, Key::Tab), (3000, Key::Enter)]);
    assert_eq!((ran.result, ran.time), (Ok(0), 3000));
}

/// More than 2,147,483,647 hundredths of a second are that many (HRLHLHPDF801), also in tenths of a second.
#[test]
fn longest_time_hrlhlhpdf801_uiadis() {
    let data = format!("01 A PIC X.\n01 N PIC 9(18) VALUE 999999999999999999.\n{AF}");
    let limit = |before: &str, value: &str| {
        let ran = run("", &data, &format!("{before} ACCEPT A AT 0101 WITH TIME-OUT AFTER {value}."), vec![]);
        assert_eq!(ran.result, Ok(0), "{value}");
        ran.clock.limits[0].as_millis()
    };
    assert_eq!(limit("", "21474836"), 21_474_836_000);
    assert_eq!(limit("", "21474837"), 21_474_836_470);
    assert_eq!(limit("", "N"), 21_474_836_470);
    assert_eq!(limit(&set(14, 1), "214748364"), 21_474_836_400);
    assert_eq!(limit(&set(14, 1), "214748365"), 21_474_836_470);
}

/// The value at the start counts, also if the item is typed itself.
#[test]
fn value_at_the_start_hrlhlhpdf801() {
    let ran = run("", "01 G.\n 05 N PIC 99 VALUE 10.\n 05 A PIC X.", "ACCEPT G AT 0101 WITH TIME-OUT AFTER N.\nDISPLAY N AT 0301.", text(3000, "99"));
    assert_eq!((ran.result, ran.lines.last().map(String::as_str), ran.time), (Ok(0), Some("99"), 10_000));
}

/// Which phrase is executed: ON EXCEPTION at a time-out, NOT ON EXCEPTION without one; ON ESCAPE is the same; without a
/// phrase "the application continues" (HRLHLHPDF801).
#[test]
fn phrases_hrlhlhpdf801() {
    let shown = |phrases: &str, keys: Typed| {
        let ran = run("", "01 A PIC X.", &format!("ACCEPT A AT 0101 WITH TIME-OUT AFTER 10 {phrases} END-ACCEPT DISPLAY 'ON' AT 0601."), keys);
        assert_eq!((ran.result, ran.lines.last().map(String::as_str)), (Ok(0), Some("ON")), "{phrases}");
        ran.lines[..5].iter().find(|l| !l.is_empty()).cloned().unwrap_or_default()
    };
    let enter = || vec![(9000, Key::Enter)];
    let (yes, no) = ("DISPLAY 'YES' AT 0501", "DISPLAY 'NO' AT 0501");
    for word in ["EXCEPTION", "ESCAPE"] {
        assert_eq!(shown(&format!("ON {word} {yes} NOT ON {word} {no}"), vec![]), "YES");
        assert_eq!(shown(&format!("ON {word} {yes} NOT ON {word} {no}"), enter()), "NO");
        assert_eq!(shown(&format!("NOT ON {word} {no}"), vec![]), "");
        assert_eq!(shown(&format!("ON {word} {yes}"), enter()), "");
    }
    assert_eq!(shown("", vec![]), "");
    // The last field is full, and AUTO goes on from it.
    let ran = run("", "01 A PIC X.", &format!("ACCEPT A AT 0101 WITH AUTO TIME-OUT AFTER 10 {ENDS}."), text(1000, "x"));
    assert_eq!((ran.lines.last().map(String::as_str), ran.time), (Some("NORMAL"), 1000));
}

/// CRT STATUS where a key ends the ACCEPT in time (HRLHLHPDF205): a function key, and Enter.
#[test]
fn status_of_a_key_in_time_hrlhlhpdf205() {
    let data = format!("01 A PIC X.\n01 S.\n 05 K1 PIC 9.\n 05 K2 PIC 99 COMP-X.\n 05 K3 PIC 99 COMP-X.\n01 N PIC 99.\n{AF}");
    let procedure = format!("MOVE '1' TO P-SECTION MOVE 3 TO P-NUMBER CALL X\"AF\" USING F P ACCEPT A AT 0101 WITH TIME-OUT AFTER 10 {ENDS}.\nMOVE K2 TO N.\nDISPLAY K1 AT 0601 N.");
    let last = |key: Key| {
        let ran = run("CRT STATUS IS S", &data, &procedure, vec![(1000, key)]);
        assert_eq!(ran.result, Ok(0));
        ran.lines[4..].to_vec()
    };
    assert_eq!(last(Key::Function(3)), ["EXCEPTION", "103"]);
    assert_eq!(last(Key::Enter), ["NORMAL", "048"]);
}

/// Each ACCEPT has a time of its own: in the ON EXCEPTION of another, which has none, and when it is executed again.
#[test]
fn each_accept_has_its_time_hrlhlhpdf801() {
    let data = "01 A PIC X.\n01 B PIC X.\n01 I PIC 9.";
    let nested = "IF 1 = 1\nACCEPT A AT 0101 WITH TIME-OUT AFTER 10 ON EXCEPTION ACCEPT B AT 0201 END-ACCEPT\nEND-IF.\nDISPLAY 'ON' AT 0501.";
    let ran = run("", data, nested, vec![(60_000, Key::Enter)]);
    assert_eq!((ran.result, ran.time, ran.clock.limits.len()), (Ok(0), 60_000, 1));
    let again = format!("PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2\nACCEPT A AT 0101 WITH TIME-OUT AFTER 10 {ENDS}\nEND-PERFORM.");
    let ran = run("", data, &again, vec![(19_000, Key::Enter)]);
    assert_eq!((ran.result, ran.lines.last().map(String::as_str), ran.time), (Ok(0), Some("NORMAL"), 19_000));
}

/// "Any field which has been partially modified contains any information which has already been received"
/// (HRLHLHPDF801): as Enter at that place leaves it, and what was not typed keeps its bytes.
#[test]
fn what_the_items_have_hrlhlhpdf801() {
    let shown = |data: &str, item: &str, options: &str, keys: Typed| {
        let ran = run("", data, &format!("ACCEPT {item} AT 0101 WITH TIME-OUT AFTER 10 {options}.\nDISPLAY 'I' AT 0301 {item}."), keys);
        assert_eq!(ran.result, Ok(0), "{data}");
        ran.lines.last().unwrap().clone()
    };
    assert_eq!(shown("01 A PIC X(5) VALUE 'abcde'.", "A", "", text(1000, "xy")), "Ixycde");
    assert_eq!(shown("01 A PIC X(5) VALUE 'abcde'.", "A", "UPPER PROMPT '*'", text(1000, "xy")), "IXYcde");
    assert_eq!(shown("01 A PIC X(5).", "A", "SECURE", text(1000, "xy")), "Ixy");
    // Insert mode: what was there goes to the right.
    assert_eq!(shown("01 A PIC X(5) VALUE 'abc'.", "A", "UPDATE", [vec![(500, INSERT_MODE)], text(1000, "xy")].concat()), "Ixyabc");
    // The other key changes no mode, and rings no bell.
    assert_eq!(shown("01 A PIC X(5) VALUE 'abc'.", "A", "UPDATE", [vec![(500, PASSED_OVER)], text(1000, "xy")].concat()), "Ixyc");
    // PROMPT is on the screen only.
    assert_eq!(shown("01 A PIC X(5).", "A", "PROMPT '*'", text(1000, "xy")), "Ixy");
    for (data, before) in [("01 A PIC X(3) VALUE 'abc'.", "Iabc"), ("01 A PIC 9(4) VALUE 12.", "I0012"), ("01 A PIC Z(3)9 VALUE '  12'.", "I  12"), ("01 A PIC S9(4) SIGN TRAILING SEPARATE VALUE -12.", "I0012-")] {
        assert_eq!(shown(data, "A", "", vec![]), before, "{data}");
    }
    for data in ["01 A PIC 9(4) VALUE 0.", "01 A PIC Z(3)9 VALUE '   0'.", "01 A PIC 9(3)V99 VALUE 0."] {
        let enter = shown(data, "A", "", [text(1000, "12"), vec![(1000, Key::Enter)]].concat());
        assert_eq!(shown(data, "A", "", text(1000, "12")), enter, "{data}");
    }
    let group = "01 G.\n 05 A PIC X(3) VALUE 'AAA'.\n 05 B PIC X(3) VALUE 'BBB'.\n 05 C PIC X(3) VALUE 'CCC'.";
    let ran = run("", group, "ACCEPT G AT 0101 WITH TIME-OUT AFTER 10.\nDISPLAY A AT 0301 B C.", text(1000, "abcx"));
    assert_eq!((ran.result, ran.lines.last().map(String::as_str)), (Ok(0), Some("abcxBBCCC")));
}

/// Fields with FULL or REQUIRED "are not required to meet those attributes ... when a timeout exception occurs"
/// (HRLHLHPDF801); Enter before is refused as without the phrase, and the time goes on.
#[test]
fn full_and_required_hrlhlhpdf801() {
    let full = |keys: Typed| {
        let ran = run("", "01 A PIC X(5).", &format!("ACCEPT A AT 0101 WITH FULL REQUIRED TIME-OUT AFTER 10 {ENDS}.\nDISPLAY 'I' AT 0601 A."), keys);
        assert_eq!((ran.result, ran.time), (Ok(0), 10_000));
        (ran.lines[4..].to_vec(), ran.clock.bells)
    };
    assert_eq!(full(vec![]), (vec!["EXCEPTION".to_string(), "I".to_string()], 0));
    assert_eq!(full(text(1000, "x")), (vec!["EXCEPTION".to_string(), "Ix".to_string()], 0));
    assert_eq!(full([text(1000, "x"), vec![(2000, Key::Enter)]].concat()), (vec!["EXCEPTION".to_string(), "Ix".to_string()], 1));
}

/// CURSOR gets the place of the cursor, as after Enter (HRLHLHPDF205).
#[test]
fn cursor_hrlhlhpdf205() {
    let data = "01 C PIC 9(4) VALUE 0101.\n01 G.\n 05 A PIC X(3).\n 05 B PIC X(3).";
    let ran = run("CURSOR IS C", data, "ACCEPT G AT 0101 WITH TIME-OUT AFTER 10.\nDISPLAY C AT 0301.", text(1000, "abcx"));
    assert_eq!((ran.result, ran.lines.last().map(String::as_str)), (Ok(0), Some("0105")));
}

/// X"AF" with "6" and 14: tenths of a second or seconds; with 15: each character starts the time again, or never
/// (Select Time-out Units, Time-out Reset Control in uiadis of Server Express 4.0 SP2).
#[test]
fn unit_and_new_start_uiadis() {
    let data = format!("01 A PIC X(5).\n{AF}");
    let time = |before: &str, keys: Typed| {
        let ran = run("", &data, &format!("{before} ACCEPT A AT 0101 WITH TIME-OUT AFTER 10 {ENDS}."), keys);
        assert_eq!((ran.result, ran.lines.last().map(String::as_str)), (Ok(0), Some("EXCEPTION")), "{before}");
        ran.time
    };
    let two = || [text(6000, "x"), text(12_000, "y")].concat();
    assert_eq!(time(&set(14, 1), vec![]), 1000);
    assert_eq!(time(&format!("{} {}", set(14, 1), set(14, 0)), vec![]), 10_000);
    assert_eq!(time(&set(15, 1), two()), 22_000);
    assert_eq!(time(&format!("{} {}", set(15, 1), set(15, 0)), two()), 10_000);
    assert_eq!(time("", two()), 10_000);
    // Other keys do not start it again without the setting.
    assert_eq!(time("", vec![(6000, Key::Tab), (7000, Key::Left)]), 10_000);
    // In a window of the window syntax, and with MS.
    for directives in ["PREPROCESS\"window1\" ENDP", "MS"] {
        let window = if directives == "MS" { "" } else { "DISPLAY WINDOW LINE 3 SIZE 20 LINES 5\n" };
        let source = source("", &data, &format!("{window}{}\nACCEPT A AT 0101 WITH UPDATE TIME-OUT AFTER 10.", set(14, 1)));
        let ran = run_source(&format!("$SET {directives}\n{source}"), Clock::new(text(500, "x")));
        assert_eq!((ran.result, ran.time), (Ok(0), 1000), "{directives}");
    }
}

/// A key which is passed over at a terminal, such as Insert on UNIX, does not start the time again and is none for USC050 and USC004; the key of
/// insert mode is one (BKCICIADISS042; uiadis of Server Express 4.0 SP2; HRLHLHPDF801; BKUIUIWNSYS003F001).
#[test]
fn keys_passed_over_give_no_time_bkciciadiss042_uiadis() {
    let data = format!("01 A PIC X(5).\n{AF}");
    let accept = |keys: Typed| run("", &data, &format!("{} ACCEPT A AT 0101 WITH TIME-OUT AFTER 10 {ENDS}.", set(15, 1)), keys);
    let ran = accept([text(3000, "x"), vec![(6000, PASSED_OVER), (8000, Key::Unused)]].concat());
    assert_eq!((ran.result, ran.lines.last().map(String::as_str), ran.time, ran.clock.bells), (Ok(0), Some("EXCEPTION"), 13_000, 0));
    let limits: Vec<u128> = ran.clock.limits.iter().map(|l| l.as_millis()).collect();
    assert_eq!(limits, [10_000, 10_000, 7000, 5000]);
    let error = accept(vec![(6000, INSERT_MODE)]).result.unwrap_err();
    assert!(error.contains(&format!("not supported: {INSERT_MODE:?} in an ACCEPT with TIME-OUT whose time starts again")) && error.contains("(USC050 "), "{error}");
    // One which waits is passed over with no time left, too, and the character behind it counts.
    let ran = run("", &data, "ACCEPT A AT 0101 WITH TIME-OUT AFTER 0.\nDISPLAY 'I' AT 0301 A.", [vec![(0, PASSED_OVER)], text(0, "y"), vec![(0, Key::Enter)]].concat());
    assert_eq!((ran.result, ran.lines.last().map(String::as_str)), (Ok(0), Some("Iy")));
    // BEFORE TIME, 250 hundredths of a second from the start.
    let before = source("", "01 A PIC X(3) VALUE 'abc'.", "ACCEPT A AT 0101 BEFORE TIME 250.\nDISPLAY 'I' AT 0301 A.");
    let ran = run_source(&format!("$SET PREPROCESS\"window1\" ENDP\n{before}"), Clock::new(vec![(1000, PASSED_OVER), (2000, PASSED_OVER)]));
    assert_eq!((ran.result, ran.lines.last().map(String::as_str), ran.time), (Ok(0), Some("Iabc"), 2500));
}

/// A line typed into an ACCEPT of the console while the screen is used: neither key of insert mode changes it (uiadis of Server Express 4.0 SP2).
#[test]
fn a_line_of_the_console_has_no_insert_mode_uiadis() {
    let keys = [vec![(0, Key::Insert)], text(0, "a"), vec![(0, Key::InsertMode)], text(0, "b"), vec![(0, Key::Enter)]].concat();
    let ran = run("", "01 A PIC X(5) VALUE 'vwxyz'.", "DISPLAY 'S' AT 0101.\nACCEPT A FROM CONSOLE.\nDISPLAY 'I' AT 0501 A.", keys);
    // The key of insert mode rings the bell, as each key which such a line has no use for.
    assert_eq!((ran.result, ran.lines.last().map(String::as_str), ran.clock.bells), (Ok(0), Some("Iab"), 1));
}

/// The end by the time takes the place of the cursor only for an item of CURSOR (USC053; HRLHLHPDF50N, HRLHLHPDF801).
#[test]
fn doubtful_place_at_the_end_of_the_time_hrlhlhpdf50n() {
    let points = |special: &str| {
        cobaltite_rules::unspecified::take_reached();
        let ran = run(special, "01 A PIC X(5).\n01 C PIC 9(4) VALUE 0101.", "ACCEPT A AT 0101 WITH PROMPT '.' TIME-OUT AFTER 2.\nDISPLAY C AT 0301.", [text(0, "ab"), vec![(0, Key::End)]].concat());
        assert_eq!(ran.result, Ok(0));
        (cobaltite_interp::reached().reached.iter().map(|r| r.notice.code.clone()).collect::<Vec<_>>(), ran.lines.last().cloned().unwrap())
    };
    assert_eq!(points(""), (vec![], "0101".to_string()));
    assert_eq!(points("CURSOR IS C"), (vec!["USC053".to_string()], "0103".to_string()));
}

/// "any subsequent time-out" (uiadis of Server Express 4.0 SP2): the setting stays for the run, whichever program
/// called X"AF" and also after its CANCEL; the call needs no screen.
#[test]
fn setting_stays_for_the_run_uiadis() {
    let sub = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{AF}\nPROCEDURE DIVISION.\n{}.\nGOBACK.\nEND PROGRAM S.\n", set(14, 1));
    let main = source("", "01 A PIC X.", "CALL 'S'.\nCANCEL 'S'.\nACCEPT A AT 0101 WITH TIME-OUT AFTER 10.") + "END PROGRAM T.\n" + &sub;
    let ran = run_source(&main, Clock::new(vec![]));
    assert_eq!((ran.result, ran.time), (Ok(0), 1000));
    let ran = run("", AF, &format!("{}.", set(15, 1)), vec![]);
    assert!(ran.result == Ok(0) && ran.clock.last.is_none(), "{:?}", ran.result);
}

/// Another setting than 0 and 1, another last byte than 1, and other numbers of "6", as 16 to skip concealed fields,
/// end the run (uiadis of Server Express 4.0 SP2).
#[test]
fn other_calls_refused_uiadis() {
    let refused = |statements: &str, expected: &str| {
        let ran = run("", AF, &format!("{statements}.\nDISPLAY 'ON' AT 0101."), vec![]);
        let error = ran.result.unwrap_err();
        assert!(error.contains(expected) && ran.clock.last.is_none(), "{error}");
    };
    refused(&set(14, 2), "not supported: X\"AF\" for '6' with the number 14: the setting is 2 and the last byte 1");
    refused(&format!("MOVE 0 TO P-LAST {}", set(15, 1)), "not supported: X\"AF\" for '6' with the number 15: the setting is 1 and the last byte 0");
    refused(&set(16, 1), "not supported: function 1 of X\"AF\" for '6' with the number 16");
}

/// What a run with keys in a description of the input writes, and its error.
fn described(data: &str, procedure: &str, keys: &str) -> String {
    let programs = lowered(&source("", data, procedure)).unwrap();
    let description = Description::parse(&format!("format = 1\nnow = 2026-01-02T03:04:05+09:00\nkeys = {keys}\n"), "keys.toml", &std::env::temp_dir()).unwrap();
    let mut described = Described::new(description);
    let (mut out, mut errors, mut input) = (Vec::new(), Vec::new(), std::io::empty());
    let result = run_in(&programs, World { described: Some(&mut described), ..world(&mut out, &mut errors, &mut input) });
    if let Err(e) = result {
        out.extend(format!("error: {e}").bytes());
    }
    String::from_utf8(out).unwrap()
}

/// Keys of a description take no time: where they end without ending the ACCEPT, the time-out is next, and `now` does
/// not go on. Without a value for the ACCEPT, and where there is no time-out, they are an error as before.
#[test]
fn keys_of_a_description_hrlhlhpdf801() {
    let data = format!("01 A PIC X(3) VALUE 'abc'.\n01 T PIC 9(8).\n{AF}");
    let run = |before: &str, value: &str, keys: &str| described(&data, &format!("{before} ACCEPT A AT 0101 WITH TIME-OUT AFTER {value} {ENDS}.\nACCEPT T FROM TIME.\nDISPLAY T AT 0601 A."), keys);
    let ends = |out: &str, how: &str, item: &str| assert!(out.ends_with(&format!("\n{how}\n03040500{item}\n---\n")), "{out}");
    ends(&run("", "10", "['xy{Enter}']"), "NORMAL", "xyc");
    ends(&run("", "10", "['xy']"), "EXCEPTION", "xyc");
    ends(&run("", "10", "['']"), "EXCEPTION", "abc");
    ends(&run("", "0", "['']"), "EXCEPTION", "abc");
    ends(&run("", "0", "['xy{Enter}']"), "NORMAL", "xyc");
    ends(&run(&set(14, 1), "10", "['xy']"), "EXCEPTION", "xyc");
    ends(&run(&set(15, 1), "10", "['xy']"), "EXCEPTION", "xyc");
    for value in ["0", "-1"] {
        let out = run("", value, "['xy']");
        assert!(out.contains("value 1 of `keys` in the description of the input does not end this ACCEPT"), "{value}: {out}");
    }
    assert!(run("", "10", "[]").contains("the description of the input has 0 values of `keys`, but this ACCEPT is another one"));
}

/// A key which waits with BEFORE TIME 0 is read, as the user did enter data; without one the ACCEPT ends. Ours: a reading
/// of BKUIUIWNSYS003F001, which speaks neither of 0 nor of keys typed before.
#[test]
fn before_time_zero_bkuiuiwnsys003f001() {
    let run = |keys: Typed| {
        let ran = run_source(&format!("$SET PREPROCESS\"window1\" ENDP\n{}", source("", "01 A PIC X(3) VALUE 'abc'.", "ACCEPT A AT 0101 BEFORE TIME 0.")), Clock::new(keys));
        (ran.result, ran.lines, ran.time)
    };
    assert_eq!(run(vec![]), (Ok(0), vec!["abc".to_string()], 0));
    assert_eq!(run([text(0, "x"), vec![(2000, Key::Enter)]].concat()), (Ok(0), vec!["xbc".to_string()], 2000));
}

/// The end of the keys of the terminal is no time-out, and without a terminal there is no screen.
#[test]
fn no_more_keys_and_no_screen() {
    let source = source("", "01 A PIC X.", "ACCEPT A AT 0101 WITH TIME-OUT AFTER 10.");
    let ran = run_source(&source, Clock { ends: true, ..Clock::new(vec![]) });
    assert!(ran.result.as_ref().is_err_and(|e| e.contains("there is nothing more to ACCEPT")), "{:?}", ran.result);
    let (mut out, mut errors, mut input) = (Vec::new(), Vec::new(), std::io::empty());
    let error = run_in(&lowered(&source).unwrap(), world(&mut out, &mut errors, &mut input)).unwrap_err().to_string();
    assert!(error.contains("this needs a screen"), "{error}");
}

/// The programs of the guide, `docs/using/screens.md`, in each language: how each one ends with the keys beside it, on
/// a terminal and with a description of the input (HRLHLHPDF801; uiadis of Server Express 4.0 SP2).
#[test]
fn guide_on_time_out_hrlhlhpdf801_uiadis() {
    let pages = [include_str!("../../../docs/using/screens.md"), include_str!("../../../docs/zh/using/screens.md"), include_str!("../../../docs/ja/using/screens.md")].map(|p| p.replace("\r\n", "\n"));
    let blocks = |page: &str, kind: &str| page.split(&format!("```{kind}\n")).skip(1).map(|b| b.split_once("```").unwrap().0.to_string()).collect::<Vec<_>>();
    let (programs, toml) = (blocks(&pages[0], "cobol"), blocks(&pages[0], "toml"));
    // The others are of the part about the keys (apps/cobaltite-cli/tests/screen_cases.rs).
    assert!(programs.len() == 2 && toml.len() == 3 && pages.iter().all(|p| blocks(p, "cobol") == programs && blocks(p, "toml") == toml));
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(&programs[0]);
    assert!(results.valid, "{:?}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options::of(Dialect::MicroFocus));
    let lowered = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).unwrap();
    // On a terminal: 20 tenths of a second after the last character.
    let mut clock = Clock::new([text(1500, "a"), text(3000, "b")].concat());
    let (mut out, mut errors, mut input) = (Vec::new(), Vec::new(), std::io::empty());
    run_in(&lowered, World { terminal: Some(&mut clock), ..world(&mut out, &mut errors, &mut input) }).unwrap();
    assert_eq!((clock.gone.as_millis(), clock.last.unwrap().text().lines().last()), (5000, Some("time-out: ab")));
    let mut given = Described::new(Description::parse(&toml[0], "in.toml", &std::env::temp_dir()).unwrap());
    let (mut out, mut errors, mut input) = (Vec::new(), Vec::new(), std::io::empty());
    run_in(&lowered, World { described: Some(&mut given), ..world(&mut out, &mut errors, &mut input) }).unwrap();
    assert!(String::from_utf8(out).unwrap().ends_with("\ntime-out: ab\n---\n"));
    assert!(pages.iter().all(|p| p.contains("`time-out: ab`") && p.contains("`USC048`") && p.contains("`USC049`") && p.contains("`USC050`")));
    // The messages which it quotes, by their start.
    let status = "not supported: CRT STATUS after the ACCEPT ended by TIME-OUT";
    let key = "not supported: Tab in an ACCEPT with TIME-OUT whose time starts again by X\"AF\"";
    let other = "special-names.\n           crt status is s.\n       data division.\n       working-storage section.\n       01 s pic x(3).\n";
    let with_status = programs[0].replacen("data division.\n       working-storage section.\n", &format!("environment division.\n       configuration section.\n       {other}"), 1);
    assert!(with_status.contains("crt status is s"));
    for (program, keys, message) in [(&with_status, "ab", status), (&programs[0], "a{Tab}", key)] {
        let results = parser.parse_string(program);
        assert!(results.valid, "{:?}", results.errors);
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options::of(Dialect::MicroFocus));
        let lowered = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).unwrap();
        let mut given = Described::new(Description::parse(&format!("format = 1\nkeys = [\"{keys}\"]\n"), "in.toml", &std::env::temp_dir()).unwrap());
        let (mut out, mut errors, mut input) = (Vec::new(), Vec::new(), std::io::empty());
        let error = run_in(&lowered, World { described: Some(&mut given), ..world(&mut out, &mut errors, &mut input) }).unwrap_err().to_string();
        assert!(error.contains(message), "{error}");
        assert!(pages.iter().all(|p| p.contains(&format!("`{message}"))), "{message}");
    }
}
