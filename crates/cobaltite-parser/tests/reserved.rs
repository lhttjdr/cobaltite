//! Reserved words which are changed, as with `-freserved` and `-fnot-reserved` of cobc and
//! the directives `ADDRSV`, `ADDSYN`, `MAKESYN` and `OVERRIDE`. What cobc 3.2 does was
//! measured with it.

use std::collections::BTreeMap;

use cobaltite_grammars::dialects::Word;
use cobaltite_parser::{CobolParser, Dialect, ParseResults, ParserConfig, SourceFormat};

fn gc(words: &[(&str, Word)]) -> Dialect {
    let words: BTreeMap<String, Word> = words.iter().map(|(w, x)| (w.to_string(), x.clone())).collect();
    Dialect::from_name("GC").unwrap().with_words(&words).unwrap()
}

fn parse(source: &str, dialect: Dialect) -> ParseResults {
    let config = ParserConfig { format: SourceFormat::FIXED, dialect: Some(dialect), strict: Some(dialect), ..Default::default() };
    CobolParser::new(config).unwrap().parse_string(source)
}

fn program(before: &str, data: &str, statements: &str) -> String {
    // A directive has its $ in the indicator area.
    let lines = |text: &str, indent: &str| text.lines().map(|l| format!("{}{l}\n", if l.starts_with('$') { "      " } else { indent })).collect::<String>();
    format!(
        "{}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. prog.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{}       PROCEDURE DIVISION.\n{}           STOP RUN.\n",
        lines(before, "      "),
        lines(data, "       "),
        lines(statements, "           ")
    )
}

fn warnings(r: &ParseResults) -> Vec<String> {
    r.warnings.iter().map(|w| w.text.clone()).collect()
}

#[test]
fn aliases() {
    let alias = |w: &str| Word::Alias(w.into());
    // The test "overriding default words" of cobc 3.2.
    let source = program("", "", "COMP-1 \"Hello, world!\"\nDISPLAY \"Hello, world!\".");
    assert!(!parse(&source, gc(&[])).valid);
    let r = parse(&source, gc(&[("COMP-1", alias("DISPLAY"))]));
    assert!(r.valid, "{:?}", r.errors);
    // Everywhere: COMP-1 is the usage DISPLAY then.
    let source = program("", "01 X PIC 9(3) COMP-1 VALUE 5.", "FOO X");
    let r = parse(&source, gc(&[("COMP-1", alias("DISPLAY")), ("FOO", alias("DISPLAY"))]));
    assert!(r.valid, "{:?}", r.errors);
    let tree = r.tree.unwrap();
    assert!(tree.all_text().contains("DISPLAY X"), "{}", tree.all_text());
    // Only whole words.
    let source = program("", "01 FOO-BAR PIC X.", "DISPLAY FOO-BAR");
    assert!(parse(&source, gc(&[("FOO", alias("DISPLAY"))])).valid);
    // It has to stand for a word which GnuCOBOL reserves.
    let words: BTreeMap<String, Word> = [("FOO".to_string(), alias("NOSUCH"))].into();
    assert!(Dialect::from_name("GC").unwrap().with_words(&words).is_err());
}

#[test]
fn reserved_and_not() {
    let source = program("", "01 file PIC X.\n01 hello PIC X.", "MOVE 'A' TO file");
    assert_eq!(warnings(&parse(&source, gc(&[]))), ["file is a reserved word of GnuCOBOL."]);
    let changed = gc(&[("FILE", Word::NotReserved), ("HELLO", Word::Reserved)]);
    assert_eq!(warnings(&parse(&source, changed)), ["hello is a reserved word of GnuCOBOL."]);
    assert_eq!((changed.reserves("file"), changed.reserves("HELLO"), changed.reserves("MOVE")), (Some(false), Some(true), Some(true)));
}

#[test]
fn directives() {
    let source = program("$SET ADDSYN \"DISPLAY\" = \"FOO\"\n$SET ADDRSV \"HELLO\"", "01 X PIC X.\n01 hello PIC X.", "FOO X\nDISPLAY X");
    let r = parse(&source, gc(&[]));
    assert!(r.valid, "{:?}", r.errors);
    assert_eq!(warnings(&r), ["hello is a reserved word of GnuCOBOL."]);
    // Only from where it is.
    let source = program("", "01 X PIC X.", "FOO X\n$SET ADDSYN \"DISPLAY\" = \"FOO\"\nFOO X");
    assert!(!parse(&source, gc(&[])).valid);
    let source = program("", "01 X PIC X.", "DISPLAY X\n$SET ADDSYN \"DISPLAY\" = \"FOO\"\nFOO X");
    assert!(parse(&source, gc(&[])).valid);
    // DISPLAY is a name after OVERRIDE, and MOVE stands for DISPLAY after MAKESYN.
    let source = program("$SET OVERRIDE \"DISPLAY\" = \"FOO\"", "01 DISPLAY PIC X.", "FOO DISPLAY");
    let r = parse(&source, gc(&[]));
    assert!(r.valid && r.warnings.is_empty(), "{:?} {:?}", r.errors, r.warnings);
    let source = program("$SET MAKESYN \"MOVE\" = \"DISPLAY\"", "01 X PIC X.\n01 Y PIC X.", "DISPLAY X TO Y\nMOVE X TO Y");
    assert!(parse(&source, gc(&[])).valid);
    // What cobc refuses.
    for (directive, problem) in [
        ("$SET ADDSYN \"DISPLAY\" = \"MOVE\"", "'MOVE' is already reserved"),
        ("$SET ADDSYN \"NOSUCH\" = \"FOO\"", "'NOSUCH' is not a default reserved word, so cannot be aliased"),
        ("$SET MAKESYN \"MOVE\" = \"EXAMINE\"", "'EXAMINE' is not a reserved word"),
    ] {
        let r = parse(&program(directive, "", "CONTINUE"), gc(&[]));
        assert!(!r.valid);
        assert_eq!(r.errors.iter().map(|e| e.text.as_str()).collect::<Vec<_>>(), [problem]);
    }
    // Only GnuCOBOL.
    let source = program("$SET ADDSYN \"DISPLAY\" = \"FOO\"", "01 X PIC X.", "FOO X");
    let mf = Dialect::from_name("MF").unwrap();
    assert!(!parse(&source, mf).valid);
}
