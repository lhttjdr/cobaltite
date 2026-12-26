//! Where errors point.

use std::sync::Arc;

use cobaltite_core::grammar::Grammars;
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};

thread_local! {
    static GRAMMARS: Arc<Grammars> = Arc::new(cobaltite_grammars::build_grammars().0);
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

/// The name of a paragraph with a placeholder which no COPY REPLACING or REPLACE filled in (HRLHLHCOMP02 of Visual COBOL 11.0): the message says so.
#[test]
fn incomplete_parse_at_a_placeholder_which_nothing_filled_in_hrlhlhcomp02() {
    let source = "       IDENTIFICATION DIVISION.\n\
                  \x20      PROGRAM-ID. T.\n\
                  \x20      PROCEDURE DIVISION.\n\
                  \x20      P-(TAG)-X.\n\
                  \x20          DISPLAY \"A\".\n";
    for keep_tokens in [true, false] {
        let config = ParserConfig { format: SourceFormat::FIXED, keep_tokens, ..Default::default() };
        let r = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_string(source));
        assert!(!r.valid);
        let e = &r.errors[0];
        assert!(e.text.starts_with("Incomplete parse.") && e.text.contains(" (TAG) looks like a placeholder which COPY REPLACING or REPLACE fills in"), "{}", e.text);
    }
}

/// "Incomplete parse" is just after the last token which was matched, as in
/// Koopa, which is the period after the name of the paragraph here; the message
/// also tells where the text starts which could not be parsed, a line after.
#[test]
fn incomplete_parse_tells_where_the_text_starts_which_could_not_be_parsed() {
    let source = "       IDENTIFICATION DIVISION.\n\
                  \x20      PROGRAM-ID. T.\n\
                  \x20      PROCEDURE DIVISION.\n\
                  \x20      P1.\n\
                  \x20          ) DISPLAY \"A\".\n";
    for keep_tokens in [true, false] {
        let config = ParserConfig { format: SourceFormat::FIXED, keep_tokens, ..Default::default() };
        let r = GRAMMARS.with(|g| CobolParser::with_grammars(config, g.clone()).unwrap().parse_string(source));
        assert!(!r.valid);
        let e = &r.errors[0];
        assert!(e.text.starts_with("Incomplete parse."), "{}", e.text);
        let at = |p: Option<&cobaltite_core::Position>| p.map(|p| format!("{}:{}", p.linenumber, p.position_in_line));
        assert_eq!(at(e.position()).as_deref(), Some("4:11"));
        assert_eq!(at(e.unparsed_position()).as_deref(), Some("5:12"));
        assert!(e.to_string().ends_with(" The text which could not be parsed starts at 5:12."), "{e}");
    }
}
