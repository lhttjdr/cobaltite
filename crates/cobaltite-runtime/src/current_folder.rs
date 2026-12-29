//! [MF] The current folder of the run, which CBL_CHANGE_DIR changes "for the run unit" (HRCLRHCALL1H; design/mf-library-files.md).
//! The one of the process stays: the paths of the description of the input, of locks and of files which are open are relative to
//! that, and Java cannot change it. `CobolFile.at` has the same rule.

use std::cell::RefCell;
use std::io;
use std::path::{Path, PathBuf};

thread_local! {
    /// A run is on one thread. None: that of the process.
    static CHANGED: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

/// Where a path which the program names is.
pub fn at(path: &Path) -> PathBuf {
    CHANGED.with_borrow(|c| match c {
        Some(folder) if !path.as_os_str().is_empty() => folder.join(path),
        _ => path.to_path_buf(),
    })
}

/// The folder which the program has changed to, for a process which the run starts.
pub fn changed() -> Option<PathBuf> {
    CHANGED.with_borrow(Clone::clone)
}

/// The current folder, whole.
pub(crate) fn current() -> io::Result<PathBuf> {
    changed().map_or_else(std::env::current_dir, Ok)
}

/// `folder` is whole, without symbolic links, as the system gives the current folder.
pub(crate) fn change(folder: PathBuf) {
    CHANGED.set(Some(folder));
}

/// At the end of a run.
pub(crate) fn forget() {
    CHANGED.set(None);
}
