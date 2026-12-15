//! Where errors point.

use std::rc::Rc;

use cobaltite_core::grammar::Grammars;
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};

thread_local! {
    static GRAMMARS: Rc<Grammars> = Rc::new(cobaltite_grammars::build_grammars().0);
}

/// The places of the errors, as line:column.
fn errors(source: &str, keep_tokens: bool) -> Vec<String> {
    let config = ParserConfig { format: SourceFormat::FIXED, keep_tokens, ..Default::default() };
    let r = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_string(source));
    assert!(!r.valid);
    r.errors.iter().map(|e| e.position().map_or("-".into(), |p| format!("{}:{}", p.linenumber, p.position_in_line))).collect()
}

/// The parse went on past the program text which is left after what it
/// accepted: the error is where it got furthest, whether or not the tokens
/// are kept.
#[test]
fn the_furthest_place_with_or_without_tokens() {
    let source = "       IDENTIFICATION DIVISION.\n\
                  \x20      PROGRAM-ID. T.\n\
                  \x20      PROCEDURE DIVISION.\n\
                  \x20          IF A = 1\n\
                  \x20             DISPLAY \"A\"\n\
                  \x20          ELSE ELSE ELSE\n";
    assert_eq!(errors(source, true), ["6:17"]);
    assert_eq!(errors(source, false), ["6:17"]);
}
