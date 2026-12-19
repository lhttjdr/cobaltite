use std::fmt;
use std::path::{Path, PathBuf};

use crate::copybooks::{first_listed, only_in_copybook_paths, Extensions, FirstFolder};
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
}

impl IsSqlIncludeNamed {
    pub fn new(file_name: impl Into<String>) -> IsSqlIncludeNamed {
        IsSqlIncludeNamed { file_name: file_name.into() }
    }
}

impl FilenameFilter for IsSqlIncludeNamed {
    fn accept(&self, _dir: &Path, name: &str) -> bool {
        // Exact match (ignoring case).
        if eq_ignore_case(&self.file_name, name) {
            return true;
        }

        // Base names (without extension) must match.
        if !eq_ignore_case(name_of(&self.file_name), name_of(name)) {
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
    locate_sql_include_from(text_name, source_file, source_file.and_then(Path::parent), copybook_paths)
}

/// As [`locate_sql_include_file`], with `start` in place of the folder of the source file.
fn locate_sql_include_from(
    text_name: &str,
    source_file: Option<&Path>,
    start: Option<&Path>,
    copybook_paths: Option<&[PathBuf]>,
) -> Option<PathBuf> {
    // A file with just this name comes first: `SQLCA.ANX` of Pro*COBOL is another file than
    // `SQLCA.cpy` (Pro*COBOL Programmer's Guide 10.2, 2-20).
    let exact = util::and(vec![util::exclude(source_file), Box::new(IsExactlyNamed(text_name.to_string()))]);
    let named = util::and(vec![util::exclude(source_file), Box::new(IsSqlIncludeNamed::new(text_name))]);

    // The folders keep their order; within one the exact name comes first.
    let mut folders = Vec::new();
    if start.is_some() {
        folders.push(util::offset_path(None, start));
    }
    if let Some(paths) = copybook_paths {
        folders.extend(util::offset_paths(None, paths).into_iter().map(|p| vec![p]));
    }
    for folder in &folders {
        for filter in [&exact, &named] {
            if let Some(found) = util::find(folder, &**filter, &util::first) {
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
/// the order is not known and matters.
pub fn locate_sql_include_in_order(
    text_name: &str,
    source_file: Option<&Path>,
    first: FirstFolder,
    working: Option<&Path>,
    copybook_paths: Option<&[PathBuf]>,
    extensions: &Extensions,
) -> Result<Option<PathBuf>, String> {
    let from = |start: Option<&Path>, paths: Option<&[PathBuf]>| include_from(text_name, source_file, start, paths, extensions);
    match first {
        FirstFolder::OfSource => from(source_file.and_then(Path::parent), copybook_paths),
        FirstFolder::Working => from(working, copybook_paths),
        FirstFolder::OnlyWorking => match from(working, None)? {
            Some(found) => Ok(Some(found)),
            None => match from(working, copybook_paths)? {
                Some(found) => Err(only_in_copybook_paths(working, &found)),
                None => Ok(None),
            },
        },
    }
}

/// [`locate_sql_include_in_order`] from `start`.
fn include_from(
    text_name: &str,
    source_file: Option<&Path>,
    start: Option<&Path>,
    copybook_paths: Option<&[PathBuf]>,
    extensions: &Extensions,
) -> Result<Option<PathBuf>, String> {
    if *extensions == Extensions::Any || !extension_of(text_name).is_empty() {
        return Ok(locate_sql_include_from(text_name, source_file, start, copybook_paths));
    }
    let mut folders = Vec::new();
    folders.extend(util::offset_path(None, start));
    if let Some(paths) = copybook_paths {
        folders.extend(util::offset_paths(None, paths));
    }
    let only = |listed: &[String]| first_listed(&folders, text_name, listed, source_file);
    match extensions {
        Extensions::Any => unreachable!("see above"),
        Extensions::First(first) => Ok(only(first)?.or_else(|| locate_sql_include_from(text_name, source_file, start, copybook_paths))),
        Extensions::Only(listed) => only(listed),
        Extensions::EitherOf { windows, unix } => crate::copybooks::either(only, windows, unix),
        Extensions::InEachFolder(listed, case) => crate::copybooks::in_each_folder(&folders, text_name, listed, source_file, *case),
    }
}

/// A file with this name, but for the case.
struct IsExactlyNamed(String);

impl FilenameFilter for IsExactlyNamed {
    fn accept(&self, _dir: &Path, name: &str) -> bool {
        eq_ignore_case(&self.0, name)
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
