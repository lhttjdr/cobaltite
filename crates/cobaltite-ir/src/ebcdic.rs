//! What is not supported yet with `CHARSET"EBCDIC"` of Micro Focus.
//!
//! Its data and literals are EBCDIC, and they are converted to ASCII for DISPLAY, from it for
//! ACCEPT, for line sequential files and the printer, and for names which go to the system:
//! CALL and ASSIGN with an item (prnals 8.11 of Server Express 2.0). Only the ACCEPT and DISPLAY
//! of the standard are supported there. So far the compiler converts literals and names, and
//! the runtime DISPLAY, ACCEPT, the records of line sequential files and printers, FILE STATUS
//! and the names of files; what else gives or takes characters is refused here.

use std::collections::BTreeMap;

use cobaltite_runtime::files::Organization;

use crate::{End, Error, Input, Operation, Position, Program};

/// Why something is refused with `CHARSET"EBCDIC"`.
pub(crate) fn not_yet(what: &str) -> String {
    format!("not supported: {what} with CHARSET\"EBCDIC\", as only DISPLAY and ACCEPT of the standard, line sequential files, printers and CALL convert its characters so far")
}

/// What a program with `CHARSET"EBCDIC"` does which is not supported yet: the first place of
/// each.
pub(crate) fn refused(program: &Program, position: &Position) -> Vec<Error> {
    let mut found: BTreeMap<&str, Position> = BTreeMap::new();
    // Text files and printers convert their records; others are taken as they are.
    let is_text = |f: &crate::File| matches!(f.organization, Organization::Lines | Organization::Print) && f.keyed.is_none();
    if program.files.iter().any(|f| !f.is_for_sort && !is_text(f)) {
        found.insert("files other than line sequential ones and printers", position.clone());
    }
    for block in &program.blocks {
        for (operation, at) in &block.operations {
            if let Some(what) = operation_refused(operation) {
                found.entry(what).or_insert_with(|| at.clone());
            }
        }
        if let Some(what) = end_refused(&block.end) {
            found.entry(what).or_insert_with(|| block.end_position.clone());
        }
    }
    let mut errors: Vec<Error> = found.into_iter().map(|(what, position)| Error { position, text: not_yet(what) }).collect();
    errors.sort_by(|a, b| (a.position.line, a.position.column).cmp(&(b.position.line, b.position.column)));
    errors
}

fn operation_refused(operation: &Operation) -> Option<&'static str> {
    Some(match operation {
        Operation::Move { .. }
        | Operation::Compute { .. }
        | Operation::Divide { .. }
        | Operation::Display { .. }
        | Operation::Pause { .. }
        | Operation::ForgetException
        | Operation::Switch { .. }
        | Operation::Point { .. }
        | Operation::PointBy { .. }
        | Operation::Allocate { .. }
        | Operation::Free { .. }
        | Operation::Fill { .. }
        | Operation::String { .. }
        | Operation::Unstring { .. }
        | Operation::Tally { .. }
        | Operation::Replace { .. }
        | Operation::Convert { .. }
        | Operation::Alter { .. }
        | Operation::Fail(_)
        | Operation::SaveFrame(_)
        | Operation::RestoreFrame(_)
        | Operation::Cancel { .. }
        | Operation::Unlock { .. }
        | Operation::Open { .. }
        | Operation::Close { .. }
        | Operation::Read { .. }
        | Operation::Write { .. }
        | Operation::Print { .. }
        | Operation::PrintPage { .. }
        | Operation::Rewrite { .. }
        | Operation::Delete { .. }
        | Operation::Start { .. } => return None,
        Operation::Accept { from: Input::EscapeKey, .. } => "the screen",
        Operation::Accept { .. } => return None,
        Operation::SortBegin { .. }
        | Operation::SortUsing { .. }
        | Operation::SortRecords { .. }
        | Operation::SortGiving { .. }
        | Operation::SortEnd { .. }
        | Operation::SortTable { .. }
        | Operation::Release { .. }
        | Operation::Return { .. } => "SORT and MERGE",
        Operation::Receive { .. } | Operation::Send { .. } | Operation::Purge { .. } | Operation::SwitchPaths { .. } | Operation::MessageCount { .. } => {
            "the communication module"
        }
        Operation::DisplayOnScreen(_) | Operation::AcceptOnScreen(_) | Operation::CallForScreen(_) => "the screen",
        Operation::Outside(_) => "ACCEPT and DISPLAY other than those of the standard",
        Operation::Markup(_) => "XML and JSON",
        Operation::Sql(_) => "EXEC SQL",
        Operation::SetObject { .. } => "objects",
    })
}

fn end_refused(end: &End) -> Option<&'static str> {
    Some(match end {
        End::Jump(_) | End::Branch { .. } | End::Altered { .. } | End::Switch { .. } | End::Perform { .. } | End::Return { .. } | End::Call { .. } | End::Leave { .. } | End::Stop { .. } | End::Declare { .. } => {
            return None;
        }
        End::Debug { .. } => "debugging",
        End::StopSort { .. } => "SORT and MERGE",
        End::XmlEvent(_) => "XML and JSON",
        End::Cics { .. } => "EXEC CICS",
        End::Dli { .. } => "EXEC DLI",
        End::Invoke(_) => "objects",
    })
}
