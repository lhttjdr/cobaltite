//! Token sources for COBOL text (`koopa.cobol.CobolTokens`), with compiler
//! directives recognized by the Directives grammar.

use std::rc::Rc;

use cobaltite_cobol::sources::{CompilerDirectives, ContinuationOfLines, DirectiveParser, InlineComments, ProgramArea};
use cobaltite_cobol::{column_rule, SourceFormat, TabStops};
use cobaltite_core::data::{Data, Tag};
use cobaltite_core::grammar::Grammars;
use cobaltite_core::parse::Parse;
use cobaltite_core::sources::{LineSplitter, ListSource, Source, TagAll, TokenSeparator};
use cobaltite_core::trees::TreeBuilder;

use crate::DIRECTIVES;

/// A [`DirectiveParser`] which runs `directive` of the Directives grammar
/// (`CompilerDirectives.tryToParseCompilerDirective`).
pub fn directive_parser(grammars: Rc<Grammars>) -> DirectiveParser {
    Box::new(move |line: &[Data], format: SourceFormat| {
        let directive = grammars.rule(DIRECTIVES, "directive")?;
        let source = ListSource::new(line.iter().cloned());
        let tag_all = TagAll::new(Box::new(source), &[format.tag(), Tag::PROGRAM_TEXT_AREA]);
        let tokens = TokenSeparator::new(Box::new(tag_all));
        let mut parse = Parse::new(&grammars, Box::new(tokens)).to(Box::new(TreeBuilder::new(false)));
        let accepts = parse.accepts(directive);
        parse.done();
        if accepts {
            parse.target::<TreeBuilder>().and_then(|t| t.tree())
        } else {
            None
        }
    })
}

/// The non-preprocessing token pipeline of `CobolTokens.getNewSource`:
/// `LineSplitter` -> `CompilerDirectives` -> `ProgramArea` ->
/// `TokenSeparator` -> `InlineComments` -> `ContinuationOfLines`.
///
/// `grammars` must contain the Directives grammar (see
/// [`crate::build_grammars`]).
pub fn cobol_tokens(
    resource: Option<Rc<str>>,
    text: &str,
    format: SourceFormat,
    tab_length: i32,
    tab_stops: TabStops,
    grammars: Rc<Grammars>,
) -> Box<dyn Source> {
    let lines = LineSplitter::new(resource, text).with_column_rule(column_rule(tab_length, tab_stops.clone()));
    let directives = CompilerDirectives::new(Box::new(lines), format, directive_parser(grammars));
    let area = ProgramArea::new(Box::new(directives), tab_length, tab_stops);
    let tokens = TokenSeparator::new(Box::new(area));
    let comments = InlineComments::new(Box::new(tokens));
    Box::new(ContinuationOfLines::new(Box::new(comments)))
}
