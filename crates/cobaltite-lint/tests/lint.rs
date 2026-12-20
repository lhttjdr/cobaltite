//! The rules, their settings and suppression by comments (docs/lint.md).

use std::collections::HashSet;

use cobaltite_lint::*;
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::{analyze, remarks as ids, Options};

/// The findings of a program in free form, after the comments in it, with `set` as the settings.
fn lint_with(source: &str, set: &[(&str, &str)]) -> Vec<(i32, &'static str, Severity)> {
    lint_in(source, SourceFormat::FREE, set)
}

/// As [`lint_with`], with `options` set too.
fn lint_options(source: &str, set: &[(&str, &str)], options: &[(&str, &str, Value)]) -> Vec<(i32, &'static str, Severity)> {
    lint_options_in(source, SourceFormat::FREE, set, options)
}

fn lint_in(source: &str, format: SourceFormat, set: &[(&str, &str)]) -> Vec<(i32, &'static str, Severity)> {
    lint_options_in(source, format, set, &[])
}

fn lint_options_in(source: &str, format: SourceFormat, set: &[(&str, &str)], options: &[(&str, &str, Value)]) -> Vec<(i32, &'static str, Severity)> {
    let config = ParserConfig { format, ..Default::default() };
    let results = CobolParser::new(config).unwrap().parse_string(source);
    assert!(results.valid, "{:?}\n{source}", results.errors);
    let tree = results.tree.unwrap();
    let model = analyze(&tree, Options::default());
    let mut settings = Settings::default();
    for (id, severity) in set {
        settings.set(id, severity).unwrap();
    }
    for (id, key, value) in options {
        settings.set_option(id, key, value.clone()).unwrap();
    }
    let mut suppressions = Suppressions::of(&tree, &model);
    let mut found = remarks(&model, &settings, &mut suppressions);
    found.extend(syntax(&tree, &settings, &mut suppressions));
    found.extend(model_rules(&model, &settings, &mut suppressions));
    found.extend(suppressions.findings(&settings));
    found.iter().map(|f| (f.place.as_ref().map_or(0, |p| p.line), f.rule, f.severity)).collect()
}

fn lint(source: &str) -> Vec<(i32, &'static str, Severity)> {
    lint_with(source, &[])
}

/// A program whose paragraph P1, on line 6, is never executed.
fn never_executed(comments: [&str; 3]) -> String {
    let [before, inline, inside] = comments;
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    STOP RUN.\n{before}\nP1. {inline}\n{inside}\n    DISPLAY 'X'.\n")
}

const NEVER: &str = ids::NEVER_EXECUTED;

/// Every remark of `check` is a rule, and the IDs are `lint.<group>.<name>`, each once.
#[test]
fn every_remark_has_a_rule() {
    for id in ids::ALL {
        assert!(rule(id).is_some(), "{id} has no rule");
    }
    let mut seen = HashSet::new();
    for r in RULES {
        assert!(seen.insert(r.id), "{} twice", r.id);
        let parts: Vec<&str> = r.id.split('.').collect();
        let is_name = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        assert!(parts.len() == 3 && parts[0] == "lint" && parts[1..].iter().all(|p| is_name(p)), "{}", r.id);
        assert!(!r.what.is_empty() && !r.basis.is_empty(), "{}", r.id);
    }
}

/// The tables of docs/lint.md, in each language, have each rule with its default, so that they
/// cannot drift from the tool.
#[test]
fn the_docs_have_the_rules() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    for doc in ["lint.md", "zh/lint.md", "ja/lint.md"] {
        let text = std::fs::read_to_string(root.join(doc)).unwrap();
        for r in RULES {
            let row = text.lines().find(|l| l.starts_with(&format!("| `{}` |", r.id)));
            let row = row.unwrap_or_else(|| panic!("{doc} has no row for {}", r.id));
            let default = row.split('|').nth(2).unwrap_or_default().trim();
            assert_eq!(default, r.default.name(), "{doc}: the default of {}", r.id);
        }
    }
}

/// The settings: a severity for a rule, `off`, and what is not a rule or a severity.
#[test]
fn settings() {
    let program = never_executed(["", "", ""]);
    assert_eq!(lint(&program), [(6, NEVER, Severity::Warning)]);
    assert_eq!(lint_with(&program, &[(NEVER, "error")]), [(6, NEVER, Severity::Error)]);
    assert_eq!(lint_with(&program, &[(NEVER, "off")]), []);
    let mut s = Settings::default();
    assert!(s.set("lint.flow.nothing", "error").unwrap_err().contains("lint.flow.nothing is not a rule of the linter"));
    assert!(s.set(NEVER, "fatal").unwrap_err().contains("fatal is not a severity: it can be error, warning, info or off"));
    assert!(Severity::Warning.fails() && Severity::Error.fails() && !Severity::Info.fails());
}

/// The forms of the comment: the line itself, the next line, the paragraph, the file.
#[test]
fn suppression() {
    let allow = |form: &str| format!("*> cobaltite-lint: {form} {NEVER}");
    // On the line of the finding.
    assert_eq!(lint(&never_executed(["", &allow("allow"), ""])), []);
    // On the line before.
    assert_eq!(lint(&never_executed([&allow("allow-next"), "", ""])), []);
    // In the paragraph.
    assert_eq!(lint(&never_executed(["", "", &allow("allow-paragraph")])), []);
    // Anywhere in the file.
    let file = format!("{}\n{}", allow("allow-file"), never_executed(["", "", ""]));
    assert_eq!(lint(&file), []);
    // Comment lines between it and its line are passed over.
    let stacked = format!("{}\n*> another comment", allow("allow-next"));
    assert_eq!(lint(&never_executed([&stacked, "", ""])), []);
    // Several IDs, with commas.
    let two = format!("*> cobaltite-lint: allow-next {}, {NEVER}", ids::NEVER_USED);
    assert_eq!(lint(&never_executed([&two, "", ""])), []);
}

/// What a comment does not turn off, and comments which are wrong or turn off nothing.
#[test]
fn suppression_reported() {
    // Another rule: the finding stays, and the comment turns off nothing.
    let other = format!("*> cobaltite-lint: allow-next {}", ids::NEVER_USED);
    assert_eq!(lint(&never_executed([&other, "", ""])), [(6, NEVER, Severity::Warning), (5, UNUSED_ALLOW, Severity::Warning)]);
    // `allow` on a line of its own is for that line only.
    let alone = format!("*> cobaltite-lint: allow {NEVER}");
    assert_eq!(lint(&never_executed([&alone, "", ""])), [(6, NEVER, Severity::Warning), (5, UNUSED_ALLOW, Severity::Warning)]);
    // A rule which is not there, a form which is not known, no rule.
    assert_eq!(lint(&never_executed(["*> cobaltite-lint: allow-next lint.flow.nothing", "", ""])), [(6, NEVER, Severity::Warning), (5, BAD_ALLOW, Severity::Error)]);
    let unknown = format!("*> cobaltite-lint: deny {NEVER}");
    assert_eq!(lint(&never_executed([&unknown, "", ""])), [(6, NEVER, Severity::Warning), (5, BAD_ALLOW, Severity::Error)]);
    assert_eq!(lint(&never_executed(["*> cobaltite-lint: allow-next", "", ""])), [(6, NEVER, Severity::Warning), (5, BAD_ALLOW, Severity::Error)]);
    // allow-paragraph outside paragraphs and sections.
    let outside = format!("*> cobaltite-lint: allow-paragraph {NEVER}\n{}", never_executed(["", "", ""]));
    assert_eq!(lint(&outside), [(7, NEVER, Severity::Warning), (1, BAD_ALLOW, Severity::Error)]);
    // The comments are findings of rules too, which can be off.
    assert_eq!(lint_with(&never_executed([&other, "", ""]), &[(UNUSED_ALLOW, "off")]), [(6, NEVER, Severity::Warning)]);
}

/// In fixed form, a comment line, with `*` in the indicator area, which every compiler takes.
#[test]
fn suppression_in_fixed_form() {
    let fixed = |comment: &str| {
        format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       PROCEDURE DIVISION.\n           STOP RUN.\n{comment}\n       P1.\n           DISPLAY 'X'.\n"
        )
    };
    assert_eq!(lint_in(&fixed(""), SourceFormat::FIXED, &[]), [(6, NEVER, Severity::Warning)]);
    let comment = format!("      * cobaltite-lint: allow-next {NEVER}");
    assert_eq!(lint_in(&fixed(&comment), SourceFormat::FIXED, &[]), []);
    let stacked = format!("      * cobaltite-lint: allow-next {NEVER}\n      * another comment");
    assert_eq!(lint_in(&fixed(&stacked), SourceFormat::FIXED, &[]), []);
}

/// `lint.flow.alter`: ANSI X3.23-1985 lists ALTER among the obsolete elements (Appendix C), and
/// ISO/IEC 1989:2002 has none; GnuCOBOL 3.2 says the same in config/cobol85.conf
/// (`alter-statement: obsolete`) and config/cobol2002.conf (`unconformable`). `lint.flow.go-to` is
/// style, and off unless the settings turn it on.
#[test]
fn alter_and_go_to() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nP0.\n    ALTER P1 TO PROCEED TO P2.\n    GO TO P1.\nP1.\n    GO TO.\nP2.\n    STOP RUN.\n";
    let ours = |found: Vec<(i32, &'static str, Severity)>| found.into_iter().filter(|f| [ALTER, GO_TO].contains(&f.1)).collect::<Vec<_>>();
    assert_eq!(ours(lint(source)), [(5, ALTER, Severity::Warning)]);
    assert_eq!(ours(lint_with(source, &[(GO_TO, "info")])), [(5, ALTER, Severity::Warning), (6, GO_TO, Severity::Info), (8, GO_TO, Severity::Info)]);
    assert_eq!(ours(lint_with(source, &[(ALTER, "off")])), []);
}

/// `lint.sql.select-star` where the columns go into host variables (INTO, a cursor), not in a
/// subquery nor in INSERT ... SELECT; `lint.sql.no-where` for UPDATE and DELETE without a WHERE of
/// their own, WHERE CURRENT OF being one. Style, both.
#[test]
fn sql_rules() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(10).\nPROCEDURE DIVISION.\n\
                  \x20   EXEC SQL SELECT * INTO :A FROM T END-EXEC.\n\
                  \x20   EXEC SQL SELECT C.* INTO :A FROM T C END-EXEC.\n\
                  \x20   EXEC SQL SELECT COUNT(*) INTO :A FROM T WHERE EXISTS (SELECT * FROM U) END-EXEC.\n\
                  \x20   EXEC SQL DECLARE C1 CURSOR FOR SELECT * FROM T END-EXEC.\n\
                  \x20   EXEC SQL INSERT INTO T SELECT * FROM U END-EXEC.\n\
                  \x20   EXEC SQL UPDATE T SET X = 1 END-EXEC.\n\
                  \x20   EXEC SQL DELETE FROM T END-EXEC.\n\
                  \x20   EXEC SQL DELETE FROM T WHERE CURRENT OF C1 END-EXEC.\n\
                  \x20   EXEC SQL UPDATE T SET X = (SELECT MAX(Y) FROM U WHERE Z = 1) END-EXEC.\n\
                  \x20   EXEC SQL UPDATE T SET X = 1 WHERE Y = 2 END-EXEC. *> cobaltite-lint: allow lint.sql.no-where\n\
                  \x20   STOP RUN.\n";
    let ours = |found: Vec<(i32, &'static str, Severity)>| found.into_iter().filter(|f| [SELECT_STAR, NO_WHERE, UNUSED_ALLOW].contains(&f.1)).collect::<Vec<_>>();
    let w = Severity::Warning;
    assert_eq!(ours(lint(source)), [(7, SELECT_STAR, w), (8, SELECT_STAR, w), (10, SELECT_STAR, w), (12, NO_WHERE, w), (13, NO_WHERE, w), (15, NO_WHERE, w), (16, UNUSED_ALLOW, w)]);
    // Off, and turned off by a comment.
    let without = source.replace("SET X = 1 END-EXEC.", "SET X = 1 END-EXEC. *> cobaltite-lint: allow lint.sql.no-where");
    assert_eq!(ours(lint_with(&without, &[(SELECT_STAR, "off")])), [(13, NO_WHERE, w), (15, NO_WHERE, w), (16, UNUSED_ALLOW, w)]);
}

/// `lint.scope.implicit-end`: a statement which ANSI X3.23-1985 gives a scope terminator, without it.
/// A PERFORM of a procedure has none; SQL DELETE is not COBOL DELETE.
#[test]
fn implicit_end() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9.\n01 B PIC X.\n01 F.\n   05 R PIC X.\nPROCEDURE DIVISION.\n    PERFORM P1.\n    IF A = 1\n        DISPLAY 'A'\n    END-IF.\n    IF A = 1\n        DISPLAY 'B'.\n    EVALUATE A\n        WHEN 1 DISPLAY 'C'\n    END-EVALUATE.\n    EVALUATE A\n        WHEN 1 DISPLAY 'D'.\n    ADD 1 TO A END-ADD.\n    ADD 1 TO A.\n    PERFORM VARYING A FROM 1 BY 1 UNTIL A > 3\n        DISPLAY A\n    END-PERFORM.\n    PERFORM VARYING A FROM 1 BY 1 UNTIL A > 3\n        DISPLAY A.\n    CALL 'SUB' END-CALL.\n    CALL 'SUB'.\n    READ F END-READ.\n    READ F.\n    STRING 'A' INTO B END-STRING.\n    STRING 'A' INTO B.\n    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    IF A = 1\n        IF A = 2\n            DISPLAY 'Z'\n    END-IF.\n    STOP RUN.\nP1.\n    EXIT.\n";
    let ours = |found: Vec<(i32, &'static str, Severity)>| found.into_iter().filter(|f| f.1 == IMPLICIT_END).collect::<Vec<_>>();
    let found = ours(lint(source));
    let lines: Vec<i32> = found.iter().map(|f| f.0).collect();
    assert!(found.iter().all(|f| f.2 == Severity::Info), "{found:?}");
    for line in [14, 19, 22, 26, 29, 31, 33, 35] {
        assert!(lines.contains(&line), "line {line} not in {lines:?}");
    }
    assert!(!lines.contains(&18) && !lines.contains(&16) && !lines.contains(&21) && !lines.contains(&23) && !lines.contains(&10) && !lines.contains(&36), "{lines:?}");
    assert_eq!(ours(lint_with(source, &[(IMPLICIT_END, "off")])), []);
    // A comment on the statement turns it off.
    let quiet = source.replace("    CALL 'SUB'.\n", "    CALL 'SUB'. *> cobaltite-lint: allow lint.scope.implicit-end\n");
    assert!(!ours(lint(&quiet)).iter().any(|f| f.0 == 28), "{:?}", ours(lint(&quiet)));
}

/// `lint.flow.fall-through`: a paragraph which a PERFORM which can run performs, and from whose end
/// control can go on to the next one. A PERFORM of one paragraph alone returns at its end; a range
/// PERFORM P1 THRU P2 falls through P1 into P2.
#[test]
fn fall_through() {
    let ours = |source: &str| lint(source).into_iter().filter(|f| f.1 == FALL_THROUGH).map(|f| (f.0, f.2)).collect::<Vec<_>>();
    let range = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN.\n    PERFORM P1 THRU P2.\n    STOP RUN.\nP1.\n    DISPLAY 'P1'.\nP2.\n    DISPLAY 'P2'.\n    EXIT.\n";
    assert_eq!(ours(range), [(7, Severity::Info)]);
    let alone = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN.\n    PERFORM P2.\n    STOP RUN.\nP1.\n    DISPLAY 'P1'.\nP2.\n    DISPLAY 'P2'.\n    EXIT.\n";
    assert_eq!(ours(alone), []);
    // Main line after PERFORM P1 falls into P1, which is also performed: its end goes on to P2.
    let mainline = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN.\n    PERFORM P1.\nP1.\n    DISPLAY 'P1'.\nP2.\n    DISPLAY 'P2'.\n    EXIT.\n";
    assert_eq!(ours(mainline), [(6, Severity::Info)]);
    assert_eq!(lint_with(range, &[(FALL_THROUGH, "off")]).into_iter().filter(|f| f.1 == FALL_THROUGH).count(), 0);
}

/// `lint.data.unreferenced`: a data item which no statement and no other item refers to. What shares
/// storage (REDEFINES) with a used item is used; an unused group is reported, not each item in it;
/// an item referred to only by OCCURS DEPENDING ON is referred to. FILLER is not.
#[test]
fn unreferenced() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 USED-GROUP.\n   05 ITEM-A PIC X.\n   05 ITEM-B PIC X.\n01 NEVER-USED PIC X(4).\n01 REDEF-ROOT.\n   05 ORIGINAL PIC X(4).\n   05 VIEW REDEFINES ORIGINAL PIC 9(4).\n01 COND-ROOT PIC 9.\n   88 COND-VAL VALUE 1.\n01 UNUSED-COND-ROOT PIC 9.\n   88 COND-UNUSED VALUE 2.\n01 TABLE-ARG.\n   05 T-ITEM PIC X(2) OCCURS 3.\n01 FILLER-GROUP.\n   05 FILLER PIC X.\n01 N PIC 9(2).\n01 ARR PIC X OCCURS 1 TO 5 DEPENDING ON N.\nLINKAGE SECTION.\n01 PARM PIC X.\nPROCEDURE DIVISION USING PARM.\n    MOVE 'X' TO ITEM-A.\n    MOVE 1234 TO VIEW.\n    IF COND-VAL DISPLAY 'YES' END-IF.\n    DISPLAY PARM.\n    STOP RUN.\n";
    let ours = |found: Vec<(i32, &'static str, Severity)>| found.into_iter().filter(|f| f.1 == UNREFERENCED).map(|f| (f.0, f.2)).collect::<Vec<_>>();
    assert_eq!(ours(lint(source)), [(7, Severity::Info), (8, Severity::Info), (14, Severity::Info), (16, Severity::Info), (18, Severity::Info), (21, Severity::Info)]);
    assert_eq!(ours(lint_with(source, &[(UNREFERENCED, "error")])).iter().all(|f| f.1 == Severity::Error), true);
}

/// The options of rules: defaults, setting them, and what is refused.
#[test]
fn options() {
    let mut s = Settings::default();
    assert_eq!((s.int(PARAGRAPH, "max-lines"), s.int(NESTING, "max-depth")), (100, 5));
    assert_eq!(s.ints(MAGIC_NUMBER, "allowed"), Vec::<i64>::new());
    s.set_option(PARAGRAPH, "max-lines", Value::Int(60)).unwrap();
    assert_eq!((s.int(PARAGRAPH, "max-lines"), s.int(NESTING, "max-depth")), (60, 5));
    s.set_option(MAGIC_NUMBER, "allowed", Value::Ints(vec![10, 20])).unwrap();
    assert_eq!(s.ints(MAGIC_NUMBER, "allowed"), [10, 20]);
    assert!(s.set_option(ALTER, "x", Value::Int(1)).unwrap_err().contains("lint.flow.alter has no options"));
    assert!(s.set_option(PARAGRAPH, "max-depth", Value::Int(1)).unwrap_err().contains("max-depth is not an option of lint.size.paragraph: it has max-lines"));
    assert!(s.set_option(PARAGRAPH, "max-lines", Value::Ints(vec![1])).unwrap_err().contains("max-lines of lint.size.paragraph takes a number, not a list of numbers"));
    assert!(s.set_option(PARAGRAPH, "max-lines", Value::Int(0)).unwrap_err().contains("max-lines of lint.size.paragraph must be at least 1, not 0"));
    assert!(s.set_option("lint.size.none", "x", Value::Int(1)).unwrap_err().contains("lint.size.none is not a rule of the linter"));
}

/// `lint.style.magic-number` (off by default): numeric literals of the procedure division other
/// than 0 and 1 and those `allowed` names. Not those of SQL; all styles included.
#[test]
fn magic_number() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9.\n01 B PIC 9.\n01 ARR PIC X OCCURS 10.\nPROCEDURE DIVISION.\n    MOVE 0 TO A.\n    MOVE 1 TO B.\n    MOVE 5 TO A.\n    ADD 100 TO A.\n    COMPUTE B = A + 2.5.\n    MOVE ARR(3) TO A.\n    PERFORM 3 TIMES\n        DISPLAY 1\n    END-PERFORM.\n    EXEC SQL UPDATE T SET X = 9 WHERE Y = 1 END-EXEC.\n    STOP RUN.\n";
    let ours = |found: Vec<(i32, &'static str, Severity)>| found.into_iter().filter(|f| f.1 == MAGIC_NUMBER).map(|f| (f.0, f.2)).collect::<Vec<_>>();
    assert_eq!(ours(lint(source)), []);
    let w = Severity::Warning;
    assert_eq!(ours(lint_with(source, &[(MAGIC_NUMBER, "warning")])), [(11, w), (12, w), (13, w), (14, w), (15, w)]);
    let allowed = [(MAGIC_NUMBER, "allowed", Value::Ints(vec![100, 3]))];
    assert_eq!(ours(lint_options(source, &[(MAGIC_NUMBER, "warning")], &allowed)), [(11, w), (13, w)]);
}

/// `lint.size.nesting`: statements nested deeper than `max-depth`, which is 5 unless set. IF,
/// EVALUATE, inline PERFORM and SEARCH nest; a PERFORM of a procedure does not.
#[test]
fn nesting() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9.\nPROCEDURE DIVISION.\n    IF A = 1\n        IF A = 2\n            IF A = 3\n                IF A = 4\n                    DISPLAY 'X'\n                END-IF\n            END-IF\n        END-IF\n    END-IF.\n    EVALUATE A\n        WHEN 1\n            PERFORM VARYING A FROM 1 BY 1 UNTIL A > 2\n                DISPLAY A\n            END-PERFORM\n    END-EVALUATE.\n    PERFORM P1.\n    STOP RUN.\nP1.\n    EXIT.\n";
    let ours = |found: Vec<(i32, &'static str, Severity)>| found.into_iter().filter(|f| f.1 == NESTING).map(|f| (f.0, f.2)).collect::<Vec<_>>();
    assert_eq!(ours(lint(source)), []);
    assert_eq!(ours(lint_options(source, &[], &[(NESTING, "max-depth", Value::Int(3))])), [(10, Severity::Warning)]);
    assert_eq!(ours(lint_options(source, &[(NESTING, "error")], &[(NESTING, "max-depth", Value::Int(2))])), [(9, Severity::Error)]);
    // EVALUATE (1) and the inline PERFORM (2) are deeper than 1.
    assert_eq!(ours(lint_options(source, &[], &[(NESTING, "max-depth", Value::Int(1))])), [(8, Severity::Warning), (18, Severity::Warning)]);
}

/// `lint.size.paragraph`: a paragraph with more lines than `max-lines`, 100 unless set. The lines
/// are from its header to its last token, as in the source.
#[test]
fn long_paragraph() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN.\n    DISPLAY 'A'.\n    DISPLAY 'B'.\n    DISPLAY 'C'.\n    DISPLAY 'D'.\n    DISPLAY 'E'.\n    STOP RUN.\n";
    let ours = |found: Vec<(i32, &'static str, Severity)>| found.into_iter().filter(|f| f.1 == PARAGRAPH).map(|f| (f.0, f.2)).collect::<Vec<_>>();
    assert_eq!(ours(lint(source)), []);
    assert_eq!(ours(lint_options(source, &[], &[(PARAGRAPH, "max-lines", Value::Int(5))])), [(4, Severity::Warning)]);
    assert_eq!(ours(lint_options(source, &[(PARAGRAPH, "info")], &[(PARAGRAPH, "max-lines", Value::Int(3))])), [(4, Severity::Info)]);
}

/// `lint.sql.unchecked`: embedded SQL with no WHENEVER SQLERROR in effect which branches, performs
/// or stops, and with no test of SQLCODE or SQLSTATE which control reaches before the next SQL.
/// WHENEVER SQLERROR CONTINUE is none; a test in the next statement, or by EVALUATE, is one.
#[test]
fn sql_unchecked() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X.\nPROCEDURE DIVISION.\n    EXEC SQL SELECT A INTO :A FROM T WHERE X = 1 END-EXEC.\n    EXEC SQL WHENEVER SQLERROR GOTO SQL-ERR END-EXEC.\n    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    EXEC SQL WHENEVER SQLERROR CONTINUE END-EXEC.\n    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    IF SQLCODE NOT = 0 DISPLAY 'ERR' END-IF.\n    EXEC SQL WHENEVER SQLERROR CONTINUE END-EXEC.\n    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    EVALUATE SQLCODE\n        WHEN 0 CONTINUE\n        WHEN OTHER DISPLAY 'E'\n    END-EVALUATE.\n    EXEC SQL WHENEVER SQLERROR STOP END-EXEC.\n    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    STOP RUN.\nSQL-ERR.\n    DISPLAY 'ERROR'.\n    STOP RUN.\n";
    let ours = |found: Vec<(i32, &'static str, Severity)>| found.into_iter().filter(|f| f.1 == UNCHECKED).map(|f| (f.0, f.2)).collect::<Vec<_>>();
    assert_eq!(ours(lint(source)), [(7, Severity::Warning), (11, Severity::Warning)]);
    assert_eq!(ours(lint_with(source, &[(UNCHECKED, "off")])), []);
    // An unchecked statement turns the rule off with a comment.
    let quiet = source.replace("    EXEC SQL WHENEVER SQLERROR CONTINUE END-EXEC.\n    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC.\n    EXEC SQL DELETE", "    EXEC SQL WHENEVER SQLERROR CONTINUE END-EXEC.\n    EXEC SQL DELETE FROM T WHERE X = 1 END-EXEC. *> cobaltite-lint: allow lint.sql.unchecked\n    EXEC SQL DELETE");
    assert_eq!(ours(lint(&quiet)), [(7, Severity::Warning)]);
}

/// `lint.flow.go-to-out-of-range`: a GO TO from a paragraph inside the range of a PERFORM which
/// can run, to a procedure outside the range. Inside the range, or outside any PERFORM, is fine.
#[test]
fn go_to_out_of_range() {
    let ours = |source: &str| {
        lint(source).into_iter().filter(|f| f.1 == GO_TO_OUT_OF_RANGE).map(|f| (f.0, f.2)).collect::<Vec<_>>()
    };
    let out = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN.\n    PERFORM P1 THRU P2.\n    STOP RUN.\nP1.\n    GO TO P3.\nP2.\n    EXIT.\nP3.\n    EXIT.\n";
    assert_eq!(ours(out), [(8, Severity::Warning)]);
    let inside = out.replace("GO TO P3.", "GO TO P2.").replace("P2.\n    EXIT.", "P2.\n    EXIT.");
    assert_eq!(ours(&inside), []);
    let mainline = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nMAIN.\n    PERFORM P1.\n    GO TO P2.\nP1.\n    EXIT.\nP2.\n    EXIT.\n";
    assert_eq!(ours(mainline), []);
    let depending = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC 9.\nPROCEDURE DIVISION.\nMAIN.\n    PERFORM P1 THRU P2.\n    STOP RUN.\nP1.\n    GO TO P2 P3 DEPENDING ON X.\nP2.\n    EXIT.\nP3.\n    EXIT.\n";
    assert_eq!(ours(depending), [(11, Severity::Warning)]);
    assert_eq!(ours(&out.replace("    GO TO P3.", "    GO TO P3. *> cobaltite-lint: allow lint.flow.go-to-out-of-range")), []);
}
