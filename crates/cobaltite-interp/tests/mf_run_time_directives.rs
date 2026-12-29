//! Directives of Micro Focus which change what a run does (T0216): what their pages define is executed, and what
//! they leave open is refused when it happens. All of it is from the pages of Visual COBOL 11.0, and not compared
//! with its compiler.

use cobaltite_interp::description::Description;
use cobaltite_interp::{run, run_in, Described, Failure, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{Dialect, Options, Rules};

/// The programs of a source in fixed format, as with `--dialect MF`.
fn lowered(source: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    lowered_at(source, "MF")
}

/// The same as with `--dialect <syntax>`.
fn lowered_at(source: &str, syntax: &str) -> Result<Vec<cobaltite_ir::Program>, Vec<String>> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let rules = Rules::of(Dialect::MicroFocus).with_syntax(syntax);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules, ..Options::of(Dialect::MicroFocus) });
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// What the run shows, and after it why it ended, if it ended with an error.
fn shown(source: &str) -> String {
    shown_at(source, None)
}

/// As [`shown`], with every point of behaviour no manual settles at `level`, if one is given, as `--unspecified LEVEL`
/// gives it.
fn shown_at(source: &str, level: Option<cobaltite_rules::unspecified::Level>) -> String {
    let mut out = Vec::new();
    let mut programs = lowered(source).unwrap();
    if let Some(level) = level {
        programs.iter_mut().for_each(|p| p.unspecified = cobaltite_rules::unspecified::Policy::all(level));
    }
    match run(&programs, &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

/// What the run shows, and the files it leaves in a folder of its own, where the description of the input has the file `F`.
/// So the source has its name and not the path of the folder, which can be too long for a line of fixed format.
fn shown_in_a_folder(name: &str, source: &str) -> (String, Vec<String>) {
    let folder = std::env::temp_dir().join(format!("cobaltite-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut described = Described::new(Description::parse("format = 1\n[files]\nF = 'F'", "in.toml", &folder).unwrap());
    let mut out = Vec::new();
    let now = || panic!("the time of the computer is not asked for");
    let world = World { input: &mut std::io::empty(), out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: Some(&mut described), terminal: None };
    let result = run_in(&lowered(source).unwrap(), world);
    let files = std::fs::read_dir(&folder).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    let _ = std::fs::remove_dir_all(&folder);
    result.unwrap();
    (String::from_utf8(out).unwrap(), files)
}

/// As [`shown`], with the rules of the platform this test runs on, which a line sequential file needs (BKFHFHORGSS005).
fn shown_on_the_platform(source: &str) -> String {
    let platform = if cfg!(windows) { cobaltite_rules::Platform::Windows } else { cobaltite_rules::Platform::Unix };
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FIXED, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(platform);
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: std::sync::Arc::new(rules), ..Options::of(Dialect::MicroFocus) });
    let programs = cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| &e.text).collect::<Vec<_>>()));
    let mut out = Vec::new();
    match run(&programs, &mut out, &mut Vec::new()) {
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
    // So it is with "1" at the call of an ENTRY, which leaves the parameter of the header linked.
    let out = shown(&sticky_example("STICKY-LINKAGE\"1\"", false).replace("USING PARAM", "USING BY CONTENT PARAM"));
    assert!(out.starts_with("aa\n") && !out.starts_with("aa\naa"), "{out}");
    assert!(out.contains("not supported: LINK-1 is not passed, and with STICKY-LINKAGE\"1\"") && out.contains("(HRCDRHCDIR6S)"), "{out}");
}

/// The levels other than the default, each with what the refusal of a point which records no value says at it for Micro
/// Focus (refusal_text of cobaltite-rules): only a policy which reached the refusing place gives these.
const LEVELS: [(cobaltite_rules::unspecified::Level, &str); 2] = [
    (cobaltite_rules::unspecified::Level::Measured, "measured was asked, but no source may be measured for MF; no level accepts it"),
    (cobaltite_rules::unspecified::Level::Unguaranteed, "unguaranteed was asked, but no choice is recorded; no level accepts it"),
];

/// For programs with the path of a file, which may go beyond column 72.
const VARIABLE: &str = "SOURCEFORMAT\"VARIABLE\"";

/// The file of F1 as a version made it which did not record the keys, with the records of [`two_keys`].
const OLD_FILE: &[u8] = b"AAXBBX";

/// The program `source` of [`two_keys`] or [`sorting_two_keys`] without the part which makes the file, which gets the bytes [`OLD_FILE`].
fn on_an_old_file(source: String, path: &std::path::Path) -> String {
    std::fs::write(path, OLD_FILE).unwrap();
    let (from, to) = (source.find("OPEN OUTPUT F1").unwrap(), source.find("CLOSE F1").unwrap());
    format!("{}CONTINUE{}", &source[..from], &source[to + "CLOSE F1".len()..])
}

/// A program with two descriptions of the same indexed file: F1 with the key in the first two bytes, F2 in the third.
fn two_keys(options: &str, path: &std::path::Path) -> String {
    let path = path.display();
    fixed(
        &format!("{VARIABLE} {options}"),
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
/// 3/9; with NOKEYCHECK it is not checked at OPEN, and only I/O which names a key that does not match gets 3/9. A file which has no
/// record of its keys shows that they do not match only by its records, when OPEN reads them, and what other I/O does with such a file the
/// page does not tell: so that OPEN is refused. Where the keys match, it is as with KEYCHECK.
#[test]
fn key_check_hrcdrhcdir3z() {
    let path = std::env::temp_dir().join(format!("cobaltite-keycheck-{}", std::process::id()));
    assert_eq!(shown(&two_keys("", &path)), "AAX 00\nF2 39\n");
    assert_eq!(shown(&two_keys("KEYCHECK", &path)), "AAX 00\nF2 39\n");
    assert_eq!(shown(&two_keys("NOKEYCHECK", &path)), "AAX 00\nF2 00\n");
    let old = |options: &str| on_an_old_file(two_keys(options, &path), &path);
    assert_eq!(shown(&old("")), "AAX 00\nF2 39\n");
    let out = shown(&old("NOKEYCHECK"));
    // The point URR055, which records no value: refused at the levels which would take one too, with the text of the
    // level asked, which only a policy which reached the OPEN gives.
    let levels: Vec<(String, &str)> = LEVELS.iter().map(|(level, said)| (shown_at(&old("NOKEYCHECK"), Some(*level)), *said)).collect();
    let _ = std::fs::remove_file(&path);
    assert!(out.starts_with("AAX 00\n") && !out.contains("F2 39"), "{out}");
    assert!(out.contains(&cobaltite_runtime::keyed::unchecked_keys_text("F2")), "{out}");
    assert!(out.contains("URR055") && out.contains("unspecified.run.nokeycheck-open-mf") && !out.contains(" was asked, but "), "{out}");
    for (at, said) in &levels {
        assert!(at.starts_with("AAX 00\n") && !at.contains("F2 39"), "{at}");
        assert!(at.contains(&cobaltite_runtime::keyed::unchecked_keys_text("F2")) && at.contains("URR055") && at.contains(said), "{at}");
    }
}

/// COMP without a value (HRCDRHCDIR1Z) with NOT ON SIZE ERROR alone on a binary item: the number which does not fit is
/// refused as with ON SIZE ERROR or without a phrase, and the phrase is not taken. Without the directive Micro Focus
/// treats the statement as one without a phrase, "the NOT ON SIZE phrase, if specified, is ignored"
/// (yaGIFm~isanvDJYFRzN45g; docs/evidence/README.md#not-on-size-error-alone, T0211). What fits takes the phrase.
#[test]
fn comp_without_value_not_on_size_error_alone_hrcdrhcdir1z() {
    let data = "01 B PIC 99 COMP VALUE 13.";
    let refusal = "not supported: a number which does not fit B, a binary item, with the directive COMP without a value of Micro Focus";
    let execute = |set: &str, procedure: &str| shown(&program(set, data, &format!("    DISPLAY \"BEFORE\"\n{procedure}\n    DISPLAY \"AFTER\"")));
    let out = execute("COMP", "    ADD 150 TO B NOT ON SIZE ERROR DISPLAY \"NOT\" END-ADD");
    assert!(out.starts_with("BEFORE\n") && !out.contains("NOT\n") && !out.contains("AFTER") && out.contains(refusal), "{out}");
    assert!(out.contains("(HRCDRHCDIR1Z)"), "{out}");
    assert_eq!(execute("COMP", "    ADD 1 TO B NOT ON SIZE ERROR DISPLAY \"NOT\" END-ADD\n    DISPLAY B"), "BEFORE\nNOT\n14\nAFTER\n");
}

/// COMP without a value (HRCDRHCDIR1Z) does not change COMP-X items, which are not "COMP items" of the page: they keep
/// the rules of "COMPUTATIONAL-X and COMPUTATIONAL-5 Formats" (gor1gbCfj_mv7KpGDb7mTQ, T0211): without a phrase the
/// result which fits the byte is stored, and with ON SIZE ERROR or NOT ON SIZE ERROR alone "only arithmetic results
/// falling within this range [of the 9s] ... are stored", the NOT phrase skipped at a size error (X~izEPBZ_fizqEGvwTzZCw).
#[test]
fn comp_without_value_comp_x_target_gor1gbcfj() {
    let data = "01 X PIC 99 COMP-X VALUE 13.\n01 N PIC 999.";
    let execute = |set: &str, procedure: &str| shown(&program(set, data, &format!("{procedure}\n    MOVE X TO N\n    DISPLAY N")));
    for set in ["COMP", ""] {
        assert_eq!(execute(set, "    ADD 150 TO X"), "163\n", "{set}");
        assert_eq!(execute(set, "    ADD 150 TO X ON SIZE ERROR DISPLAY \"SE\" END-ADD"), "SE\n013\n", "{set}");
        assert_eq!(execute(set, "    ADD 150 TO X NOT ON SIZE ERROR DISPLAY \"NOT\" END-ADD"), "013\n", "{set}");
        assert_eq!(execute(set, "    ADD 1 TO X NOT ON SIZE ERROR DISPLAY \"NOT\" END-ADD"), "NOT\n014\n", "{set}");
    }
}

/// A program which writes F1, then does `statement` (a SORT or MERGE of the work file W with OUTPUT PROCEDURE SHOW-IT)
/// on the same indexed file through F1 or F2, whose key is in the third byte, and shows what it returns.
fn sorting_two_keys(options: &str, path: &std::path::Path, statement: &str) -> String {
    let path = path.display();
    fixed(
        &format!("{VARIABLE} {options}"),
        &format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT F1 ASSIGN TO\n    '{path}'\n    ORGANIZATION INDEXED ACCESS DYNAMIC\n    RECORD KEY K1.\n\
             SELECT F2 ASSIGN TO\n    '{path}'\n    ORGANIZATION INDEXED ACCESS DYNAMIC\n    RECORD KEY K2.\n\
             SELECT W ASSIGN TO 'SORTWK'.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F1.\n01 R1.\n    03 K1 PIC XX.\n    03 X1 PIC X.\nFD F2.\n01 R2.\n    03 X2 PIC XX.\n\
             \x20   03 K2 PIC X.\nSD W.\n01 RW PIC XXX.\nWORKING-STORAGE SECTION.\n01 E PIC X VALUE 'N'.\nPROCEDURE DIVISION.\nMAIN-PARA.\n\
             \x20   OPEN OUTPUT F1\n    MOVE 'AAX' TO R1 WRITE R1\n    MOVE 'BBX' TO R1 WRITE R1\n    CLOSE F1\n\
             \x20   {statement}\n    DISPLAY 'DONE'\n    STOP RUN.\n\
             SHOW-IT.\n    PERFORM UNTIL E = 'Y'\n        RETURN W AT END MOVE 'Y' TO E\n        NOT AT END DISPLAY RW END-RETURN\n\
             \x20   END-PERFORM."
        ),
    )
}

/// NOKEYCHECK (HRCDRHCDIR3Z) for the file of SORT USING: the open which SORT does gives 3/9 with KEYCHECK where the keys do
/// not match, and with NOKEYCHECK the page does not tell what I/O other than that which names such a key does, so it is
/// refused as OPEN is, not ended with the 3/9 which NOKEYCHECK would not give; so is that of MERGE USING. Where
/// the keys match, it sorts. That is for a file which has no record of its keys; with it SORT is refused at its first READ, which uses the
/// record key without naming it.
#[test]
fn key_check_sort_using_hrcdrhcdir3z() {
    let path = std::env::temp_dir().join(format!("cobaltite-keycheck-sort-{}", std::process::id()));
    let sort = |using: &str| format!("SORT W ON DESCENDING KEY RW USING {using}\n        OUTPUT PROCEDURE SHOW-IT");
    let old = |options: &str, statement: &str| on_an_old_file(sorting_two_keys(options, &path, statement), &path);
    let checked = shown(&old("", &sort("F2")));
    // The 39 ends the run as one of OPEN does, as SORT sets the status of the file (run.sort.file-status of MF).
    assert!(checked.contains("opening F2 (") && checked.contains("failed with the status 39") && !checked.contains("DONE"), "{checked}");
    let unchecked = shown(&old("NOKEYCHECK", &sort("F2")));
    let levels: Vec<(String, &str)> = LEVELS.iter().map(|(level, said)| (shown_at(&old("NOKEYCHECK", &sort("F2")), Some(*level)), *said)).collect();
    let matching = shown(&old("NOKEYCHECK", &sort("F1")));
    // MERGE opens its files of USING the same way.
    let merged = shown(&old("NOKEYCHECK", "MERGE W ON ASCENDING KEY RW USING F1 F2\n        OUTPUT PROCEDURE SHOW-IT"));
    let recorded = shown(&sorting_two_keys("NOKEYCHECK", &path, &sort("F2")));
    let _ = std::fs::remove_file(&path);
    assert!(recorded.contains("of a record of the file F2 with NOKEYCHECK, which uses the record key without naming it") && recorded.contains("URR055"), "{recorded}");
    assert!(!recorded.contains("DONE") && !recorded.contains("AAX"), "{recorded}");
    assert!(unchecked.contains(&cobaltite_runtime::keyed::unchecked_keys_text("F2")) && unchecked.contains("NOKEYCHECK"), "{unchecked}");
    assert!(!unchecked.contains("status 39") && !unchecked.contains("DONE") && !unchecked.contains("AAX"), "{unchecked}");
    assert!(unchecked.contains("URR055") && !unchecked.contains(" was asked, but "), "{unchecked}");
    for (at, said) in &levels {
        assert!(at.contains("URR055") && at.contains(said) && !at.contains("DONE") && !at.contains("AAX"), "{at}");
    }
    assert_eq!(matching, "BBX\nAAX\nDONE\n");
    assert!(merged.contains(&cobaltite_runtime::keyed::unchecked_keys_text("F2")) && !merged.contains("status 39") && !merged.contains("DONE"), "{merged}");
}

/// What the refusal of opening an indexed file with IDXFORMAT"21" says before 2.2 Update 2, however it was set.
const RESERVED: &str = "an indexed file, with IDXFORMAT\"21\": the values from 16 on are reserved before 2.2 Update 2";

/// A program which writes a record sequential, a line sequential and a relative file, S, L and N of `folder`, and reads them.
fn three_files(set: &str, folder: &std::path::Path) -> String {
    let at = folder.display();
    fixed(
        &format!("{VARIABLE} {set}"),
        &format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
             SELECT S ASSIGN TO\n    '{at}/S'.\nSELECT L ASSIGN TO\n    '{at}/L'\n    ORGANIZATION LINE SEQUENTIAL.\n\
             SELECT N ASSIGN TO\n    '{at}/N'\n    ORGANIZATION RELATIVE ACCESS SEQUENTIAL.\n\
             DATA DIVISION.\nFILE SECTION.\nFD S.\n01 RS PIC X(4).\nFD L.\n01 RL PIC X(4).\nFD N.\n01 RN PIC X(4).\nPROCEDURE DIVISION.\n\
             \x20   OPEN OUTPUT S L N\n    MOVE 'SEQ' TO RS WRITE RS\n    MOVE 'LIN' TO RL WRITE RL\n    MOVE 'REL' TO RN WRITE RN\n    CLOSE S L N\n\
             \x20   OPEN INPUT S L N\n    READ S READ L READ N\n    DISPLAY RS RL RN\n    CLOSE S L N\n    STOP RUN."
        ),
    )
}

/// FILETYPE"21", the files of RM/COBOL: "By default, the File Handler handles all sequential and relative data files, but if you
/// want to handle them through the RM/COBOL file handler, use the INTEROP=RM configuration option" (GUID-8F9ACEE9 of 2.3 Update 1
/// to 11.0; INTEROP: GUID-D5474B13). So files which are not indexed are byte for byte those without the directive.
/// sjz1742952238557 (GUID-DE0AF376), "You need to set the FILETYPE"21" directive for I/O with existing RM/COBOL format files", names
/// no organization; the pages which do are followed, with CALLFH too, which the page of FILETYPE wants for files which are not
/// indexed (HRCDRHCDIR37).
#[test]
fn filetype_21_leaves_other_than_indexed_files_guid_8f9acee9_guid_d5474b13() {
    let written = |set: &str| {
        let folder = std::env::temp_dir().join(format!("cobaltite-filetype-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let out = shown_on_the_platform(&three_files(set, &folder));
        let files = ["S", "L", "N"].map(|f| std::fs::read(folder.join(f)).unwrap_or_default());
        let _ = std::fs::remove_dir_all(&folder);
        (out, files)
    };
    let plain = written("");
    assert_eq!((plain.0.as_str(), plain.1[0].as_slice()), ("SEQ LIN REL \n", &b"SEQ "[..]));
    assert!(plain.1[1].starts_with(b"LIN") && !plain.1[2].is_empty(), "{plain:?}");
    for set in ["FILETYPE\"21\"", "FILETYPE\"21\" IDXFORMAT\"0\"", "FILETYPE\"0\"", "CALLFH FILETYPE\"21\""] {
        assert_eq!(written(set), plain, "{set}");
    }
}

/// "$SET: 任意" of FILETYPE (HRCDRHCDIR37, nip1742952235334): in a program FILETYPE"0" changes nothing, as before FILETYPE set
/// IDXFORMAT with it, so a program with it runs and opens its indexed files as without it. After a SELECT, FILETYPE"21" makes the
/// OPEN of that file ambiguous, which is refused, and so is its FILE STATUS; between two SELECT it is for the second one only.
#[test]
fn filetype_in_a_program_hrcdrhcdir37() {
    let base = fixed(
        "",
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
         SELECT F ASSIGN TO 'F'\n    ORGANIZATION INDEXED ACCESS DYNAMIC\n    RECORD KEY K.\n\
         DATA DIVISION.\nFILE SECTION.\nFD F.\n01 R.\n    03 K PIC XX.\n    03 X PIC X.\n\
         PROCEDURE DIVISION.\n    DISPLAY 'STARTED'\n    OPEN OUTPUT F\n    MOVE 'A' TO K\n    MOVE 'B' TO X\n    WRITE R\n    CLOSE F\n\
         \x20   DISPLAY 'DONE'\n    STOP RUN.",
    );
    let with = |line: &str| base.replace("PROCEDURE DIVISION.\n", &format!("PROCEDURE DIVISION.\n      $SET {line}\n"));
    assert_eq!(shown_in_a_folder("filetype-in", &with("FILETYPE\"0\"")), ("STARTED\nDONE\n".to_string(), vec!["F".to_string()]));
    let errors = lowered(&with("FILETYPE\"21\"")).unwrap_err();
    let two = "not supported: opening F, an indexed file, whose SELECT has IDXFORMAT\"0\" and this statement IDXFORMAT\"21\", as no page tells which of them counts (HRCDRHCDIR3N, HRCDRHCDIR37): set it before the SELECT";
    assert!(errors.iter().any(|e| e == two), "{errors:?}");
    let status = with("FILETYPE\"21\"").replace("    RECORD KEY K.\n", "    RECORD KEY K FILE STATUS S.\n").replace("PROCEDURE DIVISION.\n", "WORKING-STORAGE SECTION.\n       01 S PIC XX.\n       PROCEDURE DIVISION.\n");
    let errors = lowered(&status).unwrap_err();
    assert!(errors.iter().any(|e| e.starts_with("not supported: FILE STATUS of F with FILETYPE\"21\" after its SELECT, as no page tells")), "{errors:?}");
    // The other way round too: 21 for the SELECT, and another value after it.
    let other = format!("      $SET FILETYPE\"21\"\n{}", status.replacen("$SET FILETYPE\"21\"", "$SET FILETYPE\"0\"", 1));
    let errors = lowered(&other).unwrap_err();
    assert!(errors.iter().any(|e| e.starts_with("not supported: FILE STATUS of F with FILETYPE\"0\" after its SELECT, as no page tells")), "{errors:?}");
    // Back before the second SELECT: neither F nor its OPEN has it.
    let around = base.replace("    RECORD KEY K.\n", "    RECORD KEY K.\n      $SET FILETYPE\"21\"\n       SELECT G ASSIGN TO 'G'.\n      $SET FILETYPE\"0\"\n").replace("PROCEDURE DIVISION.\n", "FD G.\n       01 Q PIC X.\n       PROCEDURE DIVISION.\n");
    assert_eq!(shown_in_a_folder("filetype-around", &around), ("STARTED\nDONE\n".to_string(), vec!["F".to_string()]));
}

/// "FILETYPE"integer" sets IDXFORMAT"integer" immediately" (nip1742952235334 of 12.0; HRCDRHCDIR37): with FILETYPE"21" opening an
/// indexed file, by OPEN, SORT or MERGE, is done from 2.2 Update 2 on, and before, where 21 is reserved (HRCDRHCDIR3N), refused before anything
/// runs; one which is only described is not. A later IDXFORMAT is the format of the file.
#[test]
fn filetype_21_for_the_open_of_an_indexed_file_nip1742952235334_hrcdrhcdir37() {
    let program = |set: &str, statements: &str| {
        fixed(
            &format!("{VARIABLE} {set}"),
            &format!(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                 SELECT F ASSIGN TO 'FT21F'\n    ORGANIZATION INDEXED ACCESS DYNAMIC\n    RECORD KEY K.\n\
                 SELECT Q ASSIGN TO 'FT21Q'.\nSELECT P ASSIGN TO 'FT21P'.\nSELECT W ASSIGN TO 'SORTWK'.\n\
                 DATA DIVISION.\nFILE SECTION.\nFD F.\n01 R.\n    03 K PIC XX.\n    03 X PIC X.\nFD Q.\n01 RQ PIC XXX.\nFD P.\n01 RP PIC XXX.\n\
                 SD W.\n01 RW PIC XXX.\nPROCEDURE DIVISION.\n    DISPLAY 'STARTED'\n    {statements}\n    STOP RUN."
            ),
        )
    };
    for statement in [
        "OPEN INPUT F",
        "OPEN OUTPUT F",
        "OPEN I-O F",
        "SORT W ON ASCENDING KEY RW USING F GIVING Q",
        "SORT W ON ASCENDING KEY RW USING Q GIVING F",
        "MERGE W ON ASCENDING KEY RW USING Q F GIVING P",
    ] {
        for set in ["FILETYPE\"21\"", "IDXFORMAT\"0\" FILETYPE\"21\""] {
            for syntax in ["MF:VC-2.2-U2", "MF:VC-11.0", "MF"] {
                assert!(lowered_at(&program(set, statement), syntax).is_ok(), "{syntax} {set} {statement}");
            }
            let errors = lowered_at(&program("IDXFORMAT\"21\"", statement), "MF:VC-2.2-U1").expect_err(statement);
            assert!(errors.iter().any(|e| e.starts_with(&format!("not supported: opening F, {RESERVED}"))), "{set} {statement}: {errors:?}");
        }
        for set in ["FILETYPE\"21\" IDXFORMAT\"0\"", "FILETYPE\"21\" FILETYPE\"0\""] {
            assert!(lowered(&program(set, statement)).is_ok(), "{set} {statement}");
        }
    }
    assert_eq!(shown(&program("FILETYPE\"21\"", "CONTINUE")), "STARTED\n");
}

/// "FILETYPE=21 コンパイラ指令が有効になっている場合は、常に、RM/COBOL ファイル状態コードが返されます" (BKCGCGRMSCS003 of 2.3 Update 1 to 11.0;
/// uxs1742952241456 of 12.0), for a file of any organization, whatever
/// IDXFORMAT follows. IDXFORMAT alone does not give them. The page of 2.2 Update 2 (HRLHLHDRMF01U923) names RM alone, so FILE STATUS is refused there.
#[test]
fn file_status_with_filetype_21_bkcgcgrmscs003_uxs1742952241456() {
    let program = |set: &str, organization: &str| {
        fixed(
            set,
            &format!(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                 SELECT F ASSIGN TO 'FT21NONE'\n    {organization}\n    FILE STATUS ST.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R.\n    03 K PIC XX.\n    03 X PIC XX.\n\
                 WORKING-STORAGE SECTION.\n01 ST PIC XX.\nPROCEDURE DIVISION.\n    OPEN INPUT F\n    DISPLAY ST\n    STOP RUN."
            ),
        )
    };
    // F is open already when G, a second SELECT of its path, is opened: 9/065 is 93.
    let two = |set: &str, organization: &str| {
        let of_g = organization.replace("RECORD KEY K", "RECORD KEY KG");
        program(set, organization)
            .replace("       DATA DIVISION.", &format!("           SELECT G ASSIGN TO 'FT21NONE'\n           {of_g}\n           FILE STATUS ST.\n       DATA DIVISION."))
            .replace("       WORKING-STORAGE", "       FD G.\n       01 RG.\n           03 KG PIC XX.\n           03 XG PIC XX.\n       WORKING-STORAGE")
            .replace("OPEN INPUT F", "OPEN OUTPUT F\n           OPEN INPUT G")
    };
    for organization in ["ORGANIZATION SEQUENTIAL", "ORGANIZATION RELATIVE", "ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY K"] {
        for (set, locked) in [("FILETYPE\"21\"", "93\n"), ("FILETYPE\"21\" IDXFORMAT\"0\"", "93\n"), ("", "9A\n"), ("IDXFORMAT\"21\"", "9A\n"), ("FILETYPE\"21\" FILETYPE\"0\"", "9A\n")] {
            assert_eq!(shown(&program(set, organization)), "35\n", "{set} {organization}");
            let path = std::env::temp_dir().join(format!("ft21-{}", std::process::id()));
            assert_eq!(shown(&two(set, organization).replace("FT21NONE", path.to_str().unwrap())), locked, "{set} {organization}");
            let _ = std::fs::remove_file(&path);
        }
    }
    let source = program("FILETYPE\"21\"", "ORGANIZATION SEQUENTIAL");
    let errors = lowered_at(&source, "MF:VC-2.2-U2").unwrap_err();
    assert!(errors.iter().any(|e| e.starts_with("not supported: FILE STATUS of F with FILETYPE\"21\" in 2.2 Update 2, as the page")), "{errors:?}");
    for syntax in ["MF:LEVEL-18", "MF:VC-2.3-U2", "MF:VC-3.0", "MF:VC-12.0"] {
        assert!(lowered_at(&source, syntax).is_ok(), "{syntax}");
    }
}

/// IDXFORMAT (HRCDRHCDIR3N of Visual COBOL 2.3 Update 2 to 11.0): "索引ファイルを作成または開く際に使用する形式". Indexed
/// files are kept here in a format of their own, which stands for the default, "0", and for "8", which "0" is the same
/// as ("8 と同等"): with these a program runs as without the directive, and with "21" with a warning. Another format is taken too, as long as no
/// indexed file is opened; opening one, by OPEN or by SORT or MERGE with USING or GIVING, is refused at that statement,
/// and the run does not start.
#[test]
fn index_format_hrcdrhcdir3n() {
    let path = std::env::temp_dir().join(format!("cobaltite-idxformat-{}", std::process::id()));
    for set in ["IDXFORMAT\"0\"", "IDXFORMAT\"8\""] {
        assert_eq!(shown(&two_keys(set, &path)), "AAX 00\nF2 39\n", "{set}");
    }
    let sort = |set: &str, statement: &str| shown(&sorting_two_keys(set, &path, statement));
    assert_eq!(sort("IDXFORMAT\"8\"", "SORT W ON DESCENDING KEY RW USING F1\n        OUTPUT PROCEDURE SHOW-IT"), "BBX\nAAX\nDONE\n");
    let _ = std::fs::remove_file(&path);
    // No indexed file is opened: any format.
    for set in ["IDXFORMAT\"3\"", "IDXFORMAT\"4\"", "IDXFORMAT\"21\"", "IDXFORMAT\"255\""] {
        assert_eq!(shown(&program(set, "01 A PIC X VALUE 'A'.", "    DISPLAY A")), "A\n", "{set}");
    }
    let refused = |source: &str, file: &str, format: &str| {
        let errors = lowered(source).expect_err(source);
        let text = format!(
            "not supported: opening {file}, an indexed file, with IDXFORMAT\"{format}\", as indexed files are kept here in a \
             format of their own, which stands only for the default, IDXFORMAT\"0\", for IDXFORMAT\"8\", which is the same, and for \
             IDXFORMAT\"21\", with a warning (HRCDRHCDIR3N)"
        );
        assert!(errors.contains(&text), "{file}: {errors:?}");
    };
    // OPEN.
    refused(&two_keys("IDXFORMAT\"3\"", &path), "F1", "3");
    refused(&two_keys("IDXFORMAT\"17\"", &path), "F1", "17");
    assert_eq!(shown(&two_keys("IDXFORMAT\"21\"", &path)), "AAX 00\nF2 39\n");
    let _ = std::fs::remove_file(&path);
    let errors = lowered_at(&two_keys("IDXFORMAT\"21\"", &path), "MF:VC-2.1").unwrap_err();
    assert!(errors.iter().any(|e| e.contains(RESERVED)), "{errors:?}");
    // "16" is documentary from 6.0 on: the page does not tell the format which the file then has. Before, it is that of extended ESDS.
    let sixteen = |syntax: &str| lowered_at(&two_keys("IDXFORMAT\"16\"", &path), syntax).expect_err(syntax);
    let documentary = "not supported: opening F1, an indexed file, with IDXFORMAT\"16\", which is documentary from 6.0 on, as its page does \
                       not tell in which format the file is then (HRCDRHCDIR3N)";
    for syntax in ["MF:VC-6.0", "MF:VC-11.0", "MF"] {
        assert!(sixteen(syntax).contains(&documentary.to_string()), "{syntax}: {:?}", sixteen(syntax));
    }
    for syntax in ["MF:VC-2.3-U2", "MF:VC-5.0"] {
        assert!(sixteen(syntax).iter().any(|e| e.contains("with IDXFORMAT\"16\", as indexed files are kept here in a format of their own")), "{syntax}: {:?}", sixteen(syntax));
    }
    // SORT and MERGE with USING and GIVING.
    let sorting = |set: &str, statement: &str| {
        let path = path.display();
        fixed(
            &format!("{VARIABLE} {set}"),
            &format!(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n\
                 SELECT F ASSIGN TO\n    '{path}'\n    ORGANIZATION INDEXED ACCESS DYNAMIC\n    RECORD KEY K.\n\
                 SELECT Q ASSIGN TO 'IDXQ'.\nSELECT P ASSIGN TO 'IDXP'.\nSELECT W ASSIGN TO 'SORTWK'.\n\
                 DATA DIVISION.\nFILE SECTION.\nFD F.\n01 R.\n    03 K PIC XX.\n    03 X PIC X.\nFD Q.\n01 RQ PIC XXX.\nFD P.\n01 RP PIC XXX.\n\
                 SD W.\n01 RW PIC XXX.\nPROCEDURE DIVISION.\n    {statement}\n    STOP RUN."
            ),
        )
    };
    refused(&sorting("IDXFORMAT\"3\"", "SORT W ON ASCENDING KEY RW USING F GIVING Q"), "F", "3");
    refused(&sorting("IDXFORMAT\"3\"", "SORT W ON ASCENDING KEY RW USING Q GIVING F"), "F", "3");
    refused(&sorting("IDXFORMAT\"12\"", "MERGE W ON ASCENDING KEY RW USING Q F GIVING P"), "F", "12");
    assert!(lowered(&sorting("IDXFORMAT\"8\"", "SORT W ON ASCENDING KEY RW USING Q GIVING F")).is_ok());
    assert!(!path.exists());
}
