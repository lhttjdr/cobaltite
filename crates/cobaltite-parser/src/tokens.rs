//! The COBOL token pipeline (`koopa.cobol.CobolTokens`), preprocessing
//! included.

use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use cobaltite_cobol::sources::conditional_compilation::Branches;
use cobaltite_cobol::sources::{
    CompilerDirectives, ContinuationOfLines, DebuggingIndicators, DebuggingLines, DebuggingMode, DebuggingReach, InlineComments, ProgramArea, Replacing, SourceCharacters, SqlComments, Tabs,
};
use cobaltite_cobol::{column_rule, CobolProject, TabStops};
use cobaltite_core::data::ColumnRule;
use cobaltite_core::grammar::Grammars;
use cobaltite_core::sources::{EndingHyphens, LineSplitter, Source, StackOfSources, TokenSeparator};
use cobaltite_grammars::dialects::Dialect;
use cobaltite_grammars::tokens::directive_parser;

use crate::bad_bytes::SharedCodes;
use crate::preprocessing::{CopyInclude, IncludesInComments, OldCopy, Replace, SqlInclude};

/// Builds the token source for COBOL text (`CobolTokens.getNewSource`):
///
/// `LineSplitter` (on a `StackOfSources`) -> `CompilerDirectives` ->
/// `ProgramArea` -> `TokenSeparator` -> `InlineComments` ->
/// \[`CopyInclude` -> `SqlInclude`\] -> `ContinuationOfLines`
/// -> \[`Replacing` -> `OldCopy` (Micro Focus) -> `Replace` -> `Replacing`\] -> `EndingHyphens`
///
/// [MF] With PREPROCESS(BASIS) from outside the source and preprocessing, the stack reads the lines which the
/// BASIS mechanism edits in place of those of the file, and a `BasisFindings` above it keeps what the edit found
/// (crate::preprocessing::basis).
/// With `executing` or `debugging_mode` there is a `DebuggingMode` after `InlineComments`, unless WITH DEBUGGING MODE is only a note in
/// the dialect ([`Dialect::debugging_reach`]).
/// Before each `Replacing` comes `DebuggingLines`, if the dialect wants that.
/// (Java did the first replacing before the continuations, and so replaced parts
/// of words which are continued on the next line.)
///
/// The bracketed stages are only there when the project preprocesses the
/// file; without it Micro Focus has `IncludesInComments` in the place of the first two. `file` is used for copybook lookup and as the resource name of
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
    cobol_tokens_with_codes(file, text, project, grammars, dialect, Reading { executing, ..Reading::default() }, SharedCodes::default())
}

/// What the tokens are for.
#[derive(Clone, Copy, Debug, Default)]
pub struct Reading {
    /// See [`crate::ParserConfig::executing`].
    pub executing: bool,
    /// See [`crate::ParserConfig::debugging_mode`].
    pub debugging_mode: bool,
    /// See [`crate::CobolParser::parse_as_written`].
    pub as_written: bool,
    /// Which lines count where the platform is not known: see [`crate::ParserConfig::platforms`].
    pub branches: Branches,
}

/// [`cobol_tokens`], where `codes` has those of the file as it was read, if it was, and gets those
/// of the members which the preprocessing stages read. COPY REPLACING and REPLACE compare them:
/// text-words of the same characters but in other codes do not match (T0281).
pub fn cobol_tokens_with_codes(
    file: Option<&Path>,
    text: &str,
    project: &Rc<dyn CobolProject>,
    grammars: &Arc<Grammars>,
    dialect: Option<Dialect>,
    reading: Reading,
    codes: SharedCodes,
) -> Box<dyn Source> {
    let mut input_stack = StackOfSources::new();
    let splitter = LineSplitter::for_source(file, text);
    // The format, unless the directives from outside the source set another.
    let format = dialect.and_then(|d| d.source_format()).unwrap_or(project.default_format());
    let preprocessing = project.is_preprocessing(file);
    // [MF] With PREPROCESS(BASIS) the lines of the program which the file edits (crate::preprocessing::basis).
    let (lines, basis) = crate::preprocessing::basis::lines_of(splitter.with_column_rule(columns_for(project, file, dialect)), project, dialect, format, preprocessing, &codes);
    input_stack.push(lines);
    let input: Box<dyn Source> = match basis {
        Some(found) => Box::new(crate::preprocessing::BasisFindings::new(Box::new(input_stack), found)),
        None => Box::new(input_stack),
    };
    // What some characters are, as the directives say.
    let mut first = dialect.map(|d| d.characters()).unwrap_or_default();
    first.as_written = reading.as_written;
    let characters = Rc::new(std::cell::Cell::new(first));
    let read = SourceCharacters::new(input, characters.clone()).with_stops_of_project(project.tab_length(file), project.tab_stops(file).clone());

    // Compiler directives, source format and source listing statements.
    let directives =
        CompilerDirectives::new(Box::new(read), format, directive_parser(grammars.clone()))
            .with_defines(project.defines())
            .with_symbols(project.symbols())
            .with_not_known(&dialect.map(|d| d.not_known()).unwrap_or_default())
            .with_branches(reading.branches);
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
    let reach = crate::preprocessing::debugging::reach_of(dialect);
    let has_debugging_mode = (reading.executing || reading.debugging_mode) && reach != DebuggingReach::Nothing;
    let comments = if has_debugging_mode { Box::new(DebuggingMode::new(comments, reach)) } else { comments };
    // The text of NOTE has no literals, also for COPY and REPLACE.
    let comments: Box<dyn Source> = match dialect {
        Some(d) => Box::new(cobaltite_grammars::notes::NoteText::new(comments, d)),
        None => comments,
    };

    let grammar = cobaltite_grammars::COBOL;

    let words = |source: Box<dyn Source>| -> Box<dyn Source> {
        let source: Box<dyn Source> = Box::new(EndingHyphens::new(source));
        match dialect {
            Some(d) => Box::new(cobaltite_grammars::reserved::ReservedWords::new(source, d)),
            None => source,
        }
    };
    let joins_literals = dialect.is_some_and(|d| d.joins_closed_literals());
    let words_of_micro_focus = dialect.is_some_and(|d| d.has_text_words_of_micro_focus());
    if !preprocessing {
        // [MF] ++INCLUDE in a comment line, which is not done here, so that the program is refused. The formatter leaves comments as they are.
        let comments: Box<dyn Source> = match dialect.filter(|d| !reading.as_written && d.follows_directives_in_source()) {
            Some(d) => Box::new(IncludesInComments::new(comments, d)),
            None => comments,
        };
        return words(Box::new(ContinuationOfLines::new(Box::new(crate::bad_bytes::BadByteTokens::new(Box::new(SqlComments::new(comments))))).joining_closed_literals(joins_literals)));
    }

    let debugging_lines = dialect.is_none_or(|d| d.replaces_in_debugging_lines());
    let replacing = |source: Box<dyn Source>| {
        Replacing::new(if debugging_lines { Box::new(DebuggingLines::new(source)) } else { source }).with_words_of_micro_focus(words_of_micro_focus)
    };
    let ignores_libraries = dialect.is_some_and(|d| d.ignores_missing_libraries());
    let copy = CopyInclude::new(comments, grammars.clone(), grammar, project.clone(), debugging_lines)
        .ignoring_missing_libraries(ignores_libraries)
        .with_dialect(dialect)
        .with_codes(codes.clone());
    let cuts_ctrl_z = !dialect.is_some_and(|d| d.keeps_ctrl_z());
    let sql = SqlInclude::new(Box::new(copy), grammars.clone(), grammar, project.clone(), cuts_ctrl_z)
        .with_dialect(dialect)
        .with_members(members)
        .with_codes(codes.clone());
    // After the copybooks, which can have SQL as well.
    let continuations = ContinuationOfLines::new(Box::new(crate::bad_bytes::BadByteTokens::new(Box::new(SqlComments::new(Box::new(sql)))))).joining_closed_literals(joins_literals);
    let replaced: Box<dyn Source> = Box::new(replacing(Box::new(continuations)));
    // [MF] OLDCOPY, on the text with the replacements of COPY and before REPLACE.
    let replaced = match dialect.filter(|d| d.follows_directives_in_source()) {
        Some(d) => Box::new(OldCopy::new(replaced, d)),
        None => replaced,
    };
    let replace = Replace::new(replaced, grammars.clone(), grammar, debugging_lines).with_codes(codes).of_micro_focus(words_of_micro_focus).with_operand_rules(dialect.and_then(|d| d.operand_rules()))
        .with_column_8(crate::preprocessing::debugging::column_8_counts(dialect))
        .ending_with_unit(dialect.is_some_and(|d| d.replace_ends_with_unit()));
    words(Box::new(replacing(Box::new(replace))))
}

/// How wide characters, and tabs above all, are in a file of the project.
/// Its columns are bytes where the dialect counts them so ([`Dialect::counts_bytes`]).
/// Where the dialect tells what a tab is, that counts and not the project: for Micro Focus
/// SOURCETABSTOP from outside the source, "8" without it, or one column with NO-SOURCETABSTOP
/// (HRCDRHCDIRCE), as [`SourceCharacters`] pads the tabs. A `$SET` in the source changes it for
/// the lines after it, to which [`SourceCharacters`] gives their columns anew.
pub(crate) fn columns_for(project: &Rc<dyn CobolProject>, file: Option<&Path>, dialect: Option<Dialect>) -> ColumnRule {
    let bytes = dialect.is_some_and(|d| d.counts_bytes());
    // Bytes of the encoding of the file, which a copybook may have of its own. One which is not known is told
    // when the file is read (crate::bad_bytes::MemberBytes::read), which fails then.
    let _own = crate::bad_bytes::InOwnEncoding::enter(file.filter(|_| bytes)).ok();
    match dialect.map(|d| d.characters().tabs) {
        Some(Tabs::Stops(n)) => column_rule(i32::try_from(n).unwrap_or(i32::MAX), TabStops::new(), bytes),
        Some(Tabs::OneColumn) => column_rule(1, TabStops::new(), bytes),
        Some(Tabs::AsTheProject | Tabs::PaddedAsTheProject) | None => column_rule(project.tab_length(file), project.tab_stops(file).clone(), bytes),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tab of a source of Micro Focus is as wide as SOURCETABSTOP from outside the source tells,
    /// "8" without it and one column with NO-SOURCETABSTOP, whatever the tab length of the project
    /// (HRCDRHCDIRCE of Visual COBOL 11.0); other dialects keep that of the project.
    #[test]
    fn columns_of_micro_focus_follow_sourcetabstop_hrcdrhcdirce() {
        // A tab length of 1, which no case below has.
        let project: Rc<dyn CobolProject> = Rc::new(cobaltite_cobol::BasicCobolProject::default());
        let mf = Dialect::from_name("MF").expect("MF");
        let with = |lines: &[&str]| {
            let outside = cobaltite_grammars::dialects::Directives { outside: lines.iter().map(|l| l.to_string()).collect(), ..Default::default() };
            mf.with_outside(&outside).expect("directives")
        };
        // The column after a tab in the first column.
        let after_tab = |dialect: Option<Dialect>| columns_for(&project, None, dialect)(0, '\t');
        assert_eq!(after_tab(Some(with(&["SOURCETABSTOP\"4\""]))), 4);
        assert_eq!(after_tab(Some(with(&["SOURCETABSTOP(3)"]))), 3);
        assert_eq!(after_tab(Some(with(&["NOSOURCETABSTOP"]))), 1);
        assert_eq!(after_tab(Some(mf)), 8);
        assert_eq!(after_tab(Some(Dialect::from_name("IBM").expect("IBM"))), 1);
        assert_eq!(after_tab(None), 1);
    }
}
