//! What is not supported yet with `CHARSET"EBCDIC"` of Micro Focus.
//!
//! Its data and literals are EBCDIC, and they are converted to ASCII for DISPLAY, from it for
//! ACCEPT, for line sequential files and the printer, and for names which go to the system:
//! CALL and ASSIGN with an item (prnals 8.11 of Server Express 2.0). Only the ACCEPT and DISPLAY
//! of the standard are supported there. So far the compiler converts literals and names, and
//! the runtime DISPLAY, ACCEPT, the records of line sequential files and printers, FILE STATUS,
//! the names of files, and the spaces of SORT and MERGE. Records of other files are kept as they
//! are, in EBCDIC, as on the mainframe (8.11.1). What else gives or takes
//! characters is refused here.
//!
//! EXEC CICS is executed for the commands whose characters are names, which are converted to
//! ASCII to be found, and texts which CICS sets, the fields of the EIB among them, which are
//! converted to EBCDIC (cobaltite-description `cics::exec`): CICS TS runs in EBCDIC (EIB fields,
//! CICS TS 5.3 Application Programming Reference SC34-7402-00, Appendix A), and so does an
//! Enterprise Server region whose programs have `CHARSET"EBCDIC"` (HCOMCMJCLOS027 of Enterprise
//! Developer 11.0). The other commands read data from the description of the input or write it
//! to the output, which is not converted, and are refused, as EXEC DLI is.

use std::collections::BTreeMap;

use crate::{Cics, CicsCommand, End, Error, Input, Operation, Position, Program};

/// Why something is refused with `CHARSET"EBCDIC"`.
pub(crate) fn not_yet(what: &str) -> String {
    format!("not supported: {what} with CHARSET\"EBCDIC\", as only DISPLAY and ACCEPT of the standard, line sequential files, printers and CALL convert its characters so far")
}

/// What a program with `CHARSET"EBCDIC"` does which is not supported yet: the first place of
/// each.
pub(crate) fn refused(program: &Program) -> Vec<Error> {
    let mut found: BTreeMap<&str, (Position, String)> = BTreeMap::new();
    for block in &program.blocks {
        for (operation, at) in &block.operations {
            if let Some(what) = operation_refused(operation) {
                found.entry(what).or_insert_with(|| (at.clone(), not_yet(what)));
            }
        }
        if let Some((what, text)) = end_refused(&block.end) {
            found.entry(what).or_insert_with(|| (block.end_position.clone(), text));
        }
    }
    let mut errors: Vec<Error> = found.into_values().map(|(position, text)| Error { position, text }).collect();
    errors.sort_by(|a, b| (a.position.line, a.position.column).cmp(&(b.position.line, b.position.column)));
    errors
}

fn operation_refused(operation: &Operation) -> Option<&'static str> {
    Some(match operation {
        Operation::Move { .. }
        | Operation::Count(_)
        | Operation::Compute { .. }
        | Operation::Divide { .. }
        | Operation::Display { .. }
        | Operation::Pause { .. }
        | Operation::CheckOccurrences { .. }
        | Operation::ForgetException
        | Operation::PassOver { .. }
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
        | Operation::Shares { .. }
        | Operation::Fail(_)
        | Operation::SaveFrame(_)
        | Operation::RestoreFrame(_)
        | Operation::Cancel { .. }
        | Operation::Unlock { .. }
        | Operation::FreeRecordLocks
        | Operation::Open { .. }
        | Operation::Close { .. }
        | Operation::DeleteFile { .. }
        | Operation::Read { .. }
        | Operation::Write { .. }
        | Operation::Print { .. }
        | Operation::PrintPage { .. }
        | Operation::Rewrite { .. }
        | Operation::Delete { .. }
        | Operation::Start { .. }
        | Operation::SortBegin { .. }
        | Operation::SortUsing { .. }
        | Operation::SortRecords { .. }
        | Operation::SortGiving { .. }
        | Operation::SortDeclared { .. }
        | Operation::SortEnd { .. }
        | Operation::SortTable { .. }
        | Operation::Release { .. }
        | Operation::Return { .. } => return None,
        Operation::Accept { from: Input::EscapeKey, .. } => "the screen",
        Operation::Accept { .. } => return None,
        Operation::Receive { .. } | Operation::Send { .. } | Operation::Purge { .. } | Operation::SwitchPaths { .. } | Operation::MessageCount { .. } => {
            "the communication module"
        }
        Operation::DisplayOnScreen(_) | Operation::AcceptOnScreen(_) | Operation::CallForScreen(_) => "the screen",
        Operation::Outside(_) => "ACCEPT and DISPLAY other than those of the standard",
        Operation::Markup(_) => "XML and JSON",
        Operation::Sql(_) => "EXEC SQL",
        Operation::SetObject { .. } | Operation::SetClass { .. } => "objects",
    })
}

fn end_refused(end: &End) -> Option<(&'static str, String)> {
    let what = match end {
        End::Jump(_) | End::Branch { .. } | End::Altered { .. } | End::Switch { .. } | End::Perform { .. } | End::Return { .. } | End::Call { .. } | End::Chain { .. } | End::Activate { .. } | End::Leave { .. } | End::Stop { .. } | End::Declare { .. } | End::StopSort { .. } => {
            return None;
        }
        End::Cics { command, .. } => return cics_refused(command).map(|what| (what, cics_not_yet(what))),
        End::Dli { .. } => return Some(("EXEC DLI", DLI_NOT_YET.to_string())),
        End::Debug { .. } => "debugging",
        End::XmlEvent(_) => "XML and JSON",
        End::Invoke(_) => "objects",
    };
    Some((what, not_yet(what)))
}

/// The commands of EXEC CICS which are executed with `CHARSET"EBCDIC"`: their characters are names
/// and texts which CICS sets, which are converted (see the module).
const CICS_IN_EBCDIC: &[CicsCommand] = &[
    CicsCommand::Abend,
    CicsCommand::Address,
    CicsCommand::AskTime,
    CicsCommand::Assign,
    CicsCommand::Delay,
    CicsCommand::Deq,
    CicsCommand::Enq,
    CicsCommand::FormatTime,
    CicsCommand::FreeMain,
    CicsCommand::GetMain,
    CicsCommand::HandleAbend,
    CicsCommand::HandleAid,
    CicsCommand::HandleCondition,
    CicsCommand::IgnoreCondition,
    CicsCommand::Link,
    CicsCommand::Pop,
    CicsCommand::Push,
    CicsCommand::Return,
    CicsCommand::SyncPoint,
    CicsCommand::Xctl,
];

/// The command of EXEC CICS, as the refusal names it, if it is refused with `CHARSET"EBCDIC"`.
fn cics_refused(c: &Cics) -> Option<&'static str> {
    if !CICS_IN_EBCDIC.contains(&c.command) {
        return Some(c.command.name());
    }
    // The TCTUA has what the description of the input gives (`cics.tctua`).
    (c.command == CicsCommand::Address && c.options.iter().any(|(name, _)| name == "TCTUA")).then_some("ADDRESS TCTUA")
}

/// Why a command of EXEC CICS is refused with `CHARSET"EBCDIC"`.
fn cics_not_yet(command: &str) -> String {
    format!(
        "not supported: EXEC CICS {command} with CHARSET\"EBCDIC\", as what it reads from the description of the input or writes to the output is not converted between ASCII and EBCDIC here; only ABEND, ADDRESS (without TCTUA), ASKTIME, ASSIGN, DELAY, DEQ, ENQ, FORMATTIME, FREEMAIN, GETMAIN, HANDLE ABEND, HANDLE AID, HANDLE CONDITION, IGNORE CONDITION, LINK, POP HANDLE, PUSH HANDLE, RETURN, SYNCPOINT and XCTL are, whose characters are names and the texts which CICS sets, the fields of the EIB among them"
    )
}

/// Why EXEC DLI is refused with `CHARSET"EBCDIC"`.
const DLI_NOT_YET: &str = "not supported: EXEC DLI with CHARSET\"EBCDIC\", as the segments and keys of the description of the input, the segment names and search arguments which the program gives, and the status codes, segment and DBD names which DL/I puts into the DIB and the PCBs are not converted between ASCII and EBCDIC here";
