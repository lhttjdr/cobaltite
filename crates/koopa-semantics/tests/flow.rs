//! What can be reached through PERFORM, GO TO and the like.

use koopa_parser::{CobolParser, ParserConfig, SourceFormat};
use koopa_semantics::*;

fn analyzed(procedure: &str) -> Model {
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nFILE SECTION.\nSD S.\n01 R PIC X.\n\
         WORKING-STORAGE SECTION.\n01 N PIC 9.\n01 TB.\n  05 E PIC 9 OCCURS 5 INDEXED BY I.\n\
         PROCEDURE DIVISION.\n{procedure}\n"
    );
    let config = ParserConfig { format: SourceFormat::FREE, ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(&source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    analyze(&results.tree.unwrap(), Options::default())
}

/// What is never executed: the names of procedures, and the text of statements.
#[track_caller]
fn check(procedure: &str, expected: &[&str]) {
    let m = analyzed(procedure);
    let p = &m.programs[0];
    assert!(p.flow.complete, "{procedure}");
    let found: Vec<String> = p
        .issues
        .iter()
        .inspect(|i| assert_eq!(i.certainty, Certainty::Remark, "{}", i.text))
        .filter(|i| i.text.ends_with("never executed"))
        .map(|i| text_of(&i.node))
        .collect();
    assert_eq!(found, expected, "{procedure}");
}

#[test]
fn falling_through() {
    check("A. MOVE 1 TO N.\nB. MOVE 2 TO N.", &[]);
    check("A. MOVE 1 TO N. STOP RUN.\nB. MOVE 2 TO N.", &["B"]);
    check("A. MOVE 1 TO N. GOBACK.\nB. MOVE 2 TO N.", &["B"]);
    check("A. STOP 'WAIT'.\nB. MOVE 2 TO N.", &[]);
    // It does nothing in a main program.
    check("A. EXIT PROGRAM.\nB. MOVE 2 TO N.", &[]);
}

#[test]
fn performing() {
    check("A. PERFORM C. STOP RUN.\nB. MOVE 1 TO N.\nC. MOVE 2 TO N.\nD. MOVE 3 TO N.", &["B", "D"]);
    check("A. PERFORM B THRU C. STOP RUN.\nB. MOVE 1 TO N.\nC. MOVE 2 TO N.\nD. MOVE 3 TO N.", &["D"]);
    // It does not come back.
    check("A. PERFORM B. MOVE 1 TO N. STOP RUN.\nB. STOP RUN.", &["MOVE 1 TO N"]);
    // It may not be performed at all.
    check("A. PERFORM B UNTIL N = 1. MOVE 1 TO N. STOP RUN.\nB. STOP RUN.", &[]);
    check("A. PERFORM B WITH TEST AFTER UNTIL N = 1. MOVE 1 TO N. STOP RUN.\nB. STOP RUN.", &["MOVE 1 TO N"]);
    // Performed, and then reached from above as well.
    check("A. PERFORM B.\nB. MOVE 1 TO N.\nC. MOVE 2 TO N.", &[]);
    // Itself.
    check("A. PERFORM A. MOVE 1 TO N.", &["MOVE 1 TO N"]);
}

#[test]
fn going_out_of_a_range() {
    check("A. PERFORM B. STOP RUN.\nB. GO TO D.\nC. MOVE 1 TO N.\nD. MOVE 2 TO N.\nE. MOVE 3 TO N.", &["C"]);
    // B goes to the end of the range which performs it.
    check(
        "M. PERFORM A THRU A-EXIT. MOVE 1 TO N. STOP RUN.\nA. PERFORM B. STOP RUN.\nA-EXIT. EXIT.\nB. GO TO A-EXIT.",
        &[],
    );
    check("M. PERFORM A THRU X. STOP RUN.\nA. GO TO X.\nB. MOVE 1 TO N.\nX. EXIT.", &["B"]);
}

#[test]
fn sections() {
    check(
        "M SECTION.\nM1. PERFORM S. STOP RUN.\nS SECTION.\nS1. MOVE 1 TO N.\nS2. MOVE 2 TO N.\nT SECTION.\nT1. MOVE 1 TO N.\nT2. MOVE 1 TO N.",
        &["T"],
    );
    check("M SECTION.\nM1. PERFORM S. STOP RUN.\nS SECTION.\nS1. EXIT SECTION.\nS2. MOVE 2 TO N.", &["S2"]);
    check("M SECTION.\nM1. PERFORM S2. STOP RUN.\nS SECTION.\nS1. MOVE 1 TO N.\nS2. MOVE 2 TO N.", &["S1"]);
}

#[test]
fn branches() {
    check("A. IF N = 1 GO TO B ELSE STOP RUN. MOVE 1 TO N.\nB. MOVE 2 TO N.", &["MOVE 1 TO N"]);
    check("A. IF N = 1 GO TO B. MOVE 1 TO N.\nB. MOVE 2 TO N.", &[]);
    check("A. EVALUATE N WHEN 1 WHEN 2 GO TO B WHEN OTHER STOP RUN END-EVALUATE MOVE 1 TO N.\nB. EXIT.", &["MOVE 1 TO N"]);
    check("A. EVALUATE N WHEN 1 GO TO B END-EVALUATE MOVE 1 TO N.\nB. EXIT.", &[]);
    check("A. GO TO B C DEPENDING ON N. STOP RUN.\nB. MOVE 1 TO N.\nC. MOVE 2 TO N.", &[]);
    check("A. SEARCH E AT END GO TO B WHEN E (I) = 1 NEXT SENTENCE END-SEARCH MOVE 1 TO N. MOVE 2 TO N.\nB. EXIT.", &["MOVE 1 TO N"]);
    check("A. IF N = 1 NEXT SENTENCE ELSE STOP RUN END-IF MOVE 1 TO N. MOVE 2 TO N.", &["MOVE 1 TO N"]);
    check("A. ADD 1 TO N ON SIZE ERROR GO TO B END-ADD. STOP RUN.\nB. MOVE 1 TO N.", &[]);
}

#[test]
fn inline_loops() {
    check("A. PERFORM UNTIL EXIT MOVE 1 TO N END-PERFORM. MOVE 2 TO N.", &["MOVE 2 TO N"]);
    check("A. PERFORM UNTIL EXIT EXIT PERFORM END-PERFORM. MOVE 2 TO N.", &[]);
    check("A. PERFORM UNTIL N = 1 EXIT PERFORM CYCLE MOVE 1 TO N END-PERFORM. MOVE 2 TO N.", &["MOVE 1 TO N"]);
    check("A. PERFORM WITH TEST AFTER UNTIL N = 1 STOP RUN END-PERFORM. MOVE 2 TO N.", &["MOVE 2 TO N"]);
    check("A. PERFORM 3 TIMES EXIT PARAGRAPH END-PERFORM. MOVE 2 TO N.\nB. MOVE 1 TO N.", &[]);
}

#[test]
fn other_ways() {
    check("A. ALTER X TO PROCEED TO C. GO TO X.\nX. GO TO B.\nB. STOP RUN.\nC. MOVE 1 TO N.", &[]);
    check("A. SORT S ASCENDING KEY R INPUT PROCEDURE B OUTPUT PROCEDURE C THRU D. STOP RUN.\nB. MOVE 1 TO N.\nC. MOVE 1 TO N.\nD. MOVE 1 TO N.\nE. MOVE 1 TO N.", &["E"]);
    check("A. STOP RUN.\nB. MOVE 1 TO N. ENTRY 'X'. MOVE 2 TO N. GOBACK.", &[]);
    check("A. GOBACK. ENTRY 'X'. MOVE 2 TO N. GOBACK.", &[]);
    check("DECLARATIVES.\nERR SECTION. USE AFTER ERROR PROCEDURE ON INPUT.\nD1. MOVE 1 TO N.\nEND DECLARATIVES.\nM SECTION.\nA. MOVE 1 TO N.", &[]);
}

#[test]
fn embedded() {
    check("A. EXEC SQL WHENEVER SQLERROR GO TO B END-EXEC. EXEC SQL COMMIT END-EXEC. STOP RUN.\nB. MOVE 1 TO N.", &[]);
    // After the only statement.
    check("A. EXEC SQL COMMIT END-EXEC. EXEC SQL WHENEVER SQLERROR GO TO B END-EXEC. STOP RUN.\nB. MOVE 1 TO N.", &["B"]);
    check("A. EXEC CICS HANDLE CONDITION ERROR(B) NOTFND (C) END-EXEC. EXEC CICS RETURN END-EXEC. GOBACK.\nB. MOVE 1 TO N. GOBACK.\nC. MOVE 1 TO N.", &[]);
    check("A. EXEC CICS XCTL PROGRAM('X') END-EXEC.\nB. MOVE 1 TO N.", &["B"]);
    check("A. EXEC CICS XCTL PROGRAM('X') NOHANDLE END-EXEC.\nB. MOVE 1 TO N.", &[]);
}

/// What ends a program is often written where nothing gets to.
#[test]
fn for_the_form() {
    check("A. STOP RUN. GOBACK.\nA-EXIT. EXIT.", &[]);
}

/// With something missing nothing is said.
#[test]
fn not_complete() {
    for text in ["A. COPY X. STOP RUN.\nB. MOVE 1 TO N.", "A. GO TO NOWHERE.\nB. MOVE 1 TO N."] {
        let m = analyzed(text);
        assert!(!m.programs[0].flow.complete);
        assert!(m.programs[0].issues.iter().all(|i| i.certainty != Certainty::Remark));
    }
}
