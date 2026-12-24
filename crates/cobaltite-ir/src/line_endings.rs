//! The line endings of a source (T0411): a file whose lines all end in CR LF, or all in LF, is read
//! the same way by any reading; one which has both, or a CR which ends no line, is not. GnuCOBOL 3.2,
//! measured, ends a line at LF and at CR LF and not at a lone CR, which is the reading of the parser
//! (`cobaltite_core::sources::line_endings`). For the other dialects no compiler page tells which
//! lines such a file has (docs/evidence/README.md, "The line endings of a source"), so it is the
//! point USR001 of the registry of behaviour no manual settles: refused by default, and read as
//! GnuCOBOL does with `unguaranteed`, with its warning.

use std::rc::Rc;

use cobaltite_core::sources::SourceBytes;
use cobaltite_rules::unspecified::registry;
use cobaltite_rules::Rules;

use crate::{Error, Position};

/// What [`line_endings`] found.
#[derive(Debug, Default)]
pub struct Found {
    /// The files which USR001 refuses, at their first other ending or lone CR: nothing of them may
    /// be executed.
    pub refused: Vec<Error>,
    /// Lone CRs with text after them on their line, where the file is read: an editor which ends a
    /// line at a CR shows that text on a line of its own, while here it is part of the line before,
    /// so that after an indicator of a comment it is comment.
    pub warnings: Vec<Error>,
}

/// The files of a parse whose lines do not all end alike, as the reader found them
/// (`CharCodes::endings`), decided with the policy of `rules`. Text not read from a file has none.
pub fn line_endings(bytes: &SourceBytes, rules: &Rules) -> Found {
    let mut found = Found::default();
    for (resource, codes) in bytes.files() {
        let mixed = codes.endings();
        if !mixed.is_mixed() {
            continue;
        }
        let file: Option<Rc<str>> = resource.map(Rc::from);
        let at = |line: i32, column: i32| Position { file: file.clone(), line, column, copied_at: None };
        if rules.name != "GC" {
            let (position, what) = match (mixed.other_ending, mixed.lone_cr) {
                (Some((line, column)), Some(cr)) if (cr.line, cr.column) < (line, column) => (at(cr.line, cr.column), "a CR which ends no line"),
                (Some((line, column)), _) => (at(line, column), "lines which end in CR LF and lines which end in LF"),
                (None, Some(cr)) => (at(cr.line, cr.column), "a CR which ends no line"),
                (None, None) => unreachable!("it is mixed"),
            };
            // Accepted, the notice goes to the sink (`take_reached`), as at every point.
            if let Err(r) = registry().decide("USR001", &rules.unspecified).noted() {
                found.refused.push(Error::refused(position, &format!("a source with {what}, from here on"), &r));
                continue;
            }
        }
        if let Some(cr) = mixed.lone_cr.filter(|c| c.text_after) {
            let text = "this CR ends no line, so what follows it is part of this line, though an editor may show it on a line of its own";
            found.warnings.push(Error { position: at(cr.line, cr.column), text: text.to_string() });
        }
    }
    found
}
