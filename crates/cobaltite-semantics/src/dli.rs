//! What the translator adds to the working storage of a program with EXEC DLI:
//! the DL/I interface block.

use std::rc::Rc;

use cobaltite_core::trees::Tree;

/// "Specifying the DL/I interface block (DIB)" in IMS Application Programming.
const NAMES: &[(&str, &str)] = &[
    ("DIBDBDNM", "PIC X(8)"),
    ("DIBDBORG", "PIC X(8)"),
    ("DIBKFBL", "PIC S9(4) COMP"),
    ("DIBSEGLV", "PIC X(2)"),
    ("DIBSEGM", "PIC X(8)"),
    ("DIBSTAT", "PIC X(2)"),
    ("DIBVER", "PIC X(2)"),
];

/// The picture of a name which DL/I brings, upper case.
pub fn description(name: &str) -> Option<&'static str> {
    NAMES.iter().find(|(n, _)| *n == name).map(|(_, picture)| *picture)
}

/// Whether a program has a command, so that it needs the translator.
pub(crate) fn is_used(tree: &Rc<Tree>) -> bool {
    tree.name() == Some("execDLIStatement") || tree.children().iter().any(is_used)
}
