//! Recognizing COBOL source files and copybooks by extension
//! (`koopa.cobol.CobolFiles`).
//!
//! By default source files have extension CBL or COB, and copybooks CPY or
//! COPY (ignoring case). The Java system properties `koopa.sources`,
//! `koopa.cobol.sources`, `koopa.copybooks` and `koopa.cobol.copybooks`
//! become the fields of [`CobolFilesConfig`]. The Java static state becomes a
//! process-wide instance reachable through [`CobolFiles::global`], unless a
//! thread has its own extensions for copybooks.

use std::cell::RefCell;
use std::path::Path;
use std::sync::{OnceLock, RwLock, RwLockReadGuard, RwLockWriteGuard};

use crate::util::{extension_of, file_name_of};

/// Raw configuration values, mirroring the Java system properties. Each is
/// a comma separated list of extensions; `None` means "not set".
#[derive(Clone, Debug, Default)]
pub struct CobolFilesConfig {
    /// `koopa.sources`
    pub sources: Option<String>,
    /// `koopa.cobol.sources`
    pub cobol_sources: Option<String>,
    /// `koopa.copybooks`
    pub copybooks: Option<String>,
    /// `koopa.cobol.copybooks`
    pub cobol_copybooks: Option<String>,
}

/// The known source and copybook extensions (upper case, insertion ordered).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CobolFiles {
    source_extensions: Vec<String>,
    copybook_extensions: Vec<String>,
}

impl Default for CobolFiles {
    fn default() -> CobolFiles {
        CobolFiles::from_config(&CobolFilesConfig::default())
    }
}

fn global_cell() -> &'static RwLock<CobolFiles> {
    static GLOBAL: OnceLock<RwLock<CobolFiles>> = OnceLock::new();
    GLOBAL.get_or_init(|| RwLock::new(CobolFiles::default()))
}

thread_local! {
    static THREAD: RefCell<Option<CobolFiles>> = const { RefCell::new(None) };
}

fn add(set: &mut Vec<String>, value: String) {
    if !set.contains(&value) {
        set.push(value);
    }
}

fn remove(set: &mut Vec<String>, value: &str) {
    set.retain(|v| v != value);
}

/// Java's `String.split(",")`: trailing empty strings are dropped.
fn java_split_commas(s: &str) -> Vec<&str> {
    if !s.contains(',') {
        return vec![s];
    }
    let mut parts: Vec<&str> = s.split(',').collect();
    while parts.last() == Some(&"") {
        parts.pop();
    }
    parts
}

impl CobolFiles {
    /// Builds the extension sets from configuration (`CobolFiles.configure`).
    pub fn from_config(config: &CobolFilesConfig) -> CobolFiles {
        let mut files = CobolFiles { source_extensions: Vec::new(), copybook_extensions: Vec::new() };

        if config.sources.is_none() && config.cobol_sources.is_none() {
            add(&mut files.source_extensions, "CBL".into());
            add(&mut files.source_extensions, "COB".into());
        } else {
            files.add_source_extensions(config.sources.as_deref());
            files.add_source_extensions(config.cobol_sources.as_deref());
        }

        if config.copybooks.is_none() && config.cobol_copybooks.is_none() {
            add(&mut files.copybook_extensions, "CPY".into());
            add(&mut files.copybook_extensions, "COPY".into());
        } else {
            files.add_copybook_extensions(config.copybooks.as_deref());
            files.add_copybook_extensions(config.cobol_copybooks.as_deref());
        }

        files
    }

    /// The process-wide settings (the Java static state).
    pub fn global() -> RwLockReadGuard<'static, CobolFiles> {
        global_cell().read().unwrap_or_else(|e| e.into_inner())
    }

    pub fn global_mut() -> RwLockWriteGuard<'static, CobolFiles> {
        global_cell().write().unwrap_or_else(|e| e.into_inner())
    }

    /// Calls `f` with the settings of this thread, or else the process-wide ones.
    pub fn with_current<R>(f: impl FnOnce(&CobolFiles) -> R) -> R {
        THREAD.with_borrow(|own| match own {
            Some(files) => f(files),
            None => f(&CobolFiles::global()),
        })
    }

    /// Sets the copybook extensions for this thread only, so that threads can
    /// parse files of different projects. `None` goes back to those of the
    /// process.
    pub fn set_thread_copybook_extensions(extensions: Option<&[&str]>) {
        THREAD.set(extensions.map(|e| {
            let mut files = CobolFiles::default();
            files.set_copybook_extensions(e);
            files
        }));
    }

    /// Reconfigures the process-wide settings (`CobolFiles.configure`).
    pub fn configure(config: &CobolFilesConfig) {
        *CobolFiles::global_mut() = CobolFiles::from_config(config);
    }

    fn add_source_extensions(&mut self, extra: Option<&str>) {
        let Some(extra) = extra else { return };
        for e in java_split_commas(extra) {
            let e = e.trim().to_uppercase();
            if e.is_empty() {
                add(&mut self.source_extensions, String::new());
            } else {
                remove(&mut self.copybook_extensions, &e);
                add(&mut self.source_extensions, e);
            }
        }
    }

    fn add_copybook_extensions(&mut self, extra: Option<&str>) {
        let Some(extra) = extra else { return };
        for e in java_split_commas(extra) {
            let e = e.trim().to_uppercase();
            if e.is_empty() {
                add(&mut self.copybook_extensions, String::new());
            } else {
                remove(&mut self.source_extensions, &e);
                add(&mut self.copybook_extensions, e);
            }
        }
    }

    /// Sets the source extensions; any of them are removed from the copybook
    /// extensions.
    pub fn set_source_extensions(&mut self, extensions: &[&str]) {
        self.source_extensions.clear();
        for e in extensions {
            let e = e.trim().to_uppercase();
            remove(&mut self.copybook_extensions, &e);
            add(&mut self.source_extensions, e);
        }
    }

    /// Sets the copybook extensions; any of them are removed from the source
    /// extensions.
    pub fn set_copybook_extensions(&mut self, extensions: &[&str]) {
        self.copybook_extensions.clear();
        for e in extensions {
            let e = e.trim().to_uppercase();
            remove(&mut self.source_extensions, &e);
            add(&mut self.copybook_extensions, e);
        }
    }

    /// Description as used in file choosers.
    pub fn full_description(&self) -> String {
        format!("{}, {}", self.source_extensions.join(", "), self.copybook_extensions.join(", "))
    }

    /// Is the given path an existing file with a COBOL extension ?
    pub fn is_cobol_file(&self, file: &Path) -> bool {
        file.is_file() && self.is_cobol_file_name(&file_name_of(file))
    }

    /// Does the file name have a COBOL (source or copybook) extension ?
    pub fn is_cobol_file_name(&self, name: &str) -> bool {
        let ext = extension_of(name).to_uppercase();
        self.source_extensions.contains(&ext) || self.copybook_extensions.contains(&ext)
    }

    /// Does the file's extension indicate a copybook ?
    pub fn is_copybook_file(&self, file: &Path) -> bool {
        self.is_copybook(&file_name_of(file))
    }

    /// Does the file name's extension indicate a copybook ?
    pub fn is_copybook(&self, file_name: &str) -> bool {
        let ext = extension_of(file_name).to_uppercase();
        self.copybook_extensions.contains(&ext)
    }

    /// `getFilenameFilter(filesOnly)`.
    pub fn accepts_file_name(&self, dir: &Path, name: &str, files_only: bool) -> bool {
        (!files_only && dir.is_dir()) || self.is_cobol_file_name(name)
    }

    /// `getCopybookFilenameFilter(filesOnly)`.
    pub fn accepts_copybook_file_name(&self, dir: &Path, name: &str, files_only: bool) -> bool {
        (!files_only && dir.is_dir()) || self.is_copybook(name)
    }

    pub fn source_extensions(&self) -> &[String] {
        &self.source_extensions
    }

    pub fn copybook_extensions(&self) -> &[String] {
        &self.copybook_extensions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let f = CobolFiles::default();
        assert_eq!(f.source_extensions(), &["CBL", "COB"]);
        assert_eq!(f.copybook_extensions(), &["CPY", "COPY"]);
        assert!(f.is_cobol_file_name("x.cbl"));
        assert!(f.is_cobol_file_name("x.Copy"));
        assert!(!f.is_cobol_file_name("x.txt"));
        assert!(f.is_copybook("A.B.cpy"));
        assert!(!f.is_copybook("A.cob"));
        assert!(!f.is_copybook("A"));
    }

    #[test]
    fn of_a_thread() {
        let is_copybook = |name: &'static str| CobolFiles::with_current(move |f| f.is_copybook(name));
        std::thread::spawn(move || {
            CobolFiles::set_thread_copybook_extensions(Some(&["inc", "cbl"]));
            assert!(is_copybook("A.INC") && is_copybook("A.cbl") && !is_copybook("A.cpy"));
            // Nothing is left of those before.
            CobolFiles::set_thread_copybook_extensions(Some(&["cpy"]));
            assert!(CobolFiles::with_current(|f| f.source_extensions() == ["CBL", "COB"]));
            CobolFiles::set_thread_copybook_extensions(Some(&["inc"]));
            assert!(std::thread::spawn(move || is_copybook("A.cpy") && !is_copybook("A.inc")).join().unwrap());
            CobolFiles::set_thread_copybook_extensions(None);
            assert!(is_copybook("A.cpy"));
        })
        .join()
        .unwrap();
    }

    #[test]
    fn configured() {
        let f = CobolFiles::from_config(&CobolFilesConfig {
            cobol_sources: Some("cbl, cpy".into()),
            ..Default::default()
        });
        assert_eq!(f.source_extensions(), &["CBL", "CPY"]);
        assert_eq!(f.copybook_extensions(), &["CPY", "COPY"]);

        let f = CobolFiles::from_config(&CobolFilesConfig {
            sources: Some("cbl".into()),
            copybooks: Some("cob,,".into()),
            cobol_copybooks: Some(",inc".into()),
            ..Default::default()
        });
        assert_eq!(f.source_extensions(), &["CBL"]);
        assert_eq!(f.copybook_extensions(), &["COB", "", "INC"]);
        assert!(f.is_copybook("SQLCA"));

        let mut f = CobolFiles::default();
        f.set_copybook_extensions(&["cbl"]);
        assert_eq!(f.source_extensions(), &["COB"]);
        assert_eq!(f.copybook_extensions(), &["CBL"]);
    }
}
