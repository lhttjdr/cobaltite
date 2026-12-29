//! The rules, their settings and suppression by comments (docs/using/lint.md): the registry tests
//! and the tests which belong to no group.

mod common;
use common::*;
use std::collections::HashSet;
use cobaltite_lint::*;
use cobaltite_parser::SourceFormat;
use cobaltite_semantics::remarks as ids;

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

/// The tables of docs/using/lint.md, in each language, have each rule with its code, name, default and source, so that they
/// cannot drift from the tool.
#[test]
fn the_docs_have_the_rules() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    for doc in ["using/lint.md", "zh/using/lint.md", "ja/using/lint.md"] {
        let text = std::fs::read_to_string(root.join(doc)).unwrap();
        // The rows of the tables: | `CODE` | `name` | default | source | what | basis |. Other
        // tables in the page, such as the validation table, have no `lint.` name in that column.
        let rows: Vec<Vec<&str>> = text
            .lines()
            .filter(|l| l.starts_with("| `") && l[3..].starts_with(|c: char| c.is_ascii_uppercase()))
            .map(|l| l.split('|').map(str::trim).collect::<Vec<_>>())
            .filter(|row| row.get(2).is_some_and(|c| c.starts_with("`lint.")))
            .collect();
        for r in RULES {
            let code = format!("`{}`", r.code);
            let row = rows.iter().find(|row| row[1] == code);
            let row = row.unwrap_or_else(|| panic!("{doc} has no row for {}", r.code));
            assert_eq!(row[2], format!("`{}`", r.id), "{doc}: the name of {}", r.code);
            assert_eq!(row[3], r.default.name(), "{doc}: the default of {}", r.code);
            assert_eq!(row[4], r.source, "{doc}: the source of {}", r.code);
        }
        assert_eq!(rows.len(), RULES.len(), "{doc}: a row for each rule, and no other");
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

/// Each rule has a code: the three letters of its group and three digits, each code once, the
/// digits of a group from 001 without gaps; and a source of [`SOURCES`] (docs/using/lint.md, Rules).
#[test]
fn codes_and_sources() {
    let mut seen = HashSet::new();
    for r in RULES {
        assert!(seen.insert(r.code), "{} twice", r.code);
        let (prefix, digits) = r.code.split_at(3);
        let group = GROUPS.iter().find(|(p, _)| *p == prefix).unwrap_or_else(|| panic!("{}: no group {prefix}", r.code));
        assert_eq!(group.1, r.group(), "{}: the group of {}", r.code, r.id);
        assert!(digits.len() == 3 && digits.chars().all(|c| c.is_ascii_digit()), "{}", r.code);
        assert!(SOURCES.contains(&r.source), "{}: source {}", r.code, r.source);
    }
    for (prefix, _) in GROUPS {
        let mut numbers: Vec<u32> = RULES.iter().filter(|r| r.code.starts_with(prefix)).map(|r| r.code[3..].parse().unwrap()).collect();
        numbers.sort();
        assert_eq!(numbers, (1..=numbers.len() as u32).collect::<Vec<_>>(), "{prefix}");
    }
    // A rule by its name or code, in any case; the start of codes selects several.
    assert_eq!(rule("SQL003").map(|r| r.id), Some(NO_WHERE));
    assert_eq!(rule("sql003").map(|r| r.id), Some(NO_WHERE));
    assert_eq!(rule(NO_WHERE).map(|r| r.code), Some("SQL003"));
    let sql: Vec<&str> = select("SQL").unwrap().iter().map(|r| r.code).collect();
    assert_eq!(sql, ["SQL001", "SQL002", "SQL003", "SQL004", "SQL005", "SQL006", "SQL007", "SQL008", "SQL009"]);
    assert_eq!(select("sql00").unwrap().len(), 9);
    assert!(select("SQL1").is_err() && select("SQ").is_err() && select("lint.sql").is_err());
    // A source sets all of its rules.
    let mut s = Settings::default();
    s.set_source("style", "off").unwrap();
    assert!(RULES.iter().filter(|r| r.source == "style").all(|r| s.severity(r.id) == Severity::Off));
    assert_eq!(s.severity(ALTER), Severity::Warning);
    s.set("SQL003", "error").unwrap();
    assert_eq!(s.severity(NO_WHERE), Severity::Error);
    assert!(s.set_source("taste", "off").unwrap_err().contains("taste is not a source of rules"));
}

/// FML-082: a comment for a rule which the settings have off is not stale; once the rule is on, it is, if it turns off
/// nothing.
#[test]
fn suppression_of_a_rule_which_is_off() {
    let source = |statement: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nP1.\n*> cobaltite-lint: allow-next FLW003\n    {statement}.\nP2.\n    STOP RUN.\n");
    let of_comment = |statement: &str, set: &[(&str, &str)]| lint_with(&source(statement), set).into_iter().filter(|f| f.1 == UNUSED_ALLOW || f.1 == GO_TO).map(|f| (f.0, f.1)).collect::<Vec<_>>();
    assert_eq!(of_comment("GO TO P2", &[]), []);
    assert_eq!(of_comment("GO TO P2", &[(GO_TO, "warning")]), []);
    assert_eq!(of_comment("DISPLAY 'A'", &[]), []);
    assert_eq!(of_comment("DISPLAY 'A'", &[(GO_TO, "warning")]), [(5, UNUSED_ALLOW)]);
}
