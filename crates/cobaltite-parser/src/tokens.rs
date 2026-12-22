//! The COBOL token pipeline (`koopa.cobol.CobolTokens`), preprocessing
//! included.

use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use cobaltite_cobol::sources::{
    CompilerDirectives, ContinuationOfLines, DebuggingIndicators, DebuggingLines, DebuggingMode, InlineComments, ProgramArea, Replacing, SourceCharacters, SqlComments,
};
use cobaltite_cobol::{column_rule, CobolProject};
use cobaltite_core::data::ColumnRule;
use cobaltite_core::grammar::Grammars;
use cobaltite_core::sources::{line_endings, LineSplitter, Source, StackOfSources, TokenSeparator};
use cobaltite_grammars::dialects::Dialect;
use cobaltite_grammars::tokens::directive_parser;

use crate::preprocessing::{CopyInclude, Replace, SqlInclude};

/// Builds the token source for COBOL text (`CobolTokens.getNewSource`):
///
/// `LineSplitter` (on a `StackOfSources`) -> `CompilerDirectives` ->
/// `ProgramArea` -> `TokenSeparator` -> `InlineComments` ->
/// \[`CopyInclude` -> `SqlInclude`\] -> `ContinuationOfLines`
/// -> \[`Replacing` -> `Replace` -> `Replacing`\]
///
/// With `executing` there is a `DebuggingMode` after `InlineComments`.
/// Before each `Replacing` comes `DebuggingLines`, if the dialect wants that.
/// (Java did the first replacing before the continuations, and so replaced parts
/// of words which are continued on the next line.)
///
/// The bracketed stages are only there when the project preprocesses the
/// file. `file` is used for copybook lookup and as the resource name of
/// positions (its canonical path, as in Java); `None` gives positions
/// without a resource. `grammars` must hold the grammars of
/// [`cobaltite_grammars::build_grammars`].
pub fn cobol_tokens(
    file: Option<&Path>,
    text: &str,
    project: &Rc<dyn CobolProject>,
    grammars: &Arc<Grammars>,
    dialect: Option<Dialect>,
    executing: bool,
) -> Box<dyn Source> {
    let mut input_stack = StackOfSources::new();
    let splitter = match file {
        Some(f) => LineSplitter::for_file(f, text, line_endings::choices()),
        None => LineSplitter::with_line_endings(None, text, line_endings::choices()),
    };
    input_stack.push(Box::new(splitter.with_column_rule(columns_for(project, file, dialect))));
    // What some characters are, as the directives say.
    let characters = Rc::new(std::cell::Cell::new(dialect.map(|d| d.characters()).unwrap_or_default()));
    let read = SourceCharacters::new(Box::new(input_stack), characters.clone());

    // Compiler directives, source format and source listing statements.
    // The format, unless the directives from outside the source set another.
    let format = dialect.and_then(|d| d.source_format()).unwrap_or(project.default_format());
    let directives =
        CompilerDirectives::new(Box::new(read), format, directive_parser(grammars.clone()))
            .with_defines(project.defines())
            .with_not_known(&dialect.map(|d| d.not_known()).unwrap_or_default());
    // The members of EXEC SQL INCLUDE, whose lines a precompiler reads as those of the source.
    let members = cobaltite_cobol::sources::PrecompilerMembers::default();
    let directives = directives.with_precompiler_members(members.clone());
    let directives = match dialect {
        Some(d) => d.with_formats(directives).with_character_directives(characters, move |directive, before| d.characters_after(directive, before)),
        None => directives,
    };

    // Split lines according to the source format.
    let area = ProgramArea::new(Box::new(directives), project.tab_length(file), project.tab_stops(file).clone());
    let area = match dialect {
        Some(d) => d.with_comments(area).with_dialect(d.name),
        None => area,
    };

    // Program text into tokens, then inline comments.
    let tokens = TokenSeparator::new(Box::new(area));
    let comments: Box<dyn Source> = Box::new(InlineComments::new(Box::new(tokens)));
    // Where debugging lines start, for strict mode.
    let comments: Box<dyn Source> = Box::new(DebuggingIndicators::new(comments));
    let comments = if executing { Box::new(DebuggingMode::new(comments)) } else { comments };
    // The text of NOTE has no literals, also for COPY and REPLACE.
    let comments: Box<dyn Source> = match dialect {
        Some(d) => Box::new(cobaltite_grammars::notes::NoteText::new(comments, d)),
        None => comments,
    };

    let preprocessing = project.is_preprocessing(file);
    let grammar = cobaltite_grammars::COBOL;

    let words = |source: Box<dyn Source>| -> Box<dyn Source> {
        match dialect {
            Some(d) => Box::new(cobaltite_grammars::reserved::ReservedWords::new(source, d)),
            None => source,
        }
    };
    if !preprocessing {
        return words(Box::new(ContinuationOfLines::new(Box::new(SqlComments::new(comments)))));
    }

    let debugging_lines = dialect.is_none_or(|d| d.replaces_in_debugging_lines());
    let replacing = |source: Box<dyn Source>| {
        Replacing::new(if debugging_lines { Box::new(DebuggingLines::new(source)) } else { source })
    };
    let ignores_libraries = dialect.is_some_and(|d| d.ignores_missing_libraries());
    let copy = CopyInclude::new(comments, grammars.clone(), grammar, project.clone(), debugging_lines)
        .ignoring_missing_libraries(ignores_libraries)
        .with_dialect(dialect);
    let cuts_ctrl_z = !dialect.is_some_and(|d| d.keeps_ctrl_z());
    let sql = SqlInclude::new(Box::new(copy), grammars.clone(), grammar, project.clone(), cuts_ctrl_z).with_dialect(dialect).with_members(members);
    // After the copybooks, which can have SQL as well.
    let continuations = ContinuationOfLines::new(Box::new(SqlComments::new(Box::new(sql))));
    let replaced = replacing(Box::new(continuations));
    let replace = Replace::new(Box::new(replaced), grammars.clone(), grammar, debugging_lines);
    words(Box::new(replacing(Box::new(replace))))
}

/// How wide characters, and tabs above all, are in a file of the project.
/// Its columns are bytes where the dialect counts them so ([`Dialect::counts_bytes`]).
pub(crate) fn columns_for(project: &Rc<dyn CobolProject>, file: Option<&Path>, dialect: Option<Dialect>) -> ColumnRule {
    column_rule(project.tab_length(file), project.tab_stops(file).clone(), dialect.is_some_and(|d| d.counts_bytes()))
}
