//! What reading a source takes besides the source itself: the folders listed to find
//! copybooks, the files read or looked for (also those which are not there), and the
//! environment variables used. A cache of what was found in a source is right as long as
//! these are the same, so whatever looks for or reads a file while a source is read tells it
//! here. Only while [`recorded`] runs on the thread; else nothing is kept.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Inputs {
    pub folders: BTreeSet<PathBuf>,
    pub files: BTreeSet<PathBuf>,
    pub variables: BTreeSet<String>,
    /// What those of `files` had when they were read which settings are found from ([`read`], [`is_file`], [`had`]):
    /// `None` for one which was not there or could not be read; several where it changed in between.
    pub contents: BTreeMap<PathBuf, BTreeSet<Option<Vec<u8>>>>,
}

thread_local! {
    static READ: RefCell<Option<Inputs>> = const { RefCell::new(None) };
}

/// Puts back what was being recorded before, also if `f` panics.
struct Outer(Option<Option<Inputs>>);

impl Drop for Outer {
    fn drop(&mut self) {
        if let Some(outer) = self.0.take() {
            READ.with(|r| *r.borrow_mut() = outer);
        }
    }
}

/// Runs `f`, with what it reads.
pub fn recorded<T>(f: impl FnOnce() -> T) -> (T, Inputs) {
    let mut outer = Outer(Some(READ.with(|r| r.replace(Some(Inputs::default())))));
    let out = f();
    let inputs = READ.with(|r| r.borrow_mut().take()).unwrap_or_default();
    READ.with(|r| *r.borrow_mut() = outer.0.take().unwrap_or_default());
    (out, inputs)
}

fn with(f: impl FnOnce(&mut Inputs)) {
    READ.with(|r| {
        if let Some(inputs) = r.borrow_mut().as_mut() {
            f(inputs);
        }
    });
}

/// A folder whose files were listed.
pub fn folder(path: &Path) {
    with(|i| _ = i.folders.insert(path.to_path_buf()));
}

/// A file which was read, or looked for.
pub fn file(path: &Path) {
    with(|i| _ = i.files.insert(path.to_path_buf()));
}

/// A file which settings are found from, with what it had when it was read, `None` if it could not be.
pub fn had(path: &Path, contents: Option<&[u8]>) {
    with(|i| {
        i.files.insert(path.to_path_buf());
        i.contents.entry(path.to_path_buf()).or_default().insert(contents.map(<[u8]>::to_vec));
    });
}

/// Reads a file which settings are found from, and tells what it had.
pub fn read(path: &Path) -> std::io::Result<Vec<u8>> {
    let bytes = std::fs::read(path);
    had(path, bytes.as_deref().ok());
    bytes
}

/// Whether a file which settings are found from is there, and tells it if it is not.
pub fn is_file(path: &Path) -> bool {
    let is_there = path.is_file();
    match is_there {
        true => file(path),
        false => had(path, None),
    }
    is_there
}

/// An environment variable which was used.
pub fn variable(name: &str) {
    with(|i| _ = i.variables.insert(name.to_string()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_while_recorded() {
        file(Path::new("before"));
        let ((), inputs) = recorded(|| {
            folder(Path::new("copy"));
            file(Path::new("copy/A.cpy"));
            variable("COBDIR");
            let ((), inner) = recorded(|| file(Path::new("inner")));
            assert_eq!(inner.files.len(), 1);
        });
        assert_eq!(inputs.folders.len(), 1);
        assert_eq!(inputs.files.iter().map(|f| f.to_string_lossy().into_owned()).collect::<Vec<_>>(), ["copy/A.cpy"]);
        assert_eq!(inputs.variables.len(), 1);
        let result = std::panic::catch_unwind(|| recorded(|| panic!("in")));
        assert!(result.is_err());
        let ((), after) = recorded(|| file(Path::new("after")));
        assert_eq!(after.files.len(), 1);
    }

    /// The bytes which were read are kept, not those which the file has afterwards, and all of them where it was
    /// read again with others.
    #[test]
    fn contents_as_they_were_read() {
        let path = std::env::temp_dir().join(format!("cobaltite-core-inputs-{}.cfg", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let ((), inputs) = recorded(|| {
            assert!(!is_file(&path));
            assert!(read(&path).is_err());
            std::fs::write(&path, "MODE=").unwrap();
            assert!(is_file(&path));
            assert_eq!(read(&path).unwrap(), b"MODE=");
            std::fs::write(&path, "MODE=ANSI\n").unwrap();
        });
        let _ = std::fs::remove_file(&path);
        assert_eq!(inputs.files, BTreeSet::from([path.clone()]));
        assert_eq!(inputs.contents, BTreeMap::from([(path, BTreeSet::from([None, Some(b"MODE=".to_vec())]))]));
    }
}
