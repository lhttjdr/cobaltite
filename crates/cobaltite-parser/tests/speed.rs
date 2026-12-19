//! How the work of parsing grows with the source, where it once grew with its square, and the
//! remark on an END-EXEC which fixed format cuts at column 72, which was how that came about.

#[allow(dead_code)]
#[path = "common/made_up_sql.rs"]
mod made_up_sql;

use std::rc::Rc;

use cobaltite_core::grammar::Grammars;
use cobaltite_parser::{CobolParser, ParseResults, ParserConfig, SourceFormat};
use made_up_sql::generate_unterminated;

fn parse(grammars: &Rc<Grammars>, text: &str) -> ParseResults {
    CobolParser::with_grammars(ParserConfig::default(), grammars.clone()).unwrap().parse_text(None, text)
}

/// `EXEC SQL` statements without their `END-EXEC`, as when it is past column 72: each was read
/// up to the end of the source, so four times as many took sixteen times as long (100 and 400
/// paragraphs: 4.7 and 79.4 s in this test). Now one which no `END-EXEC` follows fails at once,
/// as it would at the end, and the trees are the same. It counts what the parser reads, which
/// does not depend on how busy the machine is: four times as many paragraphs, four times as
/// much to read, where it was sixteen.
#[test]
fn statements_without_end_exec_take_linear_time() {
    let grammars = Rc::new(cobaltite_grammars::build_grammars().0);
    let small = parse(&grammars, &generate_unterminated(500)).reads;
    let large = parse(&grammars, &generate_unterminated(2_000)).reads;
    assert!(large < 6 * small, "{small} reads for 500 paragraphs, {large} for 2,000");
}

/// An END-EXEC past column 72 in fixed format, cut after `EN` or all in the identification area:
/// one remark, which names the first line, how many there are and how many lines have text past
/// column 72. A word which ends in column 72 before the sequence number, as in the COBOL 85 test
/// suite (`TIME-RECEIVEDCM1034.2`, CM103M), and an END-EXEC before column 73, are none.
#[test]
fn remark_on_end_exec_cut_at_column_72() {
    let grammars = Rc::new(cobaltite_grammars::build_grammars().0);
    let program = |lines: &[&str]| {
        let mut s = String::from(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. CUT.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 A PIC 9.\n       PROCEDURE DIVISION.\n",
        );
        for line in lines {
            s.push_str(line);
            s.push('\n');
        }
        s.push_str("           STOP RUN.\n");
        s
    };
    let remarks = |lines: &[&str]| -> Vec<String> {
        let r = parse(&grammars, &program(lines));
        r.warnings.iter().map(|w| w.to_string()).filter(|w| w.contains("column 72")).collect()
    };
    let id = format!("{:<72}CUT00010", "           MOVE 1 TO A.");
    let word = format!("{:>72}CUT00020", "MOVE 1 TO A DISPLAY 'X' UPON CONSOLE WITH NO ADVANCING");
    let whole = format!("{:<72}CUT00030", "           EXEC SQL DELETE FROM CUSTOMER WHERE ID = 1 END-EXEC");
    assert_eq!((id.len(), word.len(), whole.len(), &word[63..72]), (80, 80, 80, "ADVANCING"));
    assert!(remarks(&[&id, &word, &whole]).is_empty());
    let cut = format!("{:<70}END-EXEC", "           EXEC SQL DELETE FROM CUSTOMER WHERE ID = 1");
    let past = format!("{:<72}END-EXEC", "           EXEC SQL DELETE FROM CUSTOMER WHERE ID = 2");
    assert_eq!((&cut[70..72], &past[72..]), ("EN", "END-EXEC"));
    let said = remarks(&[&cut, &id, &past]);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("line 7: END-EXEC goes on past column 72 (on 2 lines in all)"), "{said:?}");
    assert!(said[0].contains("so the statement has no end; 3 lines of program text have text past column 72."), "{said:?}");
    assert!(said[0].ends_with("tell Cobaltite so: --format VARIABLE, format = \"variable\" in [source] of a cobaltite.toml, or $SET SOURCEFORMAT\"VARIABLE\" at the start of the source."), "{said:?}");

    // Two of the ways it names work here: the statements end, and there is no remark (the third,
    // `format` of a project, in the tests of the command line). SOURCEFORMAT in the directives
    // from outside the source does not change how it is read, so it is not named.
    let text = program(&[&cut, &id, &past]);
    let variable = ParserConfig { format: SourceFormat::VARIABLE, ..ParserConfig::default() };
    let set = format!("      $SET SOURCEFORMAT\"VARIABLE\"\n{text}");
    for r in [
        CobolParser::with_grammars(variable, grammars.clone()).unwrap().parse_text(None, &text),
        parse(&grammars, &set),
    ] {
        assert!(r.valid, "{:?}", r.errors);
        assert!(!r.warnings.iter().any(|w| w.to_string().contains("column 72")), "{:?}", r.warnings);
    }
    assert!(!parse(&grammars, &text).valid);
}

/// Where a statement without its END-EXEC leaves a program not understood, the error is at the
/// end, as before, but no longer after the last token: the SQL rules are not tried, so the place
/// is the last word which the rules around the statement could take, `RUN` of `STOP RUN` in line
/// 13 (before at the period after it, in the rules of the `WHERE` of the `DELETE`). The statement
/// without its END-EXEC is in line 8.
#[test]
fn place_of_a_statement_without_end_exec() {
    let grammars = Rc::new(cobaltite_grammars::build_grammars().0);
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. BROKEN.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 WS-ID PIC 9(4).\n       PROCEDURE DIVISION.\n       P1.\n           EXEC SQL DELETE FROM T WHERE ID = 1\n       P2.\n           MOVE 2 TO WS-ID.\n       P3.\n           DISPLAY WS-ID.\n           STOP RUN.\n";
    let r = parse(&grammars, program);
    assert!(!r.valid);
    let place = |p: &cobaltite_core::data::Position| (p.linenumber, p.position_in_line);
    assert_eq!(place(&r.final_position), (13, 17));
    assert_eq!(r.final_rule_stack.first().map(String::as_str), Some("execSQLStatement"));
    let error = r.errors.iter().find(|e| e.text.starts_with("Incomplete parse.")).expect("an error");
    assert_eq!(error.token.as_ref().map(|t| (place(t.start()), t.text().to_string())), Some(((13, 17), "RUN".to_string())));
    assert!(error.text.contains("Last successful match: execSQLStatement < execStatement < statement < sentence < paragraph <"), "{}", error.text);
}
