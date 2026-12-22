//! Directives of Micro Focus which change what a run does (T0216): what their pages define is executed, and what
//! they leave open is refused when it happens. All of it is from the pages of Visual COBOL 11.0, and not compared
//! with its compiler.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

/// The programs of a source in fixed format, as with `--dialect MF`.
fn lowered(source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let rules = Rules::of(Dialect::MicroFocus);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules, ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// What the run shows, and after it why it ended, if it ended with an error.
fn shown(source: &str) -> String {
    let mut out = Vec::new();
    match run(&lowered(source).unwrap(), &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

/// Lines in fixed format, after a line with `$SET` if there are `options`.
fn fixed(options: &str, text: &str) -> String {
    let set = if options.is_empty() { String::new() } else { format!("      $SET {options}\n") };
    set + &text.lines().map(|l| format!("       {l}\n")).collect::<String>()
}

/// A program with these data and statements.
fn program(options: &str, data: &str, procedure: &str) -> String {
    fixed(options, &format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n    STOP RUN."))
}

/// COMP without a value (HRCDRHCDIR1Z): the code for COMP items is not that of ANSI "in the case of numeric overflow",
/// which the page does not describe. So a number which does not fit a binary item is refused when it is stored, by an
/// arithmetic statement with ON SIZE ERROR or without, or by MOVE; what fits is stored as without it. Items which are
/// not binary, and COMP items with COMP"PACKED" ("COMP は無効"), are as without it.
#[test]
fn comp_without_value_overflow_hrcdrhcdir1z() {
    let data = "01 B PIC 99 COMP VALUE 13.\n01 S PIC S99 COMP VALUE 13.\n01 P PIC 99 COMP-3 VALUE 13.";
    let refusal = "not supported: a number which does not fit B, a binary item, with the directive COMP without a value of Micro Focus";
    let execute = |set: &str, procedure: &str| shown(&program(set, data, &format!("    DISPLAY \"BEFORE\"\n{procedure}\n    DISPLAY \"AFTER\"")));
    // What fits.
    assert_eq!(execute("COMP", "    ADD 1 TO B\n    MOVE 12.5 TO S\n    DISPLAY B\n    IF S = 12 DISPLAY \"S 12\" END-IF"), "BEFORE\n14\nS 12\nAFTER\n");
    for statement in ["    ADD 150 TO B", "    ADD 150 TO B ON SIZE ERROR DISPLAY \"SE\" END-ADD", "    COMPUTE B = B * 10", "    MOVE 150 TO B"] {
        let out = execute("COMP", statement);
        assert!(out.starts_with("BEFORE\n") && !out.contains("AFTER") && !out.contains("SE\n") && out.contains(refusal), "{statement}: {out}");
        assert!(out.contains("(HRCDRHCDIR1Z)"), "{out}");
    }
    // Without it, and for items which are not binary: as ANSI has it.
    assert_eq!(execute("", "    ADD 150 TO B ON SIZE ERROR DISPLAY \"SE\" END-ADD\n    DISPLAY B"), "BEFORE\nSE\n13\nAFTER\n");
    assert_eq!(execute("", "    MOVE 150 TO B\n    DISPLAY B"), "BEFORE\n50\nAFTER\n");
    assert_eq!(execute("COMP", "    ADD 150 TO P ON SIZE ERROR DISPLAY \"SE\" END-ADD\n    DISPLAY P"), "BEFORE\nSE\n13\nAFTER\n");
    // COMP"PACKED" makes a signed COMP item packed, and COMP counts no more.
    let signed = |set: &str, procedure: &str| shown(&program(set, "01 S PIC S99 COMP VALUE 13.", &format!("    DISPLAY \"BEFORE\"\n{procedure}\n    DISPLAY \"AFTER\"")));
    assert_eq!(signed("COMP\"PACKED\" COMP", "    ADD 150 TO S ON SIZE ERROR DISPLAY \"SE\" END-ADD\n    IF S = 13 DISPLAY \"S 13\" END-IF"), "BEFORE\nSE\nS 13\nAFTER\n");
}

/// COMP without a value (HRCDRHCDIR1Z) for the other statements which store a number in a binary item: ACCEPT
/// FROM DATE and INITIALIZE REPLACING refuse one which does not fit, as MOVE and
/// arithmetic do, instead of cutting it. What fits is stored as without the directive.
#[test]
fn comp_without_value_other_stores_hrcdrhcdir1z() {
    let data = "01 B PIC 99 COMP VALUE 13.";
    let refusal = "not supported: a number which does not fit B, a binary item, with the directive COMP without a value of Micro Focus";
    let execute = |set: &str, procedure: &str| shown(&program(set, data, &format!("    DISPLAY \"BEFORE\"\n{procedure}\n    DISPLAY \"AFTER\"")));
    // YYMMDD is at least 101, which does not fit PIC 99.
    for statement in ["    ACCEPT B FROM DATE", "    INITIALIZE B REPLACING NUMERIC DATA BY 150"] {
        let out = execute("COMP", statement);
        assert!(out.starts_with("BEFORE\n") && !out.contains("AFTER") && out.contains(refusal) && out.contains("(HRCDRHCDIR1Z)"), "{statement}: {out}");
        assert!(execute("", statement).ends_with("AFTER\n"), "{statement}");
    }
    let fits = "    INITIALIZE B REPLACING NUMERIC DATA BY 7\n    DISPLAY B";
    assert_eq!(execute("COMP", fits), "BEFORE\n07\nAFTER\n");
    // BINARY and COMP-4 are "equivalent to USAGE IS COMPUTATIONAL" (HRLHLHPDF40Q); COMP-5 is not affected (HRLHLHCLANU943).
    let usages = |usage: &str| shown(&program("COMP", &format!("01 C PIC 99 {usage} VALUE 13."), "    MOVE 150 TO C\n    DISPLAY \"AFTER\""));
    for usage in ["BINARY", "COMP-4"] {
        assert!(usages(usage).contains("not supported: a number which does not fit C, a binary item"), "{usage}");
    }
    assert!(usages("COMP-5").ends_with("AFTER\n"));
}

/// Programs with SPECIAL-NAMES for SWITCH-1, which do what `procedures` has, one after the other.
fn switching(options: &str, procedures: &[(&str, &str)]) -> String {
    let all = procedures
        .iter()
        .map(|(name, procedure)| {
            format!(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\n\
                 SPECIAL-NAMES. SWITCH-1 IS S1 ON IS S1-ON.\nPROCEDURE DIVISION.\n{procedure}\nEND PROGRAM {name}."
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    fixed(options, &all)
}

const SHOW: &str = "IF S1-ON DISPLAY 'ON' ELSE DISPLAY 'OFF' END-IF";

/// SWITCH-TYPE"2" (HRCDRHCDIR6V): the switches of ISO 2002, which all programs of the run unit share. What A changes B
/// sees when A calls it, and A sees what B changed when B comes back; "but if A ends before B is called, what A changed
/// is lost", and what is left the page does not tell: such a switch is refused where a program called after that reads
/// it. Programs which were active when A ended see what it changed.
#[test]
fn iso_switches_hrcdrhcdir6v() {
    let set = |name: &'static str| format!("    SET S1 TO ON\n    {}\n    EXIT PROGRAM.", if name.is_empty() { "CONTINUE".into() } else { format!("CALL '{name}'") });
    let show = |back: &str| format!("    {SHOW}\n    {back}.");
    // A sets it and calls C, which sees it; B, called after A ended, is refused; M, which called A, sees it.
    let lost = switching(
        "SWITCH-TYPE\"2\"",
        &[("M", format!("    CALL 'A'\n    {SHOW}\n    CALL 'B'\n    DISPLAY 'DONE'\n    STOP RUN.").as_str()), ("A", set("C").as_str()), ("C", show("EXIT PROGRAM").as_str()), ("B", show("EXIT PROGRAM").as_str())],
    );
    let out = shown(&lost);
    assert!(out.starts_with("ON\nON\n") && !out.contains("DONE"), "{out}");
    assert!(out.contains("not supported: switch 1 is read by a program which was called after the program which set it last had ended") && out.contains("(HRCDRHCDIR6V)"), "{out}");
    // D sets it and ends; M sees it and sets it itself, so B sees what M set.
    let kept = switching(
        "SWITCH-TYPE\"2\"",
        &[("M", format!("    CALL 'D'\n    {SHOW}\n    SET S1 TO OFF\n    CALL 'B'\n    STOP RUN.").as_str()), ("D", set("").as_str()), ("B", show("EXIT PROGRAM").as_str())],
    );
    assert_eq!(shown(&kept), "ON\nOFF\n");
    // SWITCH-TYPE"1", the default: B has its own switches, as the run started.
    let own = switching("", &[("M", format!("    CALL 'D'\n    {SHOW}\n    CALL 'B'\n    STOP RUN.").as_str()), ("D", set("").as_str()), ("B", show("EXIT PROGRAM").as_str())]);
    assert_eq!(shown(&own), "OFF\nOFF\n");
}

/// The example of STICKY-LINKAGE (HRCDRHCDIR6S), with the entry point ENT; with `cancel` a CANCEL instead of the call of ENT.
fn sticky_example(options: &str, cancel: bool) -> String {
    let calls = if cancel { "    CANCEL \"SUB\"\n" } else { "    CALL \"ENT\"\n" };
    fixed(
        options,
        &format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 PARAM PIC X VALUE \"a\".\n\
             PROCEDURE DIVISION.\n    CALL \"SUB\" USING PARAM\n{calls}    CALL \"SUB\"\n    STOP RUN.\nEND PROGRAM MAIN.\n\
             IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n01 LINK-1 PIC X.\n01 LINK-2 PIC X.\n\
             PROCEDURE DIVISION USING LINK-1.\n    SET ADDRESS OF LINK-2 TO ADDRESS OF LINK-1\n    DISPLAY LINK-1 LINK-2\n\
             \x20   EXIT PROGRAM.\n    ENTRY \"ENT\"\n    DISPLAY LINK-1 LINK-2\n    EXIT PROGRAM.\nEND PROGRAM SUB."
        ),
    )
}

/// STICKY-LINKAGE"2" (HRCDRHCDIR6S): "the program runs to its end" with the example of the page, as all records of the
/// LINKAGE SECTION keep their links when the program is called, unless a parameter is passed or SET changes them,
/// except in the initial state, as at the start and after CANCEL. Without the directive the second CALL fails where
/// the records are displayed, as they are not parameters of ENT.
#[test]
fn sticky_linkage_2_hrcdrhcdir6s() {
    assert_eq!(shown(&sticky_example("STICKY-LINKAGE\"2\"", false)), "aa\naa\naa\n");
    // After CANCEL the program is in its initial state, and LINK-1 has no link at the call without a parameter.
    let out = shown(&sticky_example("STICKY-LINKAGE\"2\"", true));
    assert!(out.starts_with("aa\n") && !out.starts_with("aa\naa") && out.contains("LINK-1"), "{out}");
    let out = shown(&sticky_example("", false));
    assert!(out.starts_with("aa\n") && !out.starts_with("aa\naa") && out.contains("LINK-1"), "{out}");
    // A link kept from a call BY CONTENT is to the copy made for that call, which the page does not tell about after it.
    let out = shown(&sticky_example("STICKY-LINKAGE\"2\"", false).replace("USING PARAM", "USING BY CONTENT PARAM"));
    assert!(out.starts_with("aa\n") && !out.starts_with("aa\naa"), "{out}");
    assert!(out.contains("not supported: LINK-1 is not passed") && out.contains("BY CONTENT") && out.contains("(HRCDRHCDIR6S)"), "{out}");
}

/// A program with two descriptions of the same indexed file: F1 with the key in the first two bytes, F2 in the third.
fn two_keys(options: &str, path: &std::path::Path) -> String {
    let path = path.display();
    fixed(
        options,
        &format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F1 ASSIGN TO\n    '{path}'\n    ORGANIZATION INDEXED ACCESS DYNAMIC\n    RECORD KEY K1 FILE STATUS S1.\n\
             SELECT F2 ASSIGN TO\n    '{path}'\n    ORGANIZATION INDEXED ACCESS DYNAMIC\n    RECORD KEY K2 FILE STATUS S2.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F1.\n01 R1.\n    03 K1 PIC XX.\n    03 X1 PIC X.\nFD F2.\n01 R2.\n    03 X2 PIC XX.\n\
             \x20   03 K2 PIC X.\nWORKING-STORAGE SECTION.\n01 S1 PIC XX.\n01 S2 PIC XX.\nPROCEDURE DIVISION.\n\
             \x20   OPEN OUTPUT F1\n    MOVE 'AAX' TO R1 WRITE R1\n    MOVE 'BBX' TO R1 WRITE R1\n    CLOSE F1\n\
             \x20   OPEN INPUT F1 READ F1 NEXT DISPLAY R1 ' ' S1 CLOSE F1\n    OPEN INPUT F2\n    DISPLAY 'F2 ' S2\n    STOP RUN."
        ),
    )
}

/// KEYCHECK, the default, and NOKEYCHECK (HRCDRHCDIR3Z): with KEYCHECK an OPEN of a file whose keys do not match gives
/// 3/9; with NOKEYCHECK it is not checked at OPEN, and only I/O which names a key that does not match gets 3/9. Here a
/// key that does not match is found when OPEN reads the records, and what other I/O does with such a file the page does
/// not tell: so that OPEN is refused. Where the keys match, it is as with KEYCHECK.
#[test]
fn key_check_hrcdrhcdir3z() {
    let path = std::env::temp_dir().join(format!("cobaltite-keycheck-{}", std::process::id()));
    assert_eq!(shown(&two_keys("", &path)), "AAX 00\nF2 39\n");
    assert_eq!(shown(&two_keys("KEYCHECK", &path)), "AAX 00\nF2 39\n");
    let out = shown(&two_keys("NOKEYCHECK", &path));
    let _ = std::fs::remove_file(&path);
    assert!(out.starts_with("AAX 00\n") && !out.contains("F2 39"), "{out}");
    assert!(out.contains(&cobaltite_runtime::keyed::unchecked_keys_text("F2")), "{out}");
}
