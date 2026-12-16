//! Syntax of Micro Focus which the grammar did not have (kind C of the audit
//! against the manual of Visual COBOL 8.0): it parses, Micro Focus has it, and
//! dialects which do not have it object.

use std::path::PathBuf;
use std::rc::Rc;

use cobaltite_core::grammar::Grammars;
use cobaltite_core::trees::Tree;
use cobaltite_parser::{CobolParser, Dialect, ParseResults, ParserConfig, SourceFormat};

thread_local! {
    static GRAMMARS: Rc<Grammars> = Rc::new(cobaltite_grammars::build_grammars().0);
}

const SAMPLES: [(&str, &str); 10] = [
    ("literals", include_str!("micro_focus/literals.cbl")),
    ("objects", include_str!("micro_focus/objects.cbl")),
    ("divisions", include_str!("micro_focus/divisions.cbl")),
    ("usages", include_str!("micro_focus/usages.cbl")),
    ("headers", include_str!("micro_focus/headers.cbl")),
    ("conditions", include_str!("micro_focus/conditions.cbl")),
    ("statements_a_j", include_str!("micro_focus/statements_a_j.cbl")),
    ("statements_m_z", include_str!("micro_focus/statements_m_z.cbl")),
    ("xml", include_str!("micro_focus/xml.cbl")),
    ("collections", include_str!("micro_focus/collections.cbl")),
];

fn config(dialect: &str, format: SourceFormat) -> ParserConfig {
    let dialect = Some(Dialect::from_name(dialect).unwrap());
    ParserConfig { format, strict: dialect, dialect, ..Default::default() }
}

fn parse(source: &str, config: ParserConfig) -> ParseResults {
    GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_string(source))
}

/// Text which was skipped, as it did not fit the grammar.
fn skipped(tree: &Rc<Tree>, out: &mut Vec<String>) {
    if (tree.is_water() || tree.is_node_named("unknown") || tree.is_node_named("water")) && !tree.program_text().trim().is_empty() {
        out.push(tree.program_text().trim().to_string());
        return;
    }
    for c in tree.children() {
        skipped(&c, out);
    }
}

/// What is wrong with the results, if anything.
fn complaints(r: &ParseResults) -> Vec<String> {
    let mut out: Vec<String> = r.errors.iter().chain(&r.warnings).map(|m| m.to_string()).collect();
    if !r.valid {
        out.push("not valid".into());
    }
    if let Some(t) = &r.tree {
        let mut s = Vec::new();
        skipped(t, &mut s);
        out.extend(s.iter().map(|s| format!("skipped: {s}")));
    }
    out
}

fn count(tree: &Rc<Tree>, name: &str) -> usize {
    usize::from(tree.is_node_named(name)) + tree.children().iter().map(|c| count(c, name)).sum::<usize>()
}

#[test]
fn micro_focus_has_it() {
    for (name, source) in SAMPLES {
        let r = parse(source, config("MF", SourceFormat::FREE));
        assert_eq!(complaints(&r), Vec::<String>::new(), "{name}");
    }
}

#[test]
fn others_do_not() {
    for (name, source) in SAMPLES {
        for dialect in ["IBM", "GC"] {
            let r = parse(source, config(dialect, SourceFormat::FREE));
            assert!(r.valid, "{name} {dialect}: {:?}", r.errors);
            assert!(!r.warnings.is_empty(), "{name} {dialect}");
        }
    }
}

/// What the parts are taken for.
#[test]
fn trees() {
    let tree = |name: &str| {
        let source = SAMPLES.iter().find(|s| s.0 == name).unwrap().1;
        parse(source, config("MF", SourceFormat::FREE)).tree.unwrap()
    };
    let expect = |name: &str, counts: &[(&str, usize)]| {
        let t = tree(name);
        for (node, n) in counts {
            assert_eq!(count(&t, node), *n, "{name}: {node}");
        }
    };
    expect("literals", &[("dbcsStringLiteral", 3)]);
    expect("objects", &[("objectView", 5), ("delegateCombination", 3)]);
    expect("conditions", &[("defaultValue", 1)]);
    expect(
        "statements_a_j",
        &[
            ("acceptScreenFormat", 5),
            ("acceptFromMnemonic", 0),
            ("onOverflow", 1),
            ("onException", 1),
            ("language", 2),
            ("continuationOfStatement", 0),
        ],
    );
    expect(
        "statements_m_z",
        &[("startThread", 3), ("createStatement", 2), ("resetCollectionStatement", 1), ("resetTraceStatement", 1), ("varyingThrough", 3)],
    );
    expect(
        "xml",
        &[("xdFileDescriptionEntry", 3), ("xmlStream", 3), ("documentTypeClause", 1), ("checkValidityClause", 1), ("invokedAs", 1)],
    );
    expect("usages", &[("usageClause", 7)]);
    expect(
        "collections",
        &[
            ("createStatement", 3),
            ("writeStatement", 2),
            ("readStatement", 1),
            ("rewriteStatement", 2),
            ("deleteStatement", 2),
            ("resetCollectionStatement", 1),
        ],
    );
    // COUNT IN is no usage.
    expect("xml", &[("usageClause", 1)]);
}

/// MFCOMMENT, on by default: `*` in the sequence area makes a comment line.
#[test]
fn comments_by_sequence_numbers() {
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n*A COMMENT WHICH STARTS IN COLUMN ONE\n       PROCEDURE DIVISION.\n           STOP RUN.\n";
    assert_eq!(complaints(&parse(source, config("MF", SourceFormat::FIXED))), Vec::<String>::new());
    assert!(!complaints(&parse(source, config("GC", SourceFormat::FIXED))).is_empty());
}

/// With NOMFCOMMENT `*` in the first column is part of the sequence number; `$SET` can turn it
/// off and on anywhere, and DIALECT"ANS85" turns it off (HRCDRHCDIR4F, HRCDRHCDIRB0).
#[test]
fn comments_by_sequence_numbers_set() {
    let source = |set: &str| {
        format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       PROCEDURE DIVISION.\n{set}*00010     STOP RUN.\n           STOP RUN.\n"
        )
    };
    let stops = |set: &str| {
        let r = parse(&source(set), config("MF", SourceFormat::FIXED));
        assert_eq!(complaints(&r), Vec::<String>::new(), "{set}");
        count(r.tree.as_ref().unwrap(), "stopStatement")
    };
    assert_eq!(stops(""), 1);
    assert_eq!(stops("      $SET NOMFCOMMENT\n"), 2);
    assert_eq!(stops("      $SET NO-MF-COMMENT\n"), 2);
    assert_eq!(stops("      $SET NOMFCOMMENT\n      $SET MFCOMMENT\n"), 1);
    assert_eq!(stops("      $SET CONSTANT NOMFCOMMENT \"X\"\n"), 1);
    assert_eq!(stops("      $SET DIALECT\"ANS85\"\n"), 2);
    assert_eq!(stops("      $SET DIALECT\"ANS85\" DIALECT\"MF\"\n"), 1);
    // The names of Visual COBOL 11.0.
    assert_eq!(stops("      $SET NOALTCOMMENT\n"), 2);
    assert_eq!(stops("      $SET DIALECT\"ANS85\" DIALECT\"ROCKET\"\n"), 1);
}

/// `$REGION` and `$END-REGION`, nested, only for the IDE.
#[test]
fn regions() {
    let source = include_str!("micro_focus/regions.cbl");
    assert_eq!(complaints(&parse(source, config("MF", SourceFormat::FIXED))), Vec::<String>::new());
}

/// The program is incomplete, rather than having the names of the copybook.
#[test]
fn copy_prefixing_is_refused() {
    let dir = std::env::temp_dir().join(format!("cobaltite-micro-focus-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("BOOK.CPY"), "01 A PIC X.\n").unwrap();
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nCOPY BOOK PREFIXING ZZ SUFFIXING Y.\nPROCEDURE DIVISION.\n    STOP RUN.\n";
    let paths: Vec<PathBuf> = vec![dir.clone()];
    let r = parse(source, ParserConfig { preprocessing: true, copybook_paths: paths, ..config("MF", SourceFormat::FREE) });
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(r.preprocessing_problems, ["not supported: PREFIXING and SUFFIXING of COPY BOOK"]);
    assert!(r.valid, "{:?}", r.errors);
}

/// A screen item has USAGE DISPLAY or DISPLAY-1 (HRLHLHPDF50V). Other usages, and words
/// which no clause takes, are not taken for usages of Micro Focus.
#[test]
fn usages_of_screen_items() {
    let source = include_str!("micro_focus/screens.cbl");
    let r = parse(source, config("MF", SourceFormat::FREE));
    assert!(r.valid, "{:?}", r.errors);
    let words: Vec<String> = r.warnings.iter().map(|w| w.token.as_ref().unwrap().text().to_string()).collect();
    // PROTECTED and BACK are phrases of ACCEPT and DISPLAY, which no screen item has (HRLHLHPDF501).
    assert_eq!(words, ["USAGE", "AUTOTERMINATE", "PROTECTED", "LEFT", "BACK"]);
    let tree = r.tree.unwrap();
    // LEFT is still taken for one, with the warning above.
    assert_eq!(count(&tree, "usageClause"), 5);
    assert_eq!(count(&tree, "screenEntryPhrase"), 3);
}
