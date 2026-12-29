//! What can be reached through PERFORM, GO TO and the like.

use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::*;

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
        .inspect(|i| assert!(i.certainty.is_remark(), "{}", i.text))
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
    // With a phrase as without it (HRLHLHPDFC06, HRLHLHPDF908).
    for phrase in ["GIVING N", "RETURNING E(I)", "GIVING ZERO", "GIVING 7"] {
        check(&format!("A. MOVE 1 TO N. STOP RUN {phrase}.\nB. MOVE 2 TO N."), &["B"]);
        check(&format!("A. MOVE 1 TO N. GOBACK {phrase}.\nB. MOVE 2 TO N."), &["B"]);
        check(&format!("A. MOVE 1 TO N. EXIT PROGRAM {phrase}.\nB. MOVE 2 TO N."), &[]);
    }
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
    // Until it is altered it does nothing.
    check("A. GO TO.\nB. MOVE 1 TO N ALTER A TO C GO TO A.\nC. MOVE 2 TO N.", &[]);
    check("A. SEARCH E AT END GO TO B WHEN E (I) = 1 NEXT SENTENCE END-SEARCH MOVE 1 TO N. MOVE 2 TO N.\nB. EXIT.", &["MOVE 1 TO N"]);
    check("A. SEARCH ALL E AT END GO TO B WHEN E (I) = 1 END-SEARCH MOVE 1 TO N. MOVE 2 TO N.\nB. EXIT.", &[]);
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
    // Pro*COBOL (G E-68): NOTFOUND is NOT FOUND; DO PERFORM goes on after the statement.
    let sql = |s: &str| format!("A. EXEC SQL WHENEVER NOT FOUND GO TO B END-EXEC. EXEC SQL WHENEVER {s} END-EXEC. EXEC SQL COMMIT END-EXEC. STOP RUN.\nB. MOVE 1 TO N.");
    check(&sql("NOTFOUND CONTINUE"), &["B"]);
    check(&sql("NOTFOUND STOP"), &["B"]);
    check(&sql("NOTFOUND DO CALL 'X'"), &["B"]);
    check(&sql("NOTFOUND DO PERFORM B"), &[]);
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
        assert!(m.programs[0].issues.iter().all(|i| !i.certainty.is_remark()));
    }
}

/// The links between paragraphs: `A>B` performs, `A>B-C` performs B THRU C,
/// `A=B` goes to, `A+B` falls through; `?` if never executed. Then what is
/// entered (`^`) and where the program can end (`$`).
#[track_caller]
fn drawn(procedure: &str, expected: &str) {
    use cobaltite_semantics::chart::LinkKind;
    let m = analyzed(procedure);
    let p = &m.programs[0];
    let chart = p.chart();
    let name = |n: usize| chart.nodes[n].procedure.map_or("-", |i| p.procedures[i].name.as_str());
    let mut out: Vec<String> = chart
        .links
        .iter()
        .map(|l| {
            let (from, to, dead) = (name(l.from), name(l.to), if l.reached { "" } else { "?" });
            assert_eq!(l.statements.is_empty(), l.kind == LinkKind::FallThrough);
            match l.kind {
                LinkKind::Perform { last } if last == l.to => format!("{from}>{to}{dead}"),
                LinkKind::Perform { last } => format!("{from}>{to}-{}{dead}", name(last)),
                LinkKind::GoTo => format!("{from}={to}{dead}"),
                LinkKind::FallThrough => format!("{from}+{to}{dead}"),
            }
        })
        .collect();
    for (i, n) in chart.nodes.iter().enumerate() {
        out.extend(n.entry.then(|| format!("^{}", name(i))));
        out.extend(n.ends.then(|| format!("{}$", name(i))));
        out.extend((!n.reached).then(|| format!("{}?", name(i))));
    }
    assert_eq!(out.join(" "), expected, "{procedure}");
}

#[test]
fn charts() {
    drawn("A. MOVE 1 TO N.\nB. MOVE 2 TO N.", "A+B ^A B$");
    drawn("A. PERFORM B 3 TIMES. STOP RUN.\nB. MOVE 1 TO N.\nC. MOVE 1 TO N.", "A>B ^A A$ C?");
    drawn("A. PERFORM B THRU C. STOP RUN.\nB. IF N = 1 GO TO C.\nC. EXIT.", "A>B-C B=C B+C ^A A$");
    drawn("A. STOP RUN.\nB. GO TO A.\nC. MOVE 1 TO N.\nD. EXIT.", "B=A? C+D? ^A A$ B? C? D?");
    drawn("MOVE 1 TO N. PERFORM B.\nA. MOVE 1 TO N.\nB. GOBACK.", "-+A? ->B A+B? ^- A? B$");
    // It goes to the next paragraph in any case.
    drawn("EXEC SQL COMMIT END-EXEC.\nA. GOBACK.", "-+A ^- A$");
    drawn("A. EXEC SQL WHENEVER SQLERROR GO TO C END-EXEC. EXEC SQL COMMIT END-EXEC.\nB. STOP RUN.\nC. GOBACK.", "A+B A=C ^A B$ C$");
    drawn("A. EXEC SQL WHENEVER SQLERROR DO PERFORM C END-EXEC. EXEC SQL COMMIT END-EXEC.\nB. STOP RUN.\nC. EXIT.", "A+B A>C ^A B$");
    drawn("A. SORT S ASCENDING KEY R INPUT PROCEDURE B OUTPUT PROCEDURE C THRU D. STOP RUN.\nB. EXIT.\nC. EXIT.\nD. EXIT.", "A>B A>C-D C+D ^A A$");
}

#[test]
fn charts_of_sections() {
    // Within S, and from its last paragraph to the next section.
    drawn("S SECTION.\nA. MOVE 1 TO N.\nB. MOVE 1 TO N.\nT SECTION.\nC. STOP RUN.", "S+A A+B B+T T+C ^S C$");
    drawn("S SECTION.\nA. PERFORM T. STOP RUN.\nT SECTION.\nB. EXIT SECTION.\nC. EXIT.\nU SECTION.\nD. EXIT.", "S+A A>T T+B U+D? ^S A$ C? U? D?");
    drawn("S SECTION.\nA. IF N = 1 EXIT SECTION. STOP RUN.\nB. EXIT.\nT SECTION.\nC. GOBACK.", "S+A A+T B+T? T+C ^S A$ B? C$");
}

/// [MF] OLDNEXTSENTENCE: NEXT SENTENCE does what CONTINUE does, in an IF and in a WHEN of SEARCH, after the `$SET` which sets
/// it ("$SET: Any", HRCDRHCDIR4Q): so what follows it in the sentence is executed.
#[test]
fn old_next_sentence_hrcdrhcdir4q() {
    let never = |procedure: &str| {
        let source = format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9 VALUE 0.\n01 TB.\n  05 E PIC 9 OCCURS 5 INDEXED BY I.\n\
             PROCEDURE DIVISION.\n{procedure}\n"
        );
        let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(&source);
        assert!(results.valid, "{:?}\n{source}", results.errors);
        let m = analyze(&results.tree.unwrap(), Options::of(Dialect::MicroFocus));
        m.programs[0].issues.iter().filter(|i| i.text.ends_with("never executed")).map(|i| text_of(&i.node)).collect::<Vec<_>>()
    };
    let sentence = "IF N = 1 NEXT SENTENCE ELSE STOP RUN END-IF MOVE 1 TO N.";
    let search = "SEARCH E AT END STOP RUN WHEN E (I) = 1 NEXT SENTENCE END-SEARCH MOVE 2 TO N.";
    assert_eq!(never(&format!("A. {sentence}\nB. {search}\nC. MOVE 3 TO N.")), ["MOVE 1 TO N", "MOVE 2 TO N"]);
    assert_eq!(never(&format!("A.\n$SET OLDNEXTSENTENCE\n{sentence}\nB. {search}\nC. MOVE 3 TO N.")), [""; 0]);
    assert_eq!(never(&format!("A.\n$SET OLDNEXTSENTENCE\n{sentence}\nB.\n$SET NOOLDNEXTSENTENCE\n{search}\nC. MOVE 3 TO N.")), ["MOVE 2 TO N"]);
}

/// [MF] The statements after GETTER and after SETTER are executed when the property is read and when it is set (GUID-DC9A6B61 of
/// Enterprise Developer 11.0): each is entered on its own, and the end of one does not go on to the other.
#[test]
fn accessors_of_a_property_guid_dc9a6b61() {
    let source = "CLASS-ID. C.\nWORKING-STORAGE SECTION.\n01 N PIC 9.\nPROPERTY-ID. PR BINARY-LONG.\nGETTER.\n    MOVE 1 TO N.\n    MOVE 2 TO N.\nSETTER.\n    MOVE 3 TO N.\nEND PROPERTY.\nEND CLASS.\n";
    let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(source);
    assert!(results.valid, "{:?}", results.errors);
    let model = analyze(&results.tree.unwrap(), Options::default());
    let property = model.programs.iter().find(|p| p.node.is_node_named("propertyDefinition")).unwrap();
    let flow = &property.flow;
    let line = |step: usize| match &flow.steps[step].kind {
        cobaltite_semantics::flow::StepKind::Statement(s) => Some(s.line()),
        _ => None,
    };
    assert_eq!(flow.entries.iter().map(|&e| line(e)).collect::<Vec<_>>(), [Some(6), Some(9)]);
    let next = |step: usize| flow.steps[step].next.iter().map(|&n| line(n)).collect::<Vec<_>>();
    assert_eq!(flow.entries.iter().map(|&e| next(e)).collect::<Vec<_>>(), [[Some(7)], [None]]);
}

/// ACCEPT with TIME-OUT goes on in ON EXCEPTION or in NOT ON EXCEPTION, also with a negative number, whose value is not
/// looked at (HRLHLHPDF801 of Enterprise Developer 2.1).
#[test]
fn time_out_of_accept_hrlhlhpdf801() {
    let accept = "ACCEPT N AT 0101 WITH TIME-OUT AFTER -1 ON EXCEPTION GO TO B NOT ON EXCEPTION GO TO C END-ACCEPT. STOP RUN.";
    drawn(&format!("A. {accept}\nB. STOP RUN.\nC. STOP RUN.\nD. STOP RUN."), "A=B A=C ^A B$ C$ D?");
}
