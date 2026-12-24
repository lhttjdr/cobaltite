//! The line endings of a source (T0411): a file whose lines all end in CR LF, or all in LF, is read
//! the same way by any reading; one which has both, or a CR which ends no line, is not.
//! - GnuCOBOL 3.2, measured, ends a line at LF and at CR LF and not at a lone CR: the rule for GC,
//!   and the reading of the parser (`cobaltite_core::sources::line_endings`).
//! - Micro Focus: under SOURCEFORMAT"TERMINAL" a line ends "when a carriage-return or new-line is
//!   found" (GUID-69AC447D), so such a file is no point there; that format is refused, as it is not
//!   read (HRCDRHCDIR63). For the other formats no page speaks: the point USR001, refused by default;
//!   with `unguaranteed` a lone CR ends a line too, as on that page ([`cr_ends_lines`]).
//! - The other dialects: no page speaks (docs/evidence/README.md, "The line endings of a source"):
//!   the point USR002, refused by default, read as GnuCOBOL does with `unguaranteed`.

use std::rc::Rc;

use cobaltite_core::sources::SourceBytes;
use cobaltite_rules::options::{is_gnucobol, is_micro_focus};
use cobaltite_rules::unspecified::{registry, Decision};
use cobaltite_rules::Rules;

use crate::{Error, Position};

/// What [`line_endings`] found.
#[derive(Debug, Default)]
pub struct Found {
    /// The files which USR001 or USR002 refuses, at their first other ending or lone CR: nothing of
    /// them may be executed.
    pub refused: Vec<Error>,
    /// Lone CRs with text after them on their line, where the file is read: an editor which ends a
    /// line at a CR shows that text on a line of its own, while here it is part of the line before,
    /// so that after an indicator of a comment it is comment.
    pub warnings: Vec<Error>,
}

/// Whether a lone CR ends a line of source with these rules: in a dialect of Micro Focus whose USR001
/// is accepted (see the module). The command line gives it to
/// `cobaltite_core::sources::line_endings::set_cr_ends_lines` before any source is read; the notice
/// of the point is given where a file is found mixed ([`line_endings`]).
pub fn cr_ends_lines(rules: &Rules) -> bool {
    is_micro_focus(rules) && matches!(registry().decide("USR001", &rules.unspecified), Decision::Accept { .. })
}

/// The files of a parse whose lines do not all end alike, as the reader found them
/// (`CharCodes::endings`), decided with the policy of `rules`; `terminal` if the source gives
/// SOURCEFORMAT"TERMINAL" (`cobaltite_semantics::names_terminal_format`). Text not read from a file
/// has none.
pub fn line_endings(bytes: &SourceBytes, rules: &Rules, terminal: bool) -> Found {
    let mut found = Found::default();
    let micro_focus = is_micro_focus(rules);
    // Settled by GUID-69AC447D: a CR or a new-line ends a line.
    if micro_focus && terminal {
        return found;
    }
    for (resource, codes) in bytes.files() {
        let mixed = codes.endings();
        if !mixed.is_mixed() {
            continue;
        }
        let file: Option<Rc<str>> = resource.map(Rc::from);
        let at = |line: i32, column: i32| Position { file: file.clone(), line, column, copied_at: None };
        if !is_gnucobol(rules) {
            let (position, what) = match (mixed.other_ending, mixed.lone_cr) {
                (Some((line, column)), Some(cr)) if (cr.line, cr.column) < (line, column) => (at(cr.line, cr.column), "a CR which ends no line"),
                (Some((line, column)), _) => (at(line, column), "lines which do not all end in the same way"),
                (None, Some(cr)) => (at(cr.line, cr.column), "a CR which ends no line"),
                (None, None) => unreachable!("it is mixed"),
            };
            // Accepted, the notice goes to the sink (`take_reached`), as at every point.
            let decided = match micro_focus {
                true => registry().decide("USR001", &rules.unspecified),
                false => registry().decide("USR002", &rules.unspecified),
            };
            if let Err(r) = decided.noted() {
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
