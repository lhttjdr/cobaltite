//! The command line and the environment. What is here for GnuCOBOL is what programs do
//! which were compiled with cobc 3.2. For Micro Focus it is from its manual.

use cobaltite_interp::description::Description;
use cobaltite_interp::{run_in, Described, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

const GIVEN: &str = r#"
format = 1
arguments = ["one", "two 2", "three4567890"]
[environment]
EV = "hello"
NEG = "-3.5"
EMPTY = ""
BIG = "1234567"
SP = " 12 "
NOPE = false
"#;

const DATA: &str = r#"
01 X PIC X(8) VALUE "old".
01 R PIC X(8) JUST RIGHT.
01 W PIC X(3) VALUE "-".
01 N PIC 99 VALUE 77.
01 Z PIC 9(4) VALUE 7777.
01 S PIC S9(4)V99 COMP-3 VALUE 1.
01 ED PIC ZZ9.9.
01 NM PIC X(6) VALUE "EV".
01 V PIC X(6).
"#;

fn executed(dialect: Dialect, description: &str, procedure: &str) -> Result<String, String> {
    let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{DATA}PROCEDURE DIVISION.\n{procedure}\n");
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = parser.parse_string(&source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let rules = Rules::of(dialect);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.clone(), ..Options::of(dialect) });
    let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false });
    let programs = programs.map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>().join("\n"))?;
    let mut described = Described::new(Description::parse(description, "given.toml", &std::env::temp_dir()).unwrap());
    let mut out = Vec::new();
    let world = World {
        input: &mut std::io::empty(),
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
    run_in(&programs, world).map_err(|e| e.to_string())?;
    Ok(String::from_utf8(out).unwrap())
}

#[track_caller]
fn check(dialect: Dialect, procedure: &str, expected: &str) {
    assert_eq!(executed(dialect, GIVEN, procedure).as_deref(), Ok(expected), "{dialect:?}: {procedure}");
}

#[track_caller]
fn fails(dialect: Dialect, procedure: &str, expected: &str) {
    let error = executed(dialect, GIVEN, procedure).unwrap_err();
    assert!(error.contains(expected), "{dialect:?}: {error}");
}

/// What is the same for both.
fn both(procedure: &str, expected: &str) {
    check(Dialect::GnuCobol, procedure, expected);
    check(Dialect::MicroFocus, procedure, expected);
}

const ARGUMENT: &str = "MOVE 'old' TO X ACCEPT X FROM ARGUMENT-VALUE ON EXCEPTION MOVE 'EXC' TO W NOT ON EXCEPTION MOVE 'OK' TO W END-ACCEPT DISPLAY W X";
const VARIABLE: &str = "MOVE 'old' TO X ACCEPT X FROM ENVIRONMENT-VALUE ON EXCEPTION MOVE 'EXC' TO W NOT ON EXCEPTION MOVE 'OK' TO W END-ACCEPT DISPLAY W X";

#[test]
fn arguments() {
    both("ACCEPT N FROM ARGUMENT-NUMBER DISPLAY N.", "03\n");
    both(&format!("PERFORM 5 TIMES {ARGUMENT} END-PERFORM."), "OK one     \nOK two 2   \nOK three456\nEXCold     \nEXCold     \n");
    both(&format!("DISPLAY 2 UPON ARGUMENT-NUMBER {ARGUMENT} {ARGUMENT}."), "OK two 2   \nOK three456\n");
    both(&format!("MOVE 3 TO N DISPLAY N UPON ARGUMENT-NUMBER {ARGUMENT} {ARGUMENT}."), "OK three456\nEXCold     \n");
    let wrong = "DISPLAY 4 UPON ARGUMENT-NUMBER ON EXCEPTION MOVE 'EXC' TO W NOT ON EXCEPTION MOVE 'OK' TO W END-DISPLAY DISPLAY W";
    check(Dialect::GnuCobol, &format!("{wrong} {ARGUMENT}."), "EXC\nOK one     \n");
    fails(Dialect::MicroFocus, "DISPLAY 4 UPON ARGUMENT-NUMBER.", "only 3");
    fails(Dialect::GnuCobol, "DISPLAY 0 UPON ARGUMENT-NUMBER ACCEPT X FROM ARGUMENT-VALUE.", "the name by which the program was called");
    both("ACCEPT X FROM COMMAND-LINE DISPLAY X DISPLAY 'new line' UPON COMMAND-LINE ACCEPT X FROM COMMAND-LINE DISPLAY X.", "one two \nnew line\n");
    fails(Dialect::Ibm, "ACCEPT X FROM COMMAND-LINE.", "not supported");
}

#[test]
fn variables() {
    both(&format!("{VARIABLE}."), "EXC        \n");
    both(&format!("DISPLAY 'EV' UPON ENVIRONMENT-NAME {VARIABLE} {VARIABLE}."), "OK hello   \nOK hello   \n");
    both(&format!("DISPLAY NM UPON ENVIRONMENT-NAME {VARIABLE}."), "OK hello   \n");
    both(&format!("DISPLAY 'NOPE' UPON ENVIRONMENT-NAME {VARIABLE}."), "EXC        \n");
    both(&format!("DISPLAY 'EMPTY' UPON ENVIRONMENT-NAME {VARIABLE}."), "OK         \n");
    both(&format!("DISPLAY ' ' UPON ENVIRONMENT-NAME {VARIABLE}."), "EXC        \n");
    both(&format!("DISPLAY 'EV' UPON ENVIRONMENT-NAME DISPLAY '  x ' UPON ENVIRONMENT-VALUE {VARIABLE}."), "OK   x     \n");
    let set = "MOVE ALL 'a' TO V MOVE X'00' TO V(3:1) DISPLAY V UPON ENVIRONMENT-VALUE ON EXCEPTION MOVE 'EXC' TO W NOT ON EXCEPTION MOVE 'OK' TO W END-DISPLAY DISPLAY W";
    both(&format!("{set}."), "EXC\n");
    both(&format!("DISPLAY 'QQ' UPON ENVIRONMENT-NAME {set} {VARIABLE}."), "OK \nOK aa      \n");
    fails(Dialect::MicroFocus, "DISPLAY 'OTHER' UPON ENVIRONMENT-NAME ACCEPT X FROM ENVIRONMENT-VALUE.", "does not tell what the environment variable OTHER is");
    // The message tells how to write one which is not set (docs/using/input/README.md, `environment`).
    fails(Dialect::MicroFocus, "DISPLAY 'OTHER' UPON ENVIRONMENT-NAME ACCEPT X FROM ENVIRONMENT-VALUE.", "or `false` for one which is not set, as `environment = { \"OTHER\" = false }`");
}

#[test]
fn variables_of_gnucobol() {
    let accept = |procedure: &str, expected: &str| check(Dialect::GnuCobol, procedure, expected);
    accept("ACCEPT X FROM ENVIRONMENT 'EV' DISPLAY X ACCEPT X FROM ENVIRONMENT NM DISPLAY X.", "hello   \nhello   \n");
    accept("ACCEPT R FROM ENVIRONMENT 'EV' DISPLAY R.", "   hello\n");
    accept("ACCEPT X FROM ENVIRONMENT 'NOPE' ON EXCEPTION MOVE 'EXC' TO W NOT ON EXCEPTION MOVE 'OK' TO W END-ACCEPT DISPLAY W X.", "EXC        \n");
    accept("ACCEPT Z FROM ENVIRONMENT 'NOPE' DISPLAY Z.", "0000\n");
    accept("ACCEPT Z FROM ENVIRONMENT 'BIG' DISPLAY Z.", "4567\n");
    accept("ACCEPT Z FROM ENVIRONMENT 'SP' DISPLAY Z.", "0012\n");
    accept("ACCEPT S FROM ENVIRONMENT 'NEG' DISPLAY S.", "-0003.50\n");
    accept("ACCEPT ED FROM ENVIRONMENT 'NEG' DISPLAY ED.", "  3.5\n");
    accept("SET ENVIRONMENT 'NEW' TO 'q  ' ACCEPT X FROM ENVIRONMENT 'NEW' DISPLAY X.", "q       \n");
    fails(Dialect::MicroFocus, "SET ENVIRONMENT 'EV' TO 'x'.", "not supported");
}

/// Format 6 of ACCEPT for Micro Focus (HRLHLHPDF801 of Enterprise Developer 4.0 to 11.0). Without the
/// variable the item is undefined: it is not changed, and the statements of ON EXCEPTION must not
/// read it.
#[test]
fn variables_of_micro_focus() {
    let mf = |procedure: &str, expected: &str| check(Dialect::MicroFocus, procedure, expected);
    let accept = "MOVE 'old' TO X ACCEPT X FROM ENVIRONMENT NM ON EXCEPTION MOVE 'EXC' TO W NOT ON EXCEPTION MOVE 'OK' TO W END-ACCEPT DISPLAY W X";
    mf(&format!("{accept}."), "OK hello   \n");
    let missing = "MOVE 'NOPE' TO NM ACCEPT X FROM ENVIRONMENT NM ON EXCEPTION DISPLAY 'EXC' NOT ON EXCEPTION DISPLAY 'OK' END-ACCEPT";
    mf(&format!("{missing}."), "EXC\n");
    mf("ACCEPT X FROM ENVIRONMENT NM ON EXCEPTION MOVE 'a' TO X NOT ON EXCEPTION DISPLAY X END-ACCEPT.", "hello   \n");
    let read = "after ON EXCEPTION of ACCEPT ... FROM ENVIRONMENT, which leaves the item undefined";
    fails(Dialect::MicroFocus, "ACCEPT X FROM ENVIRONMENT NM ON EXCEPTION DISPLAY 'E' X END-ACCEPT.", &format!("not supported: DISPLAY 'E' X {read}"));
    fails(Dialect::MicroFocus, "ACCEPT X FROM ENVIRONMENT NM ON EXCEPTION IF X = SPACES DISPLAY 'S' END-IF END-ACCEPT.", read);
    fails(Dialect::MicroFocus, "ACCEPT X FROM ENVIRONMENT NM ON EXCEPTION MOVE X(2:1) TO W END-ACCEPT.", read);
    fails(Dialect::MicroFocus, "ACCEPT X FROM ENVIRONMENT NM ON EXCEPTION DISPLAY X UPON ENVIRONMENT-NAME END-ACCEPT.", read);
    // A use of it after the statement ends the program, until something is put there.
    let used = "X is used, but ACCEPT ... FROM ENVIRONMENT left it undefined, as the environment variable was not there";
    fails(Dialect::MicroFocus, "MOVE 'NOPE' TO NM ACCEPT X FROM ENVIRONMENT NM END-ACCEPT DISPLAY 'A' X.", used);
    // A MOVE of it is a use too: HRLHLHPDF801 says only that the item is undefined, and no page of
    // Micro Focus puts off the error to a later use of what it is moved to.
    fails(Dialect::MicroFocus, "MOVE 'NOPE' TO NM ACCEPT X FROM ENVIRONMENT NM END-ACCEPT MOVE X TO W DISPLAY 'NO'.", used);
    fails(Dialect::MicroFocus, "MOVE 'NOPE' TO NM ACCEPT X FROM ENVIRONMENT NM END-ACCEPT IF X(3:2) = SPACES DISPLAY 'S' END-IF.", used);
    mf("MOVE 'NOPE' TO NM ACCEPT X FROM ENVIRONMENT NM END-ACCEPT MOVE 'a' TO X DISPLAY X.", "a       \n");
    mf("MOVE 'NOPE' TO NM ACCEPT X FROM ENVIRONMENT NM END-ACCEPT MOVE 'EV' TO NM ACCEPT X FROM ENVIRONMENT NM END-ACCEPT DISPLAY X.", "hello   \n");
    // cobc puts spaces.
    check(Dialect::GnuCobol, "MOVE 'NOPE' TO NM MOVE 'old' TO X ACCEPT X FROM ENVIRONMENT NM ON EXCEPTION DISPLAY '[' X ']' END-ACCEPT.", "[        ]\n");
    mf(&format!("MOVE 'EMPTY' TO NM {accept}."), "OK         \n");
    // What DISPLAY UPON ENVIRONMENT-NAME and ENVIRONMENT-VALUE set, with its spaces.
    mf(&format!("MOVE 'QQ' TO NM DISPLAY 'QQ' UPON ENVIRONMENT-NAME DISPLAY 'z ' UPON ENVIRONMENT-VALUE {accept}."), "OK z       \n");
    mf(&format!("DISPLAY 'EV' UPON ENVIRONMENT-NAME DISPLAY 'new' UPON ENVIRONMENT-VALUE {accept}."), "OK new     \n");
    // It does not change the name for ENVIRONMENT-VALUE.
    mf("DISPLAY 'SP' UPON ENVIRONMENT-NAME ACCEPT X FROM ENVIRONMENT NM ACCEPT V FROM ENVIRONMENT-VALUE DISPLAY X V.", "hello    12   \n");
    fails(Dialect::MicroFocus, "ACCEPT X FROM ENVIRONMENT 'EV'.", "has to be an alphanumeric data item here");
    fails(Dialect::MicroFocus, "ACCEPT Z FROM ENVIRONMENT NM.", "Z has to be alphanumeric here");
    fails(Dialect::MicroFocus, "ACCEPT X FROM ENVIRONMENT N.", "has to be an alphanumeric data item here");
}
