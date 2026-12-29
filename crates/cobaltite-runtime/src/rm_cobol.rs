//! [MF] Indexed files with IDXFORMAT"21", the format of RM/COBOL (HRCDRHCDIR3N), which FILETYPE"21" sets too (HRCDRHCDIR37;
//! nip1742952235334). No manual has the layout of these files (docs/evidence/README.md#rm-cobol-file-formats), so the files of a
//! program are kept in the format which they have without the directive, and an OPEN tells so once for each file. One which RM/COBOL or
//! Visual COBOL wrote is told by its mark and refused in every mode, before anything of it is changed.
//!
//! `KeyedFile.java` has the same, with the same texts.

use std::cell::RefCell;
use std::collections::HashSet;
use std::io::Read;
use std::path::{Path, PathBuf};

/// The mark of an indexed file of RM/COBOL, and where it is (docs/evidence/README.md#rm-cobol-file-formats). A file kept here can have it
/// only where the first record has these letters there: that one is refused too, as nothing else tells the two apart.
const MARK: &[u8] = b"RMKF";
const MARK_AT: usize = 6;

thread_local! {
    /// The files which were told. A run is on one thread.
    static WARNED: RefCell<HashSet<PathBuf>> = RefCell::default();
}

fn is_of_rm_cobol(path: &Path) -> bool {
    // What is no file, such as a pipe, is not looked into: that could wait.
    if !path.metadata().is_ok_and(|m| m.is_file()) {
        return false;
    }
    let mut start = Vec::new();
    // What cannot be read has its status from the OPEN itself, but for OUTPUT, which need not read.
    let read = std::fs::File::open(path).and_then(|f| f.take((MARK_AT + MARK.len()) as u64).read_to_end(&mut start));
    read.is_ok() && start.get(MARK_AT..) == Some(MARK)
}

/// Before an OPEN of the file `name`, in any mode: why it is refused, if the file is one of RM/COBOL.
pub(crate) fn refused_file(name: &str, path: &Path) -> Result<(), String> {
    match is_of_rm_cobol(path) {
        false => Ok(()),
        true => Err(format!(
            "not supported: opening {name} ({}) with IDXFORMAT\"21\": it has RMKF at its 7th byte, as an indexed file of RM/COBOL or \
             Visual COBOL has, and such files are not read or written here; it is left as it is (HRCDRHCDIR3N, GUID-8F9ACEE9). If \
             Cobaltite wrote it, and these are letters of its first record, IDXFORMAT\"0\" opens it",
            path.display()
        )),
    }
}

/// After an OPEN which went well.
pub(crate) fn warn(name: &str, path: &Path) {
    if WARNED.with_borrow_mut(|warned| warned.insert(crate::run_lock::resolved(path))) {
        eprintln!(
            "warning: the indexed file {name} ({}) is kept in a format of Cobaltite's own, not in that of RM/COBOL which IDXFORMAT\"21\" asks \
             for: RM/COBOL and Visual COBOL cannot read it, and files which they wrote cannot be read or written here (HRCDRHCDIR3N)",
            path.display()
        );
    }
}
