//! Copybook lookup (`koopa.cobol.Copybooks` and `koopa.cobol.copybooks.*`).
//!
//! The Java `koopa.copybooks.locator` system property named a class to
//! instantiate; in Rust a custom locator is installed with
//! [`Copybooks::set_locator`] instead.

use std::fmt;
use std::path::{Component, Path, PathBuf};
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
    let stops = arranged(text_name, library_name, source_file, start, copybook_paths, &Later::default(), None).remove(0).0;
    by_name_in(text_name, source_file, &stops, case)
}

/// One folder which is looked in: the first folder (that of the source, or the current one),
/// where only copybooks are taken, or one of the copybook paths or of those after them (COBCPY),
/// where also copybooks named like programs and the built-in ones are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Stop {
    pub(crate) folder: PathBuf,
    pub(crate) first: bool,
    /// How many parts of the folder, at its end, are the library, as the program has it.
    pub(crate) library: usize,
}

/// The stops with the folders of their library as `case` has them, see [`folder_in_case`].
fn libraries_in_case(stops: &[Stop], case: NameCase) -> Vec<Stop> {
    stops.iter().filter_map(|s| folder_in_case(&s.folder, s.library, case).map(|folder| Stop { folder, ..s.clone() })).collect()
}

/// The folder, whose last `named` parts the program names, with these compared as `case` says, on any file system:
/// - in their case: none if it is there only in other letters, as Windows finds the folder SUB for the library sub too;
/// - else, where the file system has no such folder, as that of Linux, one in other letters.
///
/// As it is where there is none at all.
fn folder_in_case(folder: &Path, named: usize, case: NameCase) -> Option<PathBuf> {
    let parts: Vec<Component> = folder.components().collect();
    let from = parts.len().saturating_sub(named);
    let mut path: PathBuf = parts[..from].iter().collect();
    let mut in_other_letters = false;
    for part in &parts[from..] {
        if let Component::Normal(name) = part {
            let is_there = path.join(name).exists();
            let name = name.to_string_lossy();
            if case == NameCase::Exact && is_there && !is_listed(&path, &name) {
                return None;
            }
            if case != NameCase::Exact && !is_there {
                let mut others: Vec<String> = names_in(&path).unwrap_or_default().into_iter().filter(|n| eq_ignore_case(n, &name) && path.join(n).is_dir()).collect();
                others.sort();
                if let Some(other) = others.first() {
                    path.push(other);
                    in_other_letters = true;
                    continue;
                }
            }
        }
        path.push(part);
    }
    Some(if in_other_letters { path } else { folder.to_path_buf() })
}

/// The names of what is in the folder, none if it cannot be listed.
fn names_in(folder: &Path) -> Option<Vec<String>> {
    let folder = if folder.as_os_str().is_empty() { Path::new(".") } else { folder };
    cobaltite_core::inputs::folder(folder);
    Some(std::fs::read_dir(folder).ok()?.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
}

/// Whether what the file system finds in the folder by this name has it letter for letter. A short name of Windows
/// (`RUNNER~1`), which is not listed, is no name in other letters.
fn is_listed(folder: &Path, name: &str) -> bool {
    let Some(names) = names_in(folder) else { return true };
    names.iter().any(|n| n == name) || name.contains('~') && !names.iter().any(|n| eq_ignore_case(n, name))
}

/// How many parts of a path are names or `..`: [`Path::components`] has a `.` only at the start.
fn parts_of(path: &Path) -> usize {
    path.components().filter(|c| *c != Component::CurDir).count()
}

/// The first file of the name in the stops, in their order; in one folder the very name first.
fn by_name_in(text_name: &str, source_file: Option<&Path>, stops: &[Stop], case: NameCase) -> Option<PathBuf> {
    let text_name = unquote(text_name);
    let exact_case = case == NameCase::Exact;
    // Candidates must differ from the current file (avoiding recursion), and
    // must be a copybook with a matching name.
    let filter = util::and(vec![util::exclude(source_file), Box::new(IsCopybookNamed::in_case(text_name, case))]);
    let exact = util::and(vec![util::exclude(source_file), Box::new(IsNamed(text_name.into(), exact_case))]);
    let named_as_source = util::and(vec![util::exclude(source_file), Box::new(IsSourceNamed(text_name.into(), exact_case))]);
    let built_in: Box<dyn FilenameFilter> = Box::new(IsBuiltInNamed(text_name.into()));
    stops.iter().find_map(|stop| {
        let folder = std::slice::from_ref(&stop.folder);
        let filters = if stop.first { &[&exact, &filter][..] } else { &[&exact, &filter, &named_as_source, &built_in][..] };
        filters.iter().find_map(|f| util::find(folder, &***f, &util::first))
    })
}

/// Where the copybook paths come against the first folder (that of the source, or the current
/// one) and the folders after them ([`Later`]). The built-in copybooks come last in any case.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PathsOrder {
    /// The first folder, the copybook paths, the later folders: Micro Focus from Visual COBOL and
    /// Enterprise Developer 4.0 on ("Copybook search order", HHBUCHCOMP0D of 4.0 to 11.0), and
    /// GnuCOBOL, whose cobc 3.2 looks in the current folder, then in those of -I, then in those
    /// of COBCPY.
    #[default]
    AfterFirst,
    /// The copybook paths, the first folder, the later folders: Micro Focus 2.1 to 3.0
    /// (HHBUCHCOMP0D of Enterprise Developer 2.1 to 3.0 and Visual COBOL 2.3 Update 2 and 3.0).
    BeforeFirst,
    /// The first folder, then the copybook paths and the later folders in an order which no
    /// manual gives, for the reason given: an error where the two orders give other files.
    NotKnown(&'static str),
}

/// The folders which are looked in after the copybook paths: those of COBCPY, or of COPYPATH of
/// Micro Focus in its place (HRCDRHCDIRCQ), in their order, and where the copybook paths come
/// (see [`PathsOrder`]). An empty folder is the current one of the compiler.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Later {
    pub folders: Vec<PathBuf>,
    pub order: PathsOrder,
    /// Whether the library of `COPY X OF LIB` is a folder under each of them, as under the
    /// copybook paths: so cobc 3.2 does. Micro Focus looks in them as they are: `COPY f1 IN dir1`
    /// with COBCPY `/dir2` looks for `dir1/f1` and `/dir2/f1` (table 6-1 of 6.6.2 of the Compiler
    /// chapter of Server Express 4.0 SP2).
    pub under_library: bool,
    /// Another reading, without these folders, which has to give the same file, for the reason
    /// given: NOCOPYPATH, whose page does not tell whether COBCPY is looked in again.
    pub or_none: Option<&'static str>,
    /// Whether a name with a folder of Micro Focus is looked for under these folders and the copybook paths too, if it is not in
    /// that folder: before Object COBOL 4.1 ("Copy Path-name", system-reference-1-45 of COBOL for UNIX, HP MPE/iX 5.0). See
    /// [`in_its_folder`].
    pub for_names_with_folders: bool,
    /// Why it is not told which these folders are, for COBCPY of Micro Focus: refused where a copybook is in none of the folders before
    /// them. `folders` is empty then.
    pub untold: Option<String>,
    /// The folders of COPYDIR of Micro Focus, in their order: "searched in addition to those specified by the COPYPATH directive,
    /// with the list of COPYDIR directories being searched first" (nge1742953117033 of Visual COBOL 11.0). Their place against the
    /// folder of the program and the copybook paths, and whether the library is a folder under them, no page tells: see
    /// [`readings_with_copy_dirs`].
    pub copy_dirs: Vec<PathBuf>,
}

/// Before each folder of COPYDIR in which a copybook was looked for, among the variables of [`cobaltite_core::inputs`] (no variable
/// has `=`). A $SET in the source can name it, which the settings do not show, and the key of the index cache asks for it, as a
/// copybook there can have the extension of programs (cobaltite-cli index_cache.rs).
pub const COPY_DIR_USED: &str = "COPYDIR=";

/// Why COPYDIR has more than one reading ([`readings_with_copy_dirs`]).
const COPYDIR_PLACE: &str = "no page tells whether the folders of COPYDIR come before the folder of the program and the copybook paths, or only before those of COPYPATH and COBCPY (nge1742953117033, HHBUCHCOMP0D)";
const COPYDIR_LIBRARY: &str = "no page tells whether the library of COPY is a folder under those of COPYDIR (nge1742953117033, HHBUCHCOMP0D)";

impl Later {
    /// What was found, unless it depends on folders which are not told: there is none, or only a built-in one, which comes after them,
    /// or one of the copybook paths where it is not known which of the two come first. `in_first` is what the first folder alone gives.
    pub(crate) fn told(&self, found: Option<PathBuf>, in_first: impl FnOnce() -> Result<Option<PathBuf>, String>) -> Result<Option<PathBuf>, String> {
        let Some(why) = &self.untold else { return Ok(found) };
        let Some(file) = found.as_deref().filter(|f| !is_built_in(f)) else { return Err(why.clone()) };
        if let PathsOrder::NotKnown(order) = self.order {
            if in_first()?.as_deref() != Some(file) {
                return Err(format!("{why}. {} of the copybook paths is not taken, as {order}", file.display()));
            }
        }
        Ok(found)
    }
}

/// The stops of one reading of the order, and why it is unsure (none for the first).
pub(crate) type Reading = (Vec<Stop>, Option<&'static str>);

/// The stops of each reading of the order, in their order, each with why it is unsure (none for
/// the first): the first folder `start` and the copybook paths, both under the library, then the
/// later folders, as `later` says.
pub(crate) fn arranged(
    text_name: &str,
    library_name: Option<&str>,
    source_file: Option<&Path>,
    start: Option<&Path>,
    copybook_paths: &[PathBuf],
    later: &Later,
    working: Option<&Path>,
) -> Vec<Reading> {
    let text_name = unquote(text_name);
    let library_name = library_name.map(unquote);
    let library = library_name.map_or(0, |l| parts_of(Path::new(l)));
    let first: Vec<Stop> = util::offset_path(library_name, start).into_iter().map(|folder| Stop { folder, first: true, library }).collect();
    let (built_in, paths): (Vec<Stop>, Vec<Stop>) = util::offset_paths(library_name, copybook_paths)
        .into_iter()
        .filter(|f| cobaltite_copybooks::is_meant(f, text_name, source_file))
        .map(|folder| Stop { folder, first: false, library })
        .partition(|s| cobaltite_copybooks::is_built_in(&s.folder));
    // Relative ones, and an empty one, are of the current folder of the compiler.
    let current = |f: &PathBuf| match working {
        Some(w) if f.is_relative() => w.join(f),
        _ => f.clone(),
    };
    let later_folders: Vec<PathBuf> = later.folders.iter().map(current).collect();
    let later_stops: Vec<Stop> = if later.under_library { util::offset_paths(library_name, &later_folders) } else { later_folders }
        .into_iter()
        .map(|folder| Stop { folder, first: false, library: if later.under_library { library } else { 0 } })
        .collect();
    let copy_dirs: Vec<PathBuf> = later.copy_dirs.iter().map(current).collect();
    let joined = |parts: [&[Stop]; 3]| -> Vec<Stop> { parts.concat().into_iter().chain(built_in.iter().cloned()).collect() };
    // Each with the index of the first later folder, or where it would be. Not found by the folders themselves: one of them can be a
    // copybook path too.
    let last = first.len() + paths.len();
    let orders = |later_stops: &[Stop]| -> Vec<(Reading, usize)> {
        match later.order {
            PathsOrder::AfterFirst => vec![((joined([&first, &paths, later_stops]), None), last)],
            PathsOrder::BeforeFirst => vec![((joined([&paths, &first, later_stops]), None), last)],
            PathsOrder::NotKnown(why) => {
                vec![((joined([&first, &paths, later_stops]), None), last), ((joined([&first, later_stops, &paths]), Some(why)), first.len())]
            }
        }
    };
    let mut readings = orders(&later_stops);
    if let Some(why) = later.or_none {
        readings.extend(orders(&[]).into_iter().map(|((stops, _), at)| ((stops, Some(why)), at)));
    }
    let readings = match copy_dirs.is_empty() {
        true => readings.into_iter().map(|(reading, _)| reading).collect(),
        false => readings_with_copy_dirs(&readings, &copy_dirs, library_name),
    };
    // The same stops are one reading.
    let mut distinct: Vec<Reading> = Vec::new();
    for reading in readings {
        if !distinct.iter().any(|d| d.0 == reading.0) {
            distinct.push(reading);
        }
    }
    distinct
}

/// The readings, each given with the index of its later folders, with the folders of COPYDIR: right before those, or before all; as
/// they are, as those of COBCPY (table 6-1 of the Compiler chapter of Server Express 4.0 SP2), or with the library as a folder under
/// them. A place in between gives what one of these two gives.
fn readings_with_copy_dirs(readings: &[(Reading, usize)], copy_dirs: &[PathBuf], library_name: Option<&str>) -> Vec<Reading> {
    let library = library_name.map_or(0, |l| parts_of(Path::new(l)));
    let stops = |folders: Vec<PathBuf>, library: usize| -> Vec<Stop> { folders.into_iter().map(|folder| Stop { folder, first: false, library }).collect() };
    let mut dirs = vec![(stops(copy_dirs.to_vec(), 0), None)];
    if library_name.is_some() {
        dirs.push((stops(util::offset_paths(library_name, copy_dirs), library), Some(COPYDIR_LIBRARY)));
    }
    for stop in dirs.iter().flat_map(|(stops, _)| stops) {
        cobaltite_core::inputs::variable(&format!("{COPY_DIR_USED}{}", stop.folder.display()));
    }
    let mut out = Vec::new();
    for ((stops, why), at) in readings {
        for (dirs, of_library) in &dirs {
            out.push(([&stops[..*at], dirs, &stops[*at..]].concat(), why.or(*of_library)));
            out.push(([dirs, &stops[..]].concat(), why.or(*of_library).or(Some(COPYDIR_PLACE))));
        }
    }
    out
}

/// What each reading finds, if they agree; else why the copybook is not taken.
pub(crate) fn agreed(readings: Vec<Reading>, find: impl Fn(&[Stop]) -> Result<Option<PathBuf>, String>) -> Result<Option<PathBuf>, String> {
    let mut readings = readings.into_iter();
    let Some((stops, _)) = readings.next() else { return Ok(None) };
    let found = find(&stops)?;
    for (stops, why) in readings {
        let other = find(&stops)?;
        if !is_same_file(&other, &found) {
            return Err(format!("not supported: it is {} by one reading and {} by the other, as {}", shown(&found), shown(&other), why.unwrap_or("the order is not known")));
        }
    }
    Ok(found)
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
/// Enterprise COBOL 6.4).
fn named(folder: &Path, text_name: &str, extension: &str, source_file: Option<&Path>, case: NameCase) -> Option<PathBuf> {
    let name = if extension.is_empty() { text_name.to_string() } else { format!("{text_name}.{extension}") };
    if name.is_empty() {
        return None;
    }
    let full = folder.join(&name);
    let (Some(within), Some(file)) = (full.parent(), full.file_name()) else { return None };
    // The SQLCA which OpenESQL brings is found in either case: the examples have `include sqlca` (rfw1742951802437 of Enterprise
    // Developer 12.0, GUID-0BEAA445 of Visual COBOL 9.0). A file of the user is compared as the platform does.
    let case = if text_name.eq_ignore_ascii_case("SQLCA") && cobaltite_copybooks::is_built_in(folder) { NameCase::Ignored } else { case };
    let within = folder_in_case(within, Path::new(text_name).parent().map_or(0, parts_of), case)?;
    // A folder of the name is not the copybook: `COPY SUB` where the library SUB is a folder.
    let is_file: Box<dyn FilenameFilter> = Box::new(|dir: &Path, n: &str| dir.join(n).is_file());
    let filter = util::and(vec![util::exclude(source_file), Box::new(IsNamed(file.to_string_lossy().into_owned(), case == NameCase::Exact)), is_file]);
    util::find(std::slice::from_ref(&within), &*filter, &util::first)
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
/// were not found, COPY z took z.cpy), while names on Windows match without case. `folders` gives
/// the folders for each case, as the library is compared so too. With `in_library` they are those of
/// a library, and the message says so: where it has none, GnuCOBOL takes one from outside it.
pub(crate) fn in_each_folder(folders: &dyn Fn(NameCase) -> Vec<PathBuf>, in_library: bool, text_name: &str, extensions: &[String], source_file: Option<&Path>, case: NameCase) -> Result<Option<PathBuf>, String> {
    let found = |case: NameCase| folders(case).iter().find_map(|f| extensions.iter().find_map(|e| named(f, text_name, e, source_file, case)));
    match case {
        NameCase::Ignored | NameCase::Exact => Ok(found(case)),
        NameCase::EitherOf => {
            let (on_windows, on_unix) = (found(NameCase::Ignored), found(NameCase::Exact));
            if on_windows == on_unix {
                return Ok(on_windows);
            }
            let (finds, none) = if in_library { ("finds", "none in the library") } else { ("takes", "none") };
            let shown = |found: &Option<PathBuf>| found.as_ref().map_or(none.to_string(), |f| f.display().to_string());
            Err(format!(
                "the platform is not known (platform in the rules), and the compiler {finds} {} on Windows, where names match without case, and {} on UNIX, where they match in their case",
                shown(&on_windows),
                shown(&on_unix)
            ))
        }
    }
}

/// Whether both are one file, whose path may be written in two ways, as `d/X.cpy` and `./d/X.cpy`.
fn is_same_file(a: &Option<PathBuf>, b: &Option<PathBuf>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a == b || std::fs::canonicalize(a).is_ok_and(|a| std::fs::canonicalize(b).is_ok_and(|b| a == b)),
        (a, b) => a == b,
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
/// compiler, and the later folders (COBCPY) where `later` says. An error if the order is not
/// known and matters.
#[allow(clippy::too_many_arguments)]
pub fn locate_in_order(
    text_name: &str,
    library_name: Option<&str>,
    source_file: Option<&Path>,
    first: FirstFolder,
    working: Option<&Path>,
    copybook_paths: &[PathBuf],
    extensions: &Extensions,
    later: &Later,
) -> Result<Option<PathBuf>, String> {
    if let Extensions::EitherOf { windows, unix } = extensions {
        let on = |listed: &[String], case: NameCase| {
            locate_in_order(text_name, library_name, source_file, first, working, copybook_paths, &Extensions::Only(listed.to_vec(), case), later)
        };
        return either(on(windows, NameCase::Ignored), on(unix, NameCase::Exact));
    }
    let (mut text, mut library) = (unquote(text_name).to_string(), library_name.map(|l| unquote(l).to_string()));
    if let Extensions::Only(listed, case) = extensions {
        if text.contains('\\') || library.as_ref().is_some_and(|l| l.contains('\\')) {
            if *case == NameCase::Exact {
                // On UNIX only `/` parts the folders of a name, whatever this computer takes for one.
                return Ok(None);
            }
            text = text.replace('\\', "/");
            library = library.map(|l| l.replace('\\', "/"));
        }
        if text.contains('/') {
            return in_its_folder(&text, library.as_deref(), source_file, first, working, copybook_paths, listed, *case, later);
        }
    }
    let (text_name, library_name) = (text.as_str(), library.as_deref());
    let from = |start: Option<&Path>, paths: &[PathBuf], later: &Later| {
        let found = |paths: &[PathBuf]| agreed(arranged(text_name, library_name, source_file, start, paths, later, working), |stops| locate_from(text_name, source_file, stops, extensions));
        later.told(found(paths)?, || found(&[]))
    };
    match first {
        FirstFolder::OfSource => from(source_file.and_then(Path::parent), copybook_paths, later),
        FirstFolder::Working => from(working, copybook_paths, later),
        FirstFolder::OnlyWorking => match not_only_in_copy_dirs(from(working, &[], &Later::default())?, later, &|dirs| from(None, &[], dirs))? {
            Some(found) => Ok(Some(found)),
            None => match from(working, copybook_paths, &Later::default())? {
                Some(found) => Err(only_in_copybook_paths(working, &found)),
                None => Ok(None),
            },
        },
    }
}

/// The copybook of Micro Focus whose name has a folder, with `/` between its parts. With an extension it is that file, else those
/// of COPYEXT are tried.
///
/// - From Object COBOL 4.1 on the compiler searches only that folder, and COBCPY has no effect: "Search Sequence" and "COBCPY
///   Environment Variable" of the Compiler chapter (cycomp: 5.6.1 and 5.6.2 of Object COBOL 4.1 and Server Express 1.0, 6.6.1
///   and 6.6.2 of Server Express 2.0 to 4.0 SP2, the same titles in 5.0); "Copybook search order", HHBUCHCOMP0D of 2.1 to 11.0, in Japanese.
/// - Before it "additional directories", those of COBCPY, are searched if the file is not in "a path-name incorporated in the
///   file-name" ("Copy Path-name", system-reference-1-45 of COBOL for UNIX, HP MPE/iX 5.0). The copybook paths, which the
///   book does not have, count as they do for a name without a folder.
///
/// The folder is relative to the current one of the compiler (6.6 of that chapter), and a COPY without a library acts as if the
/// folder of the main source program were the library (the same chapter). So both are looked in, under the library if there is
/// one, and it is an error where they have different files. With COPYSEARCH"RM" and "RM-EXPANDED" only the current one.
#[allow(clippy::too_many_arguments)]
fn in_its_folder(
    text_name: &str,
    library_name: Option<&str>,
    source_file: Option<&Path>,
    first: FirstFolder,
    working: Option<&Path>,
    copybook_paths: &[PathBuf],
    listed: &[String],
    case: NameCase,
    later: &Later,
) -> Result<Option<PathBuf>, String> {
    // Not the period of a folder: `../copy/BOOK` has no extension.
    let has_extension = !cobaltite_core::util::extension(text_name.rsplit('/').next().unwrap_or(text_name)).is_empty();
    let as_it_is = [String::new()];
    let listed = if has_extension { &as_it_is[..] } else { listed };
    let find = |stops: &[Stop]| {
        let folders: Vec<PathBuf> = libraries_in_case(stops, case).into_iter().map(|s| s.folder).collect();
        first_listed(&folders, text_name, listed, source_file, case)
    };
    let under = |start: Option<&Path>| find(&arranged(text_name, library_name, source_file, start, &[], &Later::default(), None).remove(0).0);
    let of_source = match first {
        FirstFolder::OfSource => under(source_file.and_then(Path::parent))?,
        FirstFolder::Working | FirstFolder::OnlyWorking => None,
    };
    let of_working = under(working)?;
    match (of_source, of_working) {
        (Some(a), Some(b)) if !is_same_file(&Some(a.clone()), &Some(b.clone())) => Err(format!(
            "not supported: {} and {} are both candidates, as a name with a folder is relative to the current folder of the compiler, and a COPY without a library looks in the folder of the main source program (6.6 of the Compiler chapter of Server Express 4.0 SP2)",
            b.display(),
            a.display()
        )),
        (Some(found), _) | (None, Some(found)) => Ok(Some(found)),
        // The first folders have none here.
        (None, None) if later.for_names_with_folders => later.told(agreed(arranged(text_name, library_name, source_file, None, copybook_paths, later, working), find)?, || Ok(None)),
        (None, None) => {
            // Where a name without a folder would be looked for too.
            let elsewhere = arranged(text_name, library_name, source_file, None, copybook_paths, later, working).remove(0).0;
            match elsewhere.chunks(1).find_map(|stop| find(stop).ok().flatten()) {
                Some(other) => Err(format!(
                    "only {} is there, which is not taken: a name with a folder is looked for only in that folder, not in the copybook paths or COBCPY (HHBUCHCOMP0D of 2.1 to 11.0; \"Search Sequence\" in cycomp of Object COBOL 4.1 and Server Express)",
                    other.display()
                )),
                None => Ok(None),
            }
        }
    }
}

/// A folder of a library of IBM, and how many parts at its end the program or the variable gives ([`library_folders`]).
#[derive(Clone, Debug)]
pub struct LibraryFolder {
    folder: PathBuf,
    named: usize,
}

/// The folders of the library of `COPY X OF LIB` where IBM compiles in the z/OS UNIX shell: a
/// literal "is treated as the actual path, relative or absolute"; a user-defined word, folded to
/// upper case, as an environment variable whose value is the path, or "multiple path names
/// delimited by colon", the separator of the platform; "If the environment variable is not set,
/// an error occurs" (the COPY statement under "Compiling in the z/OS UNIX shell", p. 440, and
/// "library-name", p. 283, of the Programming Guide of Enterprise COBOL 6.4). Relative paths
/// from `working`, the current folder of the compiler.
pub fn library_folders(library_name: &str, working: Option<&Path>) -> Result<Vec<LibraryFolder>, String> {
    let from_working = |p: PathBuf| {
        let named = parts_of(&p);
        match working {
            Some(w) if p.is_relative() => LibraryFolder { folder: w.join(p), named },
            _ => LibraryFolder { folder: p, named },
        }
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
pub fn locate_in_library(text_name: &str, source_file: Option<&Path>, folders: &[LibraryFolder], extensions: &Extensions) -> Result<Option<PathBuf>, String> {
    let paths: Vec<PathBuf> = folders.iter().map(|f| f.folder.clone()).collect();
    let mut stops = arranged(text_name, None, source_file, None, &paths, &Later::default(), None).remove(0).0;
    for stop in &mut stops {
        stop.library = folders.iter().find(|f| f.folder == stop.folder).map_or(0, |f| f.named);
    }
    locate_from(text_name, source_file, &stops, extensions)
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

/// With COPYSEARCH"RM": what the current folder has, unless the folders of COPYDIR have another file of the name. `find` looks in them
/// alone.
pub(crate) fn not_only_in_copy_dirs(found: Option<PathBuf>, later: &Later, find: &dyn Fn(&Later) -> Result<Option<PathBuf>, String>) -> Result<Option<PathBuf>, String> {
    let there = match later.copy_dirs.is_empty() {
        true => None,
        false => find(&Later { copy_dirs: later.copy_dirs.clone(), ..Later::default() })?.filter(|f| !is_built_in(f)),
    };
    if there.is_none() || is_same_file(&there, &found) {
        return Ok(found);
    }
    Err(format!(
        "not supported: with COPYSEARCH\"RM\" the current folder has {}, and a folder of COPYDIR {}, and no page tells whether \"RM\", which looks in the current folder, looks in those of COPYDIR too (GUID-FBE3DF53, nge1742953117033)",
        shown(&found),
        shown(&there)
    ))
}

/// Why a copybook which only the copybook paths have is not taken with COPYSEARCH"RM".
pub(crate) fn only_in_copybook_paths(working: Option<&Path>, found: &Path) -> String {
    format!(
        "not supported: with COPYSEARCH\"RM\" it is not in the current folder {}, only {} is, and the page does not tell whether \"RM\" looks in the copybook paths, as \"RM-EXPANDED\" does (GUID-FBE3DF53)",
        working.map_or("(none)".to_string(), |w| w.display().to_string()),
        found.display()
    )
}

/// [`locate_in_order`] in these stops.
fn locate_from(text_name: &str, source_file: Option<&Path>, stops: &[Stop], extensions: &Extensions) -> Result<Option<PathBuf>, String> {
    let unquoted = unquote(text_name);
    let any_case = |stops: &[Stop], case: NameCase| by_name_in(text_name, source_file, stops, case);
    // The library too is compared as the case says, by those whose names are compared by the platform.
    let in_case = |case: NameCase| any_case(&libraries_in_case(stops, case), case);
    if !extensions.applies_to(unquoted) {
        return match extensions {
            Extensions::Only(_, case) => Ok(in_case(*case)),
            Extensions::EitherOf { .. } => either(Ok(in_case(NameCase::Ignored)), Ok(in_case(NameCase::Exact))),
            _ => Ok(any_case(stops, NameCase::Ignored)),
        };
    }
    let folders = |case: NameCase| -> Vec<PathBuf> { libraries_in_case(stops, case).into_iter().map(|s| s.folder).collect() };
    let paths: Vec<PathBuf> = stops.iter().filter(|s| !s.first).map(|s| s.folder.clone()).collect();
    // Ours stand for those which come with the compiler, whatever the extensions are.
    let built_in: Box<dyn FilenameFilter> = Box::new(IsBuiltInNamed(unquoted.into()));
    let only = |extensions: &[String], case: NameCase| -> Result<Option<PathBuf>, String> {
        Ok(match first_listed(&folders(case), unquoted, extensions, source_file, case)? {
            Some(found) => Some(found),
            None => util::find(&paths, &*built_in, &util::first),
        })
    };
    match extensions {
        Extensions::Any => unreachable!("see applies_to"),
        Extensions::Only(listed, case) => only(listed, *case),
        Extensions::EitherOf { windows, unix } => either(only(windows, NameCase::Ignored), only(unix, NameCase::Exact)),
        Extensions::InEachFolder(listed, case) => Ok(in_each_folder(&folders, stops.iter().any(|s| s.library > 0), unquoted, listed, source_file, *case)?.or_else(|| util::find(&paths, &*built_in, &util::first))),
        Extensions::First(first) => {
            let folders: Vec<PathBuf> = stops.iter().map(|s| s.folder.clone()).collect();
            match first_listed(&folders, unquoted, first, source_file, NameCase::Ignored)? {
                Some(found) => Ok(Some(found)),
                None => Ok(any_case(stops, NameCase::Ignored)),
            }
        }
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
