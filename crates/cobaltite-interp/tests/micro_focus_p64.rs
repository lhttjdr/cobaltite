//! [MF] The size of addresses and of RETURN-CODE by the platform: P64 is the default on 64-bit UNIX, NOP64 on Windows
//! (HRCDRHCDIR92, HRCDRHCDIR5S; jgl1742953118159 and sfv1742952353399 of Visual COBOL 12.0). Cases: design/cases/mf-p64.tsv.

use cobaltite_interp::{run, Failure};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_rules::Platform;
use cobaltite_semantics::{Dialect, Options, Rules};

const UNIX: Option<Platform> = Some(Platform::Unix);
const WINDOWS: Option<Platform> = Some(Platform::Windows);
/// What every refusal without a platform says.
const WHY: &str = "8 bytes with P64, the default on 64-bit UNIX, and 4 with NOP64";

fn lowered(syntax: &str, platform: Option<Platform>, source: &str) -> Result<Vec<cobaltite_ir::Program>, String> {
    // Each source after a line `====`, as $SET is only before the first line of one.
    let programs: Result<Vec<_>, String> = source.split("====\n").map(|source| lowered_alone(syntax, platform, source)).collect();
    Ok(cobaltite_ir::join(programs?))
}

fn lowered_alone(syntax: &str, platform: Option<Platform>, source: &str) -> Result<Vec<cobaltite_ir::Program>, String> {
    let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
    let results = parser.parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax(syntax)).clone();
    rules.platform = platform;
    let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.into(), ..Options::of(Dialect::MicroFocus) });
    let texts = |e: Vec<cobaltite_ir::Error>| e.into_iter().map(|e| e.text).collect::<Vec<_>>().join("\n");
    cobaltite_ir::lower(&model, cobaltite_ir::Options { utf8: true, coverage: false }).map_err(texts)
}

/// What the program shows, with the text of what stops it; a refusal before the run starts with `refused: `.
fn shown(syntax: &str, platform: Option<Platform>, source: &str) -> String {
    let programs = match lowered(syntax, platform, source) {
        Ok(programs) => programs,
        Err(why) => return format!("refused: {why}"),
    };
    let mut out = Vec::new();
    match run(&programs, &mut out, &mut Vec::new()) {
        Err(Failure::Program { text, .. }) => out.extend(text.bytes()),
        other => other.map(|_| ()).unwrap(),
    }
    String::from_utf8(out).unwrap()
}

fn program(set: &str, data: &str, procedure: &str) -> String {
    let set = if set.is_empty() { String::new() } else { format!("$SET {set}\n") };
    format!("{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n    MOVE 0 TO RETURN-CODE\n    STOP RUN.\nEND PROGRAM M.\n")
}

fn called(set: &str, linkage: &str, header: &str, procedure: &str) -> String {
    let set = if set.is_empty() { String::new() } else { format!("$SET {set}\n") };
    format!("{set}IDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nDATA DIVISION.\nLINKAGE SECTION.\n{linkage}\nPROCEDURE DIVISION {header}.\n{procedure}\n    GOBACK.\nEND PROGRAM SUB.\n")
}

/// The lengths of a POINTER, a PROCEDURE-POINTER and RETURN-CODE (HRCDRHCDIR92, HRCDRHCDIR5S; hex1742951384637 of 12.0 for the levels
/// up to 15, HRLHLHPDF40Q for INDEX and OBJECT REFERENCE).
#[test]
fn sizes_by_platform_hrcdrhcdir92() {
    let data = "01 P POINTER.\n01 Q PROCEDURE-POINTER.";
    let lengths = "DISPLAY LENGTH OF P ' ' LENGTH OF Q ' ' LENGTH OF RETURN-CODE";
    let sizes = |syntax: &str, platform, set: &str| {
        let all = shown(syntax, platform, &program(set, data, lengths));
        all.split_whitespace().map(|n| n.trim_start_matches(['+', '0'])).collect::<Vec<_>>().join(" ")
    };
    for (syntax, platform, set, expected) in [
        ("MF", UNIX, "", "8 8 8"),
        ("MF", WINDOWS, "", "4 4 4"),
        ("MF", UNIX, "NOP64", "4 4 4"),
        ("MF", None, "NOP64", "4 4 4"),
        ("MF", UNIX, "RTNCODE-SIZE\"4\"", "8 8 4"),
        ("MF", UNIX, "RTNCODE-SIZE\"2\"", "8 8 2"),
        ("MF", UNIX, "XOPEN", "8 8 4"),
        ("MF:LEVEL-16", UNIX, "", "8 8 8"),
        ("MF:LEVEL-17", UNIX, "", "8 8 8"),
        ("MF:LEVEL-18", UNIX, "", "8 8 8"),
        ("MF:LEVEL-19", UNIX, "", "8 8 8"),
        ("MF:LEVEL-15", UNIX, "", "4 4 4"),
        ("MF:LEVEL-15", None, "", "4 4 4"),
    ] {
        assert_eq!(sizes(syntax, platform, set), expected, "{syntax} {platform:?} {set}");
    }
    // The pages disagree on RETURN-CODE on Windows, so that a program with P64 is refused there; RTNCODE-SIZE settles it.
    let windows = shown("MF", WINDOWS, &program("P64", data, lengths));
    assert!(windows.starts_with("refused: ") && windows.contains("disagree on Windows"), "{windows}");
    assert_eq!(sizes("MF", WINDOWS, "P64 RTNCODE-SIZE\"4\""), "8 8 4");
    let others = program("", "01 I INDEX.\n01 O OBJECT REFERENCE.", "DISPLAY LENGTH OF I ' ' LENGTH OF O");
    let others = shown("MF", UNIX, &others);
    assert_eq!(others.split_whitespace().map(|n| n.trim_start_matches(['+', '0'])).collect::<Vec<_>>(), ["4", "4"]);
    // THR-032, THR-033 (HRLHLHPDF40Q; HRCLRHCALL4N of ED 7.0 en): a THREAD-POINTER is as long as an address, 4 bytes at
    // four-byte addresses and 8 with P64; a group with it has 5 or 9. Without a platform the address
    // size is untold. `LENGTH OF` the item itself is refused today (THR-033), so its length is read from the layout.
    let thread = "01 T USAGE THREAD-POINTER.\n01 G.\n    05 T2 USAGE THREAD-POINTER.\n    05 A PIC X.";
    for (syntax, platform, set, expected) in [("MF", UNIX, "", "9"), ("MF", WINDOWS, "", "5"), ("MF", UNIX, "NOP64", "5"), ("MF", None, "NOP64", "5")] {
        let all = shown(syntax, platform, &program(set, thread, "DISPLAY LENGTH OF G"));
        assert_eq!(all.split_whitespace().map(|n| n.trim_start_matches(['+', '0'])).collect::<Vec<_>>().join(" "), expected, "{syntax} {platform:?} {set}");
    }
    let refused = shown("MF", None, &program("", thread, "DISPLAY LENGTH OF G"));
    assert!(refused.starts_with("refused: ") && refused.contains("not supported: G, whose length") && refused.contains(WHY), "{refused}");
    let layout = |platform: Option<Platform>, set: &str| {
        let parser = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap();
        let results = parser.parse_string(&program(set, thread, ""));
        assert!(results.valid, "{:?}", results.errors);
        let mut rules = (*Rules::of(Dialect::MicroFocus).with_syntax("MF")).clone();
        rules.platform = platform;
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), Options { rules: rules.into(), ..Options::of(Dialect::MicroFocus) });
        let p = &model.programs[0];
        p.items
            .iter()
            .enumerate()
            .map(|(id, i)| {
                let name = i.name.clone().unwrap_or_default();
                let untold = p.untold_layout(id);
                if untold.0 || untold.1 {
                    format!("{name} ?")
                } else {
                    match i.layout {
                        None => format!("{name} ?"),
                        Some(l) => format!("{name} {}+{}", l.offset, l.size),
                    }
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    assert_eq!(layout(UNIX, ""), "T 0+8 G 0+9 T2 0+8 A 8+1");
    assert_eq!(layout(WINDOWS, ""), "T 0+4 G 0+5 T2 0+4 A 4+1");
    assert_eq!(layout(UNIX, "NOP64"), "T 0+4 G 0+5 T2 0+4 A 4+1");
    assert_eq!(layout(None, ""), "T ? G ? T2 ? A ?");
}

/// Without a platform what depends on the size is refused before anything runs, and the message says how to tell it. "The pointer
/// size increases from 4 bytes to 8 bytes in a 64-bit environment" (wxl1742952461947); HRLHLHPDF804 for BY VALUE.
#[test]
fn without_a_platform_refused_where_the_size_shows_wxl1742952461947() {
    let data = "01 P POINTER.\n01 R REDEFINES P PIC X(4).\n01 G.\n    05 A PIC X.\n    05 GP POINTER.\n    05 Z PIC X.\n01 H PIC X(20).\n01 W PIC S9(18) COMP-5 VALUE 1.";
    for (what, statement) in [
        ("the length of P", "DISPLAY LENGTH OF P"),
        ("the length of RETURN-CODE", "DISPLAY LENGTH OF RETURN-CODE"),
        ("G, whose length", "DISPLAY LENGTH OF G"),
        ("G, whose length", "DISPLAY G"),
        ("G, whose length", "MOVE G TO H"),
        ("G, whose length", "MOVE H TO G"),
        ("G, whose length", "IF G = H DISPLAY 'X' END-IF"),
        ("G, whose length", "CALL 'SUB' USING G"),
        ("R, whose length", "DISPLAY R"),
        ("R, whose length", "INITIALIZE R"),
        ("W BY VALUE, which has 8 bytes", "CALL 'SUB' USING BY VALUE W"),
        ("RETURN-CODE as an argument BY REFERENCE", "CALL 'SUB' USING RETURN-CODE"),
        ("RETURN-CODE as an argument BY CONTENT", "CALL 'SUB' USING BY CONTENT RETURN-CODE"),
        ("RETURN-CODE as an argument BY VALUE", "CALL 'SUB' USING BY VALUE RETURN-CODE"),
    ] {
        let out = shown("MF", None, &program("", data, &format!("DISPLAY 'BEFORE'\n{statement}")));
        assert!(out.starts_with("refused: ") && out.contains(&format!("not supported: {what}")) && out.contains(WHY), "{statement}: {out}");
        assert!(out.contains("give NOP64 for 4 bytes") && out.contains(Platform::HOW_TO_SET), "{statement}: {out}");
    }
    let constant = program("", "01 G.\n    05 GP POINTER.\n01 G9 PIC X.\n78 L VALUE LENGTH OF G.", "DISPLAY L");
    assert!(shown("MF", None, &constant).contains("the value of the constant L, as addresses"), "{}", shown("MF", None, &constant));
    assert_eq!(shown("MF", UNIX, &constant).trim_start_matches(['+', '0']), "8\n");
    let file = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN 'p64.dat'.\n\
                DATA DIVISION.\nFILE SECTION.\nFD F.\n01 REC.\n    05 RP POINTER.\nPROCEDURE DIVISION.\n    OPEN OUTPUT F\n    CLOSE F\n    STOP RUN.\n";
    let file = shown("MF", None, file);
    assert!(file.starts_with("refused: ") && file.contains("the record REC of F") && file.contains(WHY), "{file}");
    // A parameter BY VALUE in the header of the called program.
    let sub = called("", "01 V PIC S9(18) COMP-5.", "USING BY VALUE V", "DISPLAY V");
    let sub = shown("MF", None, &sub);
    assert!(sub.starts_with("refused: ") && sub.contains("the parameter V BY VALUE, which has 8 bytes"), "{sub}");
}

/// The refusal says `NOP64` or a platform, and each of them lets the program run (HRCDRHCDIR92). `P64` alone is not advised: without
/// a platform it is refused for RETURN-CODE (HRCDRHCDIR5S).
#[test]
fn the_advice_without_a_platform_works_hrcdrhcdir92_hrcdrhcdir5s() {
    let data = "01 P POINTER.\n01 G.\n    05 A PIC X VALUE 'A'.\n    05 GP POINTER.\n01 H PIC X(1).";
    for (statement, four, eight) in [("DISPLAY LENGTH OF P", "4", "8"), ("DISPLAY LENGTH OF G", "5", "9"), ("DISPLAY LENGTH OF RETURN-CODE", "4", "8"), ("MOVE G TO H DISPLAY H", "A", "A")] {
        let shown = |platform, set: &str| shown("MF", platform, &program(set, data, statement)).trim_start_matches(['+', '0']).trim_end().to_string();
        let refused = shown(None, "");
        assert!(refused.starts_with("refused: ") && refused.contains("give NOP64 for 4 bytes, or set `platform") && !refused.contains("give P64"), "{refused}");
        assert_eq!([shown(None, "NOP64"), shown(WINDOWS, ""), shown(UNIX, "")], [four, four, eight], "{statement}");
        let alone = shown(None, "P64");
        assert!(alone.starts_with("refused: ") && alone.contains("HRCDRHCDIR5S"), "{alone}");
    }
}

/// What does not depend on the size runs without a platform, and without a message.
#[test]
fn without_a_platform_runs_where_the_size_does_not_show() {
    let data = "01 P POINTER.\n01 X PIC X(3) VALUE 'ABC'.\n01 G.\n    05 GP POINTER.\n    05 GT PIC X(3) VALUE 'DEF'.\nLINKAGE SECTION.\n01 L PIC X(3).\n01 N.\n    05 NP POINTER.\n    05 NT PIC X(3).";
    let procedure = "SET P TO ADDRESS OF X\nSET ADDRESS OF L TO P\nDISPLAY L\nSET P TO NULL\nIF P = NULL DISPLAY 'NULL' END-IF\n\
                     SET GP TO ADDRESS OF G\nSET ADDRESS OF N TO GP\nDISPLAY NT\nINITIALIZE G\nIF GP = NULL DISPLAY 'EMPTY' GT END-IF\n\
                     CALL 'SUB' USING P\nIF P = NULL DISPLAY 'BACK' END-IF\nMOVE 999 TO RETURN-CODE\nIF RETURN-CODE = 999 DISPLAY 'CODE' END-IF";
    let sub = called("", "01 Q POINTER.", "USING Q", "IF Q = NULL DISPLAY 'SUB' END-IF");
    assert_eq!(shown("MF", None, &(program("", data, procedure) + &sub)), "ABC\nNULL\nDEF\nEMPTY   \nSUB\nBACK\nCODE\n");
}

/// RETURN-CODE is PIC S9(18) COMP with P64 (HRCDRHCDIR5S). Without a platform a value beyond 4 bytes stops the run at its statement.
#[test]
fn return_code_beyond_four_bytes_hrcdrhcdir5s() {
    let data = "01 W PIC S9(18) COMP-5 VALUE 5000000000.\n01 S PIC S9(9) COMP-5 VALUE 77.";
    let of = |platform, statement: &str| shown("MF", platform, &program("", data, &format!("DISPLAY 'BEFORE'\n{statement}\nDISPLAY 'AFTER'")));
    assert_eq!(of(UNIX, "MOVE 5000000000 TO RETURN-CODE\nDISPLAY RETURN-CODE"), "BEFORE\n+000000005000000000\nAFTER\n");
    for statement in ["MOVE 5000000000 TO RETURN-CODE", "MOVE W TO RETURN-CODE", "MOVE -5000000000 TO RETURN-CODE"] {
        let out = of(None, statement);
        assert!(out.starts_with("BEFORE\nnot supported: a RETURN-CODE which does not fit in 4 bytes, ") && out.contains(WHY), "{statement}: {out}");
    }
    let computed = of(None, "COMPUTE RETURN-CODE = W + 1");
    assert!(computed.starts_with("BEFORE\n") && computed.contains("does not fit the bytes of the target") && !computed.contains("AFTER"), "{computed}");
    assert_eq!(of(None, "MOVE S TO RETURN-CODE\nMOVE 2147483647 TO RETURN-CODE\nMOVE -2147483648 TO RETURN-CODE"), "BEFORE\nAFTER\n");
    // The low 4 bytes of 5000000000 are 705032704. The other way the high ones are undefined.
    let shows = "CALL 'SUB'\nIF RETURN-CODE = 705032704 DISPLAY 'LOW' END-IF";
    let sub = called("", "01 Q POINTER.", "", "MOVE 5000000000 TO RETURN-CODE");
    let main = |set: &str| program(set, "01 F PIC 9.", shows);
    assert_eq!(shown("MF", UNIX, &(main("RTNCODE-SIZE\"4\"") + "====\n$SET RTNCODE-SIZE\"8\"\n" + &sub)), "LOW\n");
    let short = shown("MF", UNIX, &(main("RTNCODE-SIZE\"8\"") + "====\n" + &called("RTNCODE-SIZE\"4\"", "01 Q POINTER.", "", "MOVE 7 TO RETURN-CODE")));
    assert!(short.contains("M calls SUB, whose RETURN-CODE has 4 bytes and its own 8"), "{short}");
}

/// Every way in which a number beyond 4 bytes goes to RETURN-CODE without a platform stops there too (HRCDRHCDIR5S; STOP RUN with a
/// number with RM, HRLHLHDRMF01U922): characters, decimals, edited items, floating point, functions, SET and PERFORM VARYING. What
/// fits goes on, cut at the point as before.
#[test]
fn return_code_beyond_four_bytes_by_other_senders_hrcdrhcdir5s_hrlhlhdrmf01u922() {
    let data = "01 X PIC X(10) VALUE '5000000000'.\n01 S PIC X(10) VALUE '0000000007'.\n01 V PIC S9(11)V99 VALUE 5000000000.5.\n01 M PIC S9(11)V99 VALUE 2147483647.99.\n\
                01 L PIC S9(11)V99 VALUE -2147483649.\n01 E PIC Z(10)9.99.\n01 F COMP-2 VALUE 5000000000.\n01 G.\n    05 GA PIC X(10) VALUE '5000000000'.\n\
                01 W PIC S9(18) COMP-5 VALUE 5000000000.\n01 LONG PIC X(32) VALUE ALL '0'.";
    let of = |set: &str, statement: &str| shown("MF", None, &program(set, data, &format!("MOVE V TO E\nDISPLAY 'BEFORE'\n{statement}\nDISPLAY 'AFTER'")));
    for (set, statement) in [
        ("", "MOVE X TO RETURN-CODE"),
        ("", "MOVE '5000000000' TO RETURN-CODE"),
        ("", "MOVE 5000000000.5 TO RETURN-CODE"),
        ("", "MOVE V TO RETURN-CODE"),
        ("", "MOVE L TO RETURN-CODE"),
        ("", "MOVE E TO RETURN-CODE"),
        ("", "MOVE F TO RETURN-CODE"),
        ("", "MOVE GA(1:10) TO RETURN-CODE"),
        ("", "MOVE FUNCTION INTEGER(V) TO RETURN-CODE"),
        ("", "SET RETURN-CODE TO W"),
        ("", "PERFORM VARYING RETURN-CODE FROM W BY 1 UNTIL RETURN-CODE NOT = 1\nCONTINUE\nEND-PERFORM"),
        // With RM, DISPLAY without UPON is on the screen.
        ("RM", "STOP RUN W"),
    ] {
        let source = program(set, data, &format!("MOVE V TO E\nDISPLAY 'BEFORE' UPON CONSOLE\n{statement}\nDISPLAY 'AFTER' UPON CONSOLE"));
        let out = shown("MF", None, &source);
        assert!(out.starts_with("BEFORE\nnot supported: a RETURN-CODE which does not fit in 4 bytes, ") && out.contains(WHY), "{statement}: {out}");
    }
    for (statement, value) in [
        ("MOVE S TO RETURN-CODE", "7"),
        ("MOVE '12' TO RETURN-CODE", "12"),
        ("MOVE 7.9 TO RETURN-CODE", "7"),
        ("MOVE M TO RETURN-CODE", "2147483647"),
        ("MOVE S(9:2) TO RETURN-CODE", "7"),
        ("MOVE ZERO TO RETURN-CODE", "0"),
        ("MOVE FUNCTION INTEGER(7.5) TO RETURN-CODE", "7"),
        ("SET RETURN-CODE TO 7", "7"),
    ] {
        let out = of("", &format!("{statement}\nIF RETURN-CODE = {value} DISPLAY 'FITS' END-IF"));
        assert_eq!(out, "BEFORE\nFITS\nAFTER\n", "{statement}");
    }
    // The remedy of the guide for long characters, which is compared too.
    let remedy = |value: &str| shown("MF", None, &program("", &format!("01 LONG PIC X(80) VALUE '{value}'.\n01 CODE-NOW PIC S9(18) COMP-5."), "MOVE FUNCTION TRIM(LONG) TO CODE-NOW\nMOVE CODE-NOW TO RETURN-CODE\nIF RETURN-CODE = 7 DISPLAY 'SEVEN' END-IF"));
    assert_eq!(remedy("7"), "SEVEN\n");
    assert!(remedy("5000000000").starts_with("not supported: a RETURN-CODE which does not fit in 4 bytes, "), "{}", remedy("5000000000"));
    // Nothing runs: the bytes of a group, and characters of which the first can be more digits than are compared.
    for (what, statement) in [
        ("moving the group G to RETURN-CODE, which gets 4 or 8 of its bytes", "MOVE G TO RETURN-CODE"),
        ("moving RETURN-CODE to the group G, which gets its 4 or 8 bytes", "MOVE RETURN-CODE TO G"),
        ("moving characters to RETURN-CODE which can be more than 31", "MOVE LONG TO RETURN-CODE"),
        ("moving characters to RETURN-CODE which can be more than 31", "MOVE FUNCTION TRIM(X) TO RETURN-CODE"),
    ] {
        let out = of("", statement);
        assert!(out.starts_with("refused: ") && out.contains(&format!("not supported: {what}, ")) && out.contains(WHY), "{statement}: {out}");
        assert!(!of("NOP64", statement).contains(WHY), "{statement}");
    }
    // With DE-EDIT"1" each character of an edited item is a digit (HRCDRHCDIR2K), so it can have more than are compared.
    let edited = |picture: &str| shown("MF", None, &program("DE-EDIT\"1\"", &format!("01 E PIC {picture}."), "MOVE 12 TO E\nMOVE E TO RETURN-CODE\nIF RETURN-CODE = 120 DISPLAY 'FITS' END-IF"));
    assert_eq!(edited("9990"), "FITS\n");
    let long = edited("9(31)0");
    assert!(long.starts_with("refused: ") && long.contains("not supported: moving characters to RETURN-CODE which can be more than 31, ") && long.contains(WHY), "{long}");
}

/// The system area has the size of an address, so an item of 8 bytes can be passed BY VALUE (HRLHLHPDF804).
#[test]
fn by_value_of_eight_bytes_hrlhlhpdf804() {
    let main = program("", "01 W PIC S9(18) COMP-5 VALUE -7.", "CALL 'SUB' USING BY VALUE W");
    let sub = called("", "01 V PIC S9(18) COMP-5.\n01 Q POINTER.", "USING BY VALUE V", "IF V = -7 DISPLAY 'MINUS SEVEN' END-IF");
    assert_eq!(shown("MF", UNIX, &(main.clone() + &sub)), "MINUS SEVEN\n");
    let windows = shown("MF", WINDOWS, &(main + &sub));
    assert!(windows.contains("cannot be passed BY VALUE, as it has more than 4 bytes"), "{windows}");
}

/// MYMAIN and MYROUTINE (HHCLCHCALL12 of Enterprise Developer 7.0): NULL in a pointer of the called program where the caller has
/// PIC X(4) "would work as you expected" with 4 bytes, and "would corrupt the value othervalue on a 64-bit system".
#[test]
fn example_of_a_handle_hhclchcall12() {
    let main = program("", "01 G.\n    05 MYHANDLE PIC X(4) VALUE 'HAND'.\n    05 OTHERVALUE PIC X(4) VALUE 'KEEP'.", "CALL 'SUB' USING MYHANDLE\nIF OTHERVALUE = LOW-VALUES DISPLAY 'GONE' ELSE DISPLAY OTHERVALUE END-IF");
    let sub = called("", "01 H POINTER.", "USING H", "SET H TO NULL");
    assert_eq!(shown("MF", UNIX, &(main.clone() + &sub)), "GONE\n");
    assert_eq!(shown("MF", WINDOWS, &(main + &sub)), "KEEP\n");
}

/// A group with a pointer in it is longer with P64, and what follows is further back (wxl1742952461947).
#[test]
fn group_with_a_pointer_wxl1742952461947() {
    let data = "01 G.\n    05 A PIC X VALUE 'A'.\n    05 P POINTER.\n    05 Z PIC X VALUE 'Z'.";
    let of = |platform, at: u32| shown("MF", platform, &program("", data, &format!("IF LENGTH OF G = {at} AND G({at}:1) = 'Z' DISPLAY 'YES' ELSE DISPLAY 'NO' END-IF")));
    assert_eq!((of(UNIX, 10).as_str(), of(WINDOWS, 6).as_str()), ("YES\n", "YES\n"));
}

/// P64 sets INTLEVEL"5" at levels 16 and 17 (HRCDRHCDIR3T, HRCDRHCDIR92 of Enterprise Developer 2.1): binary items of 31 digits.
#[test]
fn long_binaries_hrcdrhcdir3t() {
    let source = program("", "01 B PIC S9(31) COMP VALUE 1234567890123456789012345678901.", "IF B = 1234567890123456789012345678901 DISPLAY 'LONG' END-IF");
    for syntax in ["MF:LEVEL-16", "MF:LEVEL-17"] {
        assert_eq!(shown(syntax, UNIX, &source), "LONG\n", "{syntax}");
        assert!(shown(syntax, WINDOWS, &source).contains("need INTLEVEL\"4\""), "{syntax}: {}", shown(syntax, WINDOWS, &source));
    }
}

/// RETURN-CODE by reference has its 8 bytes with the highest first, as COMP (HRCDRHCDIR5S): S9(9) COMP has the high 4.
#[test]
fn return_code_by_reference_hrcdrhcdir5s() {
    let main = program("", "01 F PIC 9.", "MOVE 5 TO RETURN-CODE\nCALL 'SUB' USING RETURN-CODE");
    for (picture, expected) in [("S9(9)", 0), ("S9(18)", 5)] {
        let sub = called("", &format!("01 C PIC {picture} COMP."), "USING C", &format!("IF C = {expected} DISPLAY 'AS TOLD' ELSE DISPLAY C END-IF"));
        assert_eq!(shown("MF", UNIX, &(main.clone() + &sub)), "AS TOLD\n", "{picture}");
    }
}

/// MDR-584: MOVE of RETURN-CODE without a platform to an item which a group qualifies: that item gets it, with a warning if it is of
/// characters, and the program runs; only a group itself is refused (HRCDRHCDIR5S).
#[test]
fn return_code_to_a_qualified_item_hrcdrhcdir5s() {
    let data = "01 G.\n    05 N PIC 9(4).\n    05 H OCCURS 2.\n        10 K PIC 9(4).";
    for name in ["N OF G", "N IN G", "G::N", "K OF H OF G(1)", "K OF G(1)", "G::H(1)::K"] {
        let source = program("", data, &format!("MOVE 7 TO RETURN-CODE\nMOVE RETURN-CODE TO {name}\nDISPLAY {name}\nMOVE 0 TO RETURN-CODE"));
        assert_eq!(shown("MF", None, &source), "0007\n", "{name}");
    }
    // A part, which is of characters, and a subscript which is qualified itself, by a group too.
    let more = format!("{data}\n01 P.\n    05 I PIC 9 VALUE 2.");
    for (name, shows) in [("N OF G(1:4)", "0000"), ("K OF G(I OF P)", "0007"), ("K OF H OF G(I OF P)", "0007"), ("K OF G(I OF P)(1:2)", "00")] {
        let source = program("", &more, &format!("MOVE 7 TO RETURN-CODE\nMOVE RETURN-CODE TO {name}\nDISPLAY {name}\nMOVE 0 TO RETURN-CODE"));
        assert_eq!(shown("MF", None, &source), format!("{shows}\n"), "{name}");
    }
    // A reference modification in the subscript is none of the group.
    for name in ["H OF G(1)", "G::H(1)", "H OF G(FUNCTION NUMVAL(X(1:1)))", "H(FUNCTION NUMVAL(X(1:1)))"] {
        let out = shown("MF", None, &program("", &format!("{data}\n01 X PIC XX VALUE '11'."), &format!("DISPLAY 'BEFORE'\nMOVE RETURN-CODE TO {name}")));
        assert!(out.starts_with("refused: ") && out.contains("not supported: moving RETURN-CODE to the group H, which gets its 4 or 8 bytes"), "{name}: {out}");
    }
    // An item of the object by SELF (GUID-C5989ABA): the group is found there too, and its item is none.
    let class = |to: &str| {
        format!("CLASS-ID. BANK INHERITS FROM BASE.\nOBJECT SECTION.\nCLASS-CONTROL.\n    BASE IS CLASS \"base\"\n    BANK IS CLASS \"bank\".\nOBJECT-STORAGE SECTION.\n01 G.\n    05 N PIC 9(4).\n\
                 METHOD-ID. \"go\".\nPROCEDURE DIVISION.\n    MOVE RETURN-CODE TO {to}\n    EXIT METHOD.\nEND METHOD \"go\".\nEND CLASS BANK.\n")
    };
    let told = |to: &str| lowered("MF", None, &class(to)).err().unwrap_or_default().contains("moving RETURN-CODE to the group G, ");
    assert_eq!((told("SELF::G"), told("SELF::N"), told("SELF::G::N"), told("N OF G")), (true, false, false, false));
}
