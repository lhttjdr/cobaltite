//! Calls between programs.

use std::collections::HashSet;

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::calls::{link, summarize, Unit};
use cobaltite_semantics::*;

fn model(source: &str, dialect: Dialect) -> Model {
    model_with(source, Options::of(dialect))
}

fn model_with(source: &str, options: Options) -> Model {
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    analyze(&results.tree.unwrap(), options)
}

fn units_of(source: &str, dialect: Dialect) -> Vec<Unit<()>> {
    summarize(&model(source, dialect)).iter().map(|u| u.at(&|_| ())).collect()
}

fn units(source: &str) -> Vec<Unit<()>> {
    units_of(source, Dialect::default())
}

fn program(name: &str, linkage: &str, using: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
         01 A PIC 9(4).\n01 B PIC 9(4).\n01 V PIC 9(4) VALUE 1.\n01 W PIC X(8) VALUE 'SUB'.\n\
         01 G.\n 05 G1 PIC X(2).\n 05 G2 PIC X(2).\n\
         LINKAGE SECTION.\n{linkage}\nPROCEDURE DIVISION{using}.\n{procedure}\n"
    )
}

/// What is reported of a program, when SUB is the given one.
fn findings(caller: &str, linkage: &str, using: &str, sub: &str) -> Vec<String> {
    findings_of(Dialect::default(), caller, linkage, using, sub)
}

fn findings_of(dialect: Dialect, caller: &str, linkage: &str, using: &str, sub: &str) -> Vec<String> {
    let files = [units_of(&program("MAIN", "01 L PIC X.", "", caller), dialect), units_of(&program("SUB", linkage, using, sub), dialect)];
    link(&files)[0].iter().map(|f| format!("{}{}", if f.certainty == Certainty::Sure { "!" } else { "" }, f.text)).collect()
}

const P: &str = "01 P PIC 9(4).\n01 Q PIC 9(4).";
const UNUSED: &str = "A is given a value, but it is never used";

#[track_caller]
fn check(caller: &str, sub: &str, expected: &[&str]) {
    assert_eq!(findings(caller, P, " USING P", sub), expected, "{caller} / {sub}");
}

#[test]
fn what_is_done_with_arguments() {
    check("MOVE 1 TO A. CALL 'SUB' USING A.", "DISPLAY P.", &[]);
    check("MOVE 1 TO A. CALL 'SUB' USING A.", "MOVE 2 TO P.", &[UNUSED]);
    check("MOVE 1 TO A. CALL 'SUB' USING A.", "GOBACK.", &[UNUSED]);
    check("CALL 'SUB' USING A. DISPLAY A.", "MOVE 2 TO P.", &[]);
    check("CALL 'SUB' USING A. DISPLAY A.", "DISPLAY P.", &["A is used by SUB, but never given a value"]);
    check("CALL 'SUB' USING A. DISPLAY A.", "GOBACK.", &["A is used, but never given a value"]);
    check("CALL 'SUB' USING A. MOVE 1 TO A. STOP RUN.", "DISPLAY P.", &["A is used by SUB, but it is not given a value before that"]);
    check("DISPLAY A. CALL 'SUB' USING A. STOP RUN.", "MOVE 1 TO P.", &["A is used before it is given a value"]);
    // It may have got one, as far as can be told.
    check("CALL 'SUB' USING A. DISPLAY A.", "IF V = 1 MOVE 2 TO P. DISPLAY P.", &[]);
    check("CALL 'SUB' USING A. DISPLAY A.", "SET ADDRESS OF Q TO ADDRESS OF P.", &[]);
    check("CALL 'OTHER' USING A. DISPLAY A.", "DISPLAY P.", &[]);
    // A copy.
    check("MOVE 1 TO A. CALL 'SUB' USING BY CONTENT A.", "GOBACK.", &[]);
}

/// A parameter in the WORKING-STORAGE SECTION: "the contents of that data item were moved to data-name-1 prior to executing the first
/// statement", but in an initial program they "are overwritten" (HRLHLHDPF602 of Micro Focus).
#[test]
fn a_parameter_outside_the_linkage_section_is_a_copy_hrlhlhdpf602() {
    let mf = |name: &str, caller: &str, using: &str, sub: &str| {
        let caller = units_of(&program("MAIN", "01 L PIC X.", "", caller), Dialect::MicroFocus);
        let sub = units_of(&program(name, P, &format!(" USING {using}"), sub), Dialect::MicroFocus);
        link(&[caller, sub])[0].iter().map(|f| f.text.clone()).collect::<Vec<_>>()
    };
    let nothing: [&str; 0] = [];
    assert_eq!(mf("SUB", "MOVE 1 TO A. CALL 'SUB' USING A.", "B", "GOBACK."), nothing);
    assert_eq!(mf("SUB", "CALL 'SUB' USING A. DISPLAY A.", "B", "MOVE 2 TO B."), ["A is used by SUB, but never given a value"]);
    assert_eq!(mf("SUB", "CALL 'SUB' USING V.", "W", "GOBACK."), ["SUB uses 8 bytes of W, but V has only 4 bytes"]);
    assert_eq!(mf("SUB INITIAL", "MOVE 1 TO A. CALL 'SUB' USING A.", "B", "DISPLAY B."), [UNUSED]);
    // In the program it has a value.
    let issues: Vec<String> = model(&program("SUB", P, " USING B", "DISPLAY B."), Dialect::MicroFocus).programs[0].issues.iter().map(|i| i.text.clone()).collect();
    assert_eq!(issues, nothing);
}

#[test]
fn the_name_in_an_item() {
    let never = "A is used by SUB, but never given a value";
    check("CALL W USING A.", "DISPLAY P.", &[never]);
    check("MOVE 'SUB' TO W. CALL W USING A.", "DISPLAY P.", &[never]);
    // It can be another one.
    check("MOVE 'OTHER' TO W. CALL W USING A. DISPLAY A.", "DISPLAY P.", &[]);
    check("ACCEPT W. CALL W USING A. DISPLAY A.", "DISPLAY P.", &[]);
}

/// The programs which a CALL with an item can call: from its VALUE, MOVE of a literal and
/// MOVE from another item of which that is known. Else a remark tells why they are not known.
#[test]
fn the_programs_an_item_names() {
    let of = |data: &str, procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 W PIC X(8) VALUE 'SUB'.\n01 X PIC X(8).\n01 Y PIC X(3).\n01 N PIC 9.\n{data}\n\
             LINKAGE SECTION.\n01 L PIC X(8).\nPROCEDURE DIVISION USING L.\n{procedure}\n"
        );
        let m = model(&source, Dialect::default());
        let p = &m.programs[0];
        let remarks: Vec<String> = p.issues.iter().filter(|i| i.text.starts_with("the programs")).map(|i| i.text.clone()).collect();
        (p.calls.last().map(|c| c.to.join(" ")).unwrap_or_default(), remarks)
    };
    let known = |procedure: &str, to: &str| assert_eq!(of("", procedure), (to.to_string(), Vec::new()), "{procedure}");
    known("CALL W.", "SUB");
    known("MOVE 'P1' TO X. MOVE 'P2' TO X. CALL X.", "P1 P2");
    known("MOVE W TO X. CALL X.", "SUB");
    known("MOVE 'P1' TO W. MOVE W TO X. CALL X.", "P1 SUB");
    // A shorter item cuts the text off; items moved to each other.
    known("MOVE 'ABCDE' TO X. MOVE X TO Y. CALL Y.", "ABC");
    known("MOVE 'P1' TO X. MOVE X TO W. MOVE W TO X. CALL X.", "P1 SUB");
    let unknown = |data: &str, procedure: &str, why: &str| {
        assert_eq!(of(data, procedure), (String::new(), vec![format!("the programs which {} names are not known: {why}", "X")]), "{procedure}");
    };
    unknown("", "ACCEPT X. CALL X.", "X is set by ACCEPT");
    unknown("", "MOVE L TO X. CALL X.", "X is given the value of L, and L is not in the WORKING-STORAGE or LOCAL-STORAGE SECTION");
    unknown("", "MOVE 'A' TO W. STRING W 'B' DELIMITED BY SIZE INTO X. CALL X.", "X is set by STRING");
    unknown("", "CALL 'SUB' USING X. CALL X.", "X is passed to a program, which may change it");
    // [MF] The program can change the item after RETURNING (HRLHLHDPF602).
    let m = model(&program("MAIN", "", "", "CALL 'S' RETURNING W. CALL W."), Dialect::MicroFocus);
    assert!(m.programs[0].issues.iter().any(|i| i.text == "the programs which W names are not all known: W is passed to a program, which may change it; it can name SUB"), "{:?}", m.programs[0].issues);
    unknown("01 Z PIC X(8) VALUE ZERO.", "MOVE Z TO X. CALL X.", "X is given the value of Z, and the VALUE of Z is not an alphanumeric literal");
    assert_eq!(of("", "CALL L.").1, ["the programs which L names are not known: L is not in the WORKING-STORAGE or LOCAL-STORAGE SECTION"]);
}

/// Where an item also gets something which is not a literal, the literals it gets are kept as candidates
/// of the call: at least these programs, with the reason why there can be others. They are not in `to`,
/// so the arguments are not checked against them.
#[test]
fn candidates_of_an_item() {
    let of = |procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 W PIC X(8) VALUE 'SUB'.\n01 X PIC X(8).\nLINKAGE SECTION.\n01 L PIC X(8).\nPROCEDURE DIVISION USING L.\n{procedure}\n"
        );
        let m = model(&source, Dialect::default());
        let p = &m.programs[0];
        let c = p.calls.last().unwrap();
        let remarks: Vec<String> = p.issues.iter().filter(|i| i.text.starts_with("the programs")).map(|i| i.text.clone()).collect();
        (c.to.join(" "), c.candidates.join(" "), c.unknown.clone().unwrap_or_default(), remarks)
    };
    let partly = |procedure: &str, candidates: &str, why: &str| {
        let name = procedure.rsplit("CALL ").next().unwrap().trim_end_matches('.');
        let remark = format!("the programs which {name} names are not all known: {why}; it can name {}", candidates.replace(' ', ", "));
        assert_eq!(of(procedure), (String::new(), candidates.to_string(), why.to_string(), vec![remark]), "{procedure}");
    };
    partly("ACCEPT W. CALL W.", "SUB", "W is set by ACCEPT");
    partly("MOVE 'P1' TO X. ACCEPT X. MOVE 'P2' TO X. CALL X.", "P1 P2", "X is set by ACCEPT");
    partly("MOVE 'P1' TO X. MOVE L TO X. CALL X.", "P1", "X is given the value of L, and L is not in the WORKING-STORAGE or LOCAL-STORAGE SECTION");
    partly("ACCEPT W. MOVE W TO X. CALL X.", "SUB", "X is given the value of W, and W is set by ACCEPT");
    partly("MOVE 'P1' TO X. CALL 'OTHER' USING X. CALL X.", "P1", "X is passed to a program, which may change it");
    // Without a literal there is no candidate.
    let none = "the programs which X names are not known: X is set by ACCEPT".to_string();
    assert_eq!(of("ACCEPT X. CALL X."), (String::new(), String::new(), "X is set by ACCEPT".to_string(), vec![none]));
    // All known: no reason.
    assert_eq!(of("MOVE 'P1' TO X. CALL X."), ("P1".to_string(), String::new(), String::new(), Vec::new()));
}

#[test]
fn a_table_of_names_at_a_filler_byte_p_139() {
    // RM/COBOL Language Reference 12, p. 139: a redefinition has the FILLER byte before an item with SYNCHRONIZED RIGHT.
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R.\n   05 A PIC X(9) SYNC RIGHT VALUE 'PGMAPGMB1'.\n   \
                  05 T REDEFINES A.\n      10 NAME PIC X(5) OCCURS 2.\nPROCEDURE DIVISION.\nCALL NAME(1).\n";
    let c = model(source, Dialect::Rm).programs[0].calls.last().unwrap().clone();
    assert_eq!((c.to, c.unknown), (Vec::new(), Some("NAME has a FILLER byte whose value is not known".to_string())));
}

/// A group as the name of the program: the values of its items one after the other, from their VALUE and MOVE
/// statements and those of the group, at most 64. An entry of a table of names, a table in an item which
/// REDEFINES one with the names as VALUEs: that of a literal subscript, or any of them with another one.
#[test]
fn groups_and_tables_of_names() {
    let of = |procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
             01 PGM.\n   05 PGM-ID PIC X(4) VALUE 'ABCD'.\n   05 PGM-NO PIC 99.\n\
             01 NAMES-DATA.\n   05 FILLER PIC X(8) VALUE 'PGMA'.\n   05 FILLER PIC X(8) VALUE 'PGMB'.\n   05 FILLER PIC X(8) VALUE 'PGMC'.\n\
             01 NAMES REDEFINES NAMES-DATA.\n   05 NAME PIC X(8) OCCURS 3.\n\
             01 TAB-DATA PIC X(16) VALUE 'AAAA1111BBBB2222'.\n\
             01 TAB REDEFINES TAB-DATA.\n   05 ENT OCCURS 2.\n      10 E-PGM PIC X(4).\n      10 E-CODE PIC X(4).\n\
             01 PGM2.\n   05 P-PRE PIC X(2) VALUE 'ZZ'.\n   05 P-NAME PIC X(4).\n\
             01 X PIC X(8).\n01 I PIC 9.\n01 J PIC 9.\n01 K PIC 9.\nPROCEDURE DIVISION.\n{procedure}\n"
        );
        let m = model(&source, Dialect::default());
        let c = m.programs[0].calls.last().unwrap().clone();
        (c.to.join(" "), c.candidates.join(" "), c.unknown.unwrap_or_default())
    };
    let known = |procedure: &str, to: &str| assert_eq!(of(procedure), (to.to_string(), String::new(), String::new()), "{procedure}");
    let partly = |procedure: &str, candidates: &str, why: &str| {
        assert_eq!(of(procedure), (String::new(), candidates.to_string(), why.to_string()), "{procedure}");
    };
    // Groups.
    known("MOVE '01' TO PGM-NO. MOVE 2 TO PGM-NO. CALL PGM.", "ABCD01 ABCD02");
    // CALLS-1650: nothing gave PGM-NO a value before, so ABCD alone is no name.
    known("MOVE 'XYZ' TO PGM. CALL PGM.", "XYZ");
    partly("MOVE '01' TO PGM-NO. ACCEPT PGM-NO. CALL PGM.", "ABCD01", "PGM-NO is set by ACCEPT");
    // P-PRE and P-NAME both change: which goes with which is not known (CALLS-1648).
    let many = (1..=9).map(|n| format!("MOVE {n} TO I. MOVE {n} TO J.")).collect::<String>();
    partly(&format!("{many} MOVE I TO P-PRE. MOVE J TO P-NAME. CALL PGM2."), "", "PGM2 is given a value only in a part");
    let many = (0..=64).map(|n| format!("MOVE 'P{n}' TO X. ")).collect::<String>();
    partly(&format!("{many} CALL X."), "", "X can have more than 64 values, from the values of its items");
    // Entries of a table of names.
    known("CALL NAME(2).", "PGMB");
    known("MOVE NAME(3) TO X. CALL X.", "PGMC");
    known("CALL E-PGM(2).", "BBBB");
    partly("CALL NAME(I).", "PGMA PGMB PGMC", "the subscript of NAME(I) is not a literal");
    partly("CALL NAME(4).", "", "4 is no subscript of NAME, which has 3 entries");
    partly("MOVE 'PGMX' TO NAME(1). CALL NAME(2).", "PGMB", "FILLER is set where it is not named, as with NAME");
    // Both: a group with an entry in it.
    partly("MOVE E-PGM(I) TO P-NAME. CALL PGM2.", "ZZAAAA ZZBBBB", "P-NAME is given the value of E-PGM(I), and the subscript of E-PGM(I) is not a literal");
}

/// CALLS-1600 to 1629, 1646 to 1653 and 1765 (HRLHLHPDF804; design/names-in-items.md): the names which an item can hold, for a MOVE to the item, to a
/// part of it, to an item in it and to a group around it. Each line: the row, the data beside the common ones, the statements, the item of the
/// CALL, the names and why they are not all known.
#[test]
fn what_an_item_can_hold_hrlhlhpdf804() {
    const G: &str = "01 G.\n02 G1 PIC X(3) VALUE 'SUB'.\n02 G2 PIC X VALUE 'A'.";
    const LONG: &str = "01 G.\n02 G1 PIC X(3) VALUE 'SUB'.\n02 G2 PIC X(5) VALUE 'A'.";
    const OPEN: &str = "01 G.\n02 G1 PIC X(3).\n02 G2 PIC X.";
    const TABLE: &str = "01 F.\n02 F1 PIC X(4) VALUE 'SUBA'.\n02 F2 PIC X(4) VALUE 'XXXX'.\n01 T REDEFINES F.\n02 E PIC X(4) OCCURS 2.";
    const PLACE: &str = "I is given a value in a part whose place is not known here";
    const PARTS: &str = "I is given values in parts";
    let rows: &[(&str, &str, &str, &str, &str, &str)] = &[
        ("1600", "", "MOVE 'B' TO I (4:1).", "I", "SUBA SUBB", ""),
        ("1601", "", "MOVE 'SUB' TO I (1:3).", "I", "SUBA", ""),
        ("1601", "", "MOVE 'SUBX' TO I (1:3).", "I", "SUBA", ""),
        ("1602", "", "MOVE 'B' TO I (4:).", "I", "SUBA SUBB", ""),
        ("1603", "", "MOVE 'SUBB' TO I (1:8).", "I", "SUBA SUBB", ""),
        ("1603", "", "MOVE 'SUBB' TO I (1:).", "I", "SUBA SUBB", ""),
        ("1604", "", "MOVE 'B' TO I (N:1).", "I", "SUBA", PLACE),
        ("1604", "", "MOVE 'B' TO I (3 + 1:1).", "I", "SUBA", PLACE),
        ("1604", "", "MOVE L1 TO I (4:N).", "I", "SUBA", PLACE),
        ("1605", "", "MOVE L1 TO I (4:1).", "I", "SUBA SUBB", ""),
        ("1605", "", "MOVE J TO I (1:4).", "I", "SUBA SUBB", ""),
        ("1606", "", "MOVE SPACE TO I (4:1).", "I", "SUB SUBA", ""),
        ("1607", "", "MOVE SPACES TO I (5:4).", "I", "SUBA", ""),
        ("1608", "", "MOVE ZERO TO I (4:1).", "I", "SUBA", "I is given ZERO, which is not an alphanumeric literal"),
        ("1609", G, "MOVE 'B' TO G (4:1).", "G", "SUBA SUBB", ""),
        ("1609", G, "MOVE 'SUBB' TO G (1:4).", "G", "SUBA SUBB", ""),
        ("1609", G, "MOVE 'B' TO G2 (1:1).", "G", "SUBA SUBB", ""),
        ("1609", G, "MOVE 'B' TO G2 OF G (1:1).", "G", "SUBA SUBB", ""),
        ("1610", LONG, "MOVE 'XYZ' TO G (1:3).", "G2", "A", ""),
        ("1610", LONG, "MOVE 'XYZSUBB' TO G (1:7).", "G2", "A SUBB", ""),
        ("1611", "", "MOVE 'B' TO I (4:1) K.", "K", "B", ""),
        ("1612", "", "MOVE 'B' TO I (4:1) I.", "I", "B SUBA", PARTS),
        ("1612", "", "MOVE 'SUBB' TO I I (5:1).", "I", "SUBA SUBB", PARTS),
        ("1613", "", "MOVE 'B' TO I (4:1). MOVE 'SUBB' TO I.", "I", "SUBA SUBB", ""),
        ("1614", "", "MOVE 'B' TO I (4:1). MOVE 'X' TO I (1:1).", "I", "SUBA", PARTS),
        ("1614", "", "EVALUATE N WHEN 1 MOVE 'B' TO I (4:1) WHEN 2 MOVE 'Z' TO I (4:1) END-EVALUATE.", "I", "SUBA SUBB SUBZ", ""),
        ("1615", "", "MOVE 'SUBB' TO K (1:4).", "K", "", "K is given a value only in a part"),
        ("1616", "", "MOVE 'B' TO J (4:1). MOVE J TO I.", "I", "SUBA SUBB", ""),
        ("1617", "01 G.\n02 G1 PIC X VALUE 'P'.\n02 N4 PIC 9(4) VALUE 1000.", "MOVE '5' TO N4 (4:1).", "G", "P1000", "N4 is given a value in a part"),
        ("1618", "", "MOVE 'SUBB' TO I. MOVE 'Z' TO J (4:1).", "I", "SUBA SUBB", ""),
        ("1619", "01 T.\n02 E PIC X(8) OCCURS 2.", "MOVE 'B' TO E (1) (4:1).", "E (1)", "", "E is in a table which does not REDEFINE items with its values"),
        // Behind the end, and of no byte.
        ("1621", "", "MOVE 'B' TO I (9:1).", "I", "SUBA", PLACE),
        ("1621", "", "MOVE 'B' TO I (9:).", "I", "SUBA", PLACE),
        // The largest numbers, and a length of 0: none of them is a part of I.
        ("1621", "", "MOVE 'B' TO I (4:18446744073709551615).", "I", "SUBA", PLACE),
        ("1621", "", "MOVE 'B' TO I (18446744073709551615:1).", "I", "SUBA", PLACE),
        ("1621", "", "MOVE 'B' TO I (18446744073709551616:1).", "I", "SUBA", PLACE),
        ("1621", "", "MOVE 'B' TO I (4:6).", "I", "SUBA", PLACE),
        ("1621", "", "MOVE 'B' TO I (4:0).", "I", "SUBA", PLACE),
        ("1621", "", "MOVE 'B' TO I (0:1).", "I", "SUBA", PLACE),
        ("1622", G, "MOVE 'XYZB' TO G.", "G", "SUBA XYZB", ""),
        // Not yet: the order of the statements.
        ("1623", "", "MOVE 'SUBA' TO K. MOVE K TO I. MOVE 'SUBB' TO K.", "I", "SUBA SUBB", ""),
        ("1624", "", "MOVE I TO K. MOVE K TO I (4:1).", "I", "SUBA", "I is given its own value through K"),
        ("1624", "", "MOVE I TO I (4:1).", "I", "SUBA", "I is given its own value through itself"),
        ("1625", "", "MOVE L1 TO I (4:1). MOVE L1 TO I (4:).", "I", "SUBA", PARTS),
        ("1626", "", "MOVE J TO I. MOVE J TO I (4:).", "I", "SUBA SUBB", PARTS),
        ("1627", G, "MOVE J TO G (1:4).", "G", "SUBA SUBB", ""),
        ("1628", G, "MOVE J TO G.", "G", "SUBA SUBB", ""),
        ("1628", G, "MOVE 'SUBB' TO G.", "G", "SUBA SUBB", ""),
        ("1629", "", "MOVE 'B' TO K (4:1). MOVE 'SUBA' TO K.", "K", "SUBA", "K is given values in parts"),
        ("1629", "", "IF N = 4 MOVE 'B' TO K (4:1) ELSE MOVE 'SUBA' TO K END-IF.", "K", "SUBA", "K is given values in parts"),
        ("1646", "01 G VALUE 'SUBA'.\n02 X1 PIC X(8).", "MOVE 'B' TO X1 (4:1).", "X1", "SUBA SUBB", ""),
        // The storage of an item which another one redefines has the VALUE of that, under one of its own.
        ("1646", "01 V PIC X(4) VALUE 'SUBA'.\n01 X1 REDEFINES V PIC X(4).", "MOVE 'SUBB' TO X1.", "X1", "SUBA SUBB", ""),
        ("1646", "01 V.\n02 V1 PIC X(3) VALUE 'SUB'.\n02 V2 PIC X VALUE 'A'.\n01 X1 REDEFINES V PIC X(4).", "MOVE 'B' TO X1 (4:1).", "X1", "SUBA SUBB", ""),
        ("1646", "01 V PIC 9(4) VALUE 12.\n01 X1 REDEFINES V PIC X(4).", "CONTINUE.", "X1", "0012", ""),
        ("1646", "01 V PIC X(4) VALUE 'SUBA'.\n01 X1 REDEFINES V PIC X(4) VALUE 'SUBB'.", "CONTINUE.", "X1", "SUBB", ""),
        ("1646", "01 V.\n02 V1 PIC X(4) VALUE 'SUBA'.\n02 X1 REDEFINES V1 PIC X(4).", "CONTINUE.", "V", "SUBA", ""),
        // Not yet: the VALUE of the items of a table.
        ("1765", "01 V.\n02 V1 PIC X(4) OCCURS 2 VALUE 'SUBA'.\n01 X1 REDEFINES V PIC X(8).", "MOVE 'SUBB' TO X1.", "X1", "SUBB", ""),
        ("1647", "01 G.\n02 G1 PIC X(3) VALUE 'SUB'.\n02 G2 PIC X.", "MOVE 'A' TO G2. MOVE 'B' TO G2.", "G", "SUBA SUBB", ""),
        ("1648", OPEN, "MOVE 'SUB' TO G1. MOVE 'B' TO G2. MOVE 'A' TO G2.", "G", "", "G is given a value only in a part"),
        ("1648", "01 G.\n02 PFX PIC X(3) VALUE SPACES.\n02 SFX PIC X VALUE SPACES.", "MOVE 'SUB' TO PFX. MOVE 'A' TO SFX.", "G", "", "G is given values in parts"),
        ("1649", OPEN, "MOVE 'SUB' TO G1. MOVE 'A' TO G2.", "G", "SUBA", ""),
        ("1651", "", "MOVE I TO K. MOVE K TO I.", "I", "SUBA", ""),
        ("1651", "01 S5 PIC X(5) VALUE 'SUBAX'.\n01 S4 PIC X(4).", "MOVE S5 TO S4. MOVE S4 TO S5.", "S5", "SUBAX", "S5 is given its own value through S4"),
        ("1652", TABLE, "MOVE 'SUBB' TO F2.", "E (1)", "SUBA", ""),
        ("1652", TABLE, "MOVE 'SUBB' TO F2.", "E (N)", "SUBA SUBB XXXX", "the subscript of E (N) is not a literal"),
        // An entry behind the end of what the table redefines has no VALUE there, and what is put into it is told.
        ("1652", "01 F PIC X(4) VALUE 'SUBA'.\n01 T REDEFINES F.\n02 E PIC X(4) OCCURS 2.", "CONTINUE.", "E (2)", "", ""),
        ("1652", "01 F PIC X(4) VALUE 'SUBA'.\n01 T REDEFINES F.\n02 E PIC X(4) OCCURS 2.", "MOVE 'SUBB' TO E (2).", "E (2)", "", "F is set where it is not named, as with E"),
        ("1652", "01 F PIC X(4) VALUE 'SUBA'.\n01 T REDEFINES F.\n02 E PIC X(4) OCCURS 2.", "MOVE 'SUBB' TO F.", "E (2)", "", ""),
        ("1653", "01 H.\n02 Q PIC X(8) VALUE 'SUBB'.\n01 G.\n02 Q PIC X(8) VALUE 'SUBA'.", "MOVE CORRESPONDING H TO G.", "Q OF G", "SUBA", "Q is set by MOVE"),
        // What a REDEFINES or RENAMES in the group sets.
        ("1653", "01 G.\n02 G1 PIC X(3) VALUE 'SUB'.\n02 G2 PIC X VALUE 'A'.\n02 R REDEFINES G2 PIC X.", "MOVE 'B' TO R.", "G", "SUBA", "G2 is set where it is not named, as with R"),
        ("1653", "01 G.\n02 G1 PIC X(3) VALUE 'SUB'.\n02 G2 PIC X VALUE 'A'.\n66 R RENAMES G2.", "MOVE 'B' TO R.", "G", "SUBA", "G1 is set where it is not named, as with R"),
        // A sender of which some bytes have no value at the start.
        ("1653", "01 G.\n02 G1 PIC X(3) VALUE 'SUB'.\n02 G2 PIC X.", "MOVE 'A' TO G2. MOVE G TO K.", "K", "SUBA", "K is given the value of G, and G has bytes without a value"),
        ("1653", "01 G.\n02 G1 PIC X(3) VALUE ZERO.\n02 G2 PIC X VALUE 'A'.", "MOVE G TO K.", "K", "", "K is given the value of G, and the VALUE of G1 is not an alphanumeric literal"),
    ];
    let mut wrong = Vec::new();
    for dialect in [Dialect::MicroFocus, Dialect::Ibm, Dialect::GnuCobol] {
        for (row, data, statements, called, names, why) in rows {
            let source = format!(
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 I PIC X(8) VALUE 'SUBA'.\n01 J PIC X(8) VALUE 'SUBB'.\n\
                 01 K PIC X(8).\n01 L1 PIC X VALUE 'B'.\n01 N PIC 9 VALUE 4.\n{data}\nPROCEDURE DIVISION.\n{statements}\nCALL {called}.\nGOBACK.\n"
            );
            let m = model(&source, dialect);
            let c = m.programs[0].calls.last().unwrap();
            let found = (if c.unknown.is_none() { c.to.join(" ") } else { c.candidates.join(" ") }, c.unknown.clone().unwrap_or_default());
            if found != (names.to_string(), why.to_string()) || c.unknown.is_some() && !c.to.is_empty() {
                wrong.push(format!("CALLS-{row} {dialect:?} {statements}: {found:?}, not {:?}", (names, why)));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// CALLS-1653: what an item is keeps its names unknown, for the reasons which a whole item has, also where an entry of a table asks for a part of it.
#[test]
fn items_whose_names_are_not_known_hrlhlhpdf804() {
    let of = |dialect: Dialect, data: &str, called: &str| {
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 4.\n{data}\nPROCEDURE DIVISION.\nMOVE 'B' TO I (4:1).\nCALL {called}.\nGOBACK.\n");
        let m = model(&source, dialect);
        let c = m.programs[0].calls.last().unwrap();
        assert!(c.to.is_empty() && c.candidates.is_empty(), "{data}: {:?} {:?}", c.to, c.candidates);
        c.unknown.clone().unwrap()
    };
    let no_text = |name: &str| format!("{name} is no alphanumeric item without JUSTIFIED, nor an unsigned integer of USAGE DISPLAY");
    let other = "GLOBAL or EXTERNAL, so other programs can change it";
    let place = "is not in the WORKING-STORAGE or LOCAL-STORAGE SECTION";
    let alone: &[(&str, String)] = &[
        ("01 I PIC X(8) JUSTIFIED.", no_text("I")),
        ("01 I PIC XXXX/XXX.", no_text("I")),
        ("01 I PIC X(8) EXTERNAL.", format!("I is {other}")),
        ("01 I PIC X(8) GLOBAL.", format!("I is {other}")),
        ("LINKAGE SECTION.\n01 I PIC X(8).", format!("I {place}")),
    ];
    // An item behind such a table moves for IBM; for Micro Focus only with ODOSLIDE.
    assert_eq!(of(Dialect::Ibm, "01 G.\n02 V PIC X OCCURS 1 TO 4 DEPENDING ON N.\n02 I PIC X(8).", "I"), "the place of I depends on an OCCURS DEPENDING ON");
    for (data, why) in alone {
        assert_eq!(&of(Dialect::MicroFocus, data, "I"), why, "{data}");
    }
    // The entry has the bytes of I alone, and the item beside it is what keeps the name unknown.
    let entry = |around: &str, beside: &str| format!("01 F{around}.\n02 I PIC X(8) VALUE 'SUBA'.\n02 S {beside}.\n01 T REDEFINES F.\n02 E PIC X(8) OCCURS 2.");
    for (around, beside, why) in [
        ("", "PIC S9(8)", no_text("S")),
        ("", "PIC X(8) JUSTIFIED", no_text("S")),
        ("", "PIC XXXX/XXX", no_text("S")),
        ("", "PIC X OCCURS 8", "F has a table in it, S".to_string()),
        (" GLOBAL", "PIC X(8)", format!("F is {other}")),
    ] {
        assert_eq!(of(Dialect::MicroFocus, &entry(around, beside), "E (1)"), why, "{around} {beside}");
    }
}

/// A small generator of numbers, the same ones each time.
struct Numbers(u64);

impl Numbers {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % n
    }
}

/// The table of design/names-in-items.md against what the items of random programs hold, whatever the order of the statements (HRLHLHPDF804): a name
/// which is known is there in some order, for literals in each one, and none which comes is missing. The items have no VALUE, one, or one for a
/// part, and get literals and each other, whole and in parts.
#[test]
fn known_names_against_every_order_hrlhlhpdf804() {
    type Bytes = Vec<Option<char>>;
    fn orders(n: usize) -> Vec<Vec<usize>> {
        (0..n).fold(vec![Vec::new()], |all, k| all.iter().flat_map(|o| (0..=k).map(move |at| [&o[..at], &[k], &o[at..]].concat())).collect())
    }
    let name = |b: &Bytes| b.iter().copied().collect::<Option<String>>().map(|n| n.trim_end().to_string());
    let mut r = Numbers(88172645463325252);
    let (mut known, mut wrong) = (0, Vec::new());
    for turn in 0..1500 {
        let only_literals = turn % 2 == 0;
        let count = if only_literals { 1 } else { 2 + r.below(2) };
        let mut data = String::new();
        let mut starts: Vec<Bytes> = Vec::new();
        for i in 0..count {
            let size = 2 + r.below(3);
            // So many bytes at the front have a value.
            let set = [0, size, 1 + r.below(size)][r.below(3)];
            data += &format!("01 I{i}.\n");
            if set > 0 {
                data += &format!("02 I{i}A PIC X({set}) VALUE '{}'.\n", "a".repeat(set));
            }
            if set < size {
                data += &format!("02 I{i}B PIC X({}).\n", size - set);
            }
            starts.push((0..size).map(|b| (b < set).then_some('a')).collect());
        }
        // The receiver, where from, how many bytes, and the text or the item.
        let mut moves: Vec<(usize, usize, usize, Result<String, usize>)> = Vec::new();
        let mut statements = String::new();
        for _ in 0..r.below(5) {
            let to = r.below(count);
            let size = starts[to].len();
            let at = r.below(size);
            let (at, length) = if r.below(5) < 2 { (0, size) } else { (at, 1 + r.below(size - at)) };
            let from = if only_literals || r.below(2) == 0 { Ok((0..length).map(|_| ['a', 'b'][r.below(2)]).collect::<String>()) } else { Err(r.below(count)) };
            let sender = match &from { Ok(text) => format!("'{text}'"), Err(i) => format!("I{i}") };
            statements += &format!("MOVE {sender} TO I{to} ({}:{length}).\n", at + 1);
            moves.push((to, at, length, from));
        }
        let calls: String = (0..count).map(|i| format!("CALL I{i}.\n")).collect();
        let source = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}PROCEDURE DIVISION.\n{statements}{calls}GOBACK.\n");
        // What the items hold in each order, up to a MOVE of bytes without a value: no such program is right.
        let mut each: Vec<Vec<HashSet<String>>> = Vec::new();
        'orders: for order in orders(moves.len()) {
            let mut now = starts.clone();
            let mut seen: Vec<HashSet<String>> = now.iter().map(|b| name(b).into_iter().collect()).collect();
            for k in order {
                let (to, at, length, from) = &moves[k];
                let mut text: Bytes = match from { Ok(text) => text.chars().map(Some).collect(), Err(i) => now[*i].clone() };
                text.resize((*length).max(text.len()), Some(' '));
                if text[..*length].contains(&None) {
                    continue 'orders;
                }
                now[*to][*at..at + length].clone_from_slice(&text[..*length]);
                seen[*to].extend(name(&now[*to]));
            }
            each.push(seen);
        }
        let m = model(&source, Dialect::MicroFocus);
        for (i, c) in m.programs[0].calls.iter().enumerate().filter(|(_, c)| c.unknown.is_none() && !each.is_empty()) {
            known += 1;
            let names: HashSet<String> = c.to.iter().map(|n| n.to_lowercase()).collect();
            let some: HashSet<String> = each.iter().flat_map(|seen| seen[i].iter().cloned()).collect();
            let is_there = if only_literals { each.iter().all(|seen| names.is_subset(&seen[i])) } else { names.is_subset(&some) };
            if !is_there || !some.is_subset(&names) {
                wrong.push(format!("I{i} has {some:?}, not {names:?}:\n{source}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} of {known}:\n{}", wrong.len(), wrong[0]);
    assert!(known > 500, "only {known} are known");
}

/// READ puts a record into the record area ([MF] HRLHLHPDFB02): what a MOVE gave an item there is not claimed to be what a CALL names.
#[test]
fn name_in_the_record_of_a_file_hrlhlhpdfb02() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO 'F'.\n\
                  DATA DIVISION.\nFILE SECTION.\nFD F.\n01 R.\n   05 PGM PIC X(8).\nPROCEDURE DIVISION.\nMOVE 'SUB1' TO PGM. READ F. CALL PGM.\n";
    let m = model(source, Dialect::MicroFocus);
    let c = m.programs[0].calls.last().unwrap();
    assert!(c.to.is_empty() && c.candidates.is_empty());
    assert_eq!(c.unknown.as_deref(), Some("PGM is not in the WORKING-STORAGE or LOCAL-STORAGE SECTION"));
}

#[test]
fn passed_on() {
    let of = |last: &str| {
        let files = [
            units(&program("MAIN", "01 L PIC X.", "", "CALL 'MID' USING A.")),
            units(&program("MID", P, " USING P", "CALL 'SUB' USING B P.")),
            units(&program("SUB", P, " USING Q P", last)),
        ];
        link(&files)[0].iter().map(|f| f.text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(of("DISPLAY P."), ["A is used by MID, but never given a value"]);
    assert_eq!(of("MOVE 1 TO P."), Vec::<String>::new());
    // How much is used.
    let files = [
        units(&program("MAIN", "01 L PIC X.", "", "CALL 'MID' USING V.")),
        units(&program("MID", "01 P. 05 P1 PIC X(3). 05 P2 PIC X(5).", " USING P", "CALL 'SUB' USING P2.")),
        units(&program("SUB", "01 P PIC X(5).", " USING P", "IF V = 1 CALL 'MID' USING P ELSE DISPLAY P.")),
    ];
    assert_eq!(link(&files)[0][0].text, "MID uses 8 bytes of P, but V has only 4 bytes");
    // Itself.
    check("MOVE 1 TO A. CALL 'SUB' USING A.", "IF V = 1 CALL 'SUB' USING P.", &[UNUSED]);
}

#[test]
fn arguments_which_do_not_fit() {
    let fit = |caller: &str, linkage: &str, using: &str, sub: &str, expected: &[&str]| {
        assert_eq!(findings(caller, linkage, using, sub), expected, "{caller}");
    };
    fit("CALL 'SUB' USING V.", P, " USING P Q", "DISPLAY P.", &[]);
    fit("CALL 'SUB' USING V.", P, " USING P Q", "DISPLAY P Q.", &["!SUB uses its parameter Q, which is not given"]);
    fit("CALL 'SUB' USING V OMITTED.", P, " USING P Q", "DISPLAY P Q.", &["!SUB uses its parameter Q, which is OMITTED"]);
    fit("CALL 'SUB' USING V.", P, " USING P Q", "IF ADDRESS OF Q NOT = NULL DISPLAY Q.", &[]);
    fit("CALL 'SUB' USING V V.", P, " USING P", "DISPLAY P.", &["SUB has only 1 parameter, but gets 2 arguments"]);
    let long = "01 P PIC X(9).";
    fit("CALL 'SUB' USING V.", long, " USING P", "DISPLAY P.", &["!SUB uses 9 bytes of P, but V has only 4 bytes"]);
    // It may know how much there is.
    let longer = "V has 4 bytes, but P of SUB has 9 bytes";
    fit("CALL 'SUB' USING V.", long, " USING P", "DISPLAY P(1:4).", &[longer]);
    fit("CALL 'SUB' USING V.", long, " USING P", "MOVE P TO W.", &[longer]);
    fit("CALL 'SUB' USING V.", long, " USING P", "INSPECT P REPLACING ALL 'A' BY 'B'.", &[longer]);
    fit("CALL 'SUB' USING V.", long, " USING P", "MOVE 'X' TO P.", &["!SUB uses 9 bytes of P, but V has only 4 bytes"]);
    fit("CALL 'SUB' USING V.", "01 P. 05 P1 PIC X(5). 05 P2 PIC X(9).", " USING P", "DISPLAY P1.", &[
        "!SUB uses 5 bytes of P, but V has only 4 bytes",
    ]);
    // The program which calls it knows how long that is.
    fit("CALL 'SUB' USING L.", long, " USING P", "DISPLAY P.", &["SUB uses 9 bytes of P, but L has only 1 byte"]);
    fit("CALL 'SUB' USING 'ABC'.", long, " USING P", "DISPLAY P.", &["!SUB uses 9 bytes of P, but 'ABC' has only 3 bytes"]);
    fit("CALL 'SUB' USING 'IT''S   '.", "01 P PIC X(8).", " USING P", "DISPLAY P.", &["!SUB uses 8 bytes of P, but 'IT''S   ' has only 7 bytes"]);
    fit("CALL 'SUB' USING BY CONTENT G1.", "01 P PIC X(4).", " USING P", "DISPLAY P.", &["!SUB uses 4 bytes of P, but G1 has only 2 bytes"]);
    fit("MOVE 'X' TO G. CALL 'SUB' USING G1.", "01 P PIC X(4).", " USING P", "DISPLAY P.", &[
        "SUB uses 4 bytes of P, but G1 has only 2 bytes, so also what comes after it",
    ]);
    fit("CALL 'SUB' USING V.", "01 P PIC 9(5) COMP.", " USING P", "DISPLAY P.", &["!V is DISPLAY, but P of SUB is binary"]);
    fit("CALL 'SUB' USING V.", "01 P PIC 99V99.", " USING P", "DISPLAY P.", &["!V has 0 decimals, but P of SUB has 2"]);
    fit("CALL 'SUB' USING V.", P, " USING BY VALUE P", "DISPLAY P.", &["!V is passed by reference, but SUB expects P by value"]);
}

#[test]
fn entries_and_nested_programs() {
    let never = "A is used by SUB, but never given a value";
    // An ENTRY has its own parameters.
    let files = [
        units(&program("MAIN", "01 L PIC X.", "", "CALL 'SUB' USING A.")),
        units(&program("X", P, " USING P", "DISPLAY P. GOBACK. ENTRY 'SUB' USING Q. DISPLAY Q. GOBACK.")),
    ];
    let text: Vec<String> = link(&files)[0].iter().map(|f| f.text.clone()).collect();
    assert_eq!(text, [never]);
    // The program in it comes before others with the same name.
    let nested = |inner: &str| {
        let source = format!(
            "{}{}END PROGRAM SUB.\nEND PROGRAM MAIN.\n",
            program("MAIN", "01 L PIC X.", "", "CALL 'SUB' USING A."),
            program("SUB", P, " USING P", inner)
        );
        let files = [units(&source), units(&program("SUB", P, " USING P", "GOBACK."))];
        link(&files)[0].iter().map(|f| f.text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(nested("DISPLAY P."), [never]);
    // Which of two ?
    let sub = || units(&program("SUB", P, " USING P", "DISPLAY P."));
    let files = [units(&program("MAIN", "01 L PIC X.", "", "CALL 'SUB' USING A.")), sub(), sub()];
    assert!(link(&files)[0].is_empty());
}

#[test]
fn numeric_literals() {
    let gnu = |argument: &str, parameter: &str, expected: &[&str]| {
        let caller = format!("CALL 'SUB' USING {argument}.");
        let found = findings_of(Dialect::GnuCobol, &caller, &format!("01 P {parameter}."), " USING P", "DISPLAY P.");
        assert_eq!(found, expected, "{argument} / {parameter}");
    };
    gnu("5", "PIC S9(9) COMP-5", &[]);
    gnu("BY CONTENT -5", "PIC S9(9) COMP-5", &[]);
    gnu("5", "PIC 9(4)", &["!5 is binary, but P of SUB is DISPLAY"]);
    gnu("5", "PIC S9(9) COMP-3", &["!SUB uses 5 bytes of P, but 5 has only 4 bytes"]);
    gnu("5", "PIC S9(7) COMP-3", &["!5 is binary, but P of SUB is packed decimal"]);
    gnu("5", "PIC S9(18) COMP-5", &["!SUB uses 8 bytes of P, but 5 has only 4 bytes"]);
    gnu("5", "PIC S9(9) COMP", &["5 is passed as COMP-5, but P of SUB is not, so its bytes may be in another order"]);
    // Four bytes are enough for the first of these only.
    gnu("2147483647", "PIC S9(18) COMP-5", &["!SUB uses 8 bytes of P, but 2147483647 has only 4 bytes"]);
    gnu("2147483648", "PIC S9(18) COMP-5", &[]);
    gnu("1.5", "PIC S9(16)V9 COMP-5", &[]);
    gnu("1.5", "PIC S9(9) COMP-5", &["!1.5 has 1 decimal, but P of SUB has 0"]);
    // How it is passed is only known for GnuCOBOL and Micro Focus.
    assert_eq!(findings_of(Dialect::Ibm, "CALL 'SUB' USING 5.", P, " USING P", "DISPLAY P."), Vec::<String>::new());
    assert_eq!(findings_of(Dialect::MicroFocus, "CALL 'SUB' USING 5.", P, " USING P", "DISPLAY P."), ["!5 is binary, but P of SUB is DISPLAY"]);
    // It is converted, or that is missing.
    gnu("BY VALUE 5", "PIC S9(9) COMP-5", &["!5 is passed by value, but SUB expects P by reference"]);
    let by_value = findings_of(Dialect::GnuCobol, "CALL 'SUB' USING BY VALUE 5.", P, " USING BY VALUE P", "DISPLAY P.");
    assert_eq!(by_value, Vec::<String>::new());
}

#[test]
fn numeric_literals_only_by_value() {
    let issues = |dialect, procedure: &str| {
        let m = model(&program("MAIN", "01 L PIC X.", "", procedure), dialect);
        m.programs[0].issues.iter().map(|i| i.text.clone()).collect::<Vec<_>>()
    };
    let call = "CALL 'SUB' USING 5 BY CONTENT -1.5 'A' LENGTH OF V BY VALUE 5.";
    let text = |n: &str| format!("{n} is a number, which not all compilers can pass other than BY VALUE");
    assert_eq!(issues(Dialect::Ibm, call), [text("5"), text("-1.5")]);
    assert_eq!(issues(Dialect::GnuCobol, call), Vec::<String>::new());
    assert_eq!(issues(Dialect::MicroFocus, call), Vec::<String>::new());
}

/// What is reported of a program with a command of CICS, when SUB has this
/// linkage section and procedure.
#[track_caller]
fn cics(command: &str, linkage: &str, sub: &str, expected: &[&str]) {
    let caller = format!("EXEC CICS {command} END-EXEC. EXEC CICS RETURN END-EXEC.");
    assert_eq!(findings(&caller, linkage, "", &format!("{sub} EXEC CICS RETURN END-EXEC.")), expected, "{command} / {sub}");
}

const AREA: &str = "01 DFHCOMMAREA. 05 CA-1 PIC X(2). 05 CA-2 PIC X(4).";

#[test]
fn commareas_which_do_not_fit() {
    let link = "LINK PROGRAM('SUB') COMMAREA(W)";
    cics(link, AREA, "DISPLAY CA-2.", &[]);
    cics(link, "01 DFHCOMMAREA PIC X.", "DISPLAY DFHCOMMAREA.", &[]);
    let only = |n: &str, of: &str| format!("SUB uses 6 bytes of DFHCOMMAREA, but gets only {n} of {of}");
    // W is as long as that, but the program is not told so.
    cics("LINK PROGRAM('SUB') COMMAREA(W) LENGTH(4)", AREA, "DISPLAY CA-2.", &[&only("4 bytes", "W")]);
    cics("LINK PROGRAM('SUB') COMMAREA(W) LENGTH(LENGTH OF V)", AREA, "DISPLAY CA-2.", &[&only("4 bytes", "W")]);
    cics("LINK PROGRAM('SUB') COMMAREA(W) LENGTH(V)", AREA, "DISPLAY CA-2.", &[]);
    for command in ["LINK", "XCTL"] {
        let v = format!("{command} PROGRAM('SUB') COMMAREA(V)");
        cics(&v, AREA, "DISPLAY CA-2.", &[&format!("!{}", only("4 bytes", "V"))]);
        cics(&v, AREA, "DISPLAY CA-1.", &["SUB gets 4 bytes of V, but its DFHCOMMAREA has 6 bytes"]);
        // It can be told to use less.
        cics(&v, AREA, "IF EIBCALEN > 4 DISPLAY CA-2.", &[&only("4 bytes", "V")]);
        cics(&v, AREA, "IF EIBCALEN > 4 MOVE CA-2(1:1) TO W.", &[]);
    }
    // What comes after it is there as well.
    cics("XCTL PROGRAM('SUB') COMMAREA(G1)", "01 DFHCOMMAREA PIC X(4).", "DISPLAY DFHCOMMAREA.", &[
        "SUB uses 4 bytes of DFHCOMMAREA, but gets only 2 bytes of G1",
    ]);
    // How much that is, is not known here.
    cics("XCTL PROGRAM('SUB') COMMAREA(V(1:2))", AREA, "DISPLAY CA-2.", &[]);
    cics("XCTL PROGRAM('SUB') COMMAREA(V)", "01 DFHCOMMAREA. 05 C PIC X OCCURS 1 TO 99 DEPENDING ON EIBCALEN.", "DISPLAY C(1).", &[]);
    cics("XCTL PROGRAM('SUB') COMMAREA(V)", "01 DFHCOMMAREA PIC S9(4) COMP-3.", "DISPLAY DFHCOMMAREA.", &[
        "!V is DISPLAY, but DFHCOMMAREA of SUB is packed decimal",
    ]);
}

/// The same if transaction T1 is SUB, with more items in SUB.
#[track_caller]
fn by_transaction(caller: &str, sub: &str, expected: &[&str]) {
    let unit = |source: &str| {
        let transactions = std::sync::Arc::new([("T1".to_string(), "SUB".to_string())].into());
        let m = model_with(source, Options { transactions, ..Options::of(Dialect::default()) });
        summarize(&m).iter().map(|u| u.at(&|_| ())).collect::<Vec<Unit<()>>>()
    };
    let cics = |text: &str| text.replace('{', "EXEC CICS ").replace('}', " END-EXEC.");
    let files = [
        unit(&program("MAIN", "01 L PIC X.", "", &cics(&format!("{caller} {{RETURN}}")))),
        unit(&program("SUB", AREA, "", &cics(&format!("{sub} {{RETURN}}")))),
    ];
    assert_eq!(link(&files)[0].iter().map(|f| f.text.clone()).collect::<Vec<_>>(), expected, "{caller} / {sub}");
}

#[test]
fn transactions() {
    let only = "SUB uses 6 bytes of DFHCOMMAREA, but gets only 4 bytes of V";
    by_transaction("{RETURN TRANSID('T1') COMMAREA(V)}", "DISPLAY CA-2.", &[only]);
    by_transaction("{RETURN TRANSID('t1') COMMAREA(W)}", "DISPLAY CA-2.", &[]);
    by_transaction("{RETURN TRANSID('T2') COMMAREA(V)}", "DISPLAY CA-2.", &[]);
    by_transaction("MOVE 'T1' TO G1. {RETURN TRANSID(G1) COMMAREA(V)}", "DISPLAY CA-2.", &[only]);
    // How it was started is something which it can find out.
    by_transaction("{RETURN TRANSID('T1')}", "DISPLAY CA-2.", &[]);

    let less = "SUB has room for only 4 bytes of the data of START, but W has 8 bytes";
    by_transaction("{START TRANSID('T1') FROM(W)}", "{RETRIEVE INTO(A)}", &[less]);
    by_transaction("{START TRANSID('T1') FROM(W) LENGTH(4)}", "{RETRIEVE INTO(A)}", &[]);
    by_transaction("{START TRANSID('T1') FROM(W)}", "{RETRIEVE INTO(W) LENGTH(4)}", &[less]);
    by_transaction("{START TRANSID('T1') FROM(W)}", "{RETRIEVE SET(ADDRESS OF DFHCOMMAREA) LENGTH(V)}", &[]);
    by_transaction("{START TRANSID('T1') FROM(W)}", "{RETRIEVE INTO(A)} {RETRIEVE INTO(W)}", &[]);
    by_transaction("{START TRANSID('T2') FROM(W)}", "{RETRIEVE INTO(A)}", &[]);
}

#[test]
fn containers() {
    let link = "{LINK PROGRAM('SUB') CHANNEL('C')}";
    let put = format!("{{PUT CONTAINER('X') CHANNEL('C') FROM(W)}} {link}");
    let less = "SUB has room for only 4 bytes of the container X, but W has 8 bytes";
    by_transaction(&put, "{GET CONTAINER('X') INTO(A)}", &[less]);
    by_transaction(&put, "{GET CONTAINER('X') CHANNEL('C') INTO(A)}", &[less]);
    by_transaction(&put, "{GET CONTAINER('X') INTO(A) FLENGTH(V)}", &[less]);
    by_transaction(&put.replace("{LINK PROGRAM('SUB')", "{RETURN TRANSID('T1')"), "{GET CONTAINER('X') INTO(A)}", &[less]);
    by_transaction(&put, "{GET CONTAINER('X') INTO(W)}", &[]);
    by_transaction(&put, "{GET CONTAINER('Y') INTO(A)}", &[]);
    by_transaction(&put, "{GET CONTAINER('X') CHANNEL('D') INTO(A)}", &[]);
    by_transaction(&put, "{GET CONTAINER('X') SET(ADDRESS OF DFHCOMMAREA) FLENGTH(V)}", &[]);
    by_transaction(&put, "{GET CONTAINER('X') NODATA FLENGTH(V)}", &[]);
    by_transaction(&put, "{GET CONTAINER('X') INTO(A)} ACCEPT G1. {GET CONTAINER(G1) INTO(W)}", &[]);
    by_transaction(&put.replace("(W)", "(W) FLENGTH(LENGTH OF V)"), "{GET CONTAINER('X') INTO(A)}", &[]);
    by_transaction(&put.replace("(W)", "(W) FLENGTH(V)"), "{GET CONTAINER('X') INTO(A)}", &[]);
    by_transaction(&put.replace("'C') FROM", "'D') FROM"), "{GET CONTAINER('X') INTO(A)}", &[]);
}

#[test]
fn containers_which_are_passed_on() {
    let unit = |name: &str, text: &str| {
        let text = text.replace('{', "EXEC CICS ").replace('}', " END-EXEC.");
        let m = model(&program(name, "01 L PIC X.", "", &format!("{text} EXEC CICS RETURN END-EXEC.")), Dialect::default());
        summarize(&m).iter().map(|u| u.at(&|_| ())).collect::<Vec<Unit<()>>>()
    };
    let check = |between: &str, expected: &[&str]| {
        let files = [
            unit("MAIN", "{PUT CONTAINER('X') CHANNEL('C') FROM(W)} {LINK PROGRAM('SUB') CHANNEL('C')}"),
            unit("SUB", between),
            unit("LAST", "{GET CONTAINER('X') INTO(A)} {LINK PROGRAM('SUB') CHANNEL('C')}"),
        ];
        assert_eq!(link(&files)[0].iter().map(|f| f.text.clone()).collect::<Vec<_>>(), expected, "{between}");
    };
    let less = "LAST has room for only 4 bytes of the container X, which it gets through SUB, but W has 8 bytes";
    let on = "{LINK PROGRAM('LAST') CHANNEL('C')}";
    check(on, &[less]);
    check(&format!("{{GET CONTAINER('X') INTO(W)}} {on}"), &[less]);
    check(&format!("{{PUT CONTAINER('Y') FROM(A)}} {on}"), &[less]);
    check(&format!("{{PUT CONTAINER('X') CHANNEL('D') FROM(A)}} {on}"), &[less]);
    check(&on.replace("LINK", "XCTL"), &[less]);
    // Without a channel it passes none.
    check("{LINK PROGRAM('LAST')}", &[]);
    check("{LINK PROGRAM('LAST') CHANNEL('D')}", &[]);
    for change in [
        "{PUT CONTAINER('X') FROM(A)}",
        "{PUT CONTAINER('X') CHANNEL('C') FROM(A)}",
        "{DELETE CONTAINER('X')}",
        "{DELETE CHANNEL('C')}",
        "{MOVE CONTAINER('Y') AS('X')}",
        "ACCEPT G1. {PUT CONTAINER(G1) FROM(A)}",
    ] {
        check(&format!("{change} {on}"), &[]);
    }
}

/// A program which passes on its current channel by the name which ASSIGN CHANNEL gives:
/// "A program's current channel is the channel - if there is one - with which it was
/// invoked", and it "does not change" ("The current channel", CICS TS 5.3 Application
/// Programming Guide SC34-7401-00, dfhp3_ch_curif); ASSIGN CHANNEL "Returns the
/// 16-character name of the current channel of the program" (Application Programming
/// Reference SC34-7402-00, dfhp4_assign; dfhp3_ch_whichcon).
#[test]
fn containers_passed_on_in_the_current_channel() {
    let unit = |name: &str, text: &str| {
        let text = text.replace('{', "EXEC CICS ").replace('}', " END-EXEC.");
        let source = program(name, "01 L PIC X.", "", &format!("{text} EXEC CICS RETURN END-EXEC."));
        let storage = "01 CH PIC X(16).\n01 CH8 PIC X(8).\n01 CHV PIC X(16) VALUE 'C'.\n01 CH20 PIC X(20).\n01 GR.\n 05 CHG PIC X(16).\n01 CHR PIC X(16).\n01 CHRR REDEFINES CHR PIC X(16).\n01 P USAGE POINTER.\n";
        let source = source.replace("LINKAGE SECTION.\n01 L PIC X.", &format!("{storage}LINKAGE SECTION.\n01 L PIC X.\n01 LK PIC X(16)."));
        let m = model(&source, Dialect::default());
        summarize(&m).iter().map(|u| u.at(&|_| ())).collect::<Vec<Unit<()>>>()
    };
    let check = |between: &str, expected: &[&str]| {
        let files = [
            unit("MAIN", "{PUT CONTAINER('X') CHANNEL('C') FROM(W)} {LINK PROGRAM('SUB') CHANNEL('C')}"),
            unit("SUB", between),
            unit("LAST", "{GET CONTAINER('X') INTO(A)}"),
        ];
        assert_eq!(link(&files)[0].iter().map(|f| f.text.clone()).collect::<Vec<_>>(), expected, "{between}");
    };
    let less = "LAST has room for only 4 bytes of the container X, which it gets through SUB, but W has 8 bytes";
    let on = "{LINK PROGRAM('LAST') CHANNEL(CH)}";
    check(&format!("{{ASSIGN CHANNEL(CH)}} {on}"), &[less]);
    check(&format!("{{ASSIGN CHANNEL(CH)}} {}", on.replace("LINK", "XCTL")), &[less]);
    check(&format!("{{ASSIGN CHANNEL(CH)}} DISPLAY CH. {{PUT CONTAINER('Y') FROM(A)}} {on}"), &[less]);
    // CH does not have the name of the current channel there, or not always.
    check(on, &[]);
    check(&format!("{on} {{ASSIGN CHANNEL(CH)}}"), &[]);
    check(&format!("IF A = 1 EXEC CICS ASSIGN CHANNEL(CH) END-EXEC END-IF. {on}"), &[]);
    check(&format!("{{ASSIGN CHANNEL(CH)}} ACCEPT CH. {on}"), &[]);
    check(&format!("{{ASSIGN CHANNEL(CH)}} MOVE 'D' TO CH. {on}"), &[]);
    check(&format!("{{ASSIGN CHANNEL(CH) PROGRAM(CH)}} {on}"), &[]);
    // ASSIGN gives 16 characters, which CH8 has no room for.
    check("{ASSIGN CHANNEL(CH8)} {LINK PROGRAM('LAST') CHANNEL(CH8)}", &[]);
    // Its VALUE is gone by then.
    check("{ASSIGN CHANNEL(CHV)} {LINK PROGRAM('LAST') CHANNEL(CHV)}", &[less]);
    check("{LINK PROGRAM('LAST') CHANNEL(CHV)}", &[less]);
    check("{ASSIGN CHANNEL(CHV)} {LINK PROGRAM('LAST') CHANNEL('D')} {LINK PROGRAM('LAST') CHANNEL(CHV)}", &[less]);
    // The container may be another one from there on.
    check(&format!("{{ASSIGN CHANNEL(CH)}} {{PUT CONTAINER('X') CHANNEL(CH) FROM(A)}} {on}"), &[]);
    check(&format!("{{ASSIGN CHANNEL(CH)}} {{PUT CONTAINER('X') FROM(A)}} {on}"), &[]);
    // A longer item has room for the 16 characters.
    check("{ASSIGN CHANNEL(CH20)} {LINK PROGRAM('LAST') CHANNEL(CH20)}", &[less]);
    check("{ASSIGN CHANNEL(CHG)} {LINK PROGRAM('LAST') CHANNEL(CHG)}", &[less]);
    check("{ASSIGN CHANNEL(CHR)} {LINK PROGRAM('LAST') CHANNEL(CHR)}", &[less]);
    // Other names of its storage: a group around it, an item which REDEFINES it, a pointer to it.
    check("{ASSIGN CHANNEL(CHG)} MOVE SPACES TO GR. {LINK PROGRAM('LAST') CHANNEL(CHG)}", &[]);
    check("{ASSIGN CHANNEL(CHR)} MOVE 'D' TO CHRR. {LINK PROGRAM('LAST') CHANNEL(CHR)}", &[]);
    check(&format!("SET P TO ADDRESS OF CH. {{ASSIGN CHANNEL(CH)}} SET ADDRESS OF LK TO P. MOVE 'D' TO LK. {on}"), &[]);
    // ASSIGN in a paragraph which is performed on every path, or only on some (the RETURN which
    // `unit` adds is in SET-END).
    check(&format!("PERFORM SET-CH. {on} {{RETURN}} SET-CH. {{ASSIGN CHANNEL(CH)}} SET-END."), &[less]);
    check(&format!("IF A = 1 PERFORM SET-CH END-IF. {on} {{RETURN}} SET-CH. {{ASSIGN CHANNEL(CH)}} SET-END."), &[]);
}

#[test]
fn data_lengths() {
    let issues = |options: &str| {
        let m = model(&program("MAIN", "01 L PIC X.", "", &format!("EXEC CICS LINK PROGRAM('SUB') {options} END-EXEC. GOBACK.")), Dialect::default());
        m.programs[0].issues.iter().map(|i| i.text.clone()).filter(|t| t.contains("DATALENGTH")).collect::<Vec<_>>()
    };
    let text = |n| format!("DATALENGTH is {n}, but the COMMAREA has only 4 bytes");
    assert_eq!(issues("COMMAREA(V) DATALENGTH(5)"), [text(5)]);
    assert_eq!(issues("COMMAREA(W) LENGTH(4) DATALENGTH(LENGTH OF W)"), [text(8)]);
    for fine in ["COMMAREA(V) DATALENGTH(4)", "COMMAREA(V) DATALENGTH(A)", "COMMAREA(V) LENGTH(A) DATALENGTH(5)"] {
        assert_eq!(issues(fine), Vec::<String>::new());
    }
}

#[test]
fn commareas_which_are_missing() {
    let none = "SUB uses DFHCOMMAREA, but gets no COMMAREA";
    cics("LINK PROGRAM('SUB')", AREA, "DISPLAY CA-1.", &[none]);
    cics("LINK PROGRAM('SUB') CHANNEL('C')", AREA, "DISPLAY CA-1.", &[none]);
    cics("LINK PROGRAM('SUB')", AREA, "IF EIBCALEN > 0 DISPLAY CA-1.", &[]);
    // A name which begins as EIBCALEN is not it.
    cics("LINK PROGRAM('SUB')", &format!("{AREA} 01 EIBCALEN2 PIC 9."), "IF EIBCALEN2 > 0 DISPLAY CA-1.", &[none]);
    cics("LINK PROGRAM('SUB')", AREA, "CONTINUE.", &[]);
    let unused = "SUB does not use DFHCOMMAREA, but gets V";
    cics("XCTL PROGRAM('SUB') COMMAREA(V)", P, "CONTINUE.", &[unused]);
    // It may get it in another way.
    cics("XCTL PROGRAM('SUB') COMMAREA(V)", P, "SET ADDRESS OF P TO ADDRESS OF DFHCOMMAREA.", &[]);
    cics("XCTL PROGRAM('SUB') COMMAREA(V)", P, "EXEC CICS ADDRESS COMMAREA(ADDRESS OF P) END-EXEC.", &[]);
    cics("LINK PROGRAM('SUB')", AREA, "EXEC CICS ADDRESS COMMAREA(ADDRESS OF CA-1) END-EXEC. DISPLAY CA-1.", &[]);
    // Not a program for CICS, so any parameter can be meant.
    assert_eq!(findings("EXEC CICS LINK PROGRAM('SUB') COMMAREA(V) END-EXEC.", P, " USING P Q", "DISPLAY Q."), Vec::<String>::new());
}

/// With NOLINKAGE, or LINKAGE=NO of CICSECM, the translator does not "supply missing DFHEIBLK and DFHCOMMAREA
/// statements" (CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 91; HRCORHCPRE04 of Enterprise Developer
/// 11.0): CICS passes the COMMAREA to the second parameter of USING DFHEIBLK DFHCOMMAREA, a program without that in
/// its header does not get it, and one which uses nothing of CICS can mean any parameter, as with LINKAGE.
#[test]
fn commareas_with_nolinkage_apg_page_91_hrcorhcpre04() {
    let options = || {
        let directives = std::sync::Arc::new(Directives { outside: vec!["CICSECM(LINKAGE=NO)".into()], ..Default::default() });
        Options { directives, ..Options::of(Dialect::MicroFocus) }
    };
    let found = |caller: &str, linkage: &str, using: &str, sub: &str| {
        let unit = |source: String| summarize(&model_with(&source, options())).iter().map(|u| u.at(&|_| ())).collect::<Vec<_>>();
        let files = [unit(program("MAIN", "01 L PIC X.", "", caller)), unit(program("SUB", linkage, using, sub))];
        link(&files)[0].iter().map(|f| f.text.clone()).collect::<Vec<_>>()
    };
    let link_a = "MOVE 1 TO A. EXEC CICS LINK PROGRAM('SUB') COMMAREA(A) END-EXEC. EXEC CICS RETURN END-EXEC.";
    let own = "01 DFHEIBLK. 05 FILLER PIC X(85).\n01 DFHCOMMAREA PIC 9(4).";
    let none = Vec::<String>::new();
    assert_eq!(found(link_a, own, " USING DFHEIBLK DFHCOMMAREA", "DISPLAY DFHCOMMAREA. EXEC CICS RETURN END-EXEC."), none);
    assert_eq!(found(link_a, own, " USING DFHEIBLK DFHCOMMAREA", "MOVE 1 TO DFHCOMMAREA. EXEC CICS RETURN END-EXEC."), [UNUSED]);
    // Without it in the header the program does not get it.
    assert_eq!(found(link_a, "01 DFHCOMMAREA PIC 9(4).", "", "DISPLAY DFHCOMMAREA. EXEC CICS RETURN END-EXEC."), ["SUB does not use DFHCOMMAREA, but gets A", UNUSED]);
    // Not a program for CICS, so any parameter can be meant.
    assert_eq!(found("EXEC CICS LINK PROGRAM('SUB') COMMAREA(V) END-EXEC.", P, " USING P Q", "DISPLAY Q."), none);
}

#[test]
fn what_is_done_with_commareas() {
    let command = "EXEC CICS LINK PROGRAM('SUB') COMMAREA(A) END-EXEC.";
    let of = |caller: &str, sub: &str| {
        let sub = format!("{sub} EXEC CICS RETURN END-EXEC.");
        findings(&format!("{caller} EXEC CICS RETURN END-EXEC."), "01 DFHCOMMAREA PIC 9(4).", "", &sub)
    };
    let none = Vec::<String>::new();
    assert_eq!(of(&format!("MOVE 1 TO A. {command}"), "DISPLAY DFHCOMMAREA."), none);
    assert_eq!(of(&format!("MOVE 1 TO A. {command}"), "MOVE 1 TO DFHCOMMAREA."), [UNUSED]);
    assert_eq!(of(&format!("{command} DISPLAY A."), "MOVE 1 TO DFHCOMMAREA."), none);
    let never = "A is used by SUB, but never given a value";
    assert_eq!(of(command, "DISPLAY DFHCOMMAREA."), [never]);
    assert_eq!(of(&format!("{command} DISPLAY A."), "CONTINUE."), ["A is used, but never given a value"]);
    // By the name in an item.
    assert_eq!(of("EXEC CICS LINK PROGRAM(W) COMMAREA(A) END-EXEC.", "DISPLAY DFHCOMMAREA."), [never]);
    // CICS finds neither programs which are in others, nor an ENTRY.
    let main = program("MAIN", "01 L PIC X.", "", command);
    let sub = program("SUB", "01 DFHCOMMAREA PIC 9(4).", "", "DISPLAY DFHCOMMAREA.");
    let texts = |files: &[Vec<Unit<()>>]| link(files)[0].iter().map(|f| f.text.clone()).collect::<Vec<_>>();
    assert_eq!(texts(&[units(&format!("{main}{sub}END PROGRAM SUB.\nEND PROGRAM MAIN.\n"))]), none);
    let entry = sub.replace("SUB", "X") + "GOBACK. ENTRY 'SUB'. EXEC CICS RETURN END-EXEC.";
    assert_eq!(texts(&[units(&main), units(&entry)]), none);
    // CALL does not pass a COMMAREA.
    let call = program("MAIN", "01 L PIC X.", "", "CALL 'SUB'.");
    assert_eq!(texts(&[units(&call), units(&sub)]), none);
}

/// What the manuals of Micro Focus and Fujitsu say of a numeric literal among the
/// arguments of CALL. NetCOBOL: rule 8 of 6.4.6, the same in V10.2 (p. 262), V10.5 (p. 264) and
/// V11.0 to V12.2.
#[test]
fn numeric_literals_of_other_compilers() {
    let issues = |dialect, procedure: &str| {
        let m = model(&program("MAIN", "01 L PIC X.", "", procedure), dialect);
        m.programs[0].issues.iter().map(|i| i.text.clone()).collect::<Vec<_>>()
    };
    let call = "CALL 'SUB' USING 5 BY CONTENT -1.5 'A' BY VALUE 5.";
    assert_eq!(issues(Dialect::MicroFocus, call), Vec::<String>::new());
    let fujitsu = |n: &str| format!("not supported: {n}, as NetCOBOL has no numeric literal among the arguments of CALL");
    assert_eq!(issues(Dialect::Fujitsu, call), [fujitsu("5"), fujitsu("-1.5"), fujitsu("5")]);
    // Micro Focus: an integer of 32 bits in binary, which is compared with the parameter.
    let linked = |linkage: &str, caller: &str| findings_of(Dialect::MicroFocus, caller, linkage, " USING P", "DISPLAY P.");
    assert_eq!(linked("01 P PIC S9(9) COMP.", "CALL 'SUB' USING 5."), Vec::<String>::new());
    assert_eq!(linked("01 P PIC S9(9)V99 COMP.", "CALL 'SUB' USING 5."), ["!SUB uses 5 bytes of P, but 5 has only 4 bytes"]);
    assert_eq!(linked("01 P PIC S9(7)V99 COMP.", "CALL 'SUB' USING 5."), ["!5 has 0 decimals, but P of SUB has 2"]);
    assert_eq!(linked("01 P PIC S9(9) COMP.", "CALL 'SUB' USING BY VALUE 5."), ["!5 is passed by value, but SUB expects P by reference"]);
}

/// Hitachi COBOL2002, 言語 拡張仕様編 of 04-70 (3021-3-605-60), 25.4.5 "CALL 文の引数指定の拡張",
/// p. 502: constants BY CONTENT (定数3) and BY VALUE (定数4), none BY REFERENCE; syntax rule 1:
/// alphanumeric, integers of up to 9 digits without a decimal point, floating-point and ZERO, and
/// NULL BY VALUE (which the lowering checks). General rule 3: BY CONTENT the program which is
/// called gets an alphanumeric item of the same length, a binary item of 4 bytes, or COMP-2.
#[test]
fn constants_of_hitachi_call_25_4_5() {
    let issues = |dialect, procedure: &str| {
        let m = model(&program("MAIN", "01 L PIC X.", "", procedure), dialect);
        m.programs[0].issues.iter().map(|i| i.text.clone()).collect::<Vec<_>>()
    };
    let none = Vec::<String>::new();
    let wrong = |n: &str, why: &str| format!("{n} cannot be an argument of CALL, as {why} (COBOL2002 言語 拡張仕様編 25.4.5, syntax rule 1)");
    let by_reference = "COBOL2002 takes no constant BY REFERENCE";
    let integer = "a numeric constant there is an integer of up to 9 digits without a decimal point, or floating-point";
    let figurative = "the only figurative constants which COBOL2002 takes there are ZERO, and NULL BY VALUE";
    for hitachi in [Dialect::Hitachi, Dialect::Hitachi64] {
        let call = "CALL 'SUB' USING 5 BY CONTENT -1.5 'A' BY VALUE 5.";
        assert_eq!(issues(hitachi, call), [wrong("5", by_reference), wrong("-1.5", integer)]);
        let allowed = "CALL 'SUB' USING BY CONTENT 123456789 -5 1.5E3 ZERO 'AB' X'41' BY VALUE 5 -1.5E-3 ZEROS 'A' NULL.";
        assert_eq!(issues(hitachi, allowed), none);
        assert_eq!(issues(hitachi, "CALL 'SUB' USING 'A' BY REFERENCE ZERO 1.5E3."), [wrong("'A'", by_reference), wrong("ZERO", by_reference), wrong("1.5E3", by_reference)]);
        assert_eq!(issues(hitachi, "CALL 'SUB' USING BY CONTENT 1234567890 BY VALUE 12.5."), [wrong("1234567890", integer), wrong("12.5", integer)]);
        assert_eq!(issues(hitachi, "CALL 'SUB' USING BY CONTENT SPACE BY VALUE HIGH-VALUE."), [wrong("SPACE", figurative), wrong("HIGH-VALUE", figurative)]);
        // NULL other than BY VALUE is refused where CALL is lowered (interpreter tests, pointers.rs).
        assert_eq!(issues(hitachi, "CALL 'SUB' USING BY REFERENCE NULL BY CONTENT NULL."), none);
    }
    // What the program which is called gets BY CONTENT is compared with its parameter.
    let linked = |linkage: &str, caller: &str| findings_of(Dialect::Hitachi, caller, linkage, " USING P", "DISPLAY P.");
    assert_eq!(linked("01 P PIC S9(9) COMP.", "CALL 'SUB' USING BY CONTENT 5."), none);
    assert_eq!(linked("01 P PIC S9(9) COMP.", "CALL 'SUB' USING BY CONTENT ZERO."), none);
    assert_eq!(linked("01 P PIC S9(18) COMP.", "CALL 'SUB' USING BY CONTENT 5."), ["!SUB uses 8 bytes of P, but 5 has only 4 bytes"]);
    assert_eq!(linked("01 P PIC S9(7)V99 COMP.", "CALL 'SUB' USING BY CONTENT 5."), ["!5 has 0 decimals, but P of SUB has 2"]);
    assert_eq!(linked("01 P COMP-2.", "CALL 'SUB' USING BY CONTENT 1.5E3."), none);
    assert_eq!(linked("01 P PIC S9(9) COMP.", "CALL 'SUB' USING BY CONTENT 1.5E3."), ["!1.5E3 is floating point, but P of SUB is binary"]);
    assert_eq!(linked("01 P PIC X(2).", "CALL 'SUB' USING BY CONTENT 'AB'."), none);
}

/// A national or DBCS literal names a program as its characters (Micro Focus, `names_of_programs`
/// of the interpreter tests: `CALL G"日本"`, `CALL N'SUB'`).
#[test]
fn literal_names_with_a_prefix() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    CALL G\"SUB\".\n    CALL N'SUB'.\n    STOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. SUB.\nPROCEDURE DIVISION.\n    GOBACK.\nEND PROGRAM SUB.\n";
    let m = model(source, Dialect::MicroFocus);
    let p = &m.programs[0];
    assert!(p.calls.iter().all(|c| c.to == ["SUB"]), "{:?}", p.calls.iter().map(|c| &c.to).collect::<Vec<_>>());
    assert!(p.issues.iter().all(|i| i.id != remarks::UNKNOWN_PROGRAM), "{:?}", p.issues.iter().map(|i| &i.text).collect::<Vec<_>>());
}

/// A CALL finds a program by the name after AS in its PROGRAM-ID paragraph, and not by its own (HRLHLHPDFX02).
#[test]
fn a_call_by_the_external_name_hrlhlhpdfx02() {
    let sub = program("SUB AS 'EXTY'", P, " USING P", "DISPLAY P.");
    for (name, is_found) in [("EXTY", true), ("SUB", false)] {
        let main = program("MAIN", "01 L PIC X.", "", &format!("CALL '{name}' USING A."));
        let files = [units_of(&main, Dialect::MicroFocus), units_of(&sub, Dialect::MicroFocus)];
        let text: Vec<String> = link(&files)[0].iter().map(|f| f.text.clone()).collect();
        assert_eq!(text.contains(&format!("A is used by {name}, but never given a value")), is_found, "{text:?}");
    }
}

/// A CALL in a COMMON program of its own name is of another program, but for a recursive one, as with a LOCAL-STORAGE
/// SECTION around it (HRLHLHCLANU008, HRLHLHPDFX02).
#[test]
fn a_common_program_is_not_seen_inside_itself_hrlhlhclanu008() {
    let nested = |header: &str| {
        let main = program("MAIN", "01 L PIC X.", "", "CALL 'SUB' USING A.").replacen("LINKAGE", &format!("{header}LINKAGE"), 1);
        let source = format!("{main}{}END PROGRAM SUB.\nEND PROGRAM MAIN.\n", program("SUB COMMON", P, " USING P", "MOVE 1 TO P. CALL 'SUB' USING A."));
        let files = [units_of(&source, Dialect::MicroFocus), units_of(&program("SUB", P, " USING P", "DISPLAY P."), Dialect::MicroFocus)];
        link(&files)[0].iter().filter(|f| f.text.contains("used by SUB")).count()
    };
    assert_eq!((nested(""), nested("LOCAL-STORAGE SECTION.\n01 LS PIC X.\n")), (1, 0));
    // RECURSIVE of the program around it makes it recursive for Micro Focus only (HRLHLHPDFX02), as in the lowering.
    let within_recursive = |dialect: Dialect| {
        let main = program("MAIN RECURSIVE", "01 L PIC X.", "", "CALL 'SUB' USING A.");
        let source = format!("{main}{}END PROGRAM SUB.\nEND PROGRAM MAIN.\n", program("SUB COMMON", P, " USING P", "MOVE 1 TO P. CALL 'SUB' USING A."));
        let files = [units_of(&source, dialect), units_of(&program("SUB", P, " USING P", "DISPLAY P."), dialect)];
        link(&files)[0].iter().filter(|f| f.text.contains("used by SUB")).count()
    };
    assert_eq!((within_recursive(Dialect::MicroFocus), within_recursive(Dialect::Ibm)), (0, 1));
}

/// RIF-066, 068 (RM/COBOL Language Reference 12, pp. 189, 190; HRLHLHDPF602): GIVING alone in a header names the result in every dialect: the program has no
/// parameter, and the argument is not compared with it. Behind USING, and in RM/COBOL before it, it changes nothing for the arguments.
#[test]
fn giving_alone_is_no_parameter_rm_cobol_12_pp_189_190() {
    for dialect in Dialect::ALL {
        let of = |header: &str| findings_of(dialect, "CALL 'SUB' USING G1.", P, header, "MOVE 1 TO Q.");
        let none = ["SUB has only 0 parameters, but gets 1 argument"];
        assert_eq!(of(" GIVING Q"), none, "{dialect:?}");
        assert_eq!(of(" RETURNING Q"), none, "{dialect:?}");
        let whole = |header: &str| findings_of(dialect, "MOVE 1 TO A. CALL 'SUB' USING A.", P, header, "DISPLAY P. MOVE 1 TO Q.");
        assert_eq!(whole(" USING P GIVING Q"), [] as [&str; 0], "{dialect:?}");
    }
    let before = findings_of(Dialect::Rm, "MOVE 1 TO A. CALL 'SUB' USING A.", P, " GIVING Q USING P", "DISPLAY P. MOVE 1 TO Q.");
    assert_eq!(before, [] as [&str; 0]);
}

/// [MF] The item after RETURNING of a CALL has the storage of that in the header of the called program (HRLHLHDPF602), so what
/// that program does with it decides, as for an argument by reference. Without RETURNING in its header it gives the item a value
/// (HRLHLHPDF804). GIVING in the header is RETURNING, and no parameter.
#[test]
fn what_is_done_with_the_item_after_returning_hrlhlhdpf602_hrlhlhpdf804() {
    let of = |caller: &str, using: &str, sub: &str| findings_of(Dialect::MicroFocus, caller, P, using, sub);
    let set = "MOVE 1 TO A. CALL 'SUB' RETURNING A.";
    let shown = "CALL 'SUB' RETURNING A. DISPLAY A.";
    for header in [" RETURNING P", " GIVING P"] {
        assert_eq!(of(set, header, "DISPLAY P. MOVE 2 TO P."), [] as [&str; 0], "{header}");
        assert_eq!(of(set, header, "MOVE 2 TO P."), [UNUSED], "{header}");
        assert_eq!(of(shown, header, "MOVE 2 TO P."), [] as [&str; 0], "{header}");
        assert_eq!(of(shown, header, "DISPLAY P."), ["A is used by SUB, but never given a value"], "{header}");
        assert_eq!(of(shown, header, "GOBACK."), ["A is used, but never given a value"], "{header}");
    }
    assert_eq!(of(&set.replace("RETURNING", "GIVING"), " RETURNING P", "MOVE 2 TO P."), [UNUSED]);
    assert_eq!(of(set, "", "MOVE 2 TO RETURN-CODE."), [UNUSED]);
    assert_eq!(of(shown, "", "MOVE 2 TO RETURN-CODE."), [] as [&str; 0]);
    // By a name in an item.
    assert_eq!(of("MOVE 1 TO A. CALL W RETURNING A.", " RETURNING P", "MOVE 2 TO P."), [UNUSED]);
    // Beside an argument, which keeps its place.
    assert_eq!(of("MOVE 1 TO A. MOVE 1 TO B. CALL 'SUB' USING B RETURNING A.", " USING Q RETURNING P", "DISPLAY P. MOVE 2 TO Q."), ["B is given a value, but it is never used"]);
    // The program passes its item on, as the item after RETURNING or as an argument.
    let on = |call: &str, last: &str, header: &str| {
        let files = [("MAIN", "", set), ("SUB", " RETURNING P", call), ("SUB2", header, last)].map(|(name, using, procedure)| units_of(&program(name, P, using, procedure), Dialect::MicroFocus));
        link(&files)[0].iter().map(|f| f.text.clone()).collect::<Vec<_>>()
    };
    for (call, header) in [("CALL 'SUB2' RETURNING P.", " RETURNING Q"), ("CALL 'SUB2' USING P.", " USING Q")] {
        assert_eq!(on(call, "DISPLAY Q.", header), [] as [&str; 0], "{call}");
        assert_eq!(on(call, "MOVE 2 TO Q.", header), [UNUSED], "{call}");
        // A program which is not known may read it.
        assert_eq!(on(&call.replace("SUB2", "OTHER"), "GOBACK.", ""), [] as [&str; 0], "{call}");
    }
    // Other dialects: only given a value, which is said without the other program.
    assert_eq!(findings_of(Dialect::Ibm, set, P, " RETURNING P", "DISPLAY P. MOVE 2 TO P."), [] as [&str; 0]);
    assert!(model(&program("MAIN", "", "", set), Dialect::Ibm).programs[0].issues.iter().any(|i| i.text == UNUSED));
}

/// [MF] The item after RETURNING keeps its value where the program gives its own none, on some path or at all, or only a part
/// (HRLHLHDPF602); the program can use its item by another name; and the item can be an argument as well.
#[test]
fn item_after_returning_in_part_and_by_other_names_hrlhlhdpf602() {
    let of = |caller: &str, linkage: &str, using: &str, sub: &str| findings_of(Dialect::MicroFocus, caller, linkage, using, sub);
    let set = "MOVE 1 TO A. CALL 'SUB' RETURNING A.";
    let shown = "MOVE 1 TO A. CALL 'SUB' RETURNING A. DISPLAY A.";
    let group = "01 P.\n 05 P1 PIC 9(2).\n 05 P2 PIC 9(2).";
    let over = "01 P PIC 9(4).\n01 X REDEFINES P PIC X(4).";
    for (linkage, sub) in [(P, "IF V = 1 MOVE 2 TO P."), (P, "GOBACK."), (group, "MOVE 2 TO P1.")] {
        assert_eq!(of(shown, linkage, " RETURNING P", sub), [] as [&str; 0], "{sub}");
        assert_eq!(of(set, linkage, " RETURNING P", sub), [UNUSED], "{sub}");
    }
    for (linkage, sub, expected) in [
        (over, "DISPLAY X.", &[][..]), (over, "MOVE 'AB' TO X.", &[UNUSED]), (group, "DISPLAY P1.", &[]), (P, "DISPLAY P(1:2).", &[]), (P, "MOVE '12' TO P(1:2).", &[UNUSED]),
    ] {
        assert_eq!(of(set, linkage, " RETURNING P", sub), expected, "{sub}");
    }
    let twice = "MOVE 1 TO A. CALL 'SUB' USING A RETURNING A.";
    assert_eq!(of(twice, P, " USING Q RETURNING P", "DISPLAY Q. MOVE 2 TO P."), [] as [&str; 0]);
    assert_eq!(of(twice, P, " USING Q RETURNING P", "MOVE 2 TO P."), [UNUSED]);
}

/// [MF] What no page tells is not taken as known: the call convention 1024 with RETURNING in only one of the CALL and the
/// header, where it is the first parameter (HHMXCHMIXL19; UCA018); different conventions, by which "the COBOL system may
/// become corrupt" (HRLHLHPDF804; UCA019); an ENTRY of a program whose header has RETURNING; and which of two programs of one
/// name is called.
#[test]
fn unsettled_items_after_returning_hhmxchmixl19_hrlhlhpdf804() {
    let of = |sets: [&str; 2], caller: &str, using: &str, sub: &str| {
        let files = [("MAIN", "", caller, sets[0]), ("SUB", using, sub, sets[1])]
            .map(|(name, using, procedure, set)| units_of(&format!("{set}{}", program(name, P, using, procedure)), Dialect::MicroFocus));
        link(&files)[0].iter().map(|f| f.text.clone()).collect::<Vec<_>>()
    };
    let first = "$SET DEFAULTCALLS\"1024\"\n";
    let returning = "MOVE 1 TO A. CALL 'SUB' RETURNING A.";
    let using = "MOVE 1 TO A. CALL 'SUB' USING A.";
    for (sets, caller, header, is_known) in [
        ([first, first], returning, " RETURNING P", true),
        ([first, first], returning, " USING P", false),
        ([first, first], returning, "", false),
        ([first, ""], returning, " RETURNING P", false),
        (["", first], returning, " RETURNING P", false),
        (["", first], returning, "", false),
        (["", ""], using, " USING P RETURNING Q", true),
        ([first, first], using, " USING P RETURNING Q", false),
        ([first, first], using, " USING P", true),
    ] {
        let expected: &[&str] = if is_known { &[UNUSED] } else { &[] };
        assert_eq!(of(sets, caller, header, "MOVE 2 TO P."), expected, "{sets:?} {caller}{header}");
    }
    let entry = "MOVE 2 TO P. GOBACK. ENTRY 'E2'. MOVE 3 TO RETURN-CODE. GOBACK.";
    assert_eq!(of(["", ""], "MOVE 1 TO A. CALL 'E2' RETURNING A.", " RETURNING P", entry), [] as [&str; 0]);
    assert_eq!(of(["", ""], "MOVE 1 TO A. CALL 'E2' RETURNING A.", " USING P", entry), [UNUSED]);
    let files = [("MAIN", "", returning), ("SUB", " RETURNING P", "MOVE 2 TO P."), ("SUB", "", "GOBACK.")]
        .map(|(name, using, procedure)| units_of(&program(name, P, using, procedure), Dialect::MicroFocus));
    assert_eq!(link(&files)[0].len(), 0);
}

/// A call prototype tells how a program is described, not what it does ("In a call prototype the Procedure Division is never
/// executed", HRLHLHPDF601).
#[test]
fn prototype_does_not_tell_what_is_done_hrlhlhpdf601() {
    let prototype = "PROGRAM-ID. SUB IS EXTERNAL.\nDATA DIVISION.\nLINKAGE SECTION.\n01 P PIC 9(4).\nPROCEDURE DIVISION HEADER.\nEND PROGRAM SUB.\n";
    for (header, phrase) in [("RETURNING P", "RETURNING A"), ("USING P", "USING A")] {
        let main = program("MAIN", "", "", &format!("MOVE 1 TO A. CALL 'SUB' {phrase}. STOP RUN."));
        let units = units_of(&format!("{}{main}", prototype.replace("HEADER", header)), Dialect::MicroFocus);
        let found: Vec<String> = link(&[units])[0].iter().map(|f| f.text.clone()).collect();
        assert_eq!(found, [] as [&str; 0], "{header}");
    }
}

/// An item which is passed at more than one place of a CALL is one storage for the called program: the value which it needs of one
/// parameter can be that which it gives the other. [MF] So too for the item after RETURNING, whose storage that of the header is
/// (HRLHLHDPF602).
#[test]
fn an_item_at_two_places_of_a_call_is_one_storage_hrlhlhdpf602() {
    let of = |caller: &str, using: &str, sub: &str| findings_of(Dialect::MicroFocus, caller, P, using, sub);
    let needed = "A is used by SUB, but never given a value";
    for (call, header) in [("CALL 'SUB' USING A RETURNING A.", " USING Q RETURNING P"), ("CALL 'SUB' USING A A.", " USING Q P"), ("CALL 'SUB' USING A A.", " USING P Q")] {
        // After STOP RUN it is not called again, so that no value is left from the last time.
        let shown = format!("{call} DISPLAY A. STOP RUN.");
        for sub in ["MOVE 2 TO Q. ADD 1 TO P.", "MOVE 2 TO P. DISPLAY Q.", "MOVE 2 TO P. ADD 1 TO Q. DISPLAY P."] {
            assert_eq!(of(&shown, header, sub), [] as [&str; 0], "{call}{header}: {sub}");
        }
        // Nothing gives it a value.
        assert_eq!(of(&shown, header, "DISPLAY P."), [needed], "{call}{header}");
        assert_eq!(of(&shown, header, "DISPLAY Q P."), [needed], "{call}{header}");
        // Whether the value comes before the use is not looked at.
        assert_eq!(of(&shown, header, "DISPLAY P. MOVE 2 TO Q."), [] as [&str; 0], "{call}{header}");
        // Two items are two storages.
        let two = shown.replacen("USING A", "USING B", 1);
        assert_eq!(of(&two, header, "MOVE 2 TO Q. ADD 1 TO P."), if header == " USING P Q" { vec!["B is used by SUB, but never given a value"] } else { vec![needed] }, "{two}{header}");
        // A value which is used through one parameter only.
        assert_eq!(of(&format!("MOVE 1 TO A. {call}"), header, "DISPLAY Q. MOVE 2 TO P."), [] as [&str; 0], "{call}{header}");
    }
    // In any dialect; a group and its field; a copy is a storage of its own.
    let ibm = |caller: &str, sub: &str| findings_of(Dialect::Ibm, caller, "01 P PIC X(4).\n01 Q PIC X(4).", " USING P Q", sub);
    assert_eq!(ibm("CALL 'SUB' USING A A. DISPLAY A. STOP RUN.", "MOVE '1' TO P. DISPLAY Q."), [] as [&str; 0]);
    let of_group = |sub: &str| findings_of(Dialect::Ibm, "CALL 'SUB' USING G G1. DISPLAY G1. STOP RUN.", "01 P PIC X(4).\n01 Q PIC X(2).", " USING P Q", sub);
    assert_eq!(of_group("MOVE '1' TO P. DISPLAY Q."), [] as [&str; 0]);
    assert_eq!(of_group("DISPLAY Q."), ["G1 is used by SUB, but never given a value"]);
    // The program passes both on.
    let on = |last: &str| {
        let files = [("MAIN", "", "CALL 'SUB' USING A A. DISPLAY A. STOP RUN."), ("SUB", " USING P Q", "CALL 'SUB2' USING P Q."), ("SUB2", " USING P Q", last)]
            .map(|(name, using, procedure)| units_of(&program(name, P, using, procedure), Dialect::Ibm));
        link(&files)[0].iter().map(|f| f.text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(on("MOVE 2 TO Q. ADD 1 TO P."), [] as [&str; 0]);
    assert_eq!(on("DISPLAY P."), [needed]);
}

/// [MF] A program without RETURNING in its header gives the item of the CALL a value only when it comes back, from the system area
/// (HRLHLHPDF804): what it uses of the same item through USING was not given a value by that.
#[test]
fn value_of_the_system_area_comes_after_the_program_hrlhlhpdf804() {
    let of = |caller: &str, using: &str, sub: &str| findings_of(Dialect::MicroFocus, caller, P, using, sub);
    let early = "A is used by SUB, but it is not given a value before that";
    let call = "CALL 'SUB' USING A RETURNING A. DISPLAY A. STOP RUN.";
    for sub in ["DISPLAY P. MOVE 3 TO RETURN-CODE.", "ADD 1 TO P.", "DISPLAY P."] {
        assert_eq!(of(call, " USING P", sub), [early], "{sub}");
        assert_eq!(of(&call.replace("RETURNING", "GIVING"), " USING P", sub), [early], "{sub}");
        // It has a value.
        assert_eq!(of(&format!("MOVE 1 TO A. {call}"), " USING P", sub), [] as [&str; 0], "{sub}");
    }
    // It does not need it, or gives it a value itself, by the same parameter or by another.
    assert_eq!(of(call, " USING P", "GOBACK."), [] as [&str; 0]);
    assert_eq!(of(call, " USING P", "MOVE 2 TO P. DISPLAY P."), [] as [&str; 0]);
    assert_eq!(of("CALL 'SUB' USING A A RETURNING A. DISPLAY A. STOP RUN.", " USING P Q", "MOVE 2 TO P. DISPLAY Q."), [] as [&str; 0]);
    // With RETURNING in its header the two are one storage while it runs.
    assert_eq!(of(call, " USING P RETURNING Q", "MOVE 2 TO Q. DISPLAY P."), [] as [&str; 0]);
    // A group and its field; the program passes both on.
    assert_eq!(findings_of(Dialect::MicroFocus, "CALL 'SUB' USING G RETURNING G1. DISPLAY G. STOP RUN.", "01 P PIC X(4).", " USING P", "DISPLAY P. MOVE 3 TO RETURN-CODE."), ["G is used by SUB, but it is not given a value before that"]);
    let files = [("MAIN", "", "CALL 'SUB' USING A. DISPLAY A. STOP RUN."), ("SUB", " USING P", "CALL 'SUB2' USING P RETURNING P."), ("SUB2", " USING Q", "DISPLAY Q.")]
        .map(|(name, using, procedure)| units_of(&program(name, P, using, procedure), Dialect::MicroFocus));
    assert_eq!(link(&files)[0].iter().map(|f| f.text.clone()).collect::<Vec<_>>(), ["A is used by SUB, but never given a value"]);
}

/// [MF] An item which only RETURNING of a CALL gives a value, and which nothing uses: the remark is there if the program is known and
/// only gives it one, by its item of RETURNING (HRLHLHDPF602) or by RETURN-CODE (HRLHLHPDF804), and not if it is not known or
/// reads the item.
#[test]
fn item_after_returning_which_nothing_uses_hrlhlhdpf602_hrlhlhpdf804() {
    let of = |caller: &str, using: &str, sub: &str| findings_of(Dialect::MicroFocus, caller, P, using, sub);
    let call = "CALL 'SUB' RETURNING A. STOP RUN.";
    assert_eq!(of(call, " RETURNING P", "MOVE 2 TO P."), [UNUSED]);
    assert_eq!(of(call, "", "MOVE 2 TO RETURN-CODE."), [UNUSED]);
    assert_eq!(of("CALL 'OTHER' RETURNING A. STOP RUN.", " RETURNING P", "MOVE 2 TO P."), [] as [&str; 0]);
    assert_eq!(of(call, " RETURNING P", "MOVE 2 TO P. DISPLAY P."), [] as [&str; 0]);
    // It is given no value, or needs the one which it had.
    assert_eq!(of(call, " RETURNING P", "GOBACK."), [] as [&str; 0]);
    assert_eq!(of(call, " RETURNING P", "ADD 1 TO P."), ["A is used by SUB, but never given a value"]);
    assert_eq!(of("CALL 'SUB' RETURNING A. DISPLAY A.", " RETURNING P", "MOVE 2 TO P."), [] as [&str; 0]);
    assert_eq!(of("CALL 'SUB' USING A RETURNING A. STOP RUN.", " USING Q RETURNING P", "DISPLAY Q. MOVE 2 TO P."), [] as [&str; 0]);
}

/// [MF] What is not known of the two ends of RETURNING: ADDRESS OF after it with the call convention 1024, which is the first
/// parameter though no item (HHMXCHMIXL19), an ENTRY with RETURNING, a convention which cannot be executed, and a program of
/// another dialect with RETURNING in its header (HRLHLHPDF804).
#[test]
fn unknown_ends_of_returning_hhmxchmixl19_hrlhlhpdf804() {
    let of = |main: (&str, &str), sub: (&str, &str, &str), dialect: Dialect| {
        let files = [units_of(&format!("{}{}", main.0, program("MAIN", P, "", main.1)), Dialect::MicroFocus), units_of(&format!("{}{}", sub.0, program("SUB", P, sub.1, sub.2)), dialect)];
        link(&files)[0].iter().map(|f| f.text.clone()).collect::<Vec<_>>()
    };
    let (none, mf): ([&str; 0], _) = ([], Dialect::MicroFocus);
    let first = "$SET DEFAULTCALLS\"1024\"\n";
    let address = "CALL 'SUB' RETURNING ADDRESS OF Q.";
    assert_eq!(of((first, address), (first, " USING P", "DISPLAY P."), mf), none);
    // With the standard convention SUB gets no parameter.
    assert_eq!(of(("", address), ("", " USING P", "DISPLAY P."), mf), ["SUB uses its parameter P, which is not given"]);
    let set = "MOVE 1 TO A. CALL 'SUB' RETURNING A.";
    assert_eq!(of(("", &set.replace("SUB", "E2")), ("", "", "GOBACK. ENTRY 'E2' RETURNING P. MOVE 2 TO P. GOBACK."), mf), none);
    // The convention 2 of the CALL is refused where it is executed.
    let names = |convention: &str| {
        let main = program("MAIN", P, "", "MOVE 1 TO A. CALL OTHER-WAY 'SUB' RETURNING A.")
            .replace("DATA DIVISION.", &format!("ENVIRONMENT DIVISION.\nCONFIGURATION SECTION.\nSPECIAL-NAMES.\n    CALL-CONVENTION {convention} IS OTHER-WAY.\nDATA DIVISION."));
        let files = [units_of(&main, mf), units_of(&program("SUB", P, " RETURNING P", "MOVE 2 TO P."), mf)];
        link(&files)[0].iter().map(|f| f.text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(names("2"), none);
    assert_eq!(names("0"), [UNUSED]);
    assert_eq!(of(("", set), ("", " RETURNING P", "MOVE 2 TO P."), mf), [UNUSED]);
    assert_eq!(of(("", set), ("", " RETURNING P", "MOVE 2 TO P."), Dialect::Ibm), none);
    assert_eq!(of(("", set), ("", "", "MOVE 2 TO RETURN-CODE."), Dialect::Ibm), [UNUSED]);
    // Between two programs of that dialect the arguments are compared as before.
    let both = [("MAIN", "", "CALL 'SUB'."), ("SUB", " USING P RETURNING Q", "DISPLAY P. MOVE 1 TO Q.")].map(|(n, u, s)| units_of(&program(n, P, u, s), Dialect::Ibm));
    assert_eq!(link(&both)[0].iter().map(|f| f.text.as_str()).collect::<Vec<_>>(), ["SUB uses its parameter P, which is not given"]);
}

/// [MF] The routines of the library which are executed: what each does with its arguments (HRCLRHCALL53, HRCLRHCALL52,
/// HRCLRHCALL0E, HRCLRHCALL3F, HRCLRHCALL74, HRCLRHCALL75) and with the item after RETURNING (HRCLRHCALL18).
#[test]
fn arguments_of_library_routines_which_are_executed() {
    let of = |call: &str, a: usize| {
        let m = model(&program("MAIN", P, "", call), Dialect::MicroFocus);
        calls::of_executed_routine(&m, 0, (0, a)).map(|d| (d.reads, d.writes))
    };
    let (read, written, changed) = (Some((true, false)), Some((false, true)), Some((true, true)));
    for name in ["CBL_TOUPPER", "CBL_TOLOWER", "cbl_toupper"] {
        let call = format!("CALL '{name}' USING W BY VALUE 8 RETURNING A.");
        assert_eq!([of(&call, 0), of(&call, 1), of(&call, calls::RETURNED)], [changed, read, written], "{name}");
    }
    for name in ["CBL_AND", "CBL_OR", "CBL_XOR", "CBL_EQ", "CBL_IMP"] {
        let call = format!("CALL '{name}' USING A W BY VALUE 4.");
        assert_eq!([of(&call, 0), of(&call, 1), of(&call, 2)], [read, changed, read], "{name}");
    }
    assert_eq!(of("CALL 'CBL_NOT' USING W BY VALUE 8.", 0), changed);
    assert_eq!([of("CALL X'F4' USING A W.", 0), of("CALL X'F4' USING A W.", 1)], [written, read]);
    assert_eq!([of("CALL X'F5' USING A W.", 0), of("CALL X'F5' USING A W.", 1)], [read, written]);
    // MLM-136: with 128 for flags CBL_READ_FILE gives the size of the file in file-offset, does not look at byte-count and leaves the buffer
    // (HRCLRHCALL3K). What flags in an item have is not known.
    let reading = |flags: &str| [1, 2, 4].map(|a| of(&format!("CALL 'CBL_READ_FILE' USING W W A {flags} W."), a));
    assert_eq!(reading("X'80'"), [written, Some((false, false)), Some((false, false))]);
    assert_eq!(reading("X'00'"), [read, read, written]);
    assert_eq!(reading("A"), [changed, read, written]);
    // A numeric literal is passed in 4 bytes of COMP-X (HRLHLHPDF804), so the flags of 128 and H'80' are x'00': an ordinary read.
    for literal in ["128", "H'80'", "0"] {
        assert_eq!(reading(literal), [read, read, written], "{literal}");
    }
    assert_eq!(reading("X'8000'"), reading("X'80'"));
    // MLB-042 and MLM-136: with the literal X"80" the buffer is neither read nor written, in each form of it, BY CONTENT too and
    // with the name of the routine in an item (HRCLRHCALL3K); calls::passed gives the same.
    let reading = |call: &str| {
        let m = model_with(&byte_stream(call), Options::of(Dialect::MicroFocus));
        [1, 2, 3, 4].map(|a| calls::of_executed_routine(&m, 0, (0, a)).map(|d| (d.reads, d.writes)))
    };
    let nothing = Some((false, false));
    let size = [written, nothing, read, nothing];
    for call in [
        "CALL 'CBL_READ_FILE' USING H OFF CNT X'80' BUF.",
        "CALL 'CBL_READ_FILE' USING H OFF CNT X\"80\" BUF.",
        "CALL 'CBL_READ_FILE' USING H OFF CNT X'8000' BUF.",
        "CALL 'CBL_READ_FILE' USING H OFF CNT BY CONTENT X'80' BY REFERENCE BUF.",
        "CALL NAME USING H OFF CNT X'80' BUF.",
    ] {
        assert_eq!(reading(call), size, "{call}");
    }
    // Numeric literals are passed in 4 bytes, so their first byte is x"00"; a literal in UTF-8 has no first byte which is known,
    // and neither has an item or a level-78 constant: the buffer is written.
    for flags in ["X'00'", "128", "H'80'", "0"] {
        assert_eq!(reading(&format!("CALL 'CBL_READ_FILE' USING H OFF CNT {flags} BUF."))[3], written, "{flags}");
    }
    for flags in ["'é'", "FL", "K"] {
        let [off, _, _, buffer] = reading(&format!("CALL 'CBL_READ_FILE' USING H OFF CNT {flags} BUF."));
        assert_eq!((off, buffer), (changed, written), "{flags}");
    }
    let passed = |flags: &str| {
        let m = model_with(&byte_stream(&format!("CALL 'CBL_READ_FILE' USING H OFF CNT {flags} BUF.")), Options::of(Dialect::MicroFocus));
        let done = calls::passed(&m, &Default::default());
        [1, 4].map(|a| done[0][0].arguments[a].as_ref().map(|d| (d.reads, d.writes)))
    };
    assert_eq!(passed("X'80'"), [written, nothing]);
    assert_eq!(passed("X'00'")[1], written);
    // A program of the name, a CALL which is refused, and GnuCOBOL.
    let own = byte_stream("CALL 'CBL_READ_FILE' USING H OFF CNT X'80' BUF.")
        + "END PROGRAM MAIN.\n"
        + &program("CBL_READ_FILE", P, " USING P", "GOBACK.")
        + "END PROGRAM CBL_READ_FILE.\n";
    assert_eq!(calls::of_executed_routine(&model(&own, Dialect::MicroFocus), 0, (0, 4)), None);
    assert_eq!(reading("CALL 'CBL_READ_FILE' USING H OFF CNT X'80'."), [None; 4]);
    let gnu = model(&byte_stream("CALL 'CBL_READ_FILE' USING H OFF CNT X'80' BUF."), Dialect::GnuCobol);
    assert_eq!(calls::of_executed_routine(&gnu, 0, (0, 4)), None);
    // Another routine, one which is refused, and a program of the user with the name (HRLHLHPDF804).
    assert_eq!(of("CALL 'PC_PRINT_FILE' USING W.", 0), None);
    assert_eq!(of("CALL 'CBL_TOUPPER' USING W.", 0), None);
    let own = program("MAIN", P, "", "CALL 'CBL_TOUPPER' USING W BY VALUE 8.") + "END PROGRAM MAIN.\n" + &program("CBL_TOUPPER", P, " USING P", "GOBACK.") + "END PROGRAM CBL_TOUPPER.\n";
    assert_eq!(calls::of_executed_routine(&model(&own, Dialect::MicroFocus), 0, (0, 0)), None);
    // GnuCOBOL has its own rules.
    assert_eq!(calls::of_executed_routine(&model(&program("MAIN", P, "", "CALL 'CBL_TOUPPER' USING W BY VALUE 8."), Dialect::GnuCobol), 0, (0, 0)), None);
}

/// A program MAIN with the items of a CALL of CBL_READ_FILE.
fn byte_stream(procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n\
         01 H PIC X(4) COMP-5 VALUE 0.\n01 OFF PIC X(8) COMP-X VALUE 0.\n01 CNT PIC X(4) COMP-X VALUE 5.\n\
         01 BUF PIC X(5) VALUE 'HELLO'.\n01 NAME PIC X(13) VALUE 'CBL_READ_FILE'.\n01 FL PIC X COMP-X VALUE 0.\n\
         78 K VALUE X'80'.\nPROCEDURE DIVISION.\n{procedure}\n"
    )
}

/// [MF] What check tells of such a CALL before it is refused: the number of the parameters, OMITTED (HRLHLHPDF804), the way
/// they are passed, the length (HRCLRHCALL53), items which are too short (HRCLRHCALL74), and a result which is lost.
#[test]
fn wrong_calls_of_library_routines_which_are_executed() {
    let of = |call: &str| findings_of(Dialect::MicroFocus, call, P, " USING P", "DISPLAY P.");
    let one = |call: &str, expected: &str| assert_eq!(of(call), [expected], "{call}");
    let page = "CALL \"CBL_TOUPPER\"";
    one("CALL 'CBL_TOUPPER' USING W.", &format!("!{page} with 1 of the 2 parameters of its page: string, BY VALUE length (HRCLRHCALL53); it is refused"));
    one("CALL 'CBL_TOUPPER' USING W BY VALUE 1 BY VALUE 1.", &format!("!{page} with 3 of the 2 parameters of its page: string, BY VALUE length (HRCLRHCALL53); it is refused"));
    one("CALL 'CBL_TOUPPER' USING OMITTED BY VALUE 1.", &format!("!{page} with OMITTED for string, which its page does not make optional (HRCLRHCALL53); it is refused"));
    one("CALL 'CBL_TOUPPER' USING W V.", &format!("!{page} with length BY REFERENCE, which its page has BY VALUE (HRCLRHCALL53); it is refused"));
    one("CALL 'CBL_TOUPPER' USING W BY VALUE V.", &format!("!{page} with length in an item which is no binary integer of 4 bytes, or of 8 in a program for 64 bits: it is X(4) COMP-5 or X(8) COMP-5 (HRCLRHCALL53); it is refused"));
    // Items which are taken as text: G1 is X(2), G a group of 4 bytes, W(1:4) a part.
    for text in ["G1", "G", "W(1:4)", "'abcd'"] {
        one(&format!("CALL 'CBL_TOUPPER' USING W BY VALUE {text}."), &format!("!{page} with length in an item which is no binary integer of 4 bytes, or of 8 in a program for 64 bits: it is X(4) COMP-5 or X(8) COMP-5 (HRCLRHCALL53); it is refused"));
    }
    // X(n) COMP-5 by its size.
    let of_size = |n: u32| {
        let main = program("MAIN", P, "", "CALL 'CBL_TOUPPER' USING W BY VALUE N.").replace("LINKAGE SECTION.", &format!("01 N PIC X({n}) COMP-5 VALUE 1.\nLINKAGE SECTION."));
        link(&[units_of(&main, Dialect::MicroFocus)])[0].len()
    };
    assert_eq!((of_size(4), of_size(2)), (0, 1));
    // RETURNING of what is no number (HRCLRHCALL18), and a text routine with CHARSET"EBCDIC" (HRCLRHCALL13).
    for text in ["G1", "G", "W(1:4)"] {
        one(&format!("CALL 'CBL_TOUPPER' USING W BY VALUE 8 RETURNING {text}."), &format!("!{text} after RETURNING of {page}, which is no fixed-point number: the status is one (HRCLRHCALL18); it is refused"));
    }
    let ebcdic = |name: &str| {
        let main = format!("$SET CHARSET\"EBCDIC\"\n{}", program("MAIN", P, "", &format!("CALL '{name}' USING W BY VALUE 8.")));
        link(&[units_of(&main, Dialect::MicroFocus)])[0].iter().map(|f| f.text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(ebcdic("CBL_TOUPPER"), [format!("{page} with CHARSET\"EBCDIC\", with which this routine is not supported (HRCLRHCALL13); it is refused")]);
    assert_eq!(ebcdic("CBL_NOT"), [] as [&str; 0]);
    one("CALL X'F4' USING V 'abc'.", "!CALL X\"F4\" with an item for array which is shorter than its 8 bytes (HRCLRHCALL74); it is refused");
    one("CALL 'CBL_TOUPPER' USING BY CONTENT W BY VALUE 8.", &format!("{page} changes only a copy of W, which is passed for string: what it gives is lost"));
    // LENGTH OF, also with SIZE, is a length (HRCLRHCALL0E, HRCLRHCALL2C).
    for right in ["BY VALUE 8", "BY VALUE LENGTH OF W", "BY VALUE LENGTH OF W SIZE 4"] {
        assert_eq!(of(&format!("CALL 'CBL_TOUPPER' USING W {right}.")), [] as [&str; 0], "{right}");
    }
    // MLB-083: CBL_READ_FILE gives back its file-offset with the literal X"80" for flags and its buffer with others, so that
    // the copy which BY CONTENT passes loses what it gives (HRCLRHCALL3K).
    let lost = |using: &str| {
        let main = byte_stream(&format!("CALL 'CBL_READ_FILE' USING {using}."));
        link(&[units_of(&main, Dialect::MicroFocus)])[0].iter().map(|f| f.text.clone()).collect::<Vec<_>>()
    };
    let copy = |item: &str, parameter: &str| vec![format!("CALL \"CBL_READ_FILE\" changes only a copy of {item}, which is passed for {parameter}: what it gives is lost")];
    for flags in ["X'80'", "X\"80\"", "X'8000'"] {
        assert_eq!(lost(&format!("H OFF CNT {flags} BY CONTENT BUF")), [""; 0], "{flags}");
        assert_eq!(lost(&format!("H BY CONTENT OFF BY REFERENCE CNT {flags} BUF")), copy("OFF", "file-offset"), "{flags}");
    }
    for flags in ["X'00'", "128", "H'80'", "0", "FL", "K"] {
        assert_eq!(lost(&format!("H OFF CNT {flags} BY CONTENT BUF")), copy("BUF", "buffer"), "{flags}");
        assert_eq!(lost(&format!("H BY CONTENT OFF BY REFERENCE CNT {flags} BUF")), [""; 0], "{flags}");
    }
    assert_eq!(lost("BY CONTENT H BY REFERENCE OFF CNT X'80' BUF"), [""; 0]);
    // A program of the name takes the place of the routine.
    let files = [units_of(&program("MAIN", P, "", "CALL 'CBL_TOUPPER' USING V."), Dialect::MicroFocus), units_of(&program("CBL_TOUPPER", P, " USING P", "DISPLAY P."), Dialect::MicroFocus)];
    assert_eq!(link(&files)[0].iter().map(|f| f.text.as_str()).collect::<Vec<_>>(), [] as [&str; 0]);
}

/// The translator of CICS gives a program without USING the parameters DFHEIBLK and DFHCOMMAREA, which its source does not show
/// (CICS TS 5.3 Application Programming Guide, SC34-7401-00, pp. 34, 89): what it does with the arguments is not known, so they
/// may be read and written. A program without CICS commands has no parameters.
#[test]
fn a_program_with_cics_has_unknown_parameters_sc34_7401() {
    let of = |caller: &str, sub: &str| findings(caller, P, "", sub);
    let cics = "EXEC CICS ASKTIME END-EXEC. GOBACK.";
    assert_eq!(of("MOVE 1 TO A. CALL 'SUB' USING A.", cics), [""; 0]);
    assert_eq!(of("CALL 'SUB' USING A. DISPLAY A.", cics), [""; 0]);
    let without = of("MOVE 1 TO A. CALL 'SUB' USING A.", "GOBACK.");
    assert!(without.iter().any(|t| t.contains("SUB has only 0 parameters, but gets 1 argument")), "{without:?}");
    // With USING the source shows them.
    let with_using = findings("MOVE 1 TO A. CALL 'SUB' USING A B.", P, " USING P", cics);
    assert!(with_using.iter().any(|t| t.contains("SUB has only 1 parameter, but gets 2 arguments")), "{with_using:?}");
}

/// IDX-009 (HRLHLHCLANU008): each name of a CALL has the entry which it goes to in the file, in the order of the names, and none if there is none.
#[test]
fn names_of_a_call_with_what_each_finds_hrlhlhclanu008() {
    let inner = program("INNER", "", "", "GOBACK.");
    let outer = program("OUTER", "", "", "MOVE 'INNER' TO W. MOVE 'SEPA' TO W. CALL W. GOBACK.");
    let source = format!("{outer}{inner}END PROGRAM INNER.\nEND PROGRAM OUTER.\n{}END PROGRAM SEPA.\n", program("SEPA", "", "", "GOBACK."));
    let m = model_with(&source, Options::of(Dialect::MicroFocus));
    let call = &calls::within(&m)[0][0];
    let mut found: Vec<_> = call.names.iter().zip(&call.found).map(|(n, f)| (n.as_str(), f.map(|(p, _)| m.programs[p].name.as_str()))).collect();
    assert_eq!(call.found.iter().flatten().copied().collect::<Vec<_>>(), call.to);
    found.sort();
    assert_eq!(found, [("INNER", Some("INNER")), ("SEPA", Some("SEPA")), ("SUB", None)]);
}

/// A space at the end of the literal in PROGRAM-ID: the run finds the program by the name without it, and so do the checks and the graph.
#[test]
fn a_program_whose_name_has_a_space_at_its_end() {
    let inner = program("\"Inner \"", "", "", "GOBACK.");
    let source = format!("{}{inner}END PROGRAM \"Inner \".\nEND PROGRAM OUTER.\n", program("OUTER", "", "", "CALL 'INNER' USING A. GOBACK."));
    let m = model_with(&source, Options::of(Dialect::MicroFocus));
    assert_eq!(calls::entry_name(&m.programs[1]), "INNER");
    assert_eq!(calls::within(&m)[0][0].to.iter().map(|t| t.0).collect::<Vec<_>>(), [1]);
    let units = [summarize(&m)];
    let found: Vec<String> = calls::link(&units).remove(0).into_iter().map(|f| f.text).collect();
    assert!(found.iter().any(|t| t.contains("0 parameters, but gets 1 argument")), "{found:?}");
}

/// CALLS-1430 (HRCDRHCDIR1R, HRLHLHCLANU005): with CASE two programs whose names differ only in their letters are two for the data flow too: what is passed
/// to a CALL of one is what that one does with it, from another file ([`calls::passed`], the editor and the graph) and in the same file
/// ([`calls::within`]). With NOCASE it is not known which of them it is.
#[test]
fn data_flow_of_a_call_by_its_letters_hrcdrhcdir1r_hrlhlhclanu005() {
    let of = |directive: &str, name: &str| {
        let options = || {
            let directives = std::sync::Arc::new(Directives { outside: vec![directive.into()], ..Default::default() });
            Options { directives, ..Options::of(Dialect::MicroFocus) }
        };
        let main = program("'MAIN'", "01 L PIC X.", "", &format!("CALL '{name}' USING A."));
        let (small, capitals) = (program("'sub'", P, " USING P", "DISPLAY P."), program("'SUB'", P, " USING P", "MOVE 1 TO P."));
        let units = |source: &str| summarize(&model_with(source, options())).iter().map(|u| u.at(&|_| ())).collect::<Vec<_>>();
        let m = model_with(&main, options());
        let settled = calls::link_all(&[units(&main), units(&small), units(&capitals)]).1;
        let done = calls::passed(&m, &settled)[0][0].arguments[0];
        let one = model_with(&format!("{main}END PROGRAM 'MAIN'.\n{small}END PROGRAM 'sub'.\n{capitals}END PROGRAM 'SUB'.\n"), options());
        let to: Vec<usize> = calls::within(&one)[0][0].to.iter().map(|t| t.0).collect();
        (done.map(|d| (d.reads, d.writes)), to)
    };
    assert_eq!(of("CASE", "sub"), (Some((true, false)), vec![1]));
    assert_eq!(of("CASE", "SUB"), (Some((false, true)), vec![2]));
    assert_eq!(of("CASE", "Sub"), (None, vec![]));
    assert_eq!(of("NOCASE", "sub"), (None, vec![]));
    // The default CASE on UNIX from level 16 and with MF alone (HRCDRHCDIR1R; GRF-146): PROGRAM-ID sub unquoted, CALL "sub" and "SUB",
    // and an item with "sub" and "SUB".
    let default = || {
        let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
        rules.platform = Some(cobaltite_rules::Platform::Unix);
        Options { rules: std::sync::Arc::new(rules), ..Options::of(Dialect::MicroFocus) }
    };
    let at = |name: &str| {
        let main = program("'MAIN'", "01 L PIC X.", "", &format!("CALL '{name}' USING A."));
        let small = program("sub", P, " USING P", "DISPLAY P.");
        let units = |source: &str| summarize(&model_with(source, default())).iter().map(|u| u.at(&|_| ())).collect::<Vec<_>>();
        let m = model_with(&main, default());
        let settled = calls::link_all(&[units(&main), units(&small)]).1;
        let done = calls::passed(&m, &settled)[0][0].arguments[0];
        let one = model_with(&format!("{main}END PROGRAM 'MAIN'.\n{small}END PROGRAM sub.\n"), default());
        let to: Vec<usize> = calls::within(&one)[0][0].to.iter().map(|t| t.0).collect();
        (done.map(|d| (d.reads, d.writes)), to)
    };
    assert_eq!(at("sub"), (Some((true, false)), vec![1]));
    assert_eq!(at("SUB"), (None, vec![]));
    let item = |value: &str| {
        let main = program("'MAIN'", "01 L PIC X.", "", &format!("MOVE '{value}' TO W. CALL W USING A.")).replace("VALUE 'SUB'", "VALUE SPACES");
        let small = program("sub", P, " USING P", "DISPLAY P.");
        let units = |source: &str| summarize(&model_with(source, default())).iter().map(|u| u.at(&|_| ())).collect::<Vec<_>>();
        let m = model_with(&main, default());
        let settled = calls::link_all(&[units(&main), units(&small)]).1;
        let done = calls::passed(&m, &settled)[0][0].arguments[0];
        done.map(|d| (d.reads, d.writes))
    };
    assert_eq!(item("sub"), Some((true, false)));
    assert_eq!(item("SUB"), None);
}

/// RIF-095 (Enterprise COBOL 6.4 Language Reference SC27-8713-03, p. 263; design/returning-item-flow.md, B1): the item after
/// RETURNING or GIVING of a header is a record of level 01 or 77 of the LINKAGE SECTION; an item of WORKING-STORAGE is elsewhere.
#[test]
fn result_in_working_storage_is_elsewhere_sc27_8713_03_p_263() {
    for dialect in [Dialect::MicroFocus, Dialect::Ibm, Dialect::Rm] {
        let elsewhere = units_of(&program("SUB", P, " RETURNING A", "MOVE 1 TO A. GOBACK."), dialect);
        assert!(elsewhere[0].entries.iter().any(|e| e.returns_elsewhere), "{dialect:?}");
        let linkage = units_of(&program("SUB", P, " RETURNING Q", "MOVE 1 TO Q. GOBACK."), dialect);
        assert!(linkage[0].entries.iter().all(|e| !e.returns_elsewhere), "{dialect:?}");
    }
}

/// CALLS-1642, 1644, 1645 (HRCDRHCDIR1R, HRLHLHPDF804, HRCLRHCALL1B): the same for a name in an item. With two spellings what each program does counts,
/// and where one of them finds none it is not known; a routine of the library is one in either spelling.
#[test]
fn data_flow_of_a_call_by_an_item_hrcdrhcdir1r_hrlhlhpdf804_hrclrhcall1b() {
    let options = || {
        let directives = std::sync::Arc::new(Directives { outside: vec!["CASE".into()], ..Default::default() });
        Options { directives, ..Options::of(Dialect::MicroFocus) }
    };
    let units = |source: &str| summarize(&model_with(source, options())).iter().map(|u| u.at(&|_| ())).collect::<Vec<_>>();
    let small = || program("'sub'", P, " USING P", "DISPLAY P.");
    let capitals = || program("'SUB'", P, " USING P", "MOVE 1 TO P.");
    let of = |statements: &str, others: &[String]| {
        let main = program("'MAIN'", "01 L PIC X.", "", &format!("{statements} CALL W USING A.")).replace("VALUE 'SUB'", "VALUE SPACES");
        let m = model_with(&main, options());
        let files: Vec<_> = std::iter::once(&main).chain(others).map(|s| units(s)).collect();
        let done = calls::passed(&m, &calls::link_all(&files).1)[0][0].arguments[0];
        done.map(|d| (d.reads, d.writes))
    };
    // W has a VALUE of spaces, which names nothing.
    let both = [small(), capitals()];
    assert_eq!(of("MOVE 'sub' TO W.", &both), Some((true, false)));
    assert_eq!(of("MOVE 'SUB' TO W.", &both), Some((false, true)));
    assert_eq!(of("MOVE 'sub' TO W. MOVE 'SUB' TO W.", &both), Some((true, true)));
    assert_eq!(of("MOVE 'SUB' TO W.", &[small()]), None);
    assert_eq!(of("MOVE 'sub' TO W. MOVE 'SUB' TO W.", &[small()]), None);
    // In one file, where the CALL can go: both programs, and nowhere else.
    let one = |statements: &str| {
        let main = program("'MAIN'", "01 L PIC X.", "", &format!("{statements} CALL W USING A.")).replace("VALUE 'SUB'", "VALUE 'sub'");
        let m = model_with(&format!("{main}END PROGRAM 'MAIN'.\n{}END PROGRAM 'sub'.\n{}END PROGRAM 'SUB'.\n", small(), capitals()), options());
        let local = calls::within(&m)[0][0].clone();
        (local.to.iter().map(|t| t.0).collect::<Vec<_>>(), local.elsewhere)
    };
    assert_eq!(one(""), (vec![1], false));
    let (mut to, elsewhere) = one("MOVE 'SUB' TO W.");
    to.sort();
    assert_eq!((to, elsewhere), (vec![1, 2], false));
    assert_eq!(one("MOVE 'Sub' TO W."), (vec![1], true));
    // The routine: by a constant in either spelling as by a literal.
    let routine = |name: &str, data: &str| {
        let source = program("'MAIN'", "01 L PIC X.", "", &format!("CALL {name} USING V BY VALUE 1 BY VALUE 0.")).replacen("01 V PIC 9(4) VALUE 1.", &format!("01 V POINTER.\n{data}"), 1);
        let m = model_with(&source, options());
        let done = calls::passed(&m, &calls::link_all(&[units(&source)]).1)[0][0].arguments[0];
        done.map(|d| (d.reads, d.writes))
    };
    let of_literal = routine("'CBL_ALLOC_MEM'", "");
    assert!(of_literal.is_some());
    for name in ["CBL_ALLOC_MEM", "cbl_alloc_mem"] {
        assert_eq!(routine(&format!("'{name}'"), ""), of_literal, "{name}");
        assert_eq!(routine("K", &format!("78 K VALUE '{name}'.")), of_literal, "{name} in a constant");
    }
}

/// CALLS-1661 (prcall and cycomp of Server Express 2.0; HRLHLHPDF804): what a program called by the name of its file does with an argument is known with both files,
/// and to the data flow of the caller alone. Its own name counts before the name of a file.
#[test]
fn data_flow_of_a_call_by_its_file_prcall() {
    let of = |name: &str, others: &[(&str, &str, &str)]| {
        let main = model(&program("MAIN", "01 L PIC X.", "", &format!("CALL '{name}' USING A.")), Dialect::MicroFocus);
        let units = |m: &Model| summarize(m).iter().map(|u| u.at(&|_| ())).collect::<Vec<_>>();
        let mut files = vec![units(&main)];
        for (file, own, does) in others {
            let mut m = model(&program(own, P, " USING P", does), Dialect::MicroFocus);
            m.programs[0].file_name = Some(file.to_string());
            files.push(units(&m));
        }
        let done = calls::passed(&main, &calls::link_all(&files).1)[0][0].arguments[0];
        done.map(|d| (d.reads, d.writes))
    };
    let (sets, reads) = ("MOVE 1 TO P.", "DISPLAY P.");
    assert_eq!(of("FOO", &[("FOO", "BAR", sets)]), Some((false, true)));
    assert_eq!(of("BAR", &[("FOO", "BAR", sets)]), Some((false, true)));
    // A file whose basename is the PROGRAM-ID is there under one name, not two.
    assert_eq!(of("FOO", &[("FOO", "FOO", sets)]), Some((false, true)));
    assert_eq!(of("FOO", &[("foo", "FOO", sets)]), Some((false, true)));
    assert_eq!(of("FOO", &[("FOO", "BAR", sets), ("OTHER", "FOO", reads)]), Some((true, false)));
    // Two files with the name, and letters which are not those of the file.
    assert_eq!(of("FOO", &[("FOO", "BAR", sets), ("FOO", "ZED", sets)]), None);
    assert_eq!(of("FOO", &[("foo", "BAR", sets)]), None);
    // GRF-157: of two programs with one PROGRAM-ID the one in the file of that name, also where the program calls both; without such a file it is not known.
    assert_eq!(of("FOO", &[("FOO", "FOO", sets), ("NEW", "FOO", reads)]), Some((false, true)));
    assert_eq!(of("FOO", &[("NEW", "FOO", reads), ("FOO", "FOO", sets)]), Some((false, true)));
    assert_eq!(of("NEW", &[("NEW", "FOO", reads), ("FOO", "FOO", sets)]), Some((true, false)));
    assert_eq!(of("FOO' USING A CALL 'NEW", &[("NEW", "FOO", reads), ("FOO", "FOO", sets)]), Some((false, true)));
    assert_eq!(of("FOO", &[("Y", "FOO", sets), ("NEW", "FOO", sets)]), None);
    // The settled units of a file named as its program hold it once, so Linker::find finds it (CALLS-1661).
    let units = |m: &Model| summarize(m).iter().map(|u| u.at(&|_| ())).collect::<Vec<_>>();
    let main = model(&program("MAIN", "01 L PIC X.", "", "CALL 'FOO' USING A."), Dialect::MicroFocus);
    let mut other = model(&program("FOO", P, " USING P", sets), Dialect::MicroFocus);
    other.programs[0].file_name = Some("FOO".to_string());
    let (_, settled) = calls::link_all(&[units(&main), units(&other)]);
    assert_eq!(settled.get(&(false, "FOO".to_string())).map(Vec::len), Some(1));
}
