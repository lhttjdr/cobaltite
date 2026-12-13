//! What the COBOL preprocessor of HiRDB adds to a program: the SQL
//! communications area, for which there is no COPY or INCLUDE to write.

use std::rc::Rc;

use cobaltite_core::trees::Tree;

/// Appendix A.2 of the HiRDB Version 10 UAP Development Guide.
const NAMES: &[(&str, &str)] = &[
    ("SQLCA", ""),
    ("SQLCAID", "PIC X(8)"),
    ("SQLCAIDC", "PIC X(5)"),
    ("SQLCAIDS", "PIC X(2)"),
    ("SQLCAIDE", "PIC X(1)"),
    ("SQLCABC", "PIC S9(9) COMP"),
    ("SQLCODE", "PIC S9(9) COMP"),
    ("SQLERRM", ""),
    ("SQLERRML", "PIC S9(4) COMP"),
    ("SQLERRMC", "PIC X(254)"),
    ("SQLERRP", "PIC X(8)"),
    ("SQLERRD", "PIC S9(9) COMP OCCURS 6 TIMES"),
    ("SQLWARN", ""),
    ("SQLWARN0", "PIC X"),
    ("SQLWARN1", "PIC X"),
    ("SQLWARN2", "PIC X"),
    ("SQLWARN3", "PIC X"),
    ("SQLWARN4", "PIC X"),
    ("SQLWARN5", "PIC X"),
    ("SQLWARN6", "PIC X"),
    ("SQLWARN7", "PIC X"),
    ("SQLEXT", ""),
    ("SQLWARN8", "PIC X"),
    ("SQLWARN9", "PIC X"),
    ("SQLWARNA", "PIC X"),
    ("SQLWARNB", "PIC X"),
    ("SQLWARNC", "PIC X"),
    ("SQLWARND", "PIC X"),
    ("SQLWARNE", "PIC X"),
    ("SQLWARNF", "PIC X"),
    ("SQLCASYS1", "PIC X(16)"),
];

/// The picture of a name which HiRDB brings, upper case. Empty for a group.
pub fn description(name: &str) -> Option<&'static str> {
    NAMES.iter().find(|(n, _)| *n == name).map(|(_, picture)| *picture)
}

/// Whether the preprocessor has something to do in a program.
pub(crate) fn is_used(tree: &Rc<Tree>) -> bool {
    tree.is_node_named("execSQLStatement") || tree.children().iter().any(is_used)
}
