//! Reserved words which are changed, as with `-freserved` and `-fnot-reserved` of cobc and
//! the directives `ADDRSV`, `ADDSYN`, `MAKESYN` and `OVERRIDE`. What cobc 3.2 does was
//! measured with it.

use std::collections::BTreeMap;

use cobaltite_grammars::dialects::Word;
use cobaltite_parser::{CobolParser, Dialect, Directives, ParseResults, ParserConfig, SourceFormat};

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
    // A word longer than the one which stands for it, as COMP=COMP-3 of -std=gcos.
    let source = program("", "01 X PIC 9(3) COMP VALUE 5.", "DISPLAY X");
    let r = parse(&source, gc(&[("COMP", alias("COMP-3"))]));
    assert!(r.valid, "{:?}", r.errors);
    assert!(r.tree.unwrap().all_text().contains("COMP-3 VALUE"));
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
    assert!(parse(&source, mf).valid, "{:?}", parse(&source, mf).errors);
}

/// The pages of `ADDRSV`, `ADDSYN`, `MAKESYN`, `OVERRIDE` and `REMOVE` in the manual of Visual
/// COBOL 11.0 (HRCDRHCDIR12, 13, 4C, 50 and 5L) and of Server Express 2.0 (`cyadir.htm`). Not
/// compared with the compiler.
#[test]
fn directives_of_micro_focus() {
    let mf = Dialect::from_name("MF").unwrap();
    let errors = |r: &ParseResults| r.errors.iter().map(|e| e.text.clone()).collect::<Vec<_>>();
    let source = program("$SET ADDSYN \"DISPLAY\" = \"FOO\"", "01 X PIC X.", "FOO X");
    let r = parse(&source, mf);
    assert!(r.valid && r.warnings.is_empty(), "{:?} {:?}", r.errors, r.warnings);
    // One or more words in ADDRSV and REMOVE.
    let source = program("$SET ADDRSV \"HELLO\" \"WORLD\"", "01 X PIC X.\n01 hello PIC X.\n01 world PIC X.", "DISPLAY X");
    let r = parse(&source, mf);
    assert!(r.valid, "{:?}", r.errors);
    assert_eq!(warnings(&r), ["hello is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 12.0 (MFLEVEL 24).", "world is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 12.0 (MFLEVEL 24)."]);
    let source = program("$SET REMOVE \"HELLO\" \"WORLD\"", "01 HELLO PIC X.\n01 WORLD PIC X.", "MOVE 'A' TO HELLO\nMOVE 'B' TO WORLD");
    let r = parse(&source, mf);
    assert!(r.valid && r.warnings.is_empty(), "{:?} {:?}", r.errors, r.warnings);
    // MAKESYN makes the second stand for the first; OVERRIDE also lets the first be a name.
    let source = program("$SET MAKESYN \"MOVE\" = \"DISPLAY\"", "01 X PIC X.\n01 Y PIC X.", "DISPLAY X TO Y\nMOVE X TO Y");
    assert!(parse(&source, mf).valid);
    let source = program("$SET OVERRIDE \"DISPLAY\" = \"FOO\"", "01 DISPLAY PIC X.", "FOO DISPLAY");
    let r = parse(&source, mf);
    assert!(r.valid && r.warnings.is_empty(), "{:?} {:?}", r.errors, r.warnings);
    // OVERRIDE takes more than one pair.
    let source = program("$SET OVERRIDE \"DISPLAY\" = \"FOO\" \"MOVE\" = \"BAR\"", "01 DISPLAY PIC X.\n01 MOVE PIC X.", "FOO DISPLAY\nBAR MOVE");
    let r = parse(&source, mf);
    assert!(r.valid && r.warnings.is_empty(), "{:?} {:?}", r.errors, r.warnings);
    // What the manual wants, and what is wrong.
    for (directive, problem) in [
        ("$SET ADDSYN \"DISPLAY\"=\"FOO\"", "the equals sign of ADDSYN must be surrounded by spaces"),
        // The example of the command line of cob on its page has two, its syntax one (HRCDRHCDIR13).
        ("$SET ADDSYN \"DISPLAY\" == \"FOO\"", "ADDSYN has one equals sign between its words, not == (HRCDRHCDIR13: \"rsv-word\" = \"user-word\")"),
        ("$SET ADDSYN \"DISPLAY\" = \"MOVE\"", "'MOVE' is already reserved"),
        ("$SET ADDSYN \"NOSUCH\" = \"FOO\"", "'NOSUCH' is not a reserved word"),
        ("$SET MAKESYN \"MOVE\" = \"FOO\"", "'FOO' is not a reserved word"),
        ("$SET OVERRIDE \"NOSUCH\" = \"FOO\"", "'NOSUCH' is not a reserved word"),
        ("$SET ADDSYN \"DISPLAY\"", "ADDSYN needs \"word\" = \"word\""),
        ("$SET ADDRSV", "ADDRSV needs a word in quotes"),
    ] {
        let r = parse(&program(directive, "", "CONTINUE"), mf);
        assert!(!r.valid, "{directive}");
        assert_eq!(errors(&r), [problem], "{directive}");
    }
    // From outside the source, as ADDSYN here, and what is wrong with it.
    let outside = |line: &str| Directives::gather(&std::env::temp_dir(), None, None, &[line.to_string()]).unwrap();
    let d = mf.with_outside(&outside("ADDSYN \"DISPLAY\" = \"FOO\"")).unwrap();
    assert!(parse(&program("", "01 X PIC X.", "FOO X"), d).valid);
    assert_eq!(mf.with_outside(&outside("ADDSYN \"NOSUCH\" = \"FOO\"")).unwrap_err(), "'NOSUCH' is not a reserved word");
    // The words of the rules, [names.words], are for Micro Focus too.
    let words: BTreeMap<String, Word> = [("FOO".to_string(), Word::Alias("DISPLAY".into()))].into();
    let d = mf.with_words(&words).unwrap();
    let r = parse(&program("", "01 X PIC X.", "FOO X"), d);
    assert!(r.valid && r.warnings.is_empty(), "{:?} {:?}", r.errors, r.warnings);
}

fn with_list(list: &'static str, words: &[(&str, Word)]) -> Dialect {
    let words: BTreeMap<String, Word> = words.iter().map(|(w, x)| (w.to_string(), x.clone())).collect();
    let rules = cobaltite_grammars::dialects::Rules { reserved_words: Some(list), words, ..Default::default() };
    Dialect::from_name("GC").unwrap().with_rules(&rules).unwrap()
}

/// `-freserved-words` of cobc 3.2: the list of `cobc --list-reserved` with it. Measured: SCREEN
/// is a name and END-DISPLAY no keyword with the list of the standard of 1985.
#[test]
fn lists_of_words() {
    let source = program("", "01 SCREEN PIC X.\n01 X PIC X.", "DISPLAY X END-DISPLAY");
    assert_eq!(warnings(&parse(&source, gc(&[]))), ["SCREEN is a reserved word of GnuCOBOL."]);
    let cobol85 = with_list("cobol85", &[]);
    assert_eq!(warnings(&parse(&source, cobol85)), ["END-DISPLAY is no reserved word of GnuCOBOL with these rules, so it cannot be used as one."]);
    assert_eq!((cobol85.reserves("SCREEN"), cobol85.reserves("DISPLAY")), (Some(false), Some(true)));
    // As without the option.
    assert_eq!(with_list("default", &[]), gc(&[]));
    // The words come after the list.
    assert_eq!(with_list("cobol85", &[("SCREEN", Word::Reserved)]).reserves("SCREEN"), Some(true));
}

/// Measured with cobc 3.2: a word which -fnot-reserved frees is no keyword.
#[test]
fn freed_keywords() {
    let source = program("", "01 X PIC X.", "DISPLAY X\nMOVE ZEROS TO X");
    let r = parse(&source, gc(&[("DISPLAY", Word::NotReserved)]));
    assert_eq!(warnings(&r), ["DISPLAY is no reserved word of GnuCOBOL with these rules, so it cannot be used as one."]);
    // As a name it is fine.
    let source = program("", "01 DISPLAY PIC X.", "MOVE 'A' TO DISPLAY");
    assert_eq!(warnings(&parse(&source, gc(&[("DISPLAY", Word::NotReserved)]))), [""; 0]);
}

/// They are options of cobc, and the syntax which they give is that of GnuCOBOL.
#[test]
fn only_for_gnucobol() {
    let words: BTreeMap<String, Word> = [("FOO".to_string(), Word::Reserved)].into();
    let error = Dialect::from_name("IBM").unwrap().with_words(&words).unwrap_err();
    assert_eq!(error, "not supported: [names.words] for IBM Enterprise COBOL for z/OS 6.4, as these are options of cobc, and only GnuCOBOL has its syntax");
    let rules = cobaltite_grammars::dialects::Rules { reserved_words: Some("ibm"), ..Default::default() };
    assert!(Dialect::from_name("MF").unwrap().with_rules(&rules).is_err());
}

/// Measured with cobc 3.2: it does not compile anything with two directives on one line.
#[test]
fn two_directives_on_one_line() {
    let errors = |r: &ParseResults| r.errors.iter().map(|e| e.text.clone()).collect::<Vec<_>>();
    for line in ["$SET ODOSLIDE $SET ADDRSV \"HELLO\"", " >>SET ODOSLIDE >>SET ADDRSV \"HELLO\"", " >>DEFINE A 1 >>DEFINE B 2", "$SET ODOSLIDE >>SET ADDRSV \"HELLO\""] {
        let r = parse(&program(line, "01 X PIC X.", "DISPLAY X"), gc(&[]));
        assert!(!r.valid, "{line}");
        assert_eq!(errors(&r), ["line 1: a second directive on the line of one, which cobc 3.2 does not compile"], "{line}");
    }
    for line in ["$SET ODOSLIDE ADDRSV \"HELLO\"", " >>SET ODOSLIDE *> >>SET X", "$SET CONSTANT A \"$X >>Y\""] {
        let r = parse(&program(line, "01 X PIC X.", "DISPLAY X"), gc(&[]));
        assert!(r.valid, "{line}: {:?}", r.errors);
    }
}

/// ACU-UNDERSCORE of Micro Focus (GUID-EBF6F038): underscores in COBOL words are hyphens, also
/// in reserved words, but not in literals nor between EXEC and END-EXEC.
#[test]
fn underscores_as_hyphens() {
    let mf = Dialect::from_name("MF").unwrap();
    let statements = "DISPLAY WS_A 'B_C'\nEXEC SQL SELECT X_Y INTO :WS_A FROM T_Z END-EXEC\nMOVE WS_A TO WS-A.";
    let text = |before: &str| {
        let r = parse(&program(before, "01 WS_A PIC X.", statements), mf);
        assert!(r.valid, "{:?}", r.errors);
        r.tree.unwrap().all_text()
    };
    let on = text("$SET ACU-UNDERSCORE");
    assert!(on.contains("01 WS-A PIC X") && on.contains("DISPLAY WS-A 'B_C'") && on.contains("MOVE WS-A TO WS-A"), "{on}");
    assert!(on.contains("SELECT X_Y INTO :WS_A FROM T_Z"), "{on}");
    let off = text("");
    assert!(off.contains("01 WS_A PIC X") && off.contains("MOVE WS_A TO WS-A"), "{off}");
    assert!(text("$SET ACU-UNDERSCORE NOACU-UNDERSCORE").contains("01 WS_A PIC X"));
    let dialect = text("$SET DIALECT\"ACU\"");
    assert!(dialect.contains("01 WS-A PIC X"), "{dialect}");
    // WORKING_STORAGE is WORKING-STORAGE.
    let source = program("$SET ACU-UNDERSCORE", "", "STOP RUN.").replace("WORKING-STORAGE", "WORKING_STORAGE");
    assert!(parse(&source, mf).valid);
}

/// The program text of the tree, as the names in it are read, and the warnings; `before` is `$SET ...` or nothing.
fn cut(before: &str, data: &str, statements: &str, dialect: Dialect) -> (String, Vec<String>) {
    let source = program(before, data, statements);
    let r = parse(&source, dialect);
    assert!(r.valid, "{:?}\n{source}", r.errors);
    let told = warnings(&r).into_iter().filter(|w| w.contains("of a name count with")).collect();
    (r.tree.unwrap().program_text(), told)
}

/// IDENTIFIERLEN of Micro Focus (GUID-E0DE015B): a longer word is "a name consisting of the first nn characters" (COBCH1006),
/// with one warning for each, and the tree still has all of it. Not cut: literals, pictures, comment entries, words of EXEC
/// SQL but host variables and the paragraphs of WHENEVER. "128" is the default, ACU sets "62" (GUID-338E190E), and releases
/// before 2.1 do not have the directive.
#[test]
fn words_longer_than_identifierlen_guid_e0de015b() {
    let mf = Dialect::from_name("MF").unwrap();
    let kept = "CUSTOMER-BALANCE-OF-LAST-MONTH";
    let long = format!("{kept}-2024");
    let set = "$SET IDENTIFIERLEN\"30\"";
    let data = format!("01 {long} PIC X(4).\n01 P PIC XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX.\n01 Q PICTURE IS XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX.");
    let (text, told) = cut(set, &data, &format!("DISPLAY {long}\n '{long}'\nMOVE {kept}-2025 TO P."), mf);
    assert!(text.contains(&format!("01 {kept} PIC X(4)")) && text.contains(&format!("DISPLAY {kept}")) && text.contains(&format!("'{long}'")) && text.contains(&format!("MOVE {kept} TO P")), "{text}");
    assert_eq!(text.matches(&"X".repeat(35)).count(), 2, "{text}");
    let warning = |word: &str| format!("the word {word} is taken as {kept}, as only 30 bytes of a name count with IDENTIFIERLEN\"30\" (GUID-E0DE015B)");
    assert_eq!(told, [warning(&long), warning(&format!("{kept}-2025"))]);
    let r = parse(&program(set, &data, "CONTINUE."), mf);
    assert!(r.tree.unwrap().all_text().contains(&long));

    // A name which goes on on the next line, and one whose last character that counts is a hyphen.
    let source = program(set, &data, &format!("DISPLAY {kept}-20.")).replace("BALANCE-OF-LAST-MONTH-20.", "BAL\n      -    ANCE-OF-LAST-MONTH-20.");
    let r = parse(&source, mf);
    assert!(r.valid, "{:?}\n{source}", r.errors);
    let text = r.tree.unwrap().program_text();
    assert!(text.contains("ANCE-OF-LAST-MONTH") && !text.contains("MONTH-20"), "{text}");
    let (text, _) = cut(set, "01 CUSTOMER-BALANCE-OF-LAST-YEAR-A PIC X.", "DISPLAY CUSTOMER-BALANCE-OF-LAST-YEAR-B.", mf);
    assert!(text.matches("CUSTOMER-BALANCE-OF-LAST-YEAR-").count() == 2 && !text.contains("YEAR-A") && !text.contains("YEAR-B"), "{text}");

    // Comment entries.
    let source = program(set, "", "CONTINUE.").replace("PROGRAM-ID. prog.\n", &format!("PROGRAM-ID. prog.\n       AUTHOR. {long}.\n       SECURITY. {long}.\n"));
    let r = parse(&source, mf);
    assert!(r.valid && warnings(&r).iter().all(|w| !w.contains("of a name count with")), "{:?} {:?}", r.errors, r.warnings);

    // EXEC SQL: host variables and WHENEVER, not the names of the database.
    let statements = format!("EXEC SQL WHENEVER SQLERROR\n GOTO {long} END-EXEC\nEXEC SQL SELECT {long}\n INTO :{long} FROM T\n END-EXEC.");
    let (text, _) = cut(set, &data, &statements, mf);
    assert!(text.contains(&format!("GOTO {kept} END-EXEC")) && text.contains(&format!("SELECT {long}")) && text.contains(&format!("INTO :{kept} FROM")), "{text}");

    // The default, ACU, and the releases without the directive.
    let word = |n: usize| "A".repeat(n);
    let has = |before: &str, n: usize, left: usize, dialect: Dialect| {
        let (text, _) = cut(before, &format!("01\n{}\nPIC X.", word(n)), "CONTINUE.", dialect);
        assert!(text.contains(&word(left)) && !text.contains(&word(left + 1)), "{before} {n}: {text}");
    };
    has("", 64, 64, mf);
    has("$SET DIALECT\"ACU\"", 64, 62, mf);
    has("$SET ACU", 64, 62, mf);
    has("$SET IDENTIFIERLEN\"31\"", 64, 31, mf);
    has("$SET DIALECT\"ACU\" IDENTIFIERLEN\"30\"", 64, 30, mf);
    has("$SET IDENTIFIERLEN(30)", 64, 30, mf);
    assert_eq!(mf.identifier_length(), Some(128));
    for (release, most) in [("MF:VC-2.1", Some(128)), ("MF:VC-12.0", Some(128)), ("MF:SX-4.0-SP2", None), ("MF:LEVEL-11", None), ("GC", None)] {
        assert_eq!(Dialect::from_name(release).unwrap().identifier_length(), most, "{release}");
    }
}

/// "30" counts characters in a source in Shift_JIS (GUID-E0DE015B): names of 20 kanji are not cut, of 31 to 30.
#[test]
fn words_longer_than_identifierlen_in_shift_jis_guid_e0de015b() {
    let mf = Dialect::from_name("MF").unwrap();
    let name = |n: usize, last: &str| format!("{}{last}", "漢".repeat(n - 1));
    cobaltite_core::util::set_thread_source_encoding(Some("Shift_JIS")).unwrap();
    let two_items = |n: usize| cut("$SET IDENTIFIERLEN\"30\"", &format!("01\n{}\nPIC X.\n01 Y REDEFINES\n{}\nPIC X.", name(n, "字"), name(n, "数")), "CONTINUE.", mf);
    let (two, one) = (two_items(20), two_items(31));
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    assert!(two.0.contains(&name(20, "字")) && two.0.contains(&name(20, "数")) && two.1.is_empty(), "{two:?}");
    assert!(!one.0.contains('字') && !one.0.contains('数') && one.0.matches(&"漢".repeat(30)).count() == 2, "{one:?}");
    assert!(one.1.len() == 2 && one.1[0].contains("only 30 characters of a name count"), "{one:?}");
}

/// What is left is not told where the last byte which counts is within a character, nor where no letter is left
/// (GUID-E0DE015B): an error.
#[test]
fn words_longer_than_identifierlen_which_are_refused_guid_e0de015b() {
    let mf = Dialect::from_name("MF").unwrap();
    for (word, why) in [
        (format!("A{}", "漢".repeat(10)), "of which only 30 bytes count with IDENTIFIERLEN\"30\": the last of them is within a character"),
        ("1234567890-1234567890-12345678-A".to_string(), "they are 1234567890-1234567890-12345678, which is no word"),
    ] {
        let config = ParserConfig { format: SourceFormat::FIXED, dialect: Some(mf), executing: true, ..Default::default() };
        let r = CobolParser::new(config).unwrap().parse_string(&program("$SET IDENTIFIERLEN\"30\"", &format!("01 {word} PIC X."), "CONTINUE."));
        assert!(!r.valid && r.errors.iter().any(|e| e.text.contains("line 6: not supported: the word") && e.text.contains(why)), "{word}: {:?}", r.errors);
    }
}

/// ACUCOMMENT of Micro Focus (GUID-200F1867): a line with `|` in its indicator area is a comment
/// line, in free format one with `|` in the first column. `$SET` can turn it on and off anywhere.
#[test]
fn pipe_comments() {
    let mf = Dialect::from_name("MF").unwrap();
    // `|` in the indicator area, column 7, for each line which is only `|...`.
    let with = |before: &str, statements: &str| {
        let source = program(before, "", statements).replace("           |", "      |");
        parse(&source, mf).valid
    };
    assert!(with("$SET ACUCOMMENT", "DISPLAY 'A'\n|NOT COBOL"));
    assert!(!with("", "DISPLAY 'A'\n|NOT COBOL"));
    assert!(with("$SET DIALECT\"ACU\"", "DISPLAY 'A'\n|NOT COBOL"));
    assert!(!with("$SET ACUCOMMENT", "DISPLAY 'A'\n$SET NOACUCOMMENT\n|NOT COBOL"));
    // Only in the indicator area.
    assert!(!with("$SET ACUCOMMENT", "DISPLAY 'A'\nCONTINUE | NOT COBOL"));
    let free = |source: &str| {
        let config = ParserConfig { format: SourceFormat::FREE, dialect: Some(mf), ..Default::default() };
        CobolParser::new(config).unwrap().parse_string(source).valid
    };
    let source = "$SET ACUCOMMENT\nIDENTIFICATION DIVISION.\nPROGRAM-ID. P.\n|NOT COBOL\nPROCEDURE DIVISION.\n  STOP RUN.\n";
    assert!(free(source));
    assert!(!free(&source.replace("$SET ACUCOMMENT\n", "")));
}

/// BY REFERENCE, VALUE and CONTENT start an argument of a section called as a function (GUID-7241BE36
/// of Enterprise Developer 9.0, MF, level 22), never a subscript: the words are reserved in every
/// dialect of Micro Focus (HRLHLHARES01U005), but keywords are only told by where they are. Where the
/// section call is not there, with FLAG"ANS85" or at level 24, BY, VALUE and ID1 were read as three
/// subscripts of a data name PN1, and nothing was reported.
#[test]
fn by_value_is_no_subscript() {
    let mf = Dialect::from_name("MF").unwrap();
    let data = "01 ID1 PIC 9.\n01 ID2 PIC 9.";
    let statement = "MOVE PN1 ( BY VALUE ID1 ) TO ID2.";
    let level22 = Dialect::from_name("MF:LEVEL-22").unwrap();
    let r = parse(&program("", data, statement), level22);
    assert!(r.valid && r.warnings.is_empty(), "{:?} {:?}", r.errors, warnings(&r));
    let xml = r.to_xml(false);
    assert!(!xml.contains("<subscript"), "{xml}");
    // A section called as a function, with BY phrases: 9.0 (GUID-507DB86F), not 10.0 (level 23), and
    // again the English pages of 11.0 and 12.0 (level 24).
    let r = parse(&program("", data, statement), mf);
    assert!(r.valid && r.warnings.is_empty(), "{:?} {:?}", r.errors, warnings(&r));
    let level23 = Dialect::from_name("MF:VC-10.0").unwrap();
    for (before, dialect) in [("$SET FLAG\"ANS85\" FLAGAS\"S\"", level22), ("", level23)] {
        let r = parse(&program(before, data, statement), dialect);
        assert!(!r.valid || !r.warnings.is_empty(), "{before}: {:?}", r.tree.map(|t| t.all_text()));
    }
    // A subscript which is a name is still one.
    let r = parse(&program("", "01 G. 05 ID1 PIC 9 OCCURS 3.\n01 ID2 PIC 9.\n01 IX PIC 9.", "MOVE ID1 ( IX ) TO ID2."), mf);
    assert!(r.valid && r.warnings.is_empty(), "{:?} {:?}", r.errors, warnings(&r));
}