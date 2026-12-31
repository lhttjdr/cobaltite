//! What `INTO` of READ and RETURN moves: the record by the rules of MOVE, or as a group is moved. The lowering and the check of
//! types ask the same here (design/files.md, "INTO of a file with one record description").

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_rules::IntoWithVarying;

use crate::{File, Program};

/// `RECORD IS VARYING` of a file. A constant with VARYING in its name, as in `RECORD CONTAINS VARYING-L`, is none.
pub fn varying_clause(file: &File) -> Option<Rc<Tree>> {
    file.description.as_ref()?.child_named("recordClause").filter(|c| c.has_child("recordIsVaryingClause"))
}

/// Whether INTO of the statement `s` of `program` moves the record of `file` as a group is moved. `rule`: what the dialect does with
/// `RECORD IS VARYING` (HRLHLHPDFB04; Enterprise COBOL 6.5 Language Reference, pp. 438 and 444; X3.23-1985 VII-45). `has_lines`: the file has lines, for which Micro Focus leaves the clause out (HRLHLHPDF40I).
pub fn is_group_move(program: &Program, file: &File, s: &Tree, rule: IntoWithVarying, has_lines: bool) -> bool {
    // NOIOCONV of Micro Focus: READ INTO is a move of groups (HRCDRHCDIR3U); not RETURN INTO.
    let is_converted = file.is_sort_file || program.settings_at(s).flags.io_conv;
    !is_converted || is_group_move_by_clause(file, rule, has_lines)
}

/// Whether `RECORD VARYING` of the file makes INTO a group move, whatever the directives of the statement are: of a record of the size which was read.
pub fn is_group_move_by_clause(file: &File, rule: IntoWithVarying, has_lines: bool) -> bool {
    let counts = match rule {
        IntoWithVarying::Move => false,
        IntoWithVarying::GroupExceptLines => !has_lines,
        IntoWithVarying::Group => true,
    };
    counts && varying_clause(file).is_some()
}

/// Behind the reason why MOVE cannot take a record to an item: that INTO of `verb` is such a move, and what can be done. `what` is the record.
pub fn as_move(verb: &str, what: &str, to_number: bool) -> String {
    let remedy = match to_number {
        true => "a record with PICTURE X is moved as an integer",
        false => "a record which is a group is moved as its characters",
    };
    format!(": {verb} INTO moves {what} as MOVE does; {remedy}")
}
