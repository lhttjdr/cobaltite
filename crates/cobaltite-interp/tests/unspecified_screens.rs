//! The screen of Micro Focus where the manuals do not settle what happens: each such place asks the
//! registry of behaviour no manual settles (crates/cobaltite-rules/unspecified/screens.toml,
//! docs/unspecified-behaviour.md), and is refused with the code of its point at every level, as no
//! point of the screen has a value which Cobaltite could take. The pages searched are in the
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
    let source = source(set, "", data, &format!("{procedure}\nSTOP RUN."));
    for (policy, asked) in policies(code) {
        let policy: Vec<&str> = policy.iter().map(String::as_str).collect();
        let out = run(&source, &policy, keys);
        assert!(out.contains(place) && out.contains(&format!("({code} ")) && out.contains(&added(code, asked)), "{code} at {asked}: {out}");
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

/// USC023, USC024, USC025 and the values of WITH COLOR, USC030, USC036, USC037, when they are literals
/// (BKUIUIWNSYS003F001 to F003; evidence.md#acu-window-characters).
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
/// as it was lowered (BKUIUIWNSYS003F001 to F003, uiwnsy; evidence.md#acu-window-characters).
#[test]
fn window_syntax_when_run_bkuiuiwnsys003f002() {
    let data = "01 S PIC X(10).\n01 T PIC X(10).\n01 A PIC X.";
    refused_when_run("USC044", WINDOW1, data, "DISPLAY WINDOW LINE 2 LINES 25", "[]", "not supported: a window which goes past the edge of the screen");
    refused_when_run("USC042", WINDOW1, data, "DISPLAY WINDOW SIZE 5\nDISPLAY 'A' UPON CRT", "[]", "not supported: ACCEPT or DISPLAY without a position in a window");
    refused_when_run("USC005", WINDOW1, data, "DISPLAY WINDOW LINES 2\nDISPLAY 'A' AT 0301", "[]", "not supported: a place below the last line of a window");
    refused_when_run("USC038", WINDOW1, data, "DISPLAY 'A' AT 0101 WITH BLANK SCREEN\nDISPLAY WINDOW\nDISPLAY 'A' AT 0101 WITH BLANK LINE", "[]", "not supported: clearing a part of the screen");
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

