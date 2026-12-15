//! Words which GnuCOBOL does not reserve, and which are names wherever cobc 3.2 takes them
//! for names. Measured with cobc 3.2 and `-fsyntax-only`: each word as the name of an item
//! in each of the statements of `STATEMENTS`.

use std::rc::Rc;

use cobaltite_core::grammar::Grammars;
use cobaltite_core::trees::Tree;
use cobaltite_parser::{CobolParser, Dialect, ParseResults, ParserConfig, SourceFormat};

thread_local! {
    static GRAMMARS: Rc<Grammars> = Rc::new(cobaltite_grammars::build_grammars().0);
}

/// `W` is the word. Those with arithmetic have numeric items, for cobc.
const STATEMENTS: [&str; 11] = [
    "DISPLAY 'X' W 'Y'.",
    "DISPLAY W.",
    "MOVE 'A' TO W DISPLAY B W B.",
    "MOVE W TO B W",
    "IF W = 'A' OR W DISPLAY W ELSE MOVE B TO W.",
    "MOVE B TO B E (W).",
    "ADD 1 TO W B.",
    "COMPUTE B = W + 1.",
    "PERFORM UNTIL W = B CALL 'X' USING W B W END-PERFORM.",
    "STRING W DELIMITED BY SIZE B DELIMITED W INTO W.",
    "ACCEPT W.",
];

/// cobc 3.2 has no syntax with these, or only `READY TRACE`.
const ALWAYS_NAMES: &str = "B-EXOR BLINKING BOLD COLOUR CONVERT EJECT END-WAIT EXAMINE EXCEEDS GRID HIGH LOW READY \
                            SERVICE SKIP1 SKIP2 SKIP3 UNDERLINED UNEQUAL ZERO-FILL";

fn parse(source: &str) -> ParseResults {
    let dialect = Dialect::from_name("GC");
    let config = ParserConfig { format: SourceFormat::FREE, dialect, strict: dialect, ..Default::default() };
    CobolParser::with_grammars(config, GRAMMARS.with(Rc::clone)).unwrap().parse_string(source)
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
        let picture = if (5..=7).contains(&i) { "9" } else { "X" };
        let data = format!("01 {word} PIC {picture}. 01 B PIC {picture}. 01 T. 05 E OCCURS 5 PIC {picture}.");
        let statement = statement.replace('W', word);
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
    for word in ALWAYS_NAMES.split_whitespace() {
        assert_eq!(not_names(word), [0usize; 0], "{word}");
    }
}

#[test]
fn ready_trace() {
    let r = parse(&program("01 READY PIC X.", "READY TRACE. MOVE 'A' TO READY. RESET TRACE."));
    assert!(r.valid && r.warnings.is_empty(), "{:?} {:?}", r.errors, r.warnings);
    assert_eq!(names(&r.tree.unwrap(), "READY"), 2);
}
