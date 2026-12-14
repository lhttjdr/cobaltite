//! Copybook lookup (`koopa.cobol.Copybooks` and `koopa.cobol.copybooks.*`).
//!
//! The Java `koopa.copybooks.locator` system property named a class to
//! instantiate; in Rust a custom locator is installed with
//! [`Copybooks::set_locator`] instead.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, RwLock};

use crate::files::CobolFiles;
use crate::util::{self, eq_ignore_case, name_of, FilenameFilter};

/// Locates copybooks (`koopa.cobol.copybooks.CopybookLocator`).
///
/// The spec on copybook resolution: "The implementor shall define the rules
/// for locating the library text referenced by text-name-1 or literal-1. When
/// neither library-name-1 nor literal-2 is specified, a default COBOL library
/// is used. The implementor defines the mechanism for identifying the default
/// COBOL library."
pub trait CopybookLocator: Send + Sync {
    fn locate(
        &self,
        text_name: &str,
        library_name: Option<&str>,
        source_file: Option<&Path>,
        copybook_paths: &[PathBuf],
    ) -> Option<PathBuf>;
}

/// Accepts copybooks (as per [`CobolFiles::is_copybook`]) whose name matches
/// the given one (`koopa.cobol.copybooks.IsCopybookNamed`; also used for the
/// identical `koopa.cobol.projects.IsCopybookNamed`).
#[derive(Clone, Debug)]
pub struct IsCopybookNamed {
    file_name: String,
}

impl IsCopybookNamed {
    pub fn new(file_name: impl Into<String>) -> IsCopybookNamed {
        IsCopybookNamed { file_name: file_name.into() }
    }
}

impl FilenameFilter for IsCopybookNamed {
    fn accept(&self, _dir: &Path, name: &str) -> bool {
        // If the names match exactly then we'll assume we have got the right
        // file.
        if eq_ignore_case(&self.file_name, name) {
            return true;
        }
        let is_copybook = CobolFiles::with_current(|f| f.is_copybook(name));
        // A name with an extension is that of this file, and of no other: BOOK.SEL is not
        // BOOK.cpy. (In Java it was.) But it can be BOOK.SEL.cpy.
        is_copybook && eq_ignore_case(name_of(name), &self.file_name)
    }
}

impl fmt::Display for IsCopybookNamed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.file_name)
    }
}

/// Accepts only the very name, which is to be looked for first: BOOK.FD and BOOK.cpy can
/// be in the same folder. Not in Java.
struct IsNamed(String);

impl FilenameFilter for IsNamed {
    fn accept(&self, _dir: &Path, name: &str) -> bool {
        eq_ignore_case(&self.0, name)
    }
}

/// Accepts copybooks which are named like programs, as those of OpenTP1 and
/// XMAP3 are (`DCTRN.cbl`). Not in Java.
struct IsSourceNamed(String);

impl FilenameFilter for IsSourceNamed {
    fn accept(&self, dir: &Path, name: &str) -> bool {
        CobolFiles::with_current(|f| f.is_cobol_file_name(name))
            && eq_ignore_case(name_of(name), &self.0)
            && !cobaltite_core::util::is_program(dir.join(name))
    }
}

/// Accepts those which come with us, whatever the extensions of copybooks are.
/// Not in Java.
struct IsBuiltInNamed(String);

impl FilenameFilter for IsBuiltInNamed {
    fn accept(&self, dir: &Path, name: &str) -> bool {
        cobaltite_copybooks::is_built_in(dir) && eq_ignore_case(name, &format!("{}.cpy", name_of(&self.0)))
    }
}

fn is_literal(name: &str) -> bool {
    name.len() >= 2
        && ((name.starts_with('"') && name.ends_with('"')) || (name.starts_with('\'') && name.ends_with('\'')))
}

fn unquote(name: &str) -> &str {
    if is_literal(name) {
        &name[1..name.len() - 1]
    } else {
        name
    }
}

/// The lookup shared by [`DefaultCopybookLocator`] and
/// [`crate::StandardCobolProject`]: look in the source file's folder first,
/// then in each copybook path, each possibly offset by the library name. The
/// first match wins. A copybook path can also have copybooks with the
/// extension of programs.
pub fn locate_by_name(
    text_name: &str,
    library_name: Option<&str>,
    source_file: Option<&Path>,
    copybook_paths: &[PathBuf],
) -> Option<PathBuf> {
    // Unquote the copybook and library names if needed.
    let text_name = unquote(text_name);
    let library_name = library_name.map(unquote);

    // Candidates must differ from the current file (avoiding recursion), and
    // must be a copybook with a matching name.
    let filter = util::and(vec![util::exclude(source_file), Box::new(IsCopybookNamed::new(text_name))]);

    let exact = util::and(vec![util::exclude(source_file), Box::new(IsNamed(text_name.into()))]);

    if let Some(source) = source_file {
        let folders = util::offset_path(library_name, source.parent());
        let found = [&exact, &filter].iter().find_map(|f| util::find(&folders, &***f, &util::first));
        if found.is_some() {
            return found;
        }
    }
    let named_as_source = util::and(vec![util::exclude(source_file), Box::new(IsSourceNamed(text_name.into()))]);
    let built_in: Box<dyn FilenameFilter> = Box::new(IsBuiltInNamed(text_name.into()));
    util::offset_paths(library_name, copybook_paths).iter().find_map(|folder| {
        if !cobaltite_copybooks::is_meant(folder, text_name, source_file) {
            return None;
        }
        let folder = std::slice::from_ref(folder);
        [&exact, &filter, &named_as_source, &built_in].iter().find_map(|f| util::find(folder, &***f, &util::first))
    })
}

/// Looks for copybooks by name, first next to the source file, then in each
/// copybook path (`koopa.cobol.copybooks.DefaultCopybookLocator`).
#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultCopybookLocator;

impl CopybookLocator for DefaultCopybookLocator {
    fn locate(
        &self,
        text_name: &str,
        library_name: Option<&str>,
        source_file: Option<&Path>,
        copybook_paths: &[PathBuf],
    ) -> Option<PathBuf> {
        locate_by_name(text_name, library_name, source_file, copybook_paths)
    }
}

fn locator_cell() -> &'static RwLock<Arc<dyn CopybookLocator>> {
    static LOCATOR: OnceLock<RwLock<Arc<dyn CopybookLocator>>> = OnceLock::new();
    LOCATOR.get_or_init(|| RwLock::new(Arc::new(DefaultCopybookLocator)))
}

/// A set of copybook paths, resolved through the process-wide
/// [`CopybookLocator`] (`koopa.cobol.Copybooks`).
#[derive(Clone, Debug, Default)]
pub struct Copybooks {
    copybook_paths: Vec<PathBuf>,
}

impl Copybooks {
    pub fn new() -> Copybooks {
        Copybooks::default()
    }

    /// Installs the locator to use; `None` reinstalls the default one.
    pub fn set_locator(locator: Option<Arc<dyn CopybookLocator>>) {
        let locator = locator.unwrap_or_else(|| Arc::new(DefaultCopybookLocator));
        *locator_cell().write().unwrap_or_else(|e| e.into_inner()) = locator;
    }

    pub fn locate(&self, text_name: &str, library_name: Option<&str>, source_file: Option<&Path>) -> Option<PathBuf> {
        let locator = locator_cell().read().unwrap_or_else(|e| e.into_inner()).clone();
        locator.locate(text_name, library_name, source_file, &self.copybook_paths)
    }

    pub fn add_all_from(&mut self, copybooks: &Copybooks) {
        self.copybook_paths.extend(copybooks.copybook_paths.iter().cloned());
    }

    pub fn add_path(&mut self, path: impl Into<PathBuf>) {
        self.copybook_paths.push(path.into());
    }

    /// Removes the first occurrence of the path.
    pub fn remove_path(&mut self, path: &Path) {
        if let Some(i) = self.copybook_paths.iter().position(|p| p == path) {
            self.copybook_paths.remove(i);
        }
    }

    pub fn paths(&self) -> &[PathBuf] {
        &self.copybook_paths
    }
}
