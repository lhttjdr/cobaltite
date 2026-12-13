use std::fmt;
use std::path::{Path, PathBuf};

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
    let filter = util::and(vec![util::exclude(source_file), Box::new(IsSqlIncludeNamed::new(text_name))]);

    let mut found = None;
    if let Some(source) = source_file {
        found = util::find(&util::offset_path(None, source.parent()), &*filter, &util::first);
    }
    if found.is_none() {
        if let Some(paths) = copybook_paths {
            found = util::find(&util::offset_paths(None, paths), &*filter, &util::first);
        }
    }
    found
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
