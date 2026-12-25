//! Words which GnuCOBOL does not reserve, and which are names wherever cobc 3.2 takes them
//! for names. Measured with cobc 3.2 and `-fsyntax-only`: each word as the name of an item
//! in each of the statements of `STATEMENTS`.

#[path = "../../../apps/cobaltite-cli/tests/parallel/mod.rs"]
mod parallel;

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_parser::{CobolParser, Dialect, ParseResults, ParserConfig, SourceFormat};

/// `@` is the word. Those with arithmetic have numeric items, for cobc, and so have those with
/// `AT @` and `LINE @`.
const STATEMENTS: [&str; 23] = [
    "DISPLAY 'X' @ 'Y'.",
    "DISPLAY @.",
    "MOVE 'A' TO @ DISPLAY B @ B.",
    "MOVE @ TO B @",
    "IF @ = 'A' OR @ DISPLAY @ ELSE MOVE B TO @.",
    "MOVE B TO B E (@).",
    "ADD 1 TO @ B.",
    "COMPUTE B = @ + 1.",
    "PERFORM UNTIL @ = B CALL 'X' USING @ B @ END-PERFORM.",
    "STRING @ DELIMITED BY SIZE B DELIMITED @ INTO @.",
    "ACCEPT @.",
    "DISPLAY B @.",
    "DISPLAY @ B.",
    "ACCEPT @ FROM DATE.",
    "DISPLAY @ UPON SYSOUT.",
    "DISPLAY @ WITH NO ADVANCING.",
    "DISPLAY @ AT 0101.",
    "ACCEPT @ AT 0101.",
    "DISPLAY B AT @.",
    "DISPLAY B @ AT 0101.",
    "DISPLAY B LINE @.",
    "ACCEPT @ WITH UPDATE.",
    "DISPLAY @ WITH BELL.",
];

/// cobc 3.2 has no syntax with these, or only `READY TRACE`.
const ALWAYS_NAMES: &str = "B-EXOR BLINKING BOLD COLOUR CONVERT EJECT END-EXEC END-WAIT EXAMINE EXCEEDS EXECUTE GRID HIGH LOW READY \
                            SERVICE SKIP1 SKIP2 SKIP3 UNDERLINED UNEQUAL ZERO-FILL";

fn parse(source: &str) -> ParseResults {
    let dialect = Dialect::from_name("GC");
    let config = ParserConfig { format: SourceFormat::FREE, dialect, strict: dialect, ..Default::default() };
    CobolParser::new(config).unwrap().parse_string(source)
}

fn program(data: &str, statements: &str) -> String {
    format!("IDENTIFICATION DIVISION. PROGRAM-ID. P.\nDATA DIVISION. WORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\nMAIN.\n{statements}\nSTOP RUN.\n")
}

fn names(tree: &Rc<Tree>, word: &str) -> usize {
    if tree.name() == Some("cobolWord") && tree.program_text() == word {
        return 1;
    }
    tree.children().iter().map(|c| names(c, word)).sum()
}

/// The statements in which `word` is not taken for a name each time.
fn not_names(word: &str) -> Vec<usize> {
    let mut found = Vec::new();
    for (i, statement) in STATEMENTS.iter().enumerate() {
        let picture = match i {
            5..=7 => "9",
            18 | 20 => "9(4)",
            _ => "X",
        };
        let data = format!("01 {word} PIC {picture}. 01 B PIC {picture}. 01 T. 05 E OCCURS 5 PIC {picture}.");
        let statement = statement.replace('@', word);
        let written = format!("{data} {statement}").split([' ', '.', '(', ')', '\n']).filter(|w| *w == word).count();
        let r = parse(&program(&data, &statement));
        if !(r.valid && r.warnings.is_empty() && r.tree.is_some_and(|t| names(&t, word) == written)) {
            found.push(i);
        }
    }
    found
}

#[test]
fn always_names() {
    let words: Vec<&str> = ALWAYS_NAMES.split_whitespace().collect();
    let found = parallel::each(&words, || (), |_, word| not_names(word));
    for (word, found) in words.iter().zip(found) {
        assert_eq!(found, [0usize; 0], "{word}");
    }
}

#[test]
fn ready_trace() {
    let r = parse(&program("01 READY PIC X.", "READY TRACE. MOVE 'A' TO READY. RESET TRACE."));
    assert!(r.valid && r.warnings.is_empty(), "{:?} {:?}", r.errors, r.warnings);
    assert_eq!(names(&r.tree.unwrap(), "READY"), 2);
}

/// Words which cobc 3.2 does not reserve but has in DISPLAY and ACCEPT, and the statements in
/// which it does not take them for names each time. Measured with cobc 3.2 and `-C`: where it
/// compiled, the code of the statement was compared with that for a name which is no word of
/// it, so that DISPLAY 'X' BELL 'Y', in which BELL is the phrase, is not taken for a name.
const SCREEN_WORDS: [(&str, &[usize]); 22] = [
    // cobc also refuses AUTO as an argument of CALL (statement 8), though nowhere else outside
    // DISPLAY and ACCEPT: not followed here.
    ("AUTO", ACCEPTED),
    ("BACKGROUND-COLOR", ALL_OF_SCREENS),
    ("BELL", ALL_OF_SCREENS),
    ("BLINK", ALL_OF_SCREENS),
    ("CONVERSION", ALL_OF_SCREENS),
    ("ERASE", ALL_OF_SCREENS),
    ("FOREGROUND-COLOR", ALL_OF_SCREENS),
    ("FULL", ALL_OF_SCREENS),
    ("HIGHLIGHT", ALL_OF_SCREENS),
    ("LOWER", ACCEPTED),
    ("LOWLIGHT", ALL_OF_SCREENS),
    ("POS", ALL_OF_SCREENS),
    ("PROTECTED", ACCEPTED),
    ("REQUIRED", ACCEPTED),
    ("REVERSE-VIDEO", ALL_OF_SCREENS),
    ("SCROLL", ALL_OF_SCREENS),
    ("SECURE", ALL_OF_SCREENS),
    ("TAB", ALL_OF_SCREENS),
    ("TIME-OUT", ACCEPTED),
    ("TITLE", &[0, 1, 2, 4, 11, 12, 14, 15, 16, 18, 19, 20, 22]),
    ("UNDERLINE", ALL_OF_SCREENS),
    ("UPPER", ACCEPTED),
];

/// All the statements with DISPLAY or ACCEPT.
const ALL_OF_SCREENS: &[usize] = &[0, 1, 2, 4, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22];
/// The item which ACCEPT gets.
const ACCEPTED: &[usize] = &[10, 13, 17, 21];

#[test]
fn words_of_screens() {
    let results = parallel::each(&SCREEN_WORDS, || (), |_, (word, cobc)| (*word, not_names(word), *cobc));
    let wrong: Vec<_> = results
        .into_iter()
        .filter(|(_, here, cobc)| here.as_slice() != *cobc)
        .map(|(word, here, cobc)| format!("{word}: here {here:?}, cobc {cobc:?}"))
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// cobc 3.2 has these phrases in ACCEPT, but not in DISPLAY.
#[test]
fn phrases_only_of_accept() {
    for phrase in ["AUTO", "AUTO-SKIP", "UPPER", "LOWER", "PROTECTED SIZE 1", "REQUIRED", "EMPTY-CHECK", "SECURE", "PROMPT", "UPDATE", "TIME-OUT 5"] {
        let accept = parse(&program("01 B PIC X.", &format!("ACCEPT B AT 0101 WITH {phrase}.")));
        assert!(accept.valid && accept.warnings.is_empty(), "ACCEPT {phrase}: {:?} {:?}", accept.errors, accept.warnings);
        let display = parse(&program("01 B PIC X.", &format!("DISPLAY B AT 0101 WITH {phrase}.")));
        assert!(!display.valid || !display.warnings.is_empty(), "DISPLAY {phrase}");
    }
}
