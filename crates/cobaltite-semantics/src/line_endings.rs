//! The line endings of a source (T0411): a file whose lines all end in CR LF, or all in LF, is read
//! the same way by any reading; one which has both, or a CR which ends no line, is not.
//! - GnuCOBOL 3.2, measured, ends a line at LF and at CR LF and not at a lone CR: the rule for GC,
//!   and the reading of the parser (`cobaltite_core::sources::line_endings`).
//! - Micro Focus: under SOURCEFORMAT"TERMINAL" a line ends "when a carriage-return or new-line is
//!   found" (GUID-69AC447D), so such a file is no point there; that format is refused, as it is not
//!   read (HRCDRHCDIR63). For the other formats no page speaks: the point USR001, refused by default;
//!   with `unguaranteed` a lone CR ends a line too, as on that page (`Dialect::cr_ends_lines`, with
//!   which the file was read), so a file of CRs only is decided too.
//! - The other dialects: no page speaks (docs/evidence/README.md, "The line endings of a source"):
//!   the point USR002, refused by default, read as GnuCOBOL does with `unguaranteed`.
//! - `COBALTITE_LINE_ENDINGS` gives the line endings itself: then they are read, and no point is asked.
//!
//! Every command which reads source asks this once a file, after reading it, and executes, translates
//! or tells nothing else of a refused file: `cobaltite_ir::line_endings` for the command line, the
//! graph of the backend for `analyze` and `export`.

use std::rc::Rc;

use cobaltite_core::sources::SourceBytes;
use cobaltite_rules::of_dialect::Whose;
use cobaltite_rules::unspecified::{registry, Decision, Notice};
use cobaltite_rules::Rules;

/// A place in a file: the file (`None` for the text parsed), its line and its column, from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub file: Option<Rc<str>>,
    pub line: i32,
    pub column: i32,
}

/// What [`decide`] found.
#[derive(Debug, Default)]
pub struct Found {
    /// The files which USR001 or USR002 refuses, at their first other ending or lone CR, with the text of the
    /// refusal: nothing of them may be executed, translated or told.
    pub refused: Vec<(Place, String)>,
    /// The points accepted, each with the place of the file where it was met: its warning.
    pub accepted: Vec<(Notice, Place)>,
    /// Lone CRs with text after them on their line, where the file is read with a lone CR ending no
    /// line: an editor which ends a line at a CR shows that text on a line of its own, while here it
    /// is part of the line before, so that after an indicator of a comment it is comment.
    pub warnings: Vec<(Place, String)>,
}

/// The text of the warning at a lone CR with text after it.
pub const LONE_CR: &str = "this CR ends no line, so what follows it is part of this line, though an editor may show it on a line of its own";

/// The codes of the points of the line endings: USR001 (Micro Focus) and USR002 (the other dialects).
pub const POINTS: [&str; 2] = ["USR001", "USR002"];

/// Whether `text` is that of a warning which [`decide`] found, as a message of the parse has it: an accepted point,
/// whose text begins with its code, or [`LONE_CR`]. For those who have only the messages, as the index of
/// `export` and `find` (T0429).
pub fn is_warning(text: &str) -> bool {
    text == LONE_CR || POINTS.iter().any(|code| text.strip_prefix(code).is_some_and(|rest| rest.starts_with(' ')))
}

/// The files of a parse whose lines do not all end alike, as the reader found them
/// (`CharCodes::endings`), decided with the policy of `rules`; `terminal` if the source gives
/// SOURCEFORMAT"TERMINAL" ([`crate::names_terminal_format`]). Text not read from a file has none.
pub fn decide(bytes: &SourceBytes, rules: &Rules, terminal: bool) -> Found {
    let mut found = Found::default();
    let whose = rules.dialect().line_endings;
    // Settled by GUID-69AC447D: a CR or a new-line ends a line.
    if whose == Whose::MicroFocus && terminal {
        return found;
    }
    let given = cobaltite_core::sources::line_endings::are_given();
    for (resource, codes) in bytes.files() {
        let mixed = codes.endings();
        if !mixed.is_mixed() {
            continue;
        }
        let file: Option<Rc<str>> = resource.map(Rc::from);
        let at = |line: i32, column: i32| Place { file: file.clone(), line, column };
        if whose != Whose::GnuCobol && !given {
            let lone = mixed.lone_cr.map(|cr| ((cr.line, cr.column), "a CR which ends no line"));
            let other = mixed.other_ending.map(|place| (place, "lines which do not all end in the same way"));
            let ending = mixed.cr_ending.map(|place| (place, "a CR which ends a line"));
            let ((line, column), what) = [lone, other, ending].into_iter().flatten().min_by_key(|(place, _)| *place).expect("it is mixed");
            let decided = match whose {
                Whose::MicroFocus => registry().decide("USR001", &rules.unspecified),
                _ => registry().decide("USR002", &rules.unspecified),
            };
            match decided {
                Decision::Refuse(r) => {
                    found.refused.push((at(line, column), r.with(&format!("a source with {what}, from here on"))));
                    continue;
                }
                Decision::Accept { notice, .. } => found.accepted.push((notice, at(line, column))),
            }
        }
        if let Some(cr) = mixed.lone_cr.filter(|c| c.text_after) {
            found.warnings.push((at(cr.line, cr.column), LONE_CR.to_string()));
        }
    }
    found
}
