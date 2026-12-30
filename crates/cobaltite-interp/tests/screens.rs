//! ACCEPT and DISPLAY on the screen, by the rules of Micro Focus. All of it is from
//! the manual of Visual COBOL, and not compared with its compiler.

use cobaltite_interp::description::Description;
use cobaltite_interp::{run_in, Described, Terminal, Waited, World};
use cobaltite_runtime::screen::{Key, Screen};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

fn lowered(source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_with(source, Rules::of(Dialect::MicroFocus))
}

fn lowered_with(source: &str, rules: std::sync::Arc<Rules>) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules, ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

fn source(special: &str, data: &str, procedure: &str) -> String {
    let special = if special.is_empty() { String::new() } else { format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n{special}.\n") };
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\n{special}DATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n")
}

/// What is displayed on the console at last, and before that the screens.
fn typed(source: &str, keys: &str) -> String {
    let programs = lowered(source).unwrap_or_else(|e| panic!("{e:?}\n{source}"));
    let folder = std::env::temp_dir();
    let description = Description::parse(&format!("format = 1\nkeys = {keys}\n"), "keys.toml", &folder).unwrap();
    let mut described = Described::new(description);
    let mut out = Vec::new();
    let world = World {
        input: &mut std::io::empty(),
        out: &mut out,
        errors: &mut Vec::new(),
        now: &cobaltite_interp::now,
        switches: Vec::new(), arguments: Vec::new(),
        debugging: false,
        mcs: None,
        described: Some(&mut described),
        terminal: None,
    };
    if let Err(e) = run_in(&programs, world) {
        out.extend(format!("error: {e}").bytes());
    }
    assert_eq!(described.unused(), Vec::<String>::new(), "{source}");
    String::from_utf8(out).unwrap()
}

/// The last screen.
#[track_caller]
fn check(special: &str, data: &str, procedure: &str, keys: &str, expected: &str) {
    let out = typed(&source(special, data, procedure), keys);
    let last = out.rsplit("--- screen ").next().unwrap();
    assert_eq!(last, expected, "{procedure}\n{out}");
}

#[track_caller]
fn refused(special: &str, data: &str, procedure: &str, expected: &str) {
    let errors = lowered(&source(special, data, procedure)).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
}

fn end(cursor: &str, text: &str) -> String {
    format!("at the end, cursor at {cursor} ---\n{text}---\n")
}

#[test]
fn places() {
    let data = "01 P PIC 9(4) VALUE 0305.\n01 L PIC 99 VALUE 2.\n01 Q.\n 05 QL PIC 99 VALUE 1.\n 05 QC PIC 99 VALUE 4.";
    let display = |statement: &str, cursor: &str, text: &str| check("", data, &format!("{statement}."), "[]", &end(cursor, text));
    display("DISPLAY 'AB' AT 0102", "1,4", " AB\n");
    display("DISPLAY 'AB' AT 001002", "1,4", " AB\n");
    display("DISPLAY 'AB' AT P", "3,7", "\n\n    AB\n");
    display("DISPLAY 'AB' AT Q", "1,6", "   AB\n");
    display("DISPLAY 'AB' AT LINE L COLUMN 3", "2,5", "\n  AB\n");
    display("DISPLAY 'AB' AT COLUMN 3 LINE L", "2,5", "\n  AB\n");
    display("DISPLAY (L, 3) 'AB'", "2,5", "\n  AB\n");
    display("DISPLAY (L + 1, 3) 'AB'", "3,5", "\n\n  AB\n");
    // Zeros go on from the last DISPLAY, and so do more operands.
    display("DISPLAY 'AB' AT 0102 DISPLAY 'C' AT 0000", "1,5", " ABC\n");
    display("DISPLAY 'AB' AT 0102 DISPLAY 'C' AT 0001", "2,2", " AB\nC\n");
    display("DISPLAY 'AB' AT 0102 DISPLAY 'C' AT 0200", "2,5", " AB\n   C\n");
    display("DISPLAY 'AB' AT 0102 'C' 'D' AT 0201", "2,2", " ABC\nD\n");
    // Each statement starts in the corner again.
    display("DISPLAY 'ABC' UPON CRT DISPLAY 'X' UPON CRT", "1,2", "XBC\n");
    check("CONSOLE IS CRT", data, "DISPLAY 'ABC' DISPLAY 'X'.", "[]", &end("1,2", "XBC\n"));
    // DISPLAY"CRT", but not for UPON CONSOLE, and DISPLAY"CONSOLE" sets it back.
    let with = |set: &str, procedure: &str| typed(&format!("$SET {set}\n{}", source("", data, procedure)), "[]");
    let last = |out: String| out.rsplit("--- screen ").next().unwrap().to_string();
    assert_eq!(last(with("DISPLAY\"CRT\"", "DISPLAY 'ABC' DISPLAY 'X'.")), end("1,2", "XBC\n"));
    assert_eq!(with("DISPLAY\"CRT\"", "DISPLAY 'ABC' UPON CONSOLE."), "ABC\n");
    assert_eq!(with("DISPLAY\"CRT\" DISPLAY\"CONSOLE\"", "DISPLAY 'ABC'."), "ABC\n");
    refused("", data, "DISPLAY 'A' AT 123.", "4 or 6 digits");
    refused("", data, "DISPLAY 'A' AT LINE 3.", "position without a column");
}

/// A second position, which strict mode does not report (T0620), is refused before anything runs. The
/// formats of ACCEPT and DISPLAY have one: HRLHLHPDF801 and HRLHLHPDF80D of Micro Focus, and format 2 on
/// pp. 491 and 495 of the NetCOBOL V12.2 Language Reference. The rules of Fujitsu do not tell how
/// programs are executed (FUJITSU-run.toml), so alone they refuse every program; here those of Micro Focus
/// fill them up.
#[test]
fn a_second_position_is_refused() {
    let data = "01 A PIC X.";
    let mut fujitsu = (*Rules::of(Dialect::Fujitsu)).clone();
    fujitsu.run = fujitsu.run.or(&Rules::of(Dialect::MicroFocus).run);
    let rules = std::sync::Arc::new(fujitsu);
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    for statement in ["ACCEPT A AT 0101 AT 0202", "DISPLAY A AT 0101 AT 0202"] {
        let expected = format!("not supported: {statement}");
        let procedure = format!("{statement}.");
        refused("", data, &procedure, &expected);
        let results = parser.parse_string(&source("", data, &procedure));
        assert!(results.valid, "{:?}", results.errors);
        let tree = results.tree.unwrap();
        let errors_with = |rules: std::sync::Arc<Rules>| -> Vec<String> {
            let model = cobaltite_semantics::analyze(&tree, Options { rules, ..Options::of(Dialect::Fujitsu) });
            let lowered = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false });
            lowered.map(|p| p[0].to_string()).unwrap_err().into_iter().map(|e| e.text).collect()
        };
        let errors = errors_with(rules.clone());
        assert!(errors.iter().any(|e| e.contains(&expected)), "{errors:?}");
        let errors = errors_with(Rules::of(Dialect::Fujitsu));
        assert!(errors.iter().any(|e| e.contains("it is not known how ")), "{errors:?}");
    }
}

#[test]
fn what_is_shown() {
    let data = "01 N PIC 9(3)V99 VALUE 1.5.\n01 S PIC S99 VALUE -12.\n01 G.\n 05 A PIC X(2) VALUE 'AA'.\n 05 FILLER PIC X(3) VALUE '???'.\n \
                05 B PIC 9 OCCURS 2 VALUE 7.\n 05 C REDEFINES B PIC X.";
    let display = |statement: &str, cursor: &str, text: &str| check("", data, &format!("{statement}."), "[]", &end(cursor, text));
    display("DISPLAY N AT 0101 S AT 0201", "2,3", "00150\n12\n");
    display("DISPLAY '-----------' AT 0101 G AT 0101", "1,8", "AA---77----\n");
    display("DISPLAY G AT 0101 MODE IS BLOCK", "1,8", "AA???77\n");
    let full = "DISPLAY 'ABCDE' AT 0101 'FGHIJ' AT 0201 'KLMNO' AT 0301";
    display(&format!("{full} SPACE AT 0202"), "2,2", "ABCDE\nF\n");
    display(&format!("{full} ALL X'01' AT 0202"), "2,2", "ABCDE\nF\nKLMNO\n");
    display(&format!("{full} ALL X'02' AT 0202 'X' AT 0101"), "1,2", "X\n");
    display(&format!("{full} LOW-VALUE AT 0202"), "2,2", "ABCDE\nFGHIJ\nKLMNO\n");
    display(&format!("{full} 'X' AT 0202 WITH BLANK LINE"), "2,3", "ABCDE\n X\nKLMNO\n");
    display(&format!("{full} 'X' AT 0202 WITH BLANK SCREEN"), "2,3", "\n X\n");
    display(&format!("{full} 'X' AT 0202 WITH ERASE EOL"), "2,3", "ABCDE\nFX\nKLMNO\n");
    // With OLDBLANKLINE BLANK LINE is as ERASE EOL (HRCDRHCDIR4O).
    let old = typed(&format!("$SET OLDBLANKLINE\n{}", source("", data, &format!("{full} 'X' AT 0202 WITH BLANK LINE."))), "[]");
    assert_eq!(old.rsplit("--- screen ").next().unwrap(), end("2,3", "ABCDE\nFX\nKLMNO\n"), "{old}");
    display("DISPLAY '*' AT 0101 WITH SIZE 5", "1,6", "*\n");
    display("DISPLAY ALL 'ab' AT 0178 WITH SIZE 7", "2,5", &format!("{}aba\nabab\n", " ".repeat(77)));
    display("DISPLAY 'ABCDE' AT 0101 WITH SIZE 3 'X'", "1,5", "ABCX\n");
    // BKCICIADISS011: other codes below 32 show a character, such as a diamond for 7.
    let out = typed_out(data, "DISPLAY X'07' AT 0101.");
    assert!(out.contains("not supported: DISPLAY of the control character 7 on the screen"), "{out}");
}

/// "$SET: 任意" (HRCDRHCDIR4O of Visual COBOL 11.0): OLDBLANKLINE within a program counts for the statements and screen items after it
/// (HHBUCHCOMP08 of Enterprise Developer 2.3).
#[test]
fn old_blank_line_within_a_program_hrcdrhcdir4o() {
    let line = "DISPLAY 'ABCDE' AT 0101 'FGHIJ' AT 0201 'KLMNO' AT 0301 'X' AT 0202 WITH BLANK LINE";
    let shown = |statements: &str| {
        let out = typed(&source("", "", statements), "[]");
        out.rsplit("--- screen ").next().unwrap().to_string()
    };
    let (old, new) = (end("2,3", "ABCDE\nFX\nKLMNO\n"), end("2,3", "ABCDE\n X\nKLMNO\n"));
    assert_eq!(shown(&format!("{line}.\n$SET OLDBLANKLINE\n")), new);
    assert_eq!(shown(&format!("CONTINUE.\n$SET OLDBLANKLINE\n {line}.")), old);
    assert_eq!(shown(&format!("CONTINUE.\n$SET OLDBLANKLINE\n CONTINUE.\n$SET NOOLDBLANKLINE\n {line}.")), new);
}

#[test]
fn typing() {
    let data = "01 X PIC X(4) VALUE 'ABCD'.\n01 N PIC 9(5) VALUE 0.\n01 E PIC ZZZ99.99 VALUE ZERO.\n01 G.\n 05 A PIC X(2) VALUE SPACE.\n 05 FILLER PIC X.\n 05 B PIC 99 VALUE 0.\n\
                01 STATUS-OF-KEYS.\n 05 K1 PIC 9.\n 05 K2 PIC 99 COMP-X.\n 05 K3 PIC 99 COMP-X.";
    let special = "CRT STATUS IS STATUS-OF-KEYS";
    let accept = |statement: &str, keys: &str, shown: &str, cursor: &str, text: &str| {
        check(special, data, &format!("{statement} DISPLAY {shown}."), &format!("[{keys}]"), &end(cursor, text));
    };
    accept("ACCEPT X AT 0101", "'xy{Enter}'", "X AT 0201 K1 K2", "2,7", "xyCD\nxyCD00\n");
    accept("ACCEPT N AT 0101", "'12{Enter}'", "N AT 0201", "2,6", "12000\n12000\n");
    accept("ACCEPT N AT 0101", "'12.{Enter}'", "N AT 0201", "2,6", "00012\n00012\n");
    accept("ACCEPT E AT 0101", "'123.4{Enter}'", "E AT 0201", "2,9", "  123.40\n  123.40\n");
    // The next field of a group follows by itself.
    accept("ACCEPT G AT 0101", "'xy12{Enter}'", "A AT 0201 B", "2,5", "xy 12\nxy12\n");
    accept("ACCEPT G AT 0101", "'x{Tab}1{BackTab}{BackTab}z{Enter}'", "A AT 0201 B", "2,5", "z  10\nz 10\n");
    // With AUTO it ends without Enter. CRT STATUS is then 1, a character in the Language
    // Reference (HRLHLHPDF205) and a number in the book of Adis (BKCICIADISS031), so it is refused.
    check("", data, "ACCEPT X AT 0101 WITH AUTO DISPLAY X AT 0201.", "['wxyz']", &end("2,5", "wxyz\nwxyz\n"));
    let out = typed(&source(special, data, "ACCEPT X AT 0101 WITH AUTO."), "['wxyz']");
    assert!(out.contains("as the Language Reference gives the character 1 for it and the book of Adis the number 1 (USC041 "), "{out}");
    // Nothing is typed, so nothing is changed.
    accept("MOVE 'A' TO X ACCEPT X AT 0101 WITH UPPER", "'{Enter}'", "X AT 0201", "2,5", "A\nA\n");
    accept("ACCEPT X AT 0101 WITH UPPER", "'xy{Enter}'", "X AT 0201", "2,5", "XYCD\nXYCD\n");
    accept("ACCEPT X AT 0101 WITH SECURE", "'secr{Enter}'", "X AT 0201", "2,5", "\nsecr\n");
    accept("MOVE SPACE TO X ACCEPT X AT 0101 WITH REQUIRED", "'{Enter}a{Enter}'", "X AT 0201", "2,5", "a\na\n");
    let out = typed(&source("", data, "MOVE 'A' TO X ACCEPT X AT 0101 WITH PROMPT '.'."), "['b{Enter}']");
    assert_eq!(out, "--- screen for ACCEPT 1, cursor at 1,1 ---\nA...\n---\n--- screen at the end, cursor at 1,5 ---\nb\n---\n");
}

#[test]
fn keys() {
    let data = "01 X PIC X(4) VALUE SPACE.\n01 F PIC 99 COMP-X VALUE 1.\n01 G.\n 05 FILLER PIC 99 COMP-X VALUE 1.\n 05 FILLER PIC X VALUE '1'.\n \
                05 FILLER PIC 99 COMP-X VALUE 0.\n 05 FILLER PIC 99 COMP-X VALUE 11.\n01 S.\n 05 S1 PIC X.\n 05 S2 PIC 99 COMP-X.\n 05 S3 PIC X.\n\
                01 N PIC 999.\n01 C PIC 9(4) VALUE 0103.";
    let accept = "ACCEPT X AT 0101 ON EXCEPTION MOVE S2 TO N DISPLAY 'key' AT 0301 N NOT ON EXCEPTION DISPLAY 'done' AT 0301 END-ACCEPT DISPLAY X AT 0201 S1.";
    let special = "CRT STATUS IS S";
    check(special, data, &format!("CALL X'AF' USING F G {accept}"), "['ab{F3}']", &end("2,6", "ab\nab  1\nkey003\n"));
    check(special, data, &format!("CALL X'AF' USING F G {accept}"), "['ab{Enter}']", &end("2,6", "ab\nab  0\ndone\n"));
    // They are off at first.
    check(special, data, accept, "['ab{F3}c{Enter}']", &end("2,6", "abc\nabc 0\ndone\n"));
    check("CURSOR IS C", data, "ACCEPT X AT 0101 DISPLAY C AT 0201.", "['b{Enter}']", &end("2,5", "  b\n0104\n"));
    // Without a valid place it is left alone.
    check("CURSOR IS C", data, "MOVE 0 TO C ACCEPT X AT 0101 DISPLAY C AT 0201.", "['b{Enter}']", &end("2,5", "b\n0000\n"));
    // A place in no field: the next field by the Language Reference, the first by the book of Adis
    // (BKCICIADISS001 to 067 of Visual COBOL 11.0; BKCICIADISS018).
    let out = typed(&source("CURSOR IS C", data, "MOVE 0110 TO C ACCEPT X AT 0101."), "[]");
    assert!(out.contains("as the Language Reference puts the cursor in the next field and the book of Adis in the first one (USC040 "), "{out}");
    let wrong = |keys: &str| typed(&source("", data, "ACCEPT X AT 0101."), keys);
    assert!(wrong("['ab']").ends_with("value 1 of `keys` in the description of the input does not end this ACCEPT"));
    assert!(wrong("['a{Enter}b']").ends_with("value 1 of `keys` in the description of the input goes on after the end of this ACCEPT"));
    assert!(wrong("[]").ends_with("but this ACCEPT is another one"));
}

#[test]
fn screen_section() {
    let data = "01 NAME PIC X(5) VALUE 'SMITH'.\n01 AMOUNT PIC 9(3)V99 VALUE 12.5.\n01 T PIC X(3) VALUE 'old'.\n01 C PIC 9 VALUE 2.\n\
        SCREEN SECTION.\n\
        01 S1 FOREGROUND-COLOR C.\n 05 BLANK SCREEN.\n 05 LINE 2 COLUMN 3 VALUE 'Name:'.\n 05 S-NAME COLUMN PLUS 2 PIC X(5) USING NAME.\n \
        05 VALUE '<'.\n 05 LINE PLUS 2 COLUMN 3 VALUE 'Amount'.\n 05 S-AMOUNT COL 10 PIC ZZ9.99 USING AMOUNT.\n 05 LINE 6 PIC X(3) TO T.\n 05 LINE 7 VALUE 'End'.";
    let all = "\n  Name: SMITH<\n\n  Amount  12.50\n\n\nEnd\n";
    check("", data, "DISPLAY S1.", "[]", &end("7,4", all));
    // One item is where it is in its record.
    check("", data, "DISPLAY S-AMOUNT.", "[]", &end("4,16", "\n\n\n          12.50\n"));
    check("", data, "DISPLAY S1 AT 0201.", "[]", &end("8,4", &format!("\n{all}")));
    // In the order of the description, and only what was typed is moved.
    let typed = "DISPLAY S1 ACCEPT S1 DISPLAY NAME AT 1001 AMOUNT AT 1101 T AT 1201.";
    let lines = |name: &str, amount: &str, t: &str, more: &str| format!("\n  Name: {name}<\n\n  Amount {amount}\n\n{t}\nEnd\n\n\n{more}");
    check("", data, typed, "['{Enter}']", &end("12,4", &lines("SMITH", " 12.50", "", "SMITH\n01250\nold\n")));
    check("", data, typed, "['Jones{Tab}7{Tab}new{Enter}']", &end("12,4", &lines("Jones", " 72.50", "new", "Jones\n07250\nnew\n")));
    check("", data, "DISPLAY S-NAME ACCEPT S-NAME DISPLAY NAME AT 1001.", "['x{Enter}']", &end("10,6", &format!("\n        xMITH\n{}xMITH\n", "\n".repeat(7))));
    refused("", "SCREEN SECTION.\n01 S.\n 05 VALUE 'A'.", "ACCEPT S.", "nothing which could be typed");
}

/// DE-EDIT"1" (HRCDRHCDIR2K) for the moves of the screen: FROM and USING (HRLHLHPDF50C) are as a MOVE, also those of ACCEPTREFRESH
/// (HRCDRHCDIR10). What ACCEPT moves to the item of TO and USING (HRLHLHPDF501) was typed into an edited item, so whether it is all
/// digits is not known before: the point UDI033.
#[test]
fn de_edit_1_on_the_screen_udi033_hrlhlhpdf50c_hrlhlhpdf501() {
    let with = |set: &str, data: &str, procedure: &str| format!("$SET {set}\n{}", source("", data, procedure));
    let a = "01 A PIC 909V99.\n01 X REDEFINES A PIC X(5).\nSCREEN SECTION.\n01 S.\n 05 LINE 1 COLUMN 1 PIC 9(5) FROM A.";
    let last = |set: &str, digits: &str| typed(&with(set, a, &format!("MOVE '{digits}' TO X DISPLAY S.")), "[]").rsplit("--- screen ").next().unwrap().to_string();
    assert_eq!(last("DE-EDIT\"1\"", "30456"), end("1,6", "30456\n"));
    assert_eq!(last("DE-EDIT\"2\"", "30456"), end("1,6", "00034\n"));
    let refused = |set: &str, data: &str, procedure: &str, expected: &str| {
        let errors = lowered(&with(set, data, procedure)).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected) && e.contains("(UDI033 ")), "{errors:?}");
    };
    // A picture which always has another character is refused, and other contents stop the run.
    refused("DE-EDIT\"1\"", "01 A PIC ZZ9.99.\nSCREEN SECTION.\n01 S.\n 05 LINE 1 COLUMN 1 PIC 9(5) FROM A.", "DISPLAY S.", "moving A with DE-EDIT\"1\", as its picture always has a character which is no digit");
    let stops = typed(&with("DE-EDIT\"1\"", a, "MOVE '3 456' TO X DISPLAY S."), "[]");
    assert!(stops.contains("not supported: moving A with DE-EDIT\"1\", as its characters are not all digits (UDI033 "), "{stops}");
    let refreshed = "01 A PIC 909V99.\n01 X REDEFINES A PIC X(5).\nSCREEN SECTION.\n01 S.\n 05 LINE 1 COLUMN 1 PIC 9(5) USING A.";
    let stops = typed(&with("DE-EDIT\"1\" ACCEPTREFRESH", refreshed, "MOVE '3 456' TO X ACCEPT S."), "[]");
    assert!(stops.contains("as its characters are not all digits (UDI033 "), "{stops}");
    for clause in ["TO", "USING"] {
        let data = format!("01 N PIC 9(5) VALUE 1.\nSCREEN SECTION.\n01 S.\n 05 LINE 1 COLUMN 1 PIC ZZZZ9 {clause} N.");
        refused("DE-EDIT\"1\"", &data, "ACCEPT S.", "not supported: ACCEPT of an edited item of the screen into N with DE-EDIT\"1\", as what is typed need not be all digits");
        assert!(lowered(&with("DE-EDIT\"2\"", &data, "ACCEPT S.")).is_ok(), "{clause}");
    }
    // Characters are moved as they are.
    assert!(lowered(&with("DE-EDIT\"1\"", "01 N PIC X(5).\nSCREEN SECTION.\n01 S.\n 05 LINE 1 COLUMN 1 PIC ZZZZ9 TO N.", "ACCEPT S.")).is_ok());
}

/// Both are on the same screen then.
#[test]
fn console_and_screen() {
    check("", "", "DISPLAY 'before'. DISPLAY 'A' AT 0301. DISPLAY 'B'. DISPLAY 'C'.", "[]", &end("5,1", "\n\nAB\nC\n"));
}

/// HRLHLHPDF509: the words of the item of CONTROL change those of the clauses when
/// the program runs. Spaces leave them as they are; `=` is a space.
#[test]
fn control() {
    let data = |control: &str| {
        format!(
            "01 K PIC X(60) VALUE {}.\n01 NAME PIC X(4) VALUE 'ab'.\n\
             SCREEN SECTION.\n01 S CONTROL K.\n 05 LINE 1 COLUMN 1 PIC X(4) USING NAME UPPER.\n 05 LINE 3 COLUMN 1 VALUE 'C'.",
            if control.is_empty() { "SPACES".to_string() } else { format!("'{control}'") }
        )
    };
    let typed = |control: &str, expected: &str| {
        check("", &data(control), "DISPLAY 'Z' AT 0201 DISPLAY S ACCEPT S DISPLAY NAME AT 0501.", "['xy{Enter}']", expected);
    };
    typed("", &end("5,5", "XY\nZ\nC\n\nXY\n"));
    typed("NO UPPER", &end("5,5", "xy\nZ\nC\n\nxy\n"));
    typed("BLANK SCREEN FCOLOR=3 BCOLOR IS BLUE", &end("5,5", "XY\n\nC\n\nXY\n"));
    typed("SECURE HIGHLIGHT", &end("5,5", "\nZ\nC\n\nXY\n"));
    let error = |control: &str, expected: &str| {
        let out = typed_out(&data(control), "DISPLAY S.");
        assert!(out.contains(expected), "{out}");
    };
    error("upper", "K of CONTROL has upper, which is none of its words");
    error("FCOLOR 16", "K of CONTROL has FCOLOR 16");
    error("PROTECT", "not supported: PROTECT in K of CONTROL");
    let nested = "01 K PIC X(9).\nSCREEN SECTION.\n01 S CONTROL K.\n 05 T CONTROL K VALUE 'A'.";
    refused("", nested, "DISPLAY S.", "CONTROL cannot be in an item of a group which has it");
    refused("", "01 K PIC 9(9).\nSCREEN SECTION.\n01 S CONTROL K VALUE 'A'.", "DISPLAY S.", "the item of CONTROL has to be one of characters");
}

fn typed_out(data: &str, procedure: &str) -> String {
    typed(&source("", data, procedure), "[]")
}

/// MS (HRLHLHDMSO01 of Visual COBOL 3.0 to 11.0): LIN and COL in a position specification,
/// the cursor where no place is given, a group as one item, UPDATE, LENGTH-CHECK, and the
/// ACCEPTREFRESH which it sets (HRCDRHCDIR10).
#[test]
fn microsoft() {
    let data = "01 H.\n 05 HA PIC X(2) VALUE 'AA'.\n 05 FILLER PIC X VALUE '-'.\n 05 HB PIC X(2) VALUE 'BB'.\n\
                01 X PIC X(4) VALUE 'ABCD'.\n01 Y PIC X(4) VALUE 'QQQQ'.\n01 N PIC 99 VALUE 5.\n\
                SCREEN SECTION.\n01 S.\n 05 LINE 1 COLUMN 1 PIC X(4) USING X.\n 05 LINE 2 COLUMN 1 PIC X(4) TO Y.";
    let screen = |set: &str, procedure: &str, keys: &str| {
        let out = typed(&format!("$SET {set}\n{}", source("", data, procedure)), keys);
        out.rsplit("--- screen ").next().unwrap().to_string()
    };
    let ms = |procedure: &str, keys: &str| screen("MS", procedure, keys);
    assert_eq!(ms("MOVE 2 TO LIN MOVE 3 TO COL DISPLAY (LIN, COL) 'AB' DISPLAY (LIN + 1, COL - 1) 'C'.", "[]"), end("3,3", "\n  AB\n C\n"));
    // ERASE without a place clears from the cursor on, and not the whole screen.
    let erase = "DISPLAY (1, 1) 'ABCDEF' (2, 1) 'GHIJ' DISPLAY (1, 3) 'x' DISPLAY ERASE.";
    assert_eq!(ms(erase, "[]"), end("1,4", "ABx\n"));
    assert_eq!(screen("NOMS", erase, "[]"), end("1,1", ""));
    // A group is one item.
    assert_eq!(ms("DISPLAY (1, 1) H.", "[]"), end("1,6", "AA-BB\n"));
    // Without UPDATE the field starts with spaces; ACCEPT at the cursor.
    assert_eq!(ms("ACCEPT (1, 1) X DISPLAY (2, 1) X.", "['z{Enter}']"), end("2,5", "z\nz\n"));
    assert_eq!(ms("ACCEPT (1, 1) X WITH UPDATE DISPLAY (2, 1) X.", "['z{Enter}']"), end("2,5", "zBCD\nzBCD\n"));
    assert_eq!(ms("DISPLAY (2, 3) 'AB' ACCEPT X WITH UPDATE DISPLAY (5, 1) X.", "['z{Enter}']"), end("5,5", "\n  ABzBCD\n\n\nzBCD\n"));
    assert_eq!(ms("MOVE SPACE TO X ACCEPT (1, 1) X WITH LENGTH-CHECK UPDATE DISPLAY (2, 1) X.", "['{Enter}abcd{Enter}']"), end("2,5", "abcd\nabcd\n"));
    // ACCEPTREFRESH: X is moved to its item before ACCEPT.
    assert_eq!(ms("DISPLAY S MOVE 'WXYZ' TO X ACCEPT S DISPLAY (3, 1) X Y.", "['{Enter}']"), end("3,9", "WXYZ\n\nWXYZQQQQ\n"));
    let errors = lowered(&format!("$SET MS\n{}", source("", data, "ACCEPT (1, 1) N."))).map(|p| p[0].to_string()).unwrap_err();
    assert!(errors.iter().any(|e| e.contains("ACCEPT of N without UPDATE with MS")), "{errors:?}");
}

/// A program of the window syntax of ACUCOBOL-GT, which is only for the fixed format (uiwnsy of
/// Server Express 4.0 SP2): with PREPROCESS"window1", and each line from column 8 on.
fn windowed(data: &str, procedure: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    windowed_with("PREPROCESS\"window1\" ENDP", data, procedure)
}

/// The same with these directives in place of `PREPROCESS"window1" ENDP`.
fn windowed_with(set: &str, data: &str, procedure: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let source = format!(
        "      $SET {set}\n{}{}{}{}",
        lines("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION."),
        lines(data),
        lines("PROCEDURE DIVISION."),
        lines(procedure)
    );
    // What is behind column 72 would be cut, and the test would be of another program.
    assert!(source.lines().skip(1).all(|l| l.chars().count() <= 72), "a line is too long:\n{source}");
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(&source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options::of(Dialect::MicroFocus));
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// What a run with keys in a description of the input writes, or its error.
fn run_windowed(data: &str, procedure: &str, keys: &str) -> String {
    let programs = windowed(data, procedure).unwrap_or_else(|e| panic!("{e:?}\n{procedure}"));
    let description = Description::parse(&format!("format = 1\nkeys = {keys}\n"), "keys.toml", &std::env::temp_dir()).unwrap();
    let mut described = Described::new(description);
    let mut out = Vec::new();
    let world = World {
        input: &mut std::io::empty(),
        out: &mut out,
        errors: &mut Vec::new(),
        now: &cobaltite_interp::now,
        switches: Vec::new(), arguments: Vec::new(),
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

/// BKUIUIWNSYS003F002 and F003 of Visual COBOL 11.0, uiwnsy of Server Express 4.0 SP2: a window
/// is a virtual terminal whose positions count from its corner, ERASE clears it, and POP-UP AREA
/// keeps what is under it for CLOSE WINDOW.
#[test]
fn windows() {
    let last = |out: String| out.rsplit("--- screen ").next().unwrap().to_string();
    let stars = "*".repeat(80);
    let procedure = "DISPLAY ALL '*' AT 0101 WITH SIZE 400\n\
                     DISPLAY WINDOW LINE 2 COLUMN 3 SIZE 4 LINES 2 ERASE\n\
                     DISPLAY 'AB' AT 0102\nDISPLAY 'CD' AT 0203\nSTOP RUN.";
    let rest = "*".repeat(74);
    let expected = format!("{stars}\n** AB {rest}\n**  CD{rest}\n{stars}\n{stars}\n");
    assert_eq!(last(run_windowed("", procedure, "[]")), end("3,6", &expected));
    // Not given, zero or off the screen: the top line and the first column, up to the edges.
    let procedure = "DISPLAY WINDOW LINE 0 COLUMN 99 LINES 2\nDISPLAY 'A' AT 0280\nSTOP RUN.";
    assert_eq!(last(run_windowed("", procedure, "[]")), end("2,80", &format!("\n{}A\n", " ".repeat(79))));
    let data = "01 S PIC X(10).";
    let procedure = "DISPLAY 'base' AT 0101\n\
                     DISPLAY WINDOW SIZE 3 LINES 1 ERASE POP-UP AREA S\n\
                     DISPLAY 'xy' AT 0101\n\
                     CLOSE WINDOW S\nDISPLAY S AT 0201\nSTOP RUN.";
    assert_eq!(last(run_windowed(data, procedure, "[]")), end("2,11", "base\n0000000001\n"));
    // ACCEPT in a window, and DISPLAY SPACES UPON CRT, which clears it to spaces.
    let data = "01 X PIC X(3) VALUE 'abc'.";
    let procedure = "DISPLAY ALL '-' AT 0101 WITH SIZE 80\nDISPLAY WINDOW COLUMN 5 SIZE 10 LINES 1\n\
                     DISPLAY SPACES UPON CRT\nACCEPT X AT 0102\nDISPLAY X AT 0106\nSTOP RUN.";
    let out = run_windowed(data, procedure, "['z{Enter}']");
    let dashes = "-".repeat(66);
    assert!(out.starts_with(&format!("--- screen for ACCEPT 1, cursor at 1,6 ---\n---- abc      {dashes}\n")), "{out}");
    assert_eq!(last(out), end("1,13", &format!("---- zbc zbc  {dashes}\n")));
}

#[test]
fn windows_refused() {
    let data = "01 S PIC X(10).\n01 T PIC X(10).\n01 A PIC X.";
    let lowering = |procedure: &str, expected: &str| {
        let errors = windowed(data, &format!("{procedure}.")).map(|p| p[0].to_string()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    };
    lowering("DISPLAY BOX AT LINE 1 AT COL 1 SIZE 5 LINES 3", "not supported: DISPLAY BOX");
    lowering("DISPLAY LINE AT LINE 1 AT COL 1 SIZE 5", "not supported: DISPLAY LINE");
    lowering("DISPLAY WINDOW BOXED", "not supported: BOXED");
    lowering("DISPLAY WINDOW SHADOW", "not supported: SHADOW");
    lowering("DISPLAY WINDOW ERASE ERASE", "is there twice");
    lowering("DISPLAY WINDOW POP-UP AREA A", "has to be an item of PIC X(10)");
    lowering("ACCEPT A AT 0101 BEFORE TIME 5 ON EXCEPTION STOP RUN END-ACCEPT", "BEFORE TIME with ON EXCEPTION");
    let running = |procedure: &str, keys: &str, expected: &str| {
        let out = run_windowed(data, &format!("{procedure}\nSTOP RUN."), keys);
        assert!(out.contains(expected), "{out}");
    };
    running("DISPLAY WINDOW LINE 2 LINES 25", "[]", "not supported: a window which goes past the edge of the screen");
    running("DISPLAY WINDOW SIZE 5\nDISPLAY 'A' UPON CRT", "[]", "not supported: ACCEPT or DISPLAY without a position in a window");
    running("DISPLAY WINDOW LINES 2\nDISPLAY 'A' AT 0301", "[]", "not supported: a place below the last line of a window");
    running("DISPLAY 'A' AT 0101 WITH BLANK SCREEN\nDISPLAY WINDOW\nDISPLAY 'A' AT 0101 WITH BLANK LINE", "[]", "not supported: clearing a part of the screen");
    running("DISPLAY WINDOW POP-UP AREA S\nDISPLAY WINDOW POP-UP AREA T\nCLOSE WINDOW S", "[]", "not supported: CLOSE WINDOW of a window which is not the last one");
    running("DISPLAY WINDOW POP-UP AREA S\nMOVE 'x' TO S\nCLOSE WINDOW S", "[]", "S of CLOSE WINDOW has not what DISPLAY WINDOW with POP-UP AREA put into it");
    running("ACCEPT A AT 0101 BEFORE TIME 5", "['a{Enter}']", "not supported: BEFORE TIME with keys in a description of the input");
}

/// The screen at the end of a program of the window syntax with these directives, run on a terminal of 25 lines and
/// 80 columns, or the error of the run.
fn window_screen(set: &str, data: &str, procedure: &str) -> Result<Screen, String> {
    window_screen_typed(set, data, procedure, Vec::new())
}

/// The same, with these keys typed.
fn window_screen_typed(set: &str, data: &str, procedure: &str, keys: Vec<Key>) -> Result<Screen, String> {
    window_screen_and_bells(set, data, procedure, keys).map(|s| s.0)
}

/// The same, and how often the bell rang.
fn window_screen_and_bells(set: &str, data: &str, procedure: &str, keys: Vec<Key>) -> Result<(Screen, usize), String> {
    struct Shown(Option<Screen>, std::collections::VecDeque<Key>, usize);
    impl Terminal for Shown {
        fn size(&self) -> std::io::Result<(usize, usize)> {
            Ok((25, 80))
        }
        fn show(&mut self, screen: &Screen) -> std::io::Result<()> {
            self.0 = Some(screen.clone());
            Ok(())
        }
        fn bell(&mut self) -> std::io::Result<()> {
            self.2 += 1;
            Ok(())
        }
        fn key(&mut self) -> std::io::Result<Option<Key>> {
            Ok(self.1.pop_front())
        }
    }
    let programs = windowed_with(set, data, &format!("{procedure}\nSTOP RUN.")).unwrap_or_else(|e| panic!("{e:?}\n{procedure}"));
    let mut shown = Shown(None, keys.into(), 0);
    let mut out = Vec::new();
    let world = World {
        input: &mut std::io::empty(),
        out: &mut out,
        errors: &mut Vec::new(),
        now: &cobaltite_interp::now,
        switches: Vec::new(), arguments: Vec::new(),
        debugging: false,
        mcs: None,
        described: None,
        terminal: Some(&mut shown),
    };
    run_in(&programs, world).map_err(|e| e.to_string())?;
    Ok((shown.0.expect("it was shown"), shown.2))
}

/// The foreground and the background of a place on the screen, line and column from 1.
fn colours_at(screen: &Screen, line: usize, column: usize) -> (u8, u8) {
    let look = screen.rows().nth(line - 1).unwrap()[column - 1].look;
    (look.foreground, look.background)
}

/// The colours which DISPLAY WINDOW gives are those of the window: they are used whenever the window is erased and
/// as the default colours of later ACCEPT and DISPLAY statements in it, a window which gives none takes those of
/// the current one, and so does the intensity of HIGHLIGHT and LOWLIGHT (ACUCOBOL-GT 8.1.3 Reference Manual,
/// pp. 6-148, 6-149; the pages of Micro Focus, BKUIUIWNSYS003F003 of Visual COBOL 11.0 and uiwnsy of Server
/// Express 4.0 SP2, have the phrases but are silent on it).
#[test]
fn window_colours_are_the_defaults_in_the_window_acu_6_148_6_149() {
    let screen = |procedure: &str| window_screen("PREPROCESS\"window1\" ENDP", "01 C PIC 9 VALUE 6.", procedure).unwrap();
    let green = "DISPLAY ALL '*' AT 0101 WITH SIZE 80 FOREGROUND-COLOR 2\n";
    // Without ERASE the window keeps what is in it, and its DISPLAY takes its colours where it gives none.
    let s = screen(&format!("{green}DISPLAY WINDOW SIZE 10 LINES 1 FOREGROUND-COLOR 4\n    BACKGROUND-COLOR 1\nDISPLAY 'AB' AT 0101\nDISPLAY 'C' AT 0103 WITH FOREGROUND-COLOR C"));
    assert_eq!(s.text().lines().next(), Some(format!("ABC{}", "*".repeat(77)).as_str()));
    assert_eq!([colours_at(&s, 1, 1), colours_at(&s, 1, 2), colours_at(&s, 1, 3), colours_at(&s, 1, 4)], [(4, 1), (4, 1), (6, 1), (2, 0)]);
    // ERASE clears it with its colours, and the background not given is that of the screen.
    let s = screen("DISPLAY WINDOW LINE 2 SIZE 5 LINES 1 ERASE BACKGROUND-COLOR 3");
    assert_eq!([colours_at(&s, 2, 1), colours_at(&s, 2, 5), colours_at(&s, 2, 6)], [(7, 3), (7, 3), (7, 0)]);
    // A window in it takes the colours it does not give from the current window.
    let s = screen("DISPLAY WINDOW SIZE 20 LINES 3 FOREGROUND-COLOR 4\n    BACKGROUND-COLOR 1\nDISPLAY WINDOW LINE 2 SIZE 5 LINES 1 BACKGROUND-COLOR 2\nDISPLAY 'X' AT 0101");
    assert_eq!(colours_at(&s, 2, 1), (4, 2));
    // HIGHLIGHT and LOWLIGHT: the intensity of the statements which give none, also in a window in it.
    let s = screen("DISPLAY WINDOW SIZE 20 LINES 3 HIGHLIGHT\nDISPLAY 'A' AT 0101\nDISPLAY 'B' AT 0102 WITH LOWLIGHT\nDISPLAY WINDOW LINE 2 SIZE 5 LINES 1\nDISPLAY 'C' AT 0101");
    assert_eq!([colours_at(&s, 1, 1), colours_at(&s, 1, 2), colours_at(&s, 2, 1)], [(15, 0), (7, 0), (15, 0)]);
    // A window which gives no colours leaves those which are there, as the screen of Micro Focus does.
    let s = screen(&format!("{green}DISPLAY WINDOW SIZE 10 LINES 1\nDISPLAY 'A' AT 0101"));
    assert_eq!(colours_at(&s, 1, 1), (2, 0));
}

/// REVERSED "exchanges the window's foreground and background colors. This affects every ACCEPT and DISPLAY statement
/// in the new window" (BKUIUIWNSYS003F003 of Visual COBOL 11.0, uiwnsy of Server Express 4.0 SP2; ACUCOBOL-GT 8.1.3
/// Reference Manual, p. 6-148): the colours which a statement gives are exchanged as well.
#[test]
fn reversed_window_exchanges_the_colours_of_every_statement_bkuiuiwnsys003f003() {
    let screen = |procedure: &str| window_screen("PREPROCESS\"window1\" ENDP", "", procedure);
    let s = screen("DISPLAY WINDOW SIZE 10 LINES 1 REVERSED\n    FOREGROUND-COLOR 4 BACKGROUND-COLOR 1\nDISPLAY 'A' AT 0101\nDISPLAY 'B' AT 0102 WITH FOREGROUND-COLOR 2\nDISPLAY 'C' AT 0103 WITH BACKGROUND-COLOR 6").unwrap();
    assert_eq!([colours_at(&s, 1, 1), colours_at(&s, 1, 2), colours_at(&s, 1, 3), colours_at(&s, 1, 10), colours_at(&s, 1, 11)], [(1, 4), (1, 2), (6, 4), (1, 4), (7, 0)]);
    // A window in a reversed one takes its colours as they are then.
    let s = screen("DISPLAY WINDOW SIZE 10 LINES 2 REVERSED\nDISPLAY WINDOW SIZE 5 LINES 1\nDISPLAY 'A' AT 0101").unwrap();
    assert_eq!(colours_at(&s, 1, 1), (0, 7));
    let refused = |procedure: &str, expected: &str| {
        let e = screen(procedure).map(|_| ()).unwrap_err();
        assert!(e.contains(expected), "{e}");
    };
    refused("DISPLAY WINDOW REVERSED\nDISPLAY 'A' AT 0101 WITH REVERSE-VIDEO", "not supported: REVERSE-VIDEO in a window with REVERSED");
    refused("DISPLAY WINDOW REVERSED\nDISPLAY 'A' AT 0101 WITH HIGHLIGHT", "not supported: HIGHLIGHT, LOWLIGHT or a colour from 8 on in a window with REVERSED");
    refused("DISPLAY WINDOW REVERSED\nDISPLAY 'A' AT 0101 WITH FOREGROUND-COLOR 12", "not supported: HIGHLIGHT, LOWLIGHT or a colour from 8 on in a window with REVERSED");
    refused("DISPLAY WINDOW REVERSED LOWLIGHT", "not supported: HIGHLIGHT or LOWLIGHT for a window with REVERSED");
    refused("DISPLAY WINDOW SIZE 10 HIGHLIGHT\nDISPLAY WINDOW SIZE 5 REVERSED", "not supported: HIGHLIGHT or LOWLIGHT for a window with REVERSED");
}

/// ACCEPT in a window takes its colours as DISPLAY does: the colours of the window where it gives none (ACUCOBOL-GT
/// 8.1.3, pp. 6-148, 6-149), exchanged with REVERSED, those it gives too (BKUIUIWNSYS003F003).
#[test]
fn accept_in_a_coloured_or_reversed_window_bkuiuiwnsys003f003() {
    let data = "01 X PIC X(2) VALUE 'ab'.\n01 Y PIC X(2) VALUE 'cd'.";
    let screen = |window: &str| {
        let procedure = format!("{window}\nACCEPT X AT 0101\nACCEPT Y AT 0104 WITH FOREGROUND-COLOR 2");
        window_screen_typed("PREPROCESS\"window1\" ENDP", data, &procedure, vec![Key::Enter, Key::Enter]).unwrap()
    };
    let s = screen("DISPLAY WINDOW SIZE 10 LINES 1 FOREGROUND-COLOR 4\n    BACKGROUND-COLOR 1");
    assert_eq!(s.text().lines().next(), Some("ab cd"));
    assert_eq!([colours_at(&s, 1, 1), colours_at(&s, 1, 2), colours_at(&s, 1, 4), colours_at(&s, 1, 5)], [(4, 1), (4, 1), (2, 1), (2, 1)]);
    let s = screen("DISPLAY WINDOW SIZE 10 LINES 1 REVERSED\n    FOREGROUND-COLOR 4 BACKGROUND-COLOR 1");
    assert_eq!([colours_at(&s, 1, 1), colours_at(&s, 1, 4), colours_at(&s, 1, 3)], [(1, 4), (1, 2), (1, 4)]);
}

/// WITH COLOR, with COLOR given to the preprocessor: the foreground black 1 to white 8, the background black 32 to
/// brown 224, and the video attributes 1024 to 16384 added to them; 0 for "the default system attribute"; with
/// FOREGROUND-COLOR or BACKGROUND-COLOR its colours are ignored and the rest is taken (BKUIUIWNSYS003F003 of Visual
/// COBOL 11.0, uiwnsy of Server Express 4.0 SP2). "The default run-time system attribute is white foreground on black
/// background, unless defined otherwise in the terminfo database" (uidatt of Server Express 4.0 SP2); this page of Micro
/// Focus wins over p. 6-26 of ACUCOBOL-GT 8.1.3 (rule 3), where a missing colour is that of the current window.
#[test]
fn window_with_color_bkuiuiwnsys003f003() {
    let set = "PREPROCESS\"window1\" COLOR ENDP";
    let data = "01 V PIC 9(5) VALUE 9.\n01 F PIC 99 VALUE 8.";
    let screen = |procedure: &str| window_screen(set, data, procedure);
    let at = |procedure: &str| colours_at(&screen(&format!("{procedure}\nDISPLAY 'A' AT 0101")).unwrap(), 1, 1);
    // Red on blue, and with high intensity.
    assert_eq!(at("DISPLAY WINDOW SIZE 5 LINES 1 WITH COLOR 69"), (4, 1));
    assert_eq!(at("DISPLAY WINDOW SIZE 5 LINES 1 WITH COLOR 4165"), (12, 1));
    // 0 is white for the foreground and black for the background, the default run-time system attribute (uidatt).
    assert_eq!(at("DISPLAY WINDOW SIZE 5 LINES 1 WITH COLOR 64"), (7, 1));
    assert_eq!(at("DISPLAY WINDOW SIZE 5 LINES 1 WITH COLOR 3"), (2, 0));
    // FOREGROUND-COLOR: the colours of COLOR are ignored, its intensity is not.
    assert_eq!(at("DISPLAY WINDOW SIZE 5 LINES 1 WITH COLOR 4165 FOREGROUND-COLOR 2"), (10, 0));
    let lowering = |procedure: &str, expected: &str| {
        let errors = windowed_with(set, data, &format!("{procedure}.")).map(|p| p[0].to_string()).unwrap_err();
        assert!(errors.iter().any(|e| e.contains(expected)), "{errors:?}");
    };
    lowering("DISPLAY WINDOW WITH COLOR 1093", "not supported: 1093 of WITH COLOR in DISPLAY WINDOW, as reverse video (1024)");
    lowering("DISPLAY WINDOW WITH COLOR 8261", "not supported: 8261 of WITH COLOR in DISPLAY WINDOW, as underline (8192) or blink (16384)");
    lowering("DISPLAY WINDOW WITH COLOR 16453", "not supported: 16453 of WITH COLOR in DISPLAY WINDOW, as underline (8192) or blink (16384)");
    // White, 25 on the page.
    lowering("DISPLAY WINDOW WITH COLOR 264", "not supported: 264 of WITH COLOR in DISPLAY WINDOW, as a white background is 25");
    lowering("DISPLAY WINDOW WITH COLOR 25", "not supported: 25 of WITH COLOR in DISPLAY WINDOW, as a white background is 25");
    lowering("DISPLAY WINDOW WITH COLOR 30", "not supported: 30 of WITH COLOR in DISPLAY WINDOW, as a white background is 25");
    lowering("DISPLAY WINDOW WITH COLOR 26", "not supported: 26 of WITH COLOR in DISPLAY WINDOW, as a white background is 25");
    lowering("DISPLAY WINDOW WITH COLOR 6213", "6213 of WITH COLOR, as it has both low intensity (2048) and high intensity (4096)");
    lowering("DISPLAY WINDOW WITH COLOR 9", "9 of WITH COLOR, as the foreground is 1 to 8");
    lowering("DISPLAY WINDOW WITH COLOR 40000", "40000 of WITH COLOR, as the values of its table add up to at most 32767");
    lowering("DISPLAY WINDOW FOREGROUND-COLOR 8", "a colour of DISPLAY WINDOW has to be from 0 to 7");
    lowering("DISPLAY WINDOW HIGHLIGHT LOWLIGHT", "is there twice");
    let e = screen("DISPLAY WINDOW WITH COLOR V").map(|_| ()).unwrap_err();
    assert!(e.contains("9 of WITH COLOR, as the foreground is 1 to 8"), "{e}");
    let e = screen("DISPLAY WINDOW BACKGROUND-COLOR F").map(|_| ()).unwrap_err();
    assert!(e.contains("BACKGROUND-COLOR of DISPLAY WINDOW is 8, but it has to be from 0 to 7"), "{e}");
    let e = screen("DISPLAY WINDOW WITH COLOR 2117 HIGHLIGHT").map(|_| ()).unwrap_err();
    assert!(e.contains("HIGHLIGHT or LOWLIGHT of DISPLAY WINDOW is not the intensity which its WITH COLOR gives"), "{e}");
}

/// BEFORE TIME, in hundredths of a second: the ACCEPT ends when nothing is typed in time, and
/// the time stops with the first character (BKUIUIWNSYS003F001).
#[test]
fn before_time() {
    struct Clock {
        keys: std::collections::VecDeque<Key>,
        limits: Vec<std::time::Duration>,
        last: Option<Screen>,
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
            Ok(())
        }
        fn key(&mut self) -> std::io::Result<Option<Key>> {
            Ok(self.keys.pop_front())
        }
        fn key_within(&mut self, limit: std::time::Duration) -> std::io::Result<Waited> {
            self.limits.push(limit);
            Ok(self.keys.pop_front().map_or(Waited::Late, Waited::Key))
        }
    }
    let data = "01 X PIC X(3) VALUE 'abc'.\n01 N PIC 9(3) VALUE 250.";
    let run = |keys: Vec<Key>| {
        let programs = windowed(data, "ACCEPT X AT 0101 BEFORE TIME N\nDISPLAY X AT 0201\nSTOP RUN.").unwrap();
        let mut clock = Clock { keys: keys.into(), limits: Vec::new(), last: None };
        let mut out = Vec::new();
        let world = World {
            input: &mut std::io::empty(),
            out: &mut out,
            errors: &mut Vec::new(),
            now: &cobaltite_interp::now,
            switches: Vec::new(), arguments: Vec::new(),
            debugging: false,
            mcs: None,
            described: None,
            terminal: Some(&mut clock),
        };
        let result = run_in(&programs, world).map_err(|e| e.to_string());
        (result, clock.last.map(|s| s.text()).unwrap_or_default(), clock.limits)
    };
    let seconds = vec![std::time::Duration::from_millis(2500)];
    assert_eq!(run(Vec::new()), (Ok(0), "abc\nabc\n".to_string(), seconds.clone()));
    assert_eq!(run(vec![Key::Character('z'), Key::Enter]), (Ok(0), "zbc\nzbc\n".to_string(), seconds));
    let (result, _, _) = run(vec![Key::Tab]);
    assert!(result.as_ref().is_err_and(|e| e.contains("not supported: Tab before the time of BEFORE TIME is over")), "{result:?}");
}

/// The book "Adis" (GUID-D9C822FD of Visual COBOL 11.0), BKCICIADISS017: an item of the SCREEN
/// SECTION has a work area. Only DISPLAY moves the item of the data into it and only ACCEPT
/// moves it out, so a second ACCEPT without a DISPLAY in between starts from what the first one
/// left there, and not from what the item of the data has now.
#[test]
fn work_area_of_the_screen_section() {
    let data = "01 NAME PIC X(5) VALUE 'SMITH'.\nSCREEN SECTION.\n01 S1.\n 05 LINE 2 COLUMN 3 VALUE 'Name:'.\n 05 S-NAME COLUMN PLUS 2 PIC X(5) USING NAME.";
    let lines = |name: &str| format!("\n  Name: {name}\n{}{name}\n", "\n".repeat(7));
    let twice = |between: &str| format!("DISPLAY S1 ACCEPT S1 MOVE 'abcde' TO NAME {between} ACCEPT S1 DISPLAY NAME AT 1001.");
    check("", data, &twice(""), "['Jones{Enter}', 'x{Enter}']", &end("10,6", &lines("xones")));
    // With a DISPLAY in between it starts from the item of the data.
    check("", data, &twice("DISPLAY S1"), "['Jones{Enter}', 'x{Enter}']", &end("10,6", &lines("xbcde")));
}

/// BKCICIADISS013: in a group each elementary item is a field of its own, and a FILLER only
/// takes up its positions. BKCICIADISS015, with its example on a screen of 80 columns: the items
/// are at line 1 column 1, line 1 column 56 and line 3 column 11, and what is on the screen
/// where the FILLER items are stays as it was.
#[test]
fn fillers_in_groups() {
    let data = "01 DISPLAY-ITEM.\n 03 DISPLAY-ITEM-1 PIC X(20) VALUE 'first'.\n 03 FILLER PIC X(35) VALUE ALL '?'.\n \
                03 DISPLAY-ITEM-2 PIC 9(10) VALUE 2.\n 03 FILLER PIC X(105).\n 03 DISPLAY-ITEM-3 PIC Z(4)9 VALUE '    3'.";
    let dots = |n: usize| ".".repeat(n);
    let text = format!("first{}{}0000000002{}\n{}\n{}    3{}\n", " ".repeat(15), dots(35), dots(15), dots(80), dots(10), dots(65));
    check("", data, "DISPLAY ALL '.' AT 0101 WITH SIZE 240 DISPLAY DISPLAY-ITEM AT 0101.", "[]", &end("3,16", &text));
}

/// BKCICIADISS021: a place of AT which is off the screen moves the screen up by one line, and
/// the lines of an ACCEPT or DISPLAY of several fields which go past it are lost. The screen of
/// a description of the input has 25 lines.
#[test]
fn below_the_screen() {
    let data = "01 W.\n 05 W1 PIC X(80) VALUE 'one'.\n 05 W2 PIC X(3) VALUE 'two'.";
    let display = |statement: &str, cursor: &str, text: &str| check("", data, &format!("{statement}."), "[]", &end(cursor, text));
    let up = format!("B\n{}C\n", "\n".repeat(23));
    display("DISPLAY 'A' AT 0101 'B' AT 0201 'C' AT 2601", "25,2", &up);
    // The page says only that the screen "scrolls up one line" (BKCICIADISS021). That the item
    // then is on the last line, line 25, and that AT 4001 scrolls once and not 15 times, is inferred
    // from that wording, not stated.
    display("DISPLAY 'A' AT 0101 'B' AT 0201 'C' AT 4001", "25,2", &up);
    display("DISPLAY 'A' AT 0101 W AT 2501", "25,80", &format!("A\n{}one\n", "\n".repeat(23)));
}

/// BKCICIADISS008: an item takes as many characters on the screen as it has bytes in memory.
/// BKCICIADISS009: a 9(4) COMP item takes 2, and its bytes are copied to the screen as they
/// are; only the DISPLAY of ANSI makes numbers USAGE DISPLAY first. Bytes below 32 are refused
/// (BKCICIADISS011, see `what_is_shown`).
#[test]
fn binary_items() {
    // 9025 is X'2341', "#A".
    let data = "01 B PIC 9(4) COMP VALUE 9025.\n01 S PIC S9(4) COMP VALUE 9025.\n01 X PIC 9(4) COMP-X VALUE 9025.\n01 ONE PIC 9(4) COMP VALUE 1.";
    check("", data, "DISPLAY B AT 0101 S AT 0201 X AT 0301.", "[]", &end("3,3", "#A\n#A\n#A\n"));
    assert_eq!(typed_out(data, "DISPLAY B."), "9025\n");
    let out = typed_out(data, "DISPLAY ONE AT 0101.");
    assert!(out.contains("not supported: DISPLAY of the control character 0 on the screen"), "{out}");
}

/// Backspace and Delete with the restore and overflow buffers of Adis (Backspace Character, 機能 14 of BKCICIADISS043
/// of Visual COBOL 11.0; uikeyc of Server Express 4.0 SP2): Backspace after Delete puts back what Delete took, not
/// what was there at first; in insert mode Delete fills the end from what the insert pushed out. The pages do not
/// tell whether the end of an ACCEPT empties the buffers, so Backspace in the next one past what it typed itself is
/// not supported.
#[test]
fn restore_and_overflow_buffers_of_adis_bkciciadiss043() {
    let data = "01 X PIC X(4) VALUE 'ABCD'.";
    check("", data, "ACCEPT X AT 0101 DISPLAY X AT 0201.", "['{Right}{Delete}{Backspace}{Enter}']", &end("2,5", "BCD\nBCD\n"));
    check("", data, "ACCEPT X AT 0101 DISPLAY X AT 0201.", "['{Insert}xy{Delete}{Enter}']", &end("2,5", "xyBC\nxyBC\n"));
    let out = typed(&source("", data, "ACCEPT X AT 0101 ACCEPT X AT 0101."), "['x{Enter}', '{Right}{Backspace}']");
    assert!(out.contains("do not tell whether the end of an ACCEPT empties these buffers; only Clear Screen is said to (USC032 "), "{out}");
}

/// HRLHLHPDF506: BLANK WHEN ZERO of an item of the screen "has no effect when the cursor is in the field", so the first field shows its
/// zero at the start of the ACCEPT, and the second one, where the cursor is not, is blank; at the end both are. An item of the data with
/// the clause has spaces, and they are what is shown: the page is about the Screen Section.
#[test]
fn blank_when_zero_of_the_current_field_hrlhlhpdf506() {
    let data = "01 N PIC 99 VALUE 0.\n01 M PIC 999 VALUE 0.\n01 D PIC 99 BLANK WHEN ZERO VALUE 0.\nSCREEN SECTION.\n01 S.\n \
                05 LINE 1 COL 1 PIC 99 USING N BLANK WHEN ZERO.\n 05 LINE 2 COL 1 PIC **9 USING M BLANK WHEN ZERO.";
    let all = typed(&source("", data, "DISPLAY S ACCEPT S DISPLAY '<' AT 0301."), "['{Tab}{Tab}{Enter}']");
    assert_eq!(all, format!("--- screen for ACCEPT 1, cursor at 1,1 ---\n00\n---\n--- screen {}", end("3,2", "\n\n<\n")));
    // What is typed is moved, and a zero typed is blank once the field is left.
    check("", data, "DISPLAY S ACCEPT S DISPLAY N AT 0301 M AT 0401.", "['00{Tab}7{Enter}']", &end("4,4", "\n**7\n00\n007\n"));
    let all = typed(&source("", data, "MOVE 0 TO D ACCEPT D AT 0101."), "['{Enter}']");
    assert!(all.starts_with("--- screen for ACCEPT 1, cursor at 1,2 ---\n---\n"), "{all}");
}

/// What DISPLAY S and ACCEPT S have for the last item in `01 S`, with all its options.
fn last_pieces(screen: &str) -> Vec<String> {
    last_pieces_with(screen, Rules::of(Dialect::MicroFocus))
}

fn last_pieces_with(screen: &str, rules: std::sync::Arc<Rules>) -> Vec<String> {
    let data = format!("01 X PIC X(5).\n01 N PIC 99.\n01 K PIC X(20).\nSCREEN SECTION.\n{screen}");
    let programs = lowered_with(&source("", &data, "DISPLAY S ACCEPT S."), rules).unwrap_or_else(|e| panic!("{e:?}\n{screen}"));
    let all = programs[0].blocks.iter().flat_map(|b| &b.operations).filter_map(|(o, _)| match o {
        cobaltite_ir::Operation::DisplayOnScreen(all) => Some(format!("{:?}", all[0].pieces.last().unwrap())),
        cobaltite_ir::Operation::AcceptOnScreen(form) => Some(format!("{:?}", form.fields.pieces.last().unwrap())),
        _ => None,
    });
    // Which piece has the CONTROL which can clear is no difference of the item: see `blank_screen_of_a_group_hrlhlhpdf501_505`.
    let without = |p: String| p.split_once("clearing: First").map_or(p.clone(), |(p, _)| p.to_string());
    all.map(without).collect()
}

/// HRLHLHPDF501: "A clause that appears in the description of a group screen item applies to all the elementary subordinate items in
/// that group in whose descriptions it would be allowed", so each clause at the group, at any depth, gives what it gives at the item;
/// and "the clause which appears at the lowest level within the hierarchy is the one which takes effect". HIGHLIGHT and LOWLIGHT are two
/// words of one clause in its diagram.
#[test]
fn clauses_of_a_group_are_those_of_its_items_hrlhlhpdf501() {
    let item = |clause: &str, what: &str| format!(" 10 LINE 1 COL 1 {what} {clause}.");
    let (text, number) = ("PIC X(5) TO X", "PIC 99 TO N");
    for (clause, what) in [
        ("AUTO", text),
        ("FULL", text),
        ("REQUIRED", text),
        ("SECURE", text),
        ("PROMPT CHARACTER '*'", text),
        ("ZERO-FILL", text),
        ("JUSTIFIED", text),
        ("BLANK WHEN ZERO", number),
        ("BLANK ZERO", number),
        ("CONTROL K", text),
        ("FOREGROUND-COLOR 3", text),
        ("BACKGROUND-COLOR 4", text),
        ("HIGHLIGHT", text),
        ("LOWLIGHT", text),
        ("BLINK", text),
        ("REVERSE-VIDEO", text),
        ("UNDERLINE", text),
    ] {
        let at_item = last_pieces(&format!("01 S.\n 05 G.\n{}", item(clause, what)));
        assert_eq!(at_item.len(), 2);
        assert_ne!(at_item, last_pieces(&format!("01 S.\n 05 G.\n{}", item("", what))), "{clause} changes nothing");
        assert_eq!(last_pieces(&format!("01 S {clause}.\n 05 G.\n{}", item("", what))), at_item, "{clause} at 01");
        assert_eq!(last_pieces(&format!("01 S.\n 05 G {clause}.\n{}", item("", what))), at_item, "{clause} at 05");
    }
    for (outer, inner) in [("FOREGROUND-COLOR 3", "FOREGROUND-COLOR 5"), ("HIGHLIGHT", "LOWLIGHT"), ("LOWLIGHT", "HIGHLIGHT"), ("PROMPT CHARACTER '*'", "PROMPT"), ("PROMPT", "PROMPT '#'")] {
        let at_item = last_pieces(&format!("01 S.\n 05 G.\n{}", item(inner, text)));
        assert_eq!(last_pieces(&format!("01 S {outer}.\n 05 G.\n{}", item(inner, text))), at_item, "{outer} around {inner}");
        assert_eq!(last_pieces(&format!("01 S {outer}.\n 05 G {inner}.\n{}", item("", text))), at_item, "{outer} around the group with {inner}");
    }
}

/// HRLHLHPDF501 with the page of each clause: those which an item cannot have pass it by, those which are refused at an item are refused
/// at a group too, and none is left out without a word.
#[test]
fn clauses_of_a_group_which_an_item_cannot_have_hrlhlhpdf501() {
    let data = |clause: &str, item: &str| format!("01 X PIC X(5) VALUE 'abc'.\n01 N PIC S99 VALUE 0.\nSCREEN SECTION.\n01 S {clause}.\n 05 LINE 1 COL 1 {item}.");
    // SECURE, AUTO, FULL, REQUIRED and PROMPT are for input and update fields (HRLHLHPDF50Q, 502, 50D, 50O, 50N): an output field is shown.
    for clause in ["SECURE", "AUTO", "FULL", "REQUIRED", "PROMPT '*'", "ZERO-FILL", "USAGE DISPLAY"] {
        check("", &data(clause, "PIC X(5) FROM X"), "DISPLAY S.", "[]", &end("1,6", "abc\n"));
    }
    refused("", &data("SECURE", "PIC X(5) USING X"), "DISPLAY S ACCEPT S.", "not supported: SECURE for an item of the screen with USING or FROM");
    // A sign without a place of its own, and a wrong picture, are told whatever the group has (HRLHLHPDF50R, HRLHLHPDF40G).
    refused("", &data("BLANK WHEN ZERO", "PIC S99 FROM N"), "DISPLAY S.", "not supported: a number with a sign on the screen, unless the sign is SEPARATE");
    refused("", &data("BLANK WHEN ZERO", "PIC S99 SIGN LEADING SEPARATE FROM N BLANK WHEN ZERO"), "DISPLAY S.", "cannot have BLANK WHEN ZERO, as its picture S99 has the sign S");
    refused("", &data("BLANK WHEN ZERO", "PIC SZZ9 FROM N"), "DISPLAY S.", "the picture SZZ9 of FILLER has S");
    for (clause, told) in [
        ("GRID", "not supported: GRID"),
        ("LEFTLINE", "not supported: LEFTLINE"),
        ("OVERLINE", "not supported: OVERLINE"),
        ("USAGE COMP", "not supported: USAGE COMP"),
        ("SIZE 3", "not supported: SIZE in the SCREEN SECTION"),
    ] {
        refused("", &data(clause, "PIC X(5) FROM X"), "DISPLAY S.", told);
        refused("", &data("", &format!("PIC X(5) FROM X {clause}")), "DISPLAY S.", told);
    }
}

/// HRLHLHPDF505: BLANK SCREEN "can be specified in any screen description entry" and is carried out before anything is shown, with the
/// colours of its own entry (HRLHLHPDF503, HRLHLHPDF50B); by HRLHLHPDF501 it counts for an item which is displayed alone.
#[test]
fn blank_screen_of_a_group_hrlhlhpdf501_505() {
    let data = "01 N PIC 99 VALUE 5.\nSCREEN SECTION.\n01 S BLANK SCREEN BACKGROUND-COLOR 1.\n 05 LINE 1 COL 1 VALUE 'A'.\n 05 S-I LINE 2 COL 1 PIC 99 FROM N BACKGROUND-COLOR 2.";
    for statement in ["DISPLAY S", "DISPLAY S-I"] {
        let screen = window_screen("", data, &format!("DISPLAY 'old' AT 0501 {statement}")).unwrap();
        assert_eq!((colours_at(&screen, 5, 1).1, colours_at(&screen, 2, 1).1), (1, 2), "{statement}");
        let text = screen.text();
        assert!(!text.contains("old") && text.contains("05") && text.contains('A') == (statement == "DISPLAY S"), "{statement}: {text}");
    }
    // Two entries: the later one gives the default colours. CONTROL of a group clears with the colours of the group, once.
    let two = "01 N PIC 99 VALUE 5.\nSCREEN SECTION.\n01 S BLANK SCREEN BACKGROUND-COLOR 1.\n 05 LINE 1 COL 1 VALUE 'A'.\n 05 LINE 2 COL 1 PIC 99 FROM N BACKGROUND-COLOR 2 BLANK SCREEN.";
    let control = |k: &str, group: &str| {
        format!("01 K PIC X(20) VALUE '{k}'.\n01 N PIC 99 VALUE 5.\nSCREEN SECTION.\n01 S CONTROL K BACKGROUND-COLOR 1.\n 05 LINE 1 COL 1 VALUE 'A'.\n 05 G {group}.\n  10 S-I LINE 2 COL 1 PIC 99 FROM N BACKGROUND-COLOR 2.")
    };
    let shows = |data: &str, statement: &str| {
        let screen = window_screen("", data, &format!("DISPLAY 'old' AT 0501 {statement}")).unwrap();
        let text = screen.text();
        (colours_at(&screen, 5, 5).1, text.contains("old"), text.contains('A'), text.contains("05"))
    };
    assert_eq!(shows(two, "DISPLAY S"), (2, false, true, true));
    assert_eq!(shows(&control("BLANK SCREEN", ""), "DISPLAY S"), (1, false, true, true));
    assert_eq!(shows(&control("BLANK SCREEN", ""), "DISPLAY S-I"), (1, false, false, true));
    assert_eq!(shows(&control("", ""), "DISPLAY S-I"), (0, true, false, true));
    // The words of CONTROL change the clause of a group in it (HRLHLHPDF509).
    assert_eq!(shows(&control("", "BLANK SCREEN"), "DISPLAY S-I"), (1, false, false, true));
    assert_eq!(shows(&control("NO BLANK SCREEN", "BLANK SCREEN"), "DISPLAY S-I"), (0, true, false, true));
    // BLANK SCREEN at the group and CONTROL at an item: its words decide for this item, and the clause for the other one, of which one
    // is enough to clear. The colours are those of the group, which has the clause.
    let at_item = |d: &str, clause: &str| {
        format!("01 D PIC X(20) VALUE '{d}'.\n01 N PIC 99 VALUE 5.\nSCREEN SECTION.\n01 S BLANK SCREEN BACKGROUND-COLOR 1.\n 05 LINE 1 COL 1 VALUE 'A'.\n 05 S-G {clause}.\n  10 S-I LINE 2 COL 1 PIC 99 FROM N BACKGROUND-COLOR 2.")
    };
    assert_eq!(shows(&at_item("NO BLANK SCREEN", "CONTROL D"), "DISPLAY S-I"), (0, true, false, true));
    assert_eq!(shows(&at_item("NO BLANK SCREEN", "CONTROL D"), "DISPLAY S-G"), (0, true, false, true));
    assert_eq!(shows(&at_item("NO BLANK SCREEN", "CONTROL D"), "DISPLAY S"), (1, false, true, true));
    assert_eq!(shows(&at_item("", "CONTROL D"), "DISPLAY S-I"), (1, false, false, true));
    // The other words of CONTROL count at the item, and not at the place of the group around it.
    assert_eq!(shows(&control("ERASE EOS", ""), "DISPLAY 'A' AT 0101 DISPLAY S-I"), (2, false, true, true));
    // The clause is ignored in ACCEPT.
    let data = "01 X PIC X VALUE 'x'.\nSCREEN SECTION.\n01 S BLANK SCREEN.\n 05 S-I LINE 2 COL 1 PIC X USING X.";
    check("", data, "DISPLAY S DISPLAY 'old' AT 0501 ACCEPT S-I.", "['{Enter}']", &end("2,2", "\nx\n\n\nold\n"));
}

/// The pages are about a source of Micro Focus. With its rules for a source of another dialect (`--dialect ACU --rules MF`, and so for RM and GC) a group
/// hands down its options alone, and nothing is refused at it; a release of Micro Focus has the pages.
#[test]
fn groups_with_the_rules_of_micro_focus_for_another_dialect_hrlhlhpdf501() {
    let rules = |syntax: &str| Rules::of(Dialect::MicroFocus).with_syntax(syntax);
    for other in ["ACU", "RM", "GC"] {
        let entry = |group: &str, item: &str| format!("01 S {group}.\n 05 LINE 1 COL 1 {item}.");
        for (group, item) in [("JUSTIFIED", "PIC X(5) TO X"), ("BELL", "PIC X(5) TO X"), ("ERASE EOL", "PIC X(5) TO X"), ("BLANK LINE", "PIC X(5) TO X"), ("SIGN LEADING SEPARATE", "PIC 99 TO N")] {
            assert_eq!(last_pieces_with(&entry(group, item), rules(other)), last_pieces_with(&entry("", item), rules(other)), "{group}");
        }
        assert_eq!(last_pieces_with(&entry("PROMPT '*'", "PIC X(5) TO X PROMPT"), rules(other)), last_pieces_with(&entry("PROMPT '*'", "PIC X(5) TO X"), rules(other)));
        for (group, item) in [("JUSTIFIED", "PIC X(5) TO X"), ("BLANK WHEN ZERO", "PIC 99 TO N")] {
            assert_eq!(last_pieces_with(&entry(group, item), rules("MF:LEVEL-12")), last_pieces(&entry("", &format!("{item} {group}"))), "{group}");
        }
        // The zero of the current field, and BLANK SCREEN of a group around the item shown.
        let shows_zero = |syntax: &str| last_pieces_with(&entry("", "PIC 99 TO N BLANK WHEN ZERO"), rules(syntax))[1].contains("shows_zero: true");
        assert!(shows_zero("MF") && !shows_zero(other));
        let data = "01 N PIC 99.\nSCREEN SECTION.\n01 S BLANK SCREEN.\n 05 S-I LINE 1 COL 1 PIC 99 FROM N.";
        let clears = |syntax: &str| lowered_with(&source("", data, "DISPLAY S-I."), rules(syntax)).unwrap()[0].to_string().contains("blank screen");
        assert!(clears("MF") && !clears(other));
        // BLANK SCREEN of a later entry clears when its turn comes, as it did.
        let in_turn = |syntax: &str| last_pieces_with(&entry("", "PIC X(5) TO X BLANK SCREEN"), rules(syntax))[0].contains("clearing: InTurn");
        assert!(!in_turn("MF") && in_turn(other));
    }
}

/// HRLHLHPDF509 with HRLHLHPDF501 and HRLHLHPDF505: what each word of CONTROL makes of the BLANK clause of an item, its own or that of
/// its group, by the table of design/data-descriptions.md, "When BLANK SCREEN clears".
#[test]
fn blank_words_of_control_hrlhlhpdf501_505_509() {
    #[derive(Debug, PartialEq)]
    enum Cleared {
        Screen,
        Line,
        Nothing,
    }
    use Cleared::{Line, Nothing, Screen as All};
    for (word, own_screen, own_line, of_group, none) in [
        ("", All, Line, All, Nothing),
        ("BLANK SCREEN", All, All, All, All),
        ("BLANK LINE", Line, Line, Line, Line),
        ("NO BLANK SCREEN", Nothing, Line, Nothing, Nothing),
        ("NO BLANK LINE", All, Nothing, All, Nothing),
        // One after another.
        ("NO BLANK SCREEN BLANK LINE", Line, Line, Line, Line),
        ("BLANK SCREEN NO BLANK LINE", All, All, All, All),
    ] {
        for (group, item, expected) in [("", "BLANK SCREEN", own_screen), ("", "BLANK LINE", own_line), ("BLANK SCREEN", "", of_group), ("", "", none)] {
            let data = format!("01 D PIC X(30) VALUE '{word}'.\nSCREEN SECTION.\n01 S {group}.\n 05 S-I LINE 2 COL 3 VALUE 'I' CONTROL D {item}.");
            let text = window_screen("", &data, "DISPLAY 'zzzz' AT 0201 DISPLAY 'old' AT 0501 DISPLAY S-I").unwrap().text();
            let found = match (text.contains("old"), text.contains("zzIz")) {
                (false, false) => All,
                (true, false) => Line,
                (true, true) => Nothing,
                (false, true) => panic!("{text}"),
            };
            assert_eq!(found, expected, "{word:?}, group {group:?}, item {item:?}");
        }
    }
    // Neither form is named, which the diagram allows.
    for word in ["BLANK", "NO BLANK"] {
        let data = format!("01 D PIC X(30) VALUE '{word}'.\nSCREEN SECTION.\n01 S BLANK SCREEN.\n 05 S-I LINE 2 COL 3 VALUE 'I' CONTROL D.");
        assert!(window_screen("", &data, "DISPLAY S-I").unwrap_err().contains("not supported: BLANK without LINE or SCREEN in D of CONTROL"), "{word}");
    }
}

/// HRLHLHPDF504: the alarm sounds "each time the item containing the clause is displayed". At the first elementary item, which USC051 asks
/// for, it rings with the group and with this item, and not with another one.
#[test]
fn bell_at_the_first_item_of_a_group_hrlhlhpdf504() {
    for clause in ["BELL", "BEEP"] {
        let data = format!("01 N PIC 99 VALUE 5.\nSCREEN SECTION.\n01 S.\n 05 S-A.\n  10 S-I LINE 1 COL 1 PIC 99 FROM N {clause}.\n  10 S-J LINE 2 COL 1 PIC 99 FROM N.");
        for (statement, rings) in [("DISPLAY S", 1), ("DISPLAY S-A", 1), ("DISPLAY S-I", 1), ("DISPLAY S-J", 0)] {
            assert_eq!(window_screen_and_bells("", &data, statement, Vec::new()).unwrap().1, rings, "{clause} {statement}");
        }
    }
}

/// HRLHLHPDF509: the other pairs of words of CONTROL which are two forms of one clause. A word gives its form, and with NO takes away only
/// this one, whatever the clause of the item is.
#[test]
fn words_of_control_in_pairs_hrlhlhpdf509() {
    type Shows<'a> = &'a dyn Fn(&str, &str) -> String;
    let shown = |item: &str, word: &str, statement: &str, keys: Vec<Key>| {
        let data = format!("01 D PIC X(30) VALUE '{word}'.\n01 X PIC X(4) VALUE SPACES.\nSCREEN SECTION.\n01 S.\n 05 S-I LINE 2 COL 3 CONTROL D\n    {item}.");
        window_screen_typed("", &data, &format!("DISPLAY 'zzzzzz' AT 0201\nDISPLAY 'old' AT 0501\n{statement}"), keys).unwrap()
    };
    // The colour 2 with HIGHLIGHT, and 10 with LOWLIGHT, are another one.
    let light = |clause: &str, word: &str| {
        let of = |colour: usize| colours_at(&shown(&format!("VALUE 'I' FOREGROUND-COLOR {colour} {clause}"), word, "DISPLAY S", Vec::new()), 2, 3).0;
        format!("{} {}", of(2), of(10))
    };
    let letters = |clause: &str, word: &str| {
        let keys = vec![Key::Character('a'), Key::Character('B'), Key::Enter];
        shown(&format!("PIC X(4) USING X {clause}"), word, "DISPLAY S ACCEPT S DISPLAY X AT 0701", keys).text().lines().nth(6).unwrap().trim_end().to_string()
    };
    let erased = |clause: &str, word: &str| {
        let text = shown(&format!("VALUE 'I' {clause}"), word, "DISPLAY S", Vec::new()).text();
        format!("{} {}", text.contains("zzIzzz"), text.contains("old"))
    };
    // The two forms, and what is seen of the first, the second and neither.
    let pairs: [(&str, &str, [&str; 3], Shows); 3] = [
        ("HIGHLIGHT", "LOWLIGHT", ["10 10", "2 2", "2 10"], &light),
        ("UPPER", "LOWER", ["AB", "ab", "aB"], &letters),
        ("ERASE EOS", "ERASE EOL", ["false false", "false true", "true true"], &erased),
    ];
    for (a, b, [is_a, is_b, is_none], shows) in pairs {
        for (word, own_a, own_b, none) in [
            (String::new(), is_a, is_b, is_none),
            (a.to_string(), is_a, is_a, is_a),
            (b.to_string(), is_b, is_b, is_b),
            (format!("NO {a}"), is_none, is_b, is_none),
            (format!("NO {b}"), is_a, is_none, is_none),
        ] {
            for (clause, expected) in [(a, own_a), (b, own_b), ("", none)] {
                assert_eq!(shows(clause, &word), expected, "{word:?}, clause {clause:?}");
            }
        }
    }
}
