//! The screen of Micro Focus where the manuals do not settle what happens: each such place asks the
//! registry of behaviour no manual settles (crates/cobaltite-rules/unspecified/screens.toml,
//! docs/unspecified-behaviour.md), and is refused with the code of its point at every level, as no
//! point of the screen has a value which Cobaltite could take, but those of the clauses of a group (USC051, USC052) and of the place of the cursor (USC053, USC054: apps/cobaltite-cli/tests/screen_cases.rs). The pages searched are in the
//! registry; the tests of the registry check its texts (crates/cobaltite-rules/tests/unspecified_screens.rs).

use std::sync::Arc;

use cobaltite_interp::description::Description;
use cobaltite_interp::{run_in, Described, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_rules::unspecified::Policy;
use cobaltite_semantics::{Dialect, Options, Rules};

/// A program in fixed format with these directives, special names, data and procedure.
fn source(set: &str, special: &str, data: &str, procedure: &str) -> String {
    let lines = |text: &str| text.lines().map(|l| format!("       {l}\n")).collect::<String>();
    let set = if set.is_empty() { String::new() } else { format!("      $SET {set}\n") };
    let special = if special.is_empty() { String::new() } else { lines(&format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n    {special}.")) };
    format!(
        "{set}{}{special}{}{}{}{}",
        lines("IDENTIFICATION DIVISION.\nPROGRAM-ID. T."),
        lines("DATA DIVISION.\nWORKING-STORAGE SECTION."),
        lines(data),
        lines("PROCEDURE DIVISION."),
        lines(procedure)
    )
}

/// The programs, lowered for Micro Focus under the policy of `--unspecified` with these arguments.
fn lowered(source: &str, policy: &[&str]) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = Rules::of(Dialect::MicroFocus);
    let mut p = Policy::default();
    for a in policy {
        p.take(a).unwrap();
    }
    Arc::make_mut(&mut rules).unspecified = p;
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules, ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// What a run with keys in a description of the input writes, or its error.
fn run(source: &str, policy: &[&str], keys: &str) -> String {
    let programs = lowered(source, policy).unwrap_or_else(|e| panic!("{e:?}\n{source}"));
    let description = Description::parse(&format!("format = 1\nkeys = {keys}\n"), "keys.toml", &std::env::temp_dir()).unwrap();
    let mut described = Described::new(description);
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
    if let Err(e) = run_in(&programs, world) {
        out.extend(format!("error: {e}").bytes());
    }
    String::from_utf8(out).unwrap()
}

/// What the registry adds to the text of a place refused at the level `asked`.
fn added(code: &str, asked: &str) -> String {
    match asked {
        "refuse" => format!("({code} unspecified.screens."),
        level => format!("; {level} was asked, but "),
    }
}

/// The levels to try: the default, and each level for the code, its area and every point.
fn policies(code: &str) -> Vec<(Vec<String>, &'static str)> {
    vec![
        (vec![], "refuse"),
        (vec![format!("{code}=unguaranteed")], "unguaranteed"),
        (vec!["USC=measured".to_string()], "measured"),
        (vec!["unguaranteed".to_string()], "unguaranteed"),
    ]
}

#[track_caller]
fn refused_when_lowered(code: &str, set: &str, special: &str, data: &str, procedure: &str, place: &str) {
    let source = source(set, special, data, procedure);
    for (policy, asked) in policies(code) {
        let policy: Vec<&str> = policy.iter().map(String::as_str).collect();
        let errors = lowered(&source, &policy).map(|p| p[0].to_string()).unwrap_err();
        let error = errors.iter().find(|e| e.contains(place)).unwrap_or_else(|| panic!("{code}: {errors:?}"));
        assert!(error.contains(&format!("({code} ")) && error.contains(&added(code, asked)) && error.ends_with("; no level accepts it)"), "{code} at {asked}: {error}");
    }
}

#[track_caller]
fn refused_when_run(code: &str, set: &str, data: &str, procedure: &str, keys: &str, place: &str) {
    refused_when_run_with(code, set, "", data, procedure, keys, place);
}

/// As [`refused_when_run`], with special names. The level of a point reached while running is the one
/// resolved when the statement was lowered, so each level of [`policies`] is tried here too.
#[track_caller]
fn refused_when_run_with(code: &str, set: &str, special: &str, data: &str, procedure: &str, keys: &str, place: &str) {
    let source = source(set, special, data, &format!("{procedure}\nSTOP RUN."));
    for (policy, asked) in policies(code) {
        let policy: Vec<&str> = policy.iter().map(String::as_str).collect();
        let out = run(&source, &policy, keys);
        assert!(
            out.contains(place) && out.contains(&format!("({code} ")) && out.contains(&added(code, asked)) && out.contains("; no level accepts it)"),
            "{code} at {asked}: {out}"
        );
    }
}

const WINDOW1: &str = "PREPROCESS\"window1\" ENDP";

/// USC015, USC016, USC017: SPACE with SIZE, and a position without a line or a column (DISPLAY,
/// HRLHLHPDF80D; ACCEPT, HRLHLHPDF801).
#[test]
fn places_hrlhlhpdf80d_hrlhlhpdf801() {
    refused_when_lowered("USC015", "", "", "01 X PIC X.", "DISPLAY SPACE AT 0101 WITH SIZE 5.", "not supported: SPACE with SIZE");
    refused_when_lowered("USC016", "", "", "01 X PIC X.", "DISPLAY 'AB' AT COLUMN 3.", "not supported: a position without a line");
    refused_when_lowered("USC017", "", "", "01 X PIC X.", "DISPLAY 'AB' AT LINE 2.", "not supported: a position without a column");
}

/// USC018: only one colour with DISPLAY-AT (GUID-3EEF8A6D); USC021: MS without UPDATE for a number
/// (HRLHLHDMSO01U909).
#[test]
fn directives_guid_3eef8a6d_hrlhlhdmso01u909() {
    refused_when_lowered("USC018", "DISPLAY-AT\"2 1\"", "", "01 X PIC X(2).", "DISPLAY X AT 0101 WITH FOREGROUND-COLOR 3.", "only one of FOREGROUND-COLOR and BACKGROUND-COLOR with DISPLAY-AT");
    refused_when_lowered("USC021", "MS", "", "01 N PIC 99 VALUE 5.", "ACCEPT (1, 1) N.", "ACCEPT of N without UPDATE with MS");
}

/// USC019, USC020: BEFORE TIME with ON EXCEPTION or CRT STATUS; USC004 is run: a key which is no
/// character before the time is over needs a terminal (BKUIUIWNSYS003F001).
#[test]
fn before_time_bkuiuiwnsys003f001() {
    let data = "01 A PIC X.\n01 S PIC X(3).";
    refused_when_lowered("USC019", WINDOW1, "", data, "ACCEPT A AT 0101 BEFORE TIME 5 ON EXCEPTION STOP RUN END-ACCEPT.", "BEFORE TIME with ON EXCEPTION");
    refused_when_lowered("USC020", WINDOW1, "CRT STATUS IS S", data, "ACCEPT A AT 0101 BEFORE TIME 5.", "BEFORE TIME with CRT STATUS");
}

/// USC048: two phrases which give a time, when lowered; USC049: CRT STATUS at a time-out, with and without ON EXCEPTION;
/// USC050: a key which enters no character, or is refused, once X"AF" made the time start again (HRLHLHPDF801 of
/// Enterprise Developer 2.1; HRLHLHPDF205; uiadis of Server Express 4.0 SP2; BKCICIADCFS023 of Visual COBOL 11.0).
#[test]
fn time_out_hrlhlhpdf801_hrlhlhpdf205_bkciciadcfs023() {
    let data = "01 A PIC X(3) VALUE 'abc'.\n01 S PIC X(3).\n01 F PIC 99 COMP-X VALUE 1.\n01 P.\n 03 FILLER PIC 99 COMP-X VALUE 1.\n 03 FILLER PIC X VALUE '6'.\n 03 FILLER PIC 99 COMP-X VALUE 15.\n 03 FILLER PIC 99 COMP-X VALUE 1.";
    let two = "not supported: two phrases which give a time in one ACCEPT";
    refused_when_lowered("USC048", "", "", data, "ACCEPT A AT 0101 WITH TIME-OUT AFTER 10 TIME-OUT AFTER 5.", two);
    for phrases in ["TIME-OUT AFTER 10 BEFORE TIME 500", "BEFORE TIME 500 TIME-OUT AFTER 10"] {
        refused_when_lowered("USC048", WINDOW1, "", data, &format!("ACCEPT A AT 0101 WITH {phrases}."), two);
    }
    let status = "not supported: CRT STATUS after the ACCEPT ended by TIME-OUT";
    for phrase in ["", "ON EXCEPTION DISPLAY 'E' AT 0201 END-ACCEPT"] {
        refused_when_run_with("USC049", "", "CRT STATUS IS S", data, &format!("ACCEPT A AT 0101 WITH TIME-OUT AFTER 10 {phrase}"), "['x']", status);
    }
    let accept = "CALL X\"AF\" USING F P\nACCEPT A AT 0101 WITH TIME-OUT AFTER 10";
    // Refused with the bell is Tab in the only field.
    for (keys, key) in [("['x{Tab}']", "Tab"), ("['x{Left}']", "Left"), ("['x{Backspace}']", "Backspace"), ("['{F3}']", "Function(3)")] {
        refused_when_run("USC050", "", data, accept, keys, &format!("not supported: {key} in an ACCEPT with TIME-OUT whose time starts again"));
    }
    // So is a letter in a number.
    let number = "01 A PIC 99 VALUE 12.\n01 F PIC 99 COMP-X VALUE 1.\n01 P.\n 03 FILLER PIC 99 COMP-X VALUE 1.\n 03 FILLER PIC X VALUE '6'.\n 03 FILLER PIC 99 COMP-X VALUE 15.\n 03 FILLER PIC 99 COMP-X VALUE 1.";
    refused_when_run("USC050", "", number, accept, "['x']", "not supported: Character('x') in an ACCEPT with TIME-OUT whose time starts again");
    // A key which ends the ACCEPT needs no answer.
    assert!(!run(&source("", "", data, &format!("{accept}\nSTOP RUN.")), &[], "['xy{Enter}']").contains("not supported"));
}

/// USC023, USC024 and the values of WITH COLOR, USC030, USC036, USC037, when they are literals
/// (BKUIUIWNSYS003F001 to F003; docs/evidence/micro-focus.md#acu-window-characters).
#[test]
fn window_syntax_when_lowered_bkuiuiwnsys003f003() {
    let data = "01 S PIC X(10).";
    refused_when_lowered("USC023", WINDOW1, "", data, "DISPLAY BOX AT LINE 1 AT COL 1 SIZE 5 LINES 3.", "not supported: DISPLAY BOX");
    refused_when_lowered("USC023", WINDOW1, "", data, "DISPLAY LINE AT LINE 1 AT COL 1 SIZE 5.", "not supported: DISPLAY LINE");
    refused_when_lowered("USC024", WINDOW1, "", data, "DISPLAY WINDOW BOXED.", "not supported: BOXED");
    refused_when_lowered("USC024", WINDOW1, "", data, "DISPLAY WINDOW SHADOW.", "not supported: SHADOW");
    let colour = "PREPROCESS\"window1\" COLOR ENDP";
    refused_when_lowered("USC030", colour, "", data, "DISPLAY WINDOW WITH COLOR 1093.", "1093 of WITH COLOR in DISPLAY WINDOW, as reverse video (1024)");
    refused_when_lowered("USC036", colour, "", data, "DISPLAY WINDOW WITH COLOR 8261.", "8261 of WITH COLOR in DISPLAY WINDOW, as underline (8192)");
    refused_when_lowered("USC037", colour, "", data, "DISPLAY WINDOW WITH COLOR 25.", "25 of WITH COLOR in DISPLAY WINDOW, as a white background is 25");
}

/// The points of windows reached while running take the level of the statement which reaches them,
/// as it was lowered (BKUIUIWNSYS003F001 to F003, uiwnsy; docs/evidence/micro-focus.md#acu-window-characters).
#[test]
fn window_syntax_when_run_bkuiuiwnsys003f002() {
    let data = "01 S PIC X(10).\n01 T PIC X(10).\n01 A PIC X.";
    refused_when_run("USC044", WINDOW1, data, "DISPLAY WINDOW LINE 2 LINES 25", "[]", "not supported: a window which goes past the edge of the screen");
    refused_when_run("USC042", WINDOW1, data, "DISPLAY WINDOW SIZE 5\nDISPLAY 'A' UPON CRT", "[]", "not supported: ACCEPT or DISPLAY without a position in a window");
    refused_when_run("USC005", WINDOW1, data, "DISPLAY WINDOW LINES 2\nDISPLAY 'A' AT 0301", "[]", "not supported: a place below the last line of a window");
    refused_when_run("USC038", WINDOW1, data, "DISPLAY 'A' AT 0101 WITH BLANK SCREEN\nDISPLAY WINDOW\nDISPLAY 'A' AT 0101 WITH BLANK LINE", "[]", "not supported: clearing a part of the screen");
    // BLANK SCREEN of an entry, of a group around the item shown, and of its CONTROL (HRLHLHPDF501, HRLHLHPDF505, HRLHLHPDF509).
    for (group, item) in [("", "BLANK SCREEN"), ("BLANK SCREEN", ""), ("CONTROL K", "")] {
        let data = format!("01 K PIC X(12) VALUE 'BLANK SCREEN'.\nSCREEN SECTION.\n01 S {group}.\n    05 S-I LINE 1 COL 1 VALUE 'A' {item}.");
        refused_when_run("USC038", WINDOW1, &data, "DISPLAY WINDOW\nDISPLAY S-I AT 0101", "[]", "not supported: clearing a part of the screen");
    }
    refused_when_run("USC045", WINDOW1, data, "DISPLAY WINDOW POP-UP AREA S\nDISPLAY WINDOW POP-UP AREA T\nCLOSE WINDOW S", "[]", "not supported: CLOSE WINDOW of a window which is not the last one");
    refused_when_run("USC046", WINDOW1, data, "DISPLAY WINDOW SIZE 10 LINES 1 REVERSED\nDISPLAY 'A' AT 0101 WITH REVERSE-VIDEO", "[]", "not supported: REVERSE-VIDEO in a window with REVERSED");
    refused_when_run("USC043", WINDOW1, data, "DISPLAY WINDOW SIZE 10 LINES 1 REVERSED\nDISPLAY 'A' AT 0101 WITH HIGHLIGHT", "[]", "in a window with REVERSED");
    let colour = "PREPROCESS\"window1\" COLOR ENDP";
    let data = "01 C PIC 9(5) VALUE 1093.";
    refused_when_run("USC030", colour, data, "DISPLAY WINDOW WITH COLOR C", "[]", "1093 of WITH COLOR in DISPLAY WINDOW, as reverse video (1024)");
}

/// USC039: a character below 32 which clears nothing (BKCICIADISS011).
#[test]
fn control_character_bkciciadiss011() {
    refused_when_run("USC039", "", "01 X PIC X.", "DISPLAY X'07' AT 0101", "[]", "not supported: DISPLAY of the control character 7 on the screen");
}


/// USC003: CURSOR for an ACCEPT in a window of the window syntax; USC043 for a window itself, with REVERSED and
/// LOWLIGHT (BKUIUIWNSYS003F001 to F003, uiwnsy of Server Express 4.0 SP2; docs/evidence/micro-focus.md#acu-window-characters).
#[test]
fn windows_when_run_bkuiuiwnsys003f001() {
    let data = "01 A PIC X.\n01 C PIC 9(4) VALUE 0101.";
    refused_when_run_with("USC003", WINDOW1, "CURSOR IS C", data, "DISPLAY WINDOW SIZE 10 LINES 3\nACCEPT A AT 0101", "[]", "not supported: CURSOR for an ACCEPT in a window");
    refused_when_run("USC043", WINDOW1, data, "DISPLAY WINDOW REVERSED LOWLIGHT", "[]", "not supported: HIGHLIGHT or LOWLIGHT for a window with REVERSED");
}

/// USC040: CURSOR in no field of the ACCEPT; USC041: CRT STATUS after an ACCEPT which went on from its last field
/// (HRLHLHPDF801, HRLHLHPDF205; BKCICIADISS018, BKCICIADISS031 of Visual COBOL 11.0).
#[test]
fn cursor_and_status_hrlhlhpdf205_bkciciadiss031() {
    refused_when_run_with("USC040", "", "CURSOR IS C", "01 X PIC X(4).\n01 C PIC 9(4).", "MOVE 0110 TO C\nACCEPT X AT 0101", "[]", "which is in no field of this ACCEPT");
    let status = "01 X PIC X(4).\n01 S.\n 05 K1 PIC 9.\n 05 K2 PIC 99 COMP-X.\n 05 K3 PIC 99 COMP-X.";
    refused_when_run_with("USC041", "", "CRT STATUS IS S", status, "ACCEPT X AT 0101 WITH AUTO", "['wxyz']", "not supported: CRT STATUS after the ACCEPT ended by going on from its last field");
}

/// USC031 to USC035: Backspace and Delete with the restore and overflow buffers of Adis where the pages do not
/// settle it (Backspace Character, 機能 14 of BKCICIADISS043 of Visual COBOL 11.0; uikeyc of Server Express 4.0 SP2).
#[test]
fn adis_buffers_when_run_bkciciadiss043() {
    let group = "01 G.\n 05 A PIC X(2) VALUE 'AB'.\n 05 B PIC X(2) VALUE 'CD'.";
    refused_when_run("USC031", "", group, "ACCEPT G AT 0101", "['x{Tab}{BackTab}{Right}{Backspace}']", "before the cursor came into this field");
    refused_when_run("USC032", "", "01 X PIC X(4) VALUE 'ABCD'.", "ACCEPT X AT 0101\nACCEPT X AT 0101", "['x{Enter}', '{Right}{Backspace}']", "after an earlier ACCEPT left characters in it");
    // The end by TIME-OUT leaves the buffers as Enter does.
    refused_when_run("USC032", "", "01 X PIC X(4) VALUE 'ABCD'.", "ACCEPT X AT 0101 WITH TIME-OUT AFTER 10\nACCEPT X AT 0101", "['x', '{Right}{Backspace}']", "after an earlier ACCEPT left characters in it");
    let number = "01 E PIC ZZZ99.99 VALUE '   12.34'.";
    refused_when_run("USC033", "", number, "ACCEPT E AT 0101", "['{Right}{Right}{ClearToEnd}{Backspace}']", "what Clear to End of Field or Clear Field took");
    refused_when_run("USC035", "", number, "ACCEPT E AT 0101", "['{Right}{Backspace}']", "Backspace to the left of the decimal point");
    refused_when_run("USC034", "", "01 E PIC ZZZ99.99 VALUE '   00.00'.", "ACCEPT E AT 0101", "['123.{Right}{Backspace}']", "one digit longer");
}

/// USC022: ACCEPT on the screen with NCHAR into an item of class NCHAR, or a group holding one typed as one
/// field (HRLHLHEDBC0V formats 4 and 5).
#[test]
fn nchar_hrlhlhedbc0v() {
    let data = "01 R.\n 05 N PIC N(3).\n 05 X PIC X(2).";
    for (procedure, place) in [("ACCEPT N AT 0101.", "which is of class NCHAR"), ("ACCEPT R AT 0101 MODE IS BLOCK.", "as one field with NCHAR")] {
        let source = source("NCHAR\"2\"", "", data, procedure);
        for (policy, asked) in policies("USC022") {
            let policy: Vec<&str> = policy.iter().map(String::as_str).collect();
            let errors = lowered_dbcs(&source, &policy).map(|p| p[0].to_string()).unwrap_err();
            let error = errors.iter().find(|e| e.contains(place)).unwrap_or_else(|| panic!("{errors:?}"));
            assert!(error.contains("(USC022 ") && error.contains(&added("USC022", asked)) && error.ends_with("; no level accepts it)"), "at {asked}: {error}");
        }
    }
}

/// As [`lowered`], on Windows with the source in Shift JIS, which DBCS and NCHAR need.
fn lowered_dbcs(source: &str, policy: &[&str]) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(cobaltite_rules::Platform::Windows);
    let mut p = Policy::default();
    for a in policy {
        p.take(a).unwrap();
    }
    rules.unspecified = p;
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: Arc::new(rules), ..Options::of(Dialect::MicroFocus) });
    let lowered = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect());
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    lowered
}

/// USC051 and USC052: BELL, ERASE, BLANK LINE and SIGN at a group, which their pages allow only for elementary items (HRLHLHPDF504, 50A,
/// 505, 50R), where that of the entries hands each clause of a group down (HRLHLHPDF501). Refused by default and at `measured`, at any
/// depth and with OLDBLANKLINE too; accepted with a warning at `unguaranteed`. At an item the same clauses run.
#[test]
fn clauses_of_a_screen_group_hrlhlhpdf501_504_505_50a_50r() {
    let first = "write it at the first elementary item in the group, with its LINE and COLUMN";
    let each = "write SIGN LEADING SEPARATE or SIGN TRAILING SEPARATE at each elementary item in the group with S in its picture";
    for (clause, page, code, set, remedy) in [
        ("BELL", "HRLHLHPDF504", "USC051", "", first),
        ("BEEP", "HRLHLHPDF504", "USC051", "", first),
        ("ERASE EOL", "HRLHLHPDF50A", "USC051", "", first),
        ("ERASE EOS", "HRLHLHPDF50A", "USC051", "", first),
        ("BLANK LINE", "HRLHLHPDF505", "USC051", "", first),
        ("BLANK LINE", "HRLHLHPDF505", "USC051", "OLDBLANKLINE", first),
        ("SIGN LEADING SEPARATE", "HRLHLHPDF50R", "USC052", "", each),
        ("SIGN IS TRAILING SEPARATE CHARACTER", "HRLHLHPDF50R", "USC052", "", each),
        ("SIGN LEADING", "HRLHLHPDF50R", "USC052", "", each),
    ] {
        let outer = format!("01 N PIC S99 VALUE 5.\nSCREEN SECTION.\n01 S {clause}.\n 05 LINE 1 COL 1 PIC 99 FROM N.");
        let inner = format!("01 N PIC S99 VALUE 5.\nSCREEN SECTION.\n01 S.\n 05 {clause}.\n  10 LINE 1 COL 1 PIC 99 FROM N.");
        for (data, name) in [(outer, "S"), (inner, "FILLER")] {
            let source = source(set, "", &data, "DISPLAY S.");
            let place = format!("not supported: {clause} at the screen group {name}, as it is allowed only with elementary items ({page}): {remedy} ({code} ");
            for policy in [&[][..], &["measured"], &[&*format!("{code}=measured")]] {
                let errors = lowered(&source, policy).map(|p| p[0].to_string()).unwrap_err();
                assert!(errors[0].starts_with(&place) && errors[0].ends_with("accepts it with unguaranteed)"), "{errors:?}");
            }
            let accepted = lowered(&source, &[&format!("{code}=unguaranteed")]).unwrap_or_else(|e| panic!("{e:?}"));
            assert_eq!(accepted[0].unspecified_notices.iter().map(|n| n.code.as_str()).collect::<Vec<_>>(), [code], "{clause}");
        }
        // What the message asks for; SIGN without SEPARATE is not done at an item.
        let clause = if clause == "SIGN LEADING" { "SIGN LEADING SEPARATE" } else { clause };
        let data = format!("01 N PIC S99 VALUE 5.\nSCREEN SECTION.\n01 S.\n 05 LINE 1 COL 1 PIC S99 {}\n    FROM N {clause}.", if code == "USC052" { "" } else { "SIGN LEADING SEPARATE" });
        assert!(lowered(&source(set, "", &data, "DISPLAY S."), &[]).is_ok_and(|p| p[0].unspecified_notices.is_empty()), "{clause}");
    }
}
