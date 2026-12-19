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
    exact: bool,
}

impl IsCopybookNamed {
    pub fn new(file_name: impl Into<String>) -> IsCopybookNamed {
        IsCopybookNamed { file_name: file_name.into(), exact: false }
    }

    /// The same, names compared as `case` says.
    fn in_case(file_name: impl Into<String>, case: NameCase) -> IsCopybookNamed {
        IsCopybookNamed { file_name: file_name.into(), exact: case == NameCase::Exact }
    }

    fn same(&self, a: &str, b: &str) -> bool {
        if self.exact { a == b } else { eq_ignore_case(a, b) }
    }
}

impl FilenameFilter for IsCopybookNamed {
    fn accept(&self, _dir: &Path, name: &str) -> bool {
        // If the names match exactly then we'll assume we have got the right
        // file.
        if self.same(&self.file_name, name) {
            return true;
        }
        let is_copybook = CobolFiles::with_current(|f| f.is_copybook(name));
        // A name with an extension is that of this file, and of no other: BOOK.SEL is not
        // BOOK.cpy. (In Java it was.) But it can be BOOK.SEL.cpy.
        is_copybook && self.same(name_of(name), &self.file_name)
    }
}

impl fmt::Display for IsCopybookNamed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.file_name)
    }
}

/// Accepts only the very name, which is to be looked for first: BOOK.FD and BOOK.cpy can
/// be in the same folder. Not in Java.
struct IsNamed(String, bool);

impl FilenameFilter for IsNamed {
    fn accept(&self, _dir: &Path, name: &str) -> bool {
        same_name(&self.0, name, self.1)
    }
}

/// Accepts copybooks which are named like programs, as those of OpenTP1 and
/// XMAP3 are (`DCTRN.cbl`). Not in Java.
struct IsSourceNamed(String, bool);

impl FilenameFilter for IsSourceNamed {
    fn accept(&self, dir: &Path, name: &str) -> bool {
        CobolFiles::with_current(|f| f.is_cobol_file_name(name))
            && same_name(name_of(name), &self.0, self.1)
            && !cobaltite_core::util::is_program(dir.join(name))
    }
}

/// Whether the names agree, in their case if so, else without.
fn same_name(a: &str, b: &str, exact: bool) -> bool {
    if exact { a == b } else { eq_ignore_case(a, b) }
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
    locate_by_name_from(text_name, library_name, source_file, source_file.and_then(Path::parent), copybook_paths, NameCase::Ignored)
}

/// As [`locate_by_name`], with `start` in place of the folder of the source file, and the names
/// compared as `case` says.
fn locate_by_name_from(
    text_name: &str,
    library_name: Option<&str>,
    source_file: Option<&Path>,
    start: Option<&Path>,
    copybook_paths: &[PathBuf],
    case: NameCase,
) -> Option<PathBuf> {
    // Unquote the copybook and library names if needed.
    let text_name = unquote(text_name);
    let library_name = library_name.map(unquote);
    let exact_case = case == NameCase::Exact;

    // Candidates must differ from the current file (avoiding recursion), and
    // must be a copybook with a matching name.
    let filter = util::and(vec![util::exclude(source_file), Box::new(IsCopybookNamed::in_case(text_name, case))]);

    let exact = util::and(vec![util::exclude(source_file), Box::new(IsNamed(text_name.into(), exact_case))]);

    if start.is_some() {
        let folders = util::offset_path(library_name, start);
        let found = [&exact, &filter].iter().find_map(|f| util::find(&folders, &***f, &util::first));
        if found.is_some() {
            return found;
        }
    }
    let named_as_source = util::and(vec![util::exclude(source_file), Box::new(IsSourceNamed(text_name.into(), exact_case))]);
    let built_in: Box<dyn FilenameFilter> = Box::new(IsBuiltInNamed(text_name.into()));
    util::offset_paths(library_name, copybook_paths).iter().find_map(|folder| {
        if !cobaltite_copybooks::is_meant(folder, text_name, source_file) {
            return None;
        }
        let folder = std::slice::from_ref(folder);
        [&exact, &filter, &named_as_source, &built_in].iter().find_map(|f| util::find(folder, &***f, &util::first))
    })
}

/// In which order the extensions are tried for the name of a copybook which has none. A name
/// with an extension is that of its file, in any case.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Extensions {
    /// The very name first, then any extension of copybooks, as [`locate_by_name`] does.
    #[default]
    Any,
    /// These first in each folder, in this order, then as with `Any`: the default extension of
    /// source files of Pro*COBOL, "usually COB" (2.3.3.1 "Filename Extensions" of its guide,
    /// 12.2 and 23), which leaves the default to the system.
    First(Vec<String>),
    /// Only these, in this order, `""` for none: COPYEXT of Micro Focus (HRCDRHCDIR27), the names
    /// compared as the case says by the platform of the rules: in their case on UNIX, where
    /// "both upper and lower case extensions" must be set for programs from the mainframe
    /// "(UNIX only)", without case on Windows.
    Only(Vec<String>, NameCase),
    /// COPYEXT of Micro Focus where the platform is not known: those of Windows, where names
    /// match without case, and of UNIX, where they match in their case (HRCDRHCDIR27), which have
    /// to give the same file.
    EitherOf { windows: Vec<String>, unix: Vec<String> },
    /// Only these, in this order, `""` for none, all in one folder before the next, the names
    /// compared as the case says: those of GnuCOBOL (see `Dialect::copy_extensions_with` of
    /// cobaltite-grammars). A name with an extension too, which `""` takes first.
    InEachFolder(Vec<String>, NameCase),
}

/// How the names of files are compared with that of a copybook.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NameCase {
    /// Without case, as on Windows.
    #[default]
    Ignored,
    /// In their case, as on UNIX.
    Exact,
    /// The platform is not known: both have to give the same file.
    EitherOf,
}

impl Extensions {
    /// Whether this name is looked for in the order: it has no extension, or the order says
    /// how names compare.
    fn applies_to(&self, text_name: &str) -> bool {
        matches!(self, Extensions::InEachFolder(..)) || *self != Extensions::Any && cobaltite_core::util::extension(text_name).is_empty()
    }
}

/// Which folder is looked in before the copybook paths, for a name without a folder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FirstFolder {
    /// That of the main source program: Micro Focus ("Copybook search order", HHBUCHCOMP0D of
    /// Visual COBOL 11.0) and GnuCOBOL (10.1.4 "Locating Copybooks" of its Programmer's Guide,
    /// 3.1), and the others as before.
    #[default]
    OfSource,
    /// The current folder of the compiler, then the copybook paths: IBM under z/OS UNIX ("Copy
    /// member search order" of Enterprise COBOL 6.1 and 6.2; Programming Guide of 4.2, pp. 283,
    /// 288, 364), EXEC SQL INCLUDE of Pro*COBOL (the INCLUDE option of its guide, 8.0.5 to 26),
    /// COPYSEARCH"RM-EXPANDED" of Micro Focus (GUID-FBE3DF53).
    Working,
    /// Only the current folder of the compiler: COPYSEARCH"RM" of Micro Focus (GUID-FBE3DF53),
    /// whose page does not tell whether the copybook paths come after it, as they do for
    /// "RM-EXPANDED". So an error where only they would have the copybook.
    OnlyWorking,
}

/// The name with the extension, if it is in the folder, the names compared as `case` says. The
/// name can have folders, relative to the folder or absolute, as a literal of IBM can: "a
/// file-name, a relative path name, or an absolute path name" (p. 440 of the Programming Guide of
/// Enterprise COBOL 6.4); only its last part is compared so.
fn named(folder: &Path, text_name: &str, extension: &str, source_file: Option<&Path>, case: NameCase) -> Option<PathBuf> {
    let name = if extension.is_empty() { text_name.to_string() } else { format!("{text_name}.{extension}") };
    if name.is_empty() {
        return None;
    }
    let full = folder.join(&name);
    let (Some(within), Some(file)) = (full.parent(), full.file_name()) else { return None };
    // A folder of the name is not the copybook: `COPY SUB` where the library SUB is a folder.
    let is_file: Box<dyn FilenameFilter> = Box::new(|dir: &Path, n: &str| dir.join(n).is_file());
    let filter = util::and(vec![util::exclude(source_file), Box::new(IsNamed(file.to_string_lossy().into_owned(), case == NameCase::Exact)), is_file]);
    util::find(std::slice::from_ref(&within.to_path_buf()), &*filter, &util::first)
}

/// The first file of the name with one of the extensions in the folders, the names compared as
/// `case` says. Whether the next extension or the next folder comes first, the manuals do not
/// tell: COPYEXT tries the extensions "in turn" (HRCDRHCDIR27 of Visual COBOL 11.0; cyadir of
/// Server Express 2.0), and "Copybook search order" gives the folders (HHBUCHCOMP0D), neither
/// with the other. So an error where the two give other files.
pub(crate) fn first_listed(folders: &[PathBuf], text_name: &str, extensions: &[String], source_file: Option<&Path>, case: NameCase) -> Result<Option<PathBuf>, String> {
    let by_folder = folders.iter().find_map(|f| extensions.iter().find_map(|e| named(f, text_name, e, source_file, case)));
    let by_extension = extensions.iter().find_map(|e| folders.iter().find_map(|f| named(f, text_name, e, source_file, case)));
    if by_folder == by_extension {
        return Ok(by_folder);
    }
    Err(format!(
        "not supported: {} and {} are both candidates, as the manuals do not tell whether Micro Focus tries the next extension of COPYEXT or the next folder first (HRCDRHCDIR27, HHBUCHCOMP0D)",
        shown(&by_folder),
        shown(&by_extension)
    ))
}

/// The first file of the name with one of the extensions, in the first folder which has one
/// (see [`Extensions::InEachFolder`]), the names compared as `case` says. An error where the
/// platform is not known and it matters: cobc 3.2.0 on Linux compares the whole name in its
/// case (2026-12-19, `cobc -E T.cbl` with X.cpy, y.cpy, Z.CPY and z.cpy: COPY x and COPY Y
/// were not found, COPY z took z.cpy), while names on Windows match without case.
pub(crate) fn in_each_folder(folders: &[PathBuf], text_name: &str, extensions: &[String], source_file: Option<&Path>, case: NameCase) -> Result<Option<PathBuf>, String> {
    let found = |case: NameCase| folders.iter().find_map(|f| extensions.iter().find_map(|e| named(f, text_name, e, source_file, case)));
    match case {
        NameCase::Ignored | NameCase::Exact => Ok(found(case)),
        NameCase::EitherOf => {
            let (on_windows, on_unix) = (found(NameCase::Ignored), found(NameCase::Exact));
            if on_windows == on_unix {
                return Ok(on_windows);
            }
            Err(format!(
                "the platform is not known (platform in the rules), and the compiler takes {} on Windows, where names match without case, and {} on UNIX, where they match in their case",
                shown(&on_windows),
                shown(&on_unix)
            ))
        }
    }
}

fn shown(found: &Option<PathBuf>) -> String {
    found.as_ref().map_or("none".to_string(), |f| f.display().to_string())
}

/// The file which Micro Focus takes on both platforms, or why there is none: names match without
/// case on Windows, in their case on UNIX, where COPYEXT needs "both upper and lower case
/// extensions" for programs from the mainframe (HRCDRHCDIR27).
pub(crate) fn either(on_windows: Result<Option<PathBuf>, String>, on_unix: Result<Option<PathBuf>, String>) -> Result<Option<PathBuf>, String> {
    let (on_windows, on_unix) = (on_windows?, on_unix?);
    if on_windows == on_unix {
        return Ok(on_windows);
    }
    Err(format!(
        "the platform is not known (platform in the rules), and Micro Focus takes {} on Windows, where names match without case, and {} on UNIX, where they match in their case (HRCDRHCDIR27)",
        shown(&on_windows),
        shown(&on_unix)
    ))
}

/// As [`locate_by_name`], with the extensions tried in this order, and `first` before the
/// copybook paths: the folder of the source file or `working`, the current folder of the
/// compiler. An error if the order is not known and matters.
pub fn locate_in_order(
    text_name: &str,
    library_name: Option<&str>,
    source_file: Option<&Path>,
    first: FirstFolder,
    working: Option<&Path>,
    copybook_paths: &[PathBuf],
    extensions: &Extensions,
) -> Result<Option<PathBuf>, String> {
    let from = |start: Option<&Path>, paths: &[PathBuf]| locate_from(text_name, library_name, source_file, start, paths, extensions);
    match first {
        FirstFolder::OfSource => from(source_file.and_then(Path::parent), copybook_paths),
        FirstFolder::Working => from(working, copybook_paths),
        FirstFolder::OnlyWorking => match from(working, &[])? {
            Some(found) => Ok(Some(found)),
            None => match from(working, copybook_paths)? {
                Some(found) => Err(only_in_copybook_paths(working, &found)),
                None => Ok(None),
            },
        },
    }
}

/// The folders of the library of `COPY X OF LIB` where IBM compiles in the z/OS UNIX shell: a
/// literal "is treated as the actual path, relative or absolute"; a user-defined word, folded to
/// upper case, as an environment variable whose value is the path, or "multiple path names
/// delimited by colon", the separator of the platform; "If the environment variable is not set,
/// an error occurs" (the COPY statement under "Compiling in the z/OS UNIX shell", p. 440, and
/// "library-name", p. 283, of the Programming Guide of Enterprise COBOL 6.4). Relative paths
/// from `working`, the current folder of the compiler.
pub fn library_folders(library_name: &str, working: Option<&Path>) -> Result<Vec<PathBuf>, String> {
    let from_working = |p: PathBuf| match working {
        Some(w) if p.is_relative() => w.join(p),
        _ => p,
    };
    if is_literal(library_name) {
        return Ok(vec![from_working(PathBuf::from(unquote(library_name)))]);
    }
    let variable = library_name.to_uppercase();
    cobaltite_core::inputs::variable(&variable);
    match std::env::var_os(&variable) {
        Some(value) => Ok(std::env::split_paths(&value).filter(|p| !p.as_os_str().is_empty()).map(from_working).collect()),
        None => Err(format!(
            "the environment variable {variable}, which names the folders of the library, is not set (\"If the environment variable is not set, an error occurs\": the COPY statement under \"Compiling in the z/OS UNIX shell\", p. 440 of the Programming Guide of Enterprise COBOL 6.4)"
        )),
    }
}

/// As [`locate_in_order`], only in these folders: those of a library ([`library_folders`]),
/// where the copybook paths, -I and SYSLIB, are not looked in, as they are only "for COPY
/// statements in which you have not coded an explicit library-name" (p. 283 of the Programming
/// Guide of Enterprise COBOL 6.4).
pub fn locate_in_library(text_name: &str, source_file: Option<&Path>, folders: &[PathBuf], extensions: &Extensions) -> Result<Option<PathBuf>, String> {
    locate_from(text_name, None, source_file, None, folders, extensions)
}

/// Whether the file is one of the built-in copybooks.
pub fn is_built_in(file: &Path) -> bool {
    file.parent().is_some_and(cobaltite_copybooks::is_built_in)
}

/// What to add to the message of a missing copybook where a file of its name is next to the
/// program, but `first` does not look there: the folders which were looked in, why, and how to
/// get it.
pub fn next_to_the_program(found: &Path, first: FirstFolder, working: Option<&Path>, paths: &[PathBuf], why: &str) -> String {
    let mut searched: Vec<String> = working.map(|w| w.display().to_string()).into_iter().collect();
    if first != FirstFolder::OnlyWorking {
        searched.extend(paths.iter().map(|p| p.display().to_string()));
    }
    let searched = if searched.is_empty() { "no folder".to_string() } else { searched.join(", ") };
    let folder = found.parent().map_or_else(String::new, |f| f.display().to_string());
    format!(
        "; looked in {searched}. {} is next to the program, but is not taken, as {why}. To take it, run Cobaltite from {folder}, add {folder} to the copybook paths, or choose a dialect which looks in the folder of the program",
        found.display()
    )
}

/// Why a copybook which only the copybook paths have is not taken with COPYSEARCH"RM".
pub(crate) fn only_in_copybook_paths(working: Option<&Path>, found: &Path) -> String {
    format!(
        "not supported: with COPYSEARCH\"RM\" it is not in the current folder {}, only {} is, and the page does not tell whether \"RM\" looks in the copybook paths, as \"RM-EXPANDED\" does (GUID-FBE3DF53)",
        working.map_or("(none)".to_string(), |w| w.display().to_string()),
        found.display()
    )
}

/// [`locate_in_order`] from `start`.
fn locate_from(
    text_name: &str,
    library_name: Option<&str>,
    source_file: Option<&Path>,
    start: Option<&Path>,
    copybook_paths: &[PathBuf],
    extensions: &Extensions,
) -> Result<Option<PathBuf>, String> {
    let unquoted = unquote(text_name);
    let any_case = |case: NameCase| locate_by_name_from(text_name, library_name, source_file, start, copybook_paths, case);
    if !extensions.applies_to(unquoted) {
        return match extensions {
            Extensions::Only(_, case) => Ok(any_case(*case)),
            Extensions::EitherOf { .. } => either(Ok(any_case(NameCase::Ignored)), Ok(any_case(NameCase::Exact))),
            _ => Ok(any_case(NameCase::Ignored)),
        };
    }
    let library_name = library_name.map(unquote);
    let mut folders = Vec::new();
    folders.extend(util::offset_path(library_name, start));
    let paths: Vec<PathBuf> = util::offset_paths(library_name, copybook_paths)
        .into_iter()
        .filter(|f| cobaltite_copybooks::is_meant(f, unquoted, source_file))
        .collect();
    folders.extend(paths.iter().cloned());
    // Ours stand for those which come with the compiler, whatever the extensions are.
    let built_in: Box<dyn FilenameFilter> = Box::new(IsBuiltInNamed(unquoted.into()));
    let only = |extensions: &[String], case: NameCase| -> Result<Option<PathBuf>, String> {
        Ok(match first_listed(&folders, unquoted, extensions, source_file, case)? {
            Some(found) => Some(found),
            None => util::find(&paths, &*built_in, &util::first),
        })
    };
    match extensions {
        Extensions::Any => unreachable!("see applies_to"),
        Extensions::Only(listed, case) => only(listed, *case),
        Extensions::EitherOf { windows, unix } => either(only(windows, NameCase::Ignored), only(unix, NameCase::Exact)),
        Extensions::InEachFolder(listed, case) => Ok(in_each_folder(&folders, unquoted, listed, source_file, *case)?.or_else(|| util::find(&paths, &*built_in, &util::first))),
        Extensions::First(first) => match first_listed(&folders, unquoted, first, source_file, NameCase::Ignored)? {
            Some(found) => Ok(Some(found)),
            None => Ok(any_case(NameCase::Ignored)),
        },
    }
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
