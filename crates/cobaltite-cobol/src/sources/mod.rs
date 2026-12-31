//! COBOL token sources (`koopa.cobol.sources`).
//!
//! All sources here are chainable: they wrap a `Box<dyn Source>`, expose it
//! through [`Source::inner`] (so `find_source` works across the chain), and
//! forward `close`.

pub mod compiler_directives;
pub mod conditional_compilation;
pub mod conditional_values;
pub mod continuation_of_lines;
mod copy_statement;
pub mod debugging_lines;
pub mod debugging_mode;
pub mod inline_comments;
pub mod is_sql_include_named;
pub mod level_78;
pub mod loc_count;
mod places;
pub mod program_area;
pub mod replacement_data;
pub mod replacing;
pub mod source_characters;
pub mod sql_comments;
mod source_format;

pub use compiler_directives::{CompilerDirectives, Directive, DirectiveParser, LineProblem, PrecompilerLine, PrecompilerMembers, RefusedLine};
pub use continuation_of_lines::ContinuationOfLines;
pub use debugging_lines::{is_debugging_text, DebuggingIndicators, DebuggingLines, DebuggingText};
pub use debugging_mode::{DebuggingMode, DebuggingPlace, DebuggingReach};
pub use inline_comments::InlineComments;
pub use is_sql_include_named::{locate_sql_include_file, locate_sql_include_in_order, IsSqlIncludeNamed};
pub use loc_count::LOCCount;
pub use places::Places;
pub use program_area::{AreaProblem, ProgramArea};
pub use replacement_data::{ReplacementData, ReplacingPhrase, ReplacingPhrases};
pub use replacing::{is_operator_of_two, is_sign_of_name, splits_word, Over, Replacing};
pub use source_characters::{Characters, SourceCharacters, Tabs};
pub use sql_comments::SqlComments;
pub use source_format::SourceFormat;

use std::collections::VecDeque;

use cobaltite_core::sources::Source;
use cobaltite_core::{Data, Tag};

/// Reads data up to and including the next END_OF_LINE token
/// (`koopa.core.sources.Sources.getLine`). Returns `None` if the source is
/// exhausted before anything was read.
pub(crate) fn get_line(source: &mut dyn Source) -> Option<VecDeque<Data>> {
    let mut line: Option<VecDeque<Data>> = None;
    loop {
        let Some(d) = source.next() else { return line };
        let eol = matches!(&d, Data::Token(t) if t.has_tag(Tag::END_OF_LINE));
        line.get_or_insert_with(VecDeque::new).push_back(d);
        if eol {
            return line;
        }
    }
}
