//! The line endings of a source, which USR001 (Micro Focus) or USR002 decides (T0411): what
//! [`cobaltite_semantics::line_endings::decide`] found, as errors of the command line.

use cobaltite_core::sources::SourceBytes;
use cobaltite_rules::unspecified::Notice;
use cobaltite_rules::Rules;
use cobaltite_semantics::line_endings::Place;

use crate::{Error, Position};

/// What [`line_endings`] found.
#[derive(Debug, Default)]
pub struct Found {
    /// The files refused: nothing of them may be executed, translated or told.
    pub refused: Vec<Error>,
    /// The points accepted, each with the place of the file where it was met: its warning.
    pub accepted: Vec<(Notice, Position)>,
    /// Lone CRs with text after them on their line, where a lone CR ends no line.
    pub warnings: Vec<Error>,
}

fn position(p: Place) -> Position {
    Position { file: p.file, line: p.line, column: p.column, copied_at: None }
}

/// [`cobaltite_semantics::line_endings::decide`], as errors and positions of the command line.
pub fn line_endings(bytes: &SourceBytes, rules: &Rules, terminal: bool) -> Found {
    let found = cobaltite_semantics::line_endings::decide(bytes, rules, terminal);
    Found {
        refused: found.refused.into_iter().map(|(p, text)| Error { position: position(p), text }).collect(),
        accepted: found.accepted.into_iter().map(|(n, p)| (n, position(p))).collect(),
        warnings: found.warnings.into_iter().map(|(p, text)| Error { position: position(p), text }).collect(),
    }
}
