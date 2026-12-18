//! What reading a source takes besides the source itself: the folders listed to find
//! copybooks, the files read or looked for (also those which are not there), and the
//! environment variables used. A cache of what was found in a source is right as long as
//! these are the same, so whatever looks for or reads a file while a source is read tells it
//! here. Only while [`recorded`] runs on the thread; else nothing is kept.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Inputs {
    pub folders: BTreeSet<PathBuf>,
    pub files: BTreeSet<PathBuf>,
    pub variables: BTreeSet<String>,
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
}
