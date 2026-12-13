//! What the CICS translator adds to the linkage section of a program: the
//! EXEC interface block, and DFHCOMMAREA unless the program declares it.

use std::rc::Rc;

use cobaltite_core::trees::Tree;

use crate::syntax::name_of;

/// "EXEC interface block fields" in the documentation of CICS TS 5.5.
const NAMES: &[(&str, &str)] = &[
    ("DFHCOMMAREA", ""),
    ("DFHEIBLK", ""),
    ("EIBAID", "PIC X(1)"),
    ("EIBATT", "PIC X(1)"),
    ("EIBCALEN", "PIC S9(4) COMP"),
    ("EIBCOMPL", "PIC X(1)"),
    ("EIBCONF", "PIC X(1)"),
    ("EIBCPOSN", "PIC S9(4) COMP"),
    ("EIBDATE", "PIC S9(7) COMP-3"),
    ("EIBDS", "PIC X(8)"),
    ("EIBEOC", "PIC X(1)"),
    ("EIBERR", "PIC X(1)"),
    ("EIBERRCD", "PIC X(4)"),
    ("EIBFMH", "PIC X(1)"),
    ("EIBFN", "PIC X(2)"),
    ("EIBFREE", "PIC X(1)"),
    ("EIBNODAT", "PIC X(1)"),
    ("EIBRCODE", "PIC X(6)"),
    ("EIBRECV", "PIC X(1)"),
    ("EIBREQID", "PIC X(8)"),
    ("EIBRESP", "PIC S9(8) COMP"),
    ("EIBRESP2", "PIC S9(8) COMP"),
    ("EIBRLDBK", "PIC X(1)"),
    ("EIBRSRCE", "PIC X(8)"),
    ("EIBSIG", "PIC X(1)"),
    ("EIBSYNC", "PIC X(1)"),
    ("EIBSYNRB", "PIC X(1)"),
    ("EIBTASKN", "PIC S9(7) COMP-3"),
    ("EIBTIME", "PIC S9(7) COMP-3"),
    ("EIBTRMID", "PIC X(4)"),
    ("EIBTRNID", "PIC X(4)"),
];

/// The picture of a name which CICS brings, upper case. Empty if it is a
/// group or not known.
pub fn description(name: &str) -> Option<&'static str> {
    NAMES.iter().find(|(n, _)| *n == name).map(|(_, picture)| *picture)
}

/// Whether a program is meant for CICS: it has a command, or one of the
/// copybooks, as a program can also do no more than look at the EIB.
pub(crate) fn is_used(tree: &Rc<Tree>) -> bool {
    match tree.name() {
        Some("execCICSStatement") => true,
        Some("copyStatement") => tree.child_named("textName").is_some_and(|n| name_of(&n).starts_with("DFH")),
        _ => tree.children().iter().any(is_used),
    }
}
