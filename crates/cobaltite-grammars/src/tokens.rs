//! Token sources for COBOL text (`koopa.cobol.CobolTokens`), with compiler
//! directives recognized by the Directives grammar.

use std::rc::Rc;
use std::sync::Arc;

use cobaltite_cobol::sources::{CompilerDirectives, ContinuationOfLines, Directive, DirectiveParser, InlineComments, ProgramArea};
use cobaltite_cobol::{column_rule, SourceFormat, TabStops};
use cobaltite_core::data::{Data, Tag};
use cobaltite_core::grammar::{Grammars, Needed};
use cobaltite_core::parse::Parse;
use cobaltite_core::sources::{EndingHyphens, LineSplitter, ListSource, Source, TagAll, TokenSeparator};
use cobaltite_core::trees::TreeBuilder;

use crate::DIRECTIVES;

/// A [`DirectiveParser`] which runs `directive` of the Directives grammar
/// (`CompilerDirectives.tryToParseCompilerDirective`).
pub fn directive_parser(grammars: Arc<Grammars>) -> DirectiveParser {
    let directive = grammars.rule(DIRECTIVES, "directive");
    let needed = directive.map_or(Needed::Nothing, |d| grammars.needed(d));
    Box::new(move |line: &[Data], format: SourceFormat| {
        let directive = directive?;
        // Few lines are directives, so don't parse those which can not be one.
        let mut text: String = line.iter().filter_map(|d| d.as_token()).map(|t| t.text()).collect();
        // Most lines are in capitals already, and `to_uppercase` copies.
        if !text.is_ascii() || text.bytes().any(|b| b.is_ascii_lowercase()) {
            text = text.to_uppercase();
        }
        if !needed.is_in(&text) {
            return None;
        }
        let source = ListSource::new(line.iter().cloned());
        let tag_all = TagAll::new(Box::new(source), &[format.tag(), Tag::PROGRAM_TEXT_AREA]);
        let tokens = TokenSeparator::new(Box::new(tag_all));
        let mut parse = Parse::new(&grammars, Box::new(tokens)).to(Box::new(TreeBuilder::new(false)));
        let accepts = parse.accepts(directive);
        parse.done();
        if !accepts {
            return None;
        }
        let tree = parse.target::<TreeBuilder>().and_then(|t| t.tree())?;
        Some(Directive { tree, dialect_uses: parse.dialect_uses().to_vec() })
    })
}

/// The non-preprocessing token pipeline of `CobolTokens.getNewSource`:
/// `LineSplitter` -> `CompilerDirectives` -> `ProgramArea` ->
/// `TokenSeparator` -> `InlineComments` -> `ContinuationOfLines` -> `EndingHyphens`.
///
/// `grammars` must contain the Directives grammar (see
/// [`crate::build_grammars`]).
pub fn cobol_tokens(
    resource: Option<Rc<str>>,
    text: &str,
    format: SourceFormat,
    tab_length: i32,
    tab_stops: TabStops,
    grammars: Arc<Grammars>,
) -> Box<dyn Source> {
    let lines = LineSplitter::new(resource, text).with_column_rule(column_rule(tab_length, tab_stops.clone(), false));
    let directives = CompilerDirectives::new(Box::new(lines), format, directive_parser(grammars));
    let area = ProgramArea::new(Box::new(directives), tab_length, tab_stops);
    let tokens = TokenSeparator::new(Box::new(area));
    let comments = InlineComments::new(Box::new(tokens));
    Box::new(EndingHyphens::new(Box::new(ContinuationOfLines::new(Box::new(comments)))))
}
