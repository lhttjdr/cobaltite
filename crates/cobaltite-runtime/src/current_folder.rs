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

/// `folder` is whole, without symbolic links, as `canonicalize` gives it. A program sees it as the system gives the current folder.
pub(crate) fn change(folder: PathBuf) {
    CHANGED.set(Some(if cfg!(windows) { folder.to_str().and_then(plain).unwrap_or(folder) } else { folder }));
}

/// `\\?\D:\data` and `\\?\UNC\server\data`, the names which `canonicalize` gives on Windows, as `D:\data` and `\\server\data`. None if it is another
/// form, which has no such name.
fn plain(folder: &str) -> Option<PathBuf> {
    let rest = folder.strip_prefix(r"\\?\")?;
    if let Some(shared) = rest.strip_prefix(r"UNC\") {
        return Some(format!(r"\\{shared}").into());
    }
    matches!(rest.as_bytes(), [letter, b':', b'\\', ..] if letter.is_ascii_alphabetic()).then(|| rest.into())
}

/// At the end of a run.
pub(crate) fn forget() {
    CHANGED.set(None);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "Contains the current working directory" (HRCLRHCALL2C): in the form in which Windows gives it to every program.
    #[test]
    fn names_of_canonicalize_as_windows_writes_them_hrclrhcall2c() {
        for (canonical, expected) in [
            (r"\\?\D:\data\in", Some(r"D:\data\in")),
            (r"\\?\d:\", Some(r"d:\")),
            (r"\\?\UNC\server\share\in", Some(r"\\server\share\in")),
            (r"\\?\Volume{b75e2c83-0000-0000-0000-602f00000000}\in", None),
            (r"D:\data", None),
            ("/data/in", None),
        ] {
            assert_eq!(plain(canonical), expected.map(PathBuf::from), "{canonical}");
        }
    }

    /// What `canonicalize` gives of the current folder is, once changed to, the name which the system has for it.
    #[test]
    fn the_folder_changed_to_has_the_name_of_the_system_hrclrhcall1h() {
        let there = std::env::current_dir().unwrap();
        change(std::fs::canonicalize(&there).unwrap());
        let now = current().unwrap();
        forget();
        assert!(!now.to_string_lossy().starts_with(r"\\?\") && now.is_absolute(), "{now:?}");
        assert_eq!(std::fs::canonicalize(now).unwrap(), std::fs::canonicalize(there).unwrap());
    }
}
