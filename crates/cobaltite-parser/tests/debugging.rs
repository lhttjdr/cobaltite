//! Which debugging lines are text of the program WITH DEBUGGING MODE, and what is told of the others: design/debugging-lines.md. The programs
//! which are executed are in cobaltite-cli, `tests/debugging_lines.rs`; here are the words by which the end of a program is found.

use cobaltite_core::Tag;
use cobaltite_parser::preprocessing::debugging::{reach_of, DebuggingPlace, DebuggingReach};
use cobaltite_parser::{CobolParser, Dialect, ParseResults, ParserConfig, SourceFormat, DIALECTS};

fn parse(source: &str, dialect: &str) -> ParseResults {
    let config = ParserConfig { format: SourceFormat::FIXED, dialect: Dialect::from_name(dialect), debugging_mode: true, ..Default::default() };
    let r = CobolParser::new(config).unwrap().parse_string(source);
    assert!(r.valid, "{:?}\n{source}", r.errors);
    r
}

/// The lines with `D` in column 7 whose text is text of the program.
fn text_lines(source: &str, dialect: &str) -> Vec<usize> {
    let tokens = parse(source, dialect).tree.unwrap().tokens();
    let is_text = |line: usize| tokens.iter().any(|t| t.start().linenumber as usize == line && t.has_tag(Tag::PROGRAM_TEXT_AREA) && !t.has_tag(Tag::COMMENT) && !t.text().trim().is_empty());
    source.lines().enumerate().filter(|(_, l)| l.get(6..7) == Some("D")).map(|(i, _)| i + 1).filter(|&n| is_text(n)).collect()
}

const MODE: &str = "       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n       SOURCE-COMPUTER. PC WITH DEBUGGING MODE.\n       PROCEDURE DIVISION.\n      D    DISPLAY \"D\".\n           GOBACK.\n";

/// A program with the clause, whose debugging line is line 6, and one behind it, whose debugging line is the last but one.
fn two(id: &str, end: &str) -> String {
    format!("       {id}\n{MODE}       {end}\n       PROGRAM-ID. S.\n       PROCEDURE DIVISION.\n      D    DISPLAY \"S\".\n           GOBACK.\n")
}

/// The clause is for the source unit which has it and those in it (HRLHLHPDF203; X3.23-1985, VI-10; RM/COBOL 12 Language Reference, p. 61), with cobc 3.2 for
/// the rest of the file, and with Hitachi it is only a note (3021-3-602-50, PDF page 784).
#[test]
fn reach_of_each_dialect_hrlhlhpdf203() {
    for d in DIALECTS.iter() {
        let wanted = match d.name {
            "GC" => DebuggingReach::File,
            "HITACHI" => DebuggingReach::Nothing,
            "RM" => DebuggingReach::Unsettled,
            _ => DebuggingReach::Program,
        };
        assert_eq!(reach_of(Some(*d)), wanted, "{}", d.name);
        // Where a page has such a line: HRLHLHDEBU01S004, Enterprise COBOL 6.5 PDF page 150, X3.23-1985, VI-141, B1WD-3442-06 PDF page 60.
        let place = match d.name {
            "MF" | "IBM" | "ILE" | "ISO" | "FUJITSU" => DebuggingPlace::BehindClause,
            _ => DebuggingPlace::NotTold,
        };
        // RM/COBOL is read as run reads it, so nothing asks for its place.
        if d.name != "RM" {
            assert_eq!(d.debugging_place(), place, "{}", d.name);
        }
    }
    assert_eq!(reach_of(None), DebuggingReach::File);
    let source = two("PROGRAM-ID. M.", "END PROGRAM M.");
    assert_eq!(text_lines(&source, "MF"), [6]);
    assert_eq!(text_lines(&source, "ACU"), [6]);
    assert_eq!(text_lines(&source, "GC"), [6, 11]);
    assert_eq!(text_lines(&source, "RM"), [6, 11]);
    assert_eq!(text_lines(&source, "HITACHI"), [0; 0]);
}

/// The forms of the name in PROGRAM-ID and END PROGRAM: words of several tokens, no space behind the period, a period behind it on the line of a comment.
#[test]
fn names_of_the_program_hrlhlhpdf203() {
    for (id, end) in [
        ("PROGRAM-ID. MY_PROG.", "END PROGRAM MY_PROG."),
        ("PROGRAM-ID.M.", "END PROGRAM M."),
        ("PROGRAM-ID. M IS INITIAL.", "END PROGRAM M ."),
        ("PROGRAM-ID. M.", "END PROGRAM M. *> the end"),
        ("PROGRAM-ID. 'M'.", "END PROGRAM \"m\"."),
        ("PROGRAM-ID. M-1.", "END PROGRAM M-1."),
    ] {
        assert_eq!(text_lines(&two(id, end), "MF"), [6], "{id} {end}");
    }
}

/// `====`, which has nothing between, and a copybook with a period in its name, end where they end: the END PROGRAM behind them counts.
#[test]
fn pseudo_text_before_the_end_hrlhlhcomp03() {
    for statement in ["COPY A.CPY.", "COPY A REPLACING ==X== BY ====.", "REPLACE ==END PROGRAM M.== BY ====."] {
        let source = two("PROGRAM-ID. M.", "END PROGRAM M.").replace("           GOBACK.\n       END", &format!("           {statement}\n           GOBACK.\n       END"));
        let r = parse(&source, "MF");
        assert_eq!(text_lines(&source, "MF"), [6], "{statement}: {:?}", r.warnings);
    }
}

/// A debugging line whose text is only a comment is no line which could be lost: an inline comment, and the lines of a comment of SQL, which Pro*COBOL has
/// (Programmer's Guide 10.2, 2.2.6).
#[test]
fn only_a_comment_on_the_line() {
    let program = |line: &str| format!("       PROGRAM-ID. M.\n{MODE}").replace("      D    DISPLAY \"D\".\n", line);
    for line in ["      D    *> note\n", "      D*> note\n", "           EXEC SQL COMMIT\n      D-- note\n           END-EXEC.\n", "           EXEC SQL COMMIT\n      D--+ hint\n           END-EXEC.\n",
        "           EXEC SQL COMMIT\n      D/* one\n      Dtwo */\n           END-EXEC.\n", "           EXEC SQL COMMIT\n      D    /* one\n      D       two */\n           END-EXEC.\n"] {
        let r = parse(&program(line), "MF");
        assert!(r.preprocessing.is_empty(), "{line}: {:?}", r.preprocessing);
    }
}

/// Without the clause the lines are comments, and behind a sign in SQL too: the clause which can be in a COPY that was not read is told for them.
#[test]
fn lines_with_a_sign_in_sql_are_told() {
    for (line, is_told) in [("D- 1", true), ("D-- note", false), ("D/ 2", true), ("D  AND B = 1", true)] {
        let source = format!(
            "       PROGRAM-ID. M.\n       ENVIRONMENT DIVISION.\n       CONFIGURATION SECTION.\n       COPY CLA.\n       PROCEDURE DIVISION.\n           EXEC SQL DELETE FROM T WHERE A = 1\n      {line}\n           END-EXEC.\n"
        );
        let told = parse(&source, "MF").preprocessing;
        assert_eq!(told.iter().any(|p| p.text.contains("the debugging lines from line 7 on")), is_told, "{line}: {told:?}");
    }
}
