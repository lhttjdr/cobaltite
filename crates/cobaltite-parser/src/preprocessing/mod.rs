//! Preprocessing (`koopa.cobol.parser.preprocessing` and the preprocessing
//! sources of `koopa.cobol.sources`): COPY, REPLACE and EXEC SQL INCLUDE
//! statements, and the replacing phrases they define.

pub(crate) mod basis;
mod copy_include;
pub mod debugging;
mod includes_in_comments;
mod left;
mod old_copy;
mod replace;
pub mod replacing;
mod reports;
mod sql_include;
mod statement;

pub use basis::BasisFindings;
pub use copy_include::CopyInclude;
pub use includes_in_comments::IncludesInComments;
pub use left::{statements_not_read, statements_without_tree};
pub use old_copy::OldCopy;
pub use replace::Replace;
pub use reports::Reported;
pub use sql_include::SqlInclude;

use cobaltite_core::data::{Position, TokenRef};
use cobaltite_core::trees::Tree;
use cobaltite_core::Data;

/// Where a preprocessing problem is: the file as the parse names it (the source or a copybook), and the
/// line and column in it, from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProblemPlace {
    pub file: String,
    pub line: u32,
    pub column: u32,
}

impl ProblemPlace {
    /// The place of a position; `None` where it has no file.
    pub fn of(p: &Position) -> Option<ProblemPlace> {
        Some(ProblemPlace {
            file: p.resource_name()?.to_string(),
            line: p.linenumber.max(0) as u32,
            column: p.position_in_line.max(0) as u32,
        })
    }
}

/// A problem met while preprocessing, with where it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// The message, as [`crate::ParseResults::preprocessing_problems`] gives it.
    pub text: String,
    /// The place of the statement or token it is about; `None` for a problem which no place of the
    /// source tells, such as a warning of directives from outside it.
    pub place: Option<ProblemPlace>,
    /// The text which is missing is known without it: the items of SQLCA and SQLDA.
    pub is_known: bool,
}

impl Problem {
    pub fn new(text: impl Into<String>, place: Option<ProblemPlace>) -> Problem {
        Problem { text: text.into(), place, is_known: false }
    }

    /// The place of the first token of a tree node.
    pub fn of_tree(text: impl Into<String>, node: &Tree) -> Problem {
        let place = node.start_position().as_ref().and_then(ProblemPlace::of);
        Problem::new(text, place)
    }

    /// The place of a token.
    pub fn of_token(text: impl Into<String>, token: &TokenRef) -> Problem {
        Problem::new(text, ProblemPlace::of(token.start()))
    }

    /// The place of the first word of a statement read as data, before it was parsed (COPY or REPLACE).
    pub fn of_data(text: impl Into<String>, data: &[Data]) -> Problem {
        let place = data.iter().find_map(|d| match d {
            Data::Token(t) if !t.text().trim().is_empty() => Some(ProblemPlace::of(t.start())),
            Data::Tree(t) => Some(t.start_position().as_ref().and_then(ProblemPlace::of)),
            _ => None,
        }).flatten();
        Problem::new(text, place)
    }
}
