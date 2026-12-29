//! [MF] The file statuses of RM/COBOL, which a program with FILETYPE"21" always gets, for files of every organization (BKCGCGRMSCS003 of
//! Enterprise Developer 2.3 to 11.0; uxs1742952241456 of 12.0). DIALECT"RM" sets that directive.
//!
//! The table of the page has 35, 37, 38, 41, 42, 43 and 46 to 49 as they are without the directive, and 93, 98 and 99 where Micro Focus has
//! 9/065, 9/071 and 9/139, and 9/068. The statuses which it does not have are of two kinds:
//!
//! - With two digits, such as 10, 22 or 34: they stay, which is our reading, as Appendix A of the RM/COBOL User's Guide 12 (pp. 419 to 427)
//!   has them with the same meaning. A program which can see one of the errors among them (3x) is told so once for each file.
//! - 9/007, 9/009, 9/018, 9/021, 9/029, 9/041, 9/042 and 9/129, for which no page of Micro Focus has a status of RM/COBOL: the point UFI061
//!   (docs/evidence/micro-focus.md#mf-rm-statuses).
//!   Where it is accepted they are what Appendix A has for the error: [`of_rm_cobol`].
//!
//! `CobolFile.java` has the same, with the same texts.

use std::cell::RefCell;
use std::collections::HashSet;

use cobaltite_rules::unspecified::Policy;

use crate::files::{self, Status};

/// The point of the statuses which have no counterpart.
pub const NO_COUNTERPART: &str = "UFI061";

thread_local! {
    /// The files which were told. A run is on one thread.
    static WARNED: RefCell<HashSet<String>> = RefCell::default();
}

/// The status of RM/COBOL for one of Micro Focus, or none where no page has it.
pub fn of(status: Status) -> Option<Status> {
    match status {
        files::FILE_LOCKED => Some(*b"93"),
        files::RECORD_LOCKED => Some(*b"99"),
        // 9/139, "Record length or key inconsistent", which is 39 and 44 without the directive (fhscod of Server Express 2.0).
        [b'3', b'9'] | [b'4', b'4'] => Some(*b"98"),
        _ if files::is_extended(status) => None,
        _ => Some(status),
    }
}

/// What RM/COBOL itself has for a status which the page does not have, by Appendix A of its User's Guide 12: a full disk is 34 for a sequential
/// file (p. 424) and 24 for a relative or indexed one (p. 423), a damaged index 98, and so a file whose length does not fit the record length
/// (p. 436), a DELETE FILE of an open file 41 (p. 427), a WRITE with a relative key below one 24 (p. 423), and a file which cannot be found by its path 35 (p. 424), which is so for a folder that is not there. It has no broken pipe and no
/// folder in place of a file: they are errors of the operating system, and those are 30 (pp. 424 and 439), which is our inference.
fn of_rm_cobol(status: Status, is_keyed: bool) -> Status {
    match status {
        files::DISK_FULL if is_keyed => *b"24",
        files::DISK_FULL => *b"34",
        files::BROKEN_INDEX | files::PART_RECORD => *b"98",
        files::NO_FOLDER => *b"35",
        files::DELETES_OPEN => *b"41",
        files::RECORD_ZERO => *b"24",
        files::BROKEN_PIPE | files::IS_FOLDER => *b"30",
        _ => status,
    }
}

/// Whether the page has the status, or tells by what it is that it cannot have it: a success, or the end of a file, or an invalid key.
fn is_told(status: Status) -> bool {
    status[0] != b'3' || matches!(&status, b"35" | b"37" | b"38" | b"39")
}

/// What the FILE STATUS item of the file `name` gets after `what`, or why the run ends there. `is_keyed`: a relative or indexed file.
pub fn told(what: &str, name: &str, is_keyed: bool, status: Status) -> Result<Status, String> {
    if !is_told(status) && WARNED.with_borrow_mut(|warned| warned.insert(name.to_string())) {
        eprintln!(
            "warning: the file status {} of {name} with FILETYPE\"21\" is not in the list of the statuses of RM/COBOL (BKCGCGRMSCS003); it is \
             given as it is without the directive, as RM/COBOL itself has it (RM/COBOL User's Guide 12, Appendix A)",
            files::status_text(status)
        );
    }
    of(status).map_or_else(
        || {
            let place = format!(
                "not supported: {what} {name} with FILE STATUS and FILETYPE\"21\", which failed with the status {}, for which no page has a status \
                 of RM/COBOL (BKCGCGRMSCS003)",
                files::status_text(status)
            );
            crate::running::decide("UFI061", &Policy::default()).noted().map_err(|r| r.with(&place)).map(|_| of_rm_cobol(status, is_keyed))
        },
        Ok,
    )
}

/// The status in the message with which a run ends that does not look at it: that of RM/COBOL, whose second character is told as the number
/// of its byte: "9/051" is 93 (BKCGCGRMSCS003 of 2.3 Update 2 to 11.0).
pub fn text(status: Status) -> String {
    match of(status) {
        Some([b'9', second]) => format!("9/{second:03}"),
        _ => files::status_text(status),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table of BKCGCGRMSCS003, and what it does not have.
    #[test]
    fn statuses_of_rm_cobol_bkcgcgrmscs003() {
        for same in [b"00", b"02", b"04", b"05", b"07", b"10", b"14", b"21", b"22", b"23", b"24", b"30", b"34", b"35", b"37", b"38", b"41", b"42", b"43", b"46", b"47", b"48", b"49"] {
            assert_eq!((of(*same), text(*same)), (Some(*same), String::from_utf8(same.to_vec()).unwrap()));
        }
        for (micro_focus, rm, shown) in [(files::FILE_LOCKED, b"93", "9/051"), (files::RECORD_LOCKED, b"99", "9/057"), (*b"39", b"98", "9/056"), (*b"44", b"98", "9/056")] {
            assert_eq!((of(micro_focus), text(micro_focus)), (Some(*rm), shown.to_string()));
        }
        for (none, shown) in [
            (files::DISK_FULL, "9/007"),
            (files::NO_FOLDER, "9/009"),
            (files::PART_RECORD, "9/018"),
            (files::IS_FOLDER, "9/021"),
            (files::DELETES_OPEN, "9/029"),
            (files::RECORD_ZERO, "9/129"),
            (files::BROKEN_INDEX, "9/041"),
            (files::BROKEN_PIPE, "9/042"),
        ] {
            assert_eq!((of(none), text(none)), (None, shown.to_string()));
        }
    }

    /// UFI061: refused at the place by default; `unguaranteed` gives the status which RM/COBOL has (User's Guide 12, pp. 423, 424, 436).
    #[test]
    fn a_full_disk_is_a_point_ufi061_bkcgcgrmscs003() {
        let refusal = told("writing", "F", false, files::DISK_FULL).unwrap_err();
        assert!(refusal.starts_with("not supported: writing F with FILE STATUS and FILETYPE\"21\", which failed with the status 9/007, for which no page"), "{refusal}");
        assert!(refusal.contains("UFI061"), "{refusal}");
        let mut accepts = Policy::default();
        accepts.take("UFI061=unguaranteed").unwrap();
        crate::set_unspecified(vec![accepts]);
        for (status, is_keyed, rm) in [
            (files::DISK_FULL, false, b"34"),
            (files::DISK_FULL, true, b"24"),
            (files::BROKEN_INDEX, true, b"98"),
            (files::PART_RECORD, false, b"98"),
            (files::NO_FOLDER, false, b"35"),
            (files::IS_FOLDER, true, b"30"),
            (files::DELETES_OPEN, false, b"41"),
            (files::RECORD_ZERO, true, b"24"),
            (files::BROKEN_PIPE, false, b"30"),
        ] {
            assert_eq!(told("writing", "F", is_keyed, status), Ok(*rm));
        }
        crate::set_unspecified(Vec::new());
    }

    /// Only an error whose status the page does not have is told.
    #[test]
    fn what_the_page_does_not_have() {
        assert!([b"30", b"34"].iter().all(|s| !is_told(**s)));
        assert!([b"00", b"10", b"22", b"35", b"39", b"41"].iter().all(|s| is_told(**s)));
    }
}
