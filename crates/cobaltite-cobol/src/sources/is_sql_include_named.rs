use std::fmt;
use std::path::{Path, PathBuf};

use crate::copybooks::{agreed, arranged, first_listed, not_only_in_copy_dirs, only_in_copybook_paths, Extensions, FirstFolder, Later, NameCase, Stop};
use crate::files::CobolFiles;
use crate::util::{self, eq_ignore_case, extension_of, name_of, FilenameFilter};

/// Common extensions for SQL include files (COBOL-related only).
const SQL_INCLUDE_EXTENSIONS: [&str; 5] = [
    "",     // No extension (e.g. SQLCA, ORACA)
    "cob",  // COBOL source/copybook
    "cbl",  // COBOL source
    "cpy",  // Copybook
    "copy", // Copybook
];

/// Accepts files matching an SQL include file name
/// (`koopa.cobol.sources.IsSqlIncludeNamed`). More lenient than
/// [`crate::IsCopybookNamed`]: SQL include files (like SQLCA, ORACA) may have
/// no extension, or one of several COBOL extensions.
#[derive(Clone, Debug)]
pub struct IsSqlIncludeNamed {
    file_name: String,
    exact: bool,
}

impl IsSqlIncludeNamed {
    pub fn new(file_name: impl Into<String>) -> IsSqlIncludeNamed {
        IsSqlIncludeNamed { file_name: file_name.into(), exact: false }
    }

    /// The same, names compared as `case` says.
    fn in_case(file_name: impl Into<String>, case: NameCase) -> IsSqlIncludeNamed {
        IsSqlIncludeNamed { file_name: file_name.into(), exact: case == NameCase::Exact }
    }

    fn same(&self, a: &str, b: &str) -> bool {
        if self.exact { a == b } else { eq_ignore_case(a, b) }
    }
}

impl FilenameFilter for IsSqlIncludeNamed {
    fn accept(&self, _dir: &Path, name: &str) -> bool {
        // Exact match, or ignoring case.
        if self.same(&self.file_name, name) {
            return true;
        }

        // Base names (without extension) must match.
        if !self.same(name_of(&self.file_name), name_of(name)) {
            return false;
        }

        // Then the extension must be acceptable...
        let extension = extension_of(name).to_lowercase();
        if SQL_INCLUDE_EXTENSIONS.contains(&extension.as_str()) {
            return true;
        }

        // ... or recognized as a copybook extension.
        CobolFiles::with_current(|f| f.is_copybook(name))
    }
}

impl fmt::Display for IsSqlIncludeNamed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.file_name)
    }
}

/// Locates an SQL include file by name: first in the source file's folder,
/// then in the copybook paths (if the project has any). The first match
/// wins. This is `SqlInclude.locateSqlIncludeFile`, made available ahead of
/// the `SqlInclude` port; `copybook_paths` is what
/// [`crate::CobolProject::copybook_paths`] returns.
pub fn locate_sql_include_file(
    text_name: &str,
    source_file: Option<&Path>,
    copybook_paths: Option<&[PathBuf]>,
) -> Option<PathBuf> {
    locate_sql_include_from(text_name, source_file, source_file.and_then(Path::parent), copybook_paths, NameCase::Ignored)
}

/// As [`locate_sql_include_file`], with `start` in place of the folder of the source file, and
/// the names compared as `case` says.
fn locate_sql_include_from(
    text_name: &str,
    source_file: Option<&Path>,
    start: Option<&Path>,
    copybook_paths: Option<&[PathBuf]>,
    case: NameCase,
) -> Option<PathBuf> {
    // A file with just this name comes first: `SQLCA.ANX` of Pro*COBOL is another file than
    // `SQLCA.cpy` (Pro*COBOL Programmer's Guide 10.2, 2-20).
    let exact = util::and(vec![util::exclude(source_file), Box::new(IsExactlyNamed(text_name.to_string(), case))]);
    let named = util::and(vec![util::exclude(source_file), Box::new(IsSqlIncludeNamed::in_case(text_name, case))]);

    let mut folders: Vec<PathBuf> = util::offset_path(None, start);
    folders.extend(util::offset_paths(None, copybook_paths.unwrap_or_default()));
    in_folders(&*exact, &*named, &folders)
}

/// The first file which the filters take in the folders, in their order; within one the exact
/// name comes first.
fn in_folders(exact: &dyn FilenameFilter, named: &dyn FilenameFilter, folders: &[PathBuf]) -> Option<PathBuf> {
    for folder in folders.iter().map(std::slice::from_ref) {
        for filter in [exact, named] {
            if let Some(found) = util::find(folder, filter, &util::first) {
                return Some(found);
            }
        }
    }
    None
}

/// As [`locate_sql_include_file`], with the extensions tried in this order for a name without
/// one: Pro*COBOL tries its default extension first ([`Extensions::First`]), OpenESQL of Micro
/// Focus those of COPY, as its INCLUDE "is the same as the COBOL COPY" (HRDBRHESQL0J). `first`
/// comes before the copybook paths, as for [`crate::locate_in_order`]: Pro*COBOL "searches
/// first in the current directory" (the INCLUDE option of its guide, 8.0.5 to 26). An error if
/// the order is not known and matters. The folders of `later` (COBCPY) where it says, as for
/// COPY.
#[allow(clippy::too_many_arguments)]
pub fn locate_sql_include_in_order(
    text_name: &str,
    source_file: Option<&Path>,
    first: FirstFolder,
    working: Option<&Path>,
    copybook_paths: Option<&[PathBuf]>,
    extensions: &Extensions,
    later: &Later,
) -> Result<Option<PathBuf>, String> {
    let from = |start: Option<&Path>, paths: Option<&[PathBuf]>, later: &Later| {
        let found = |paths: &[PathBuf]| agreed(arranged(text_name, None, source_file, start, paths, later, working), |stops| include_from(text_name, source_file, stops, extensions));
        later.told(found(paths.unwrap_or_default())?, || found(&[]))
    };
    match first {
        FirstFolder::OfSource => from(source_file.and_then(Path::parent), copybook_paths, later),
        FirstFolder::Working => from(working, copybook_paths, later),
        FirstFolder::OnlyWorking => match not_only_in_copy_dirs(from(working, None, &Later::default())?, later, &|dirs| from(None, None, dirs))? {
            Some(found) => Ok(Some(found)),
            None => match from(working, copybook_paths, &Later::default())? {
                Some(found) => Err(only_in_copybook_paths(working, &found)),
                None => Ok(None),
            },
        },
    }
}

/// [`locate_sql_include_in_order`] in these stops.
fn include_from(text_name: &str, source_file: Option<&Path>, stops: &[Stop], extensions: &Extensions) -> Result<Option<PathBuf>, String> {
    let folders: Vec<PathBuf> = stops.iter().map(|s| s.folder.clone()).collect();
    let with_case = |case: NameCase| {
        let exact = util::and(vec![util::exclude(source_file), Box::new(IsExactlyNamed(text_name.to_string(), case))]);
        let named = util::and(vec![util::exclude(source_file), Box::new(IsSqlIncludeNamed::in_case(text_name, case))]);
        in_folders(&*exact, &*named, &folders)
    };
    if *extensions == Extensions::Any {
        return Ok(with_case(NameCase::Ignored));
    }
    if !extension_of(text_name).is_empty() {
        return match extensions {
            Extensions::Only(_, case) => Ok(with_case(*case)),
            Extensions::EitherOf { .. } => crate::copybooks::either(Ok(with_case(NameCase::Ignored)), Ok(with_case(NameCase::Exact))),
            _ => Ok(with_case(NameCase::Ignored)),
        };
    }
    let only = |listed: &[String], case: NameCase| first_listed(&folders, text_name, listed, source_file, case);
    match extensions {
        Extensions::Any => unreachable!("see above"),
        Extensions::First(first) => Ok(only(first, NameCase::Ignored)?.or_else(|| with_case(NameCase::Ignored))),
        Extensions::Only(listed, case) => only(listed, *case),
        Extensions::EitherOf { windows, unix } => crate::copybooks::either(only(windows, NameCase::Ignored), only(unix, NameCase::Exact)),
        Extensions::InEachFolder(listed, case) => crate::copybooks::in_each_folder(&|_| folders.clone(), false, text_name, listed, source_file, *case),
    }
}

/// A file with this name, in the case which `case` gives.
struct IsExactlyNamed(String, NameCase);

impl FilenameFilter for IsExactlyNamed {
    fn accept(&self, _dir: &Path, name: &str) -> bool {
        if self.1 == NameCase::Exact { self.0 == name } else { eq_ignore_case(&self.0, name) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts() {
        let f = IsSqlIncludeNamed::new("SQLCA");
        let d = Path::new(".");
        assert!(f.accept(d, "sqlca"));
        assert!(f.accept(d, "SQLCA.cpy"));
        assert!(f.accept(d, "sqlca.COB"));
        assert!(f.accept(d, "SQLCA.copy"));
        assert!(!f.accept(d, "SQLCA.h"));
        assert!(!f.accept(d, "ORACA.cpy"));
    }
}
