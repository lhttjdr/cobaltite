//! How COBOL files should be handled (`koopa.cobol.CobolProject` and
//! `koopa.cobol.util.CopybookPaths`).

use std::path::{Path, PathBuf};

use crate::sources::SourceFormat;
use crate::util::TabStops;

/// Which top level grammar rule should be used for a file. This replaces
/// `CobolProject.parserFor(File)`, which returned a grammar rule; the
/// parser layer maps this onto its own rules (`copybook` and
/// `compilationGroup` in the Java `CobolGrammar`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ParserKind {
    Copybook,
    CompilationGroup,
}

/// The CobolProject defines how COBOL files should be handled: what
/// formatting do they use, which files are copybooks, where is a certain
/// named copybook ?
///
/// Compared to Java, `getGrammar()` is left out (the grammar lives in the
/// parser layer), and `parserFor` returns a [`ParserKind`].
pub trait CobolProject {
    /// The `source_file` is looking for copybook `text_name` of
    /// `library_name`. Returns the right file for that copybook, if found.
    fn locate_copybook(&self, text_name: &str, library_name: Option<&str>, source_file: Option<&Path>)
        -> Option<PathBuf>;

    /// As `locate_copybook`, with the extensions tried in this order for a name without one, and
    /// `first` before the copybook paths (see [`crate::FirstFolder`]); an error if the order is
    /// not known and matters.
    fn locate_copybook_in_order(
        &self,
        text_name: &str,
        library_name: Option<&str>,
        source_file: Option<&Path>,
        first: crate::copybooks::FirstFolder,
        extensions: &crate::copybooks::Extensions,
        later: &crate::copybooks::Later,
    ) -> Result<Option<PathBuf>, String>;

    /// The folder which the compiler would have as its current one, where some dialects look for
    /// copybooks first ([`crate::FirstFolder::Working`]): the current folder of this process
    /// unless the project sets another.
    fn working_folder(&self) -> Option<PathBuf> {
        std::env::current_dir().ok()
    }

    /// The extensions of copybooks which the project or the command line set, which GnuCOBOL
    /// tries as those of `-ext` (see `Dialect::copy_extensions_with` of cobaltite-grammars);
    /// none unless set.
    fn explicit_copybook_extensions(&self) -> &[String] {
        &[]
    }

    /// Which grammar rule should be used to parse the file ?
    fn parser_for(&self, file: Option<&Path>) -> ParserKind;

    fn default_format(&self) -> SourceFormat;
    fn set_default_format(&mut self, format: SourceFormat);
    fn format(&self, file: Option<&Path>) -> SourceFormat;

    /// The default tab length, as a number of spaces.
    fn default_tab_length(&self) -> i32;
    /// Sets the default tab length. Fails for values below 1 (Java threw an
    /// `IllegalArgumentException`).
    fn set_default_tab_length(&mut self, tab_length: i32) -> Result<(), String>;
    fn tab_length(&self, file: Option<&Path>) -> i32;

    fn default_tab_stops(&self) -> &TabStops;
    fn set_default_tab_stops(&mut self, tab_stops: TabStops);
    fn tab_stops(&self, file: Option<&Path>) -> &TabStops;

    fn is_default_preprocessing(&self) -> bool;
    fn set_default_preprocessing(&mut self, preprocessing: bool);
    fn is_preprocessing(&self, file: Option<&Path>) -> bool;

    /// Variables for conditional compilation, as `NAME` or `NAME=value`.
    fn defines(&self) -> &[String] {
        &[]
    }

    /// Symbols of Pro*COBOL alone, which only EXEC ORACLE IFDEF and IFNDEF ask for.
    fn symbols(&self) -> &[String] {
        &[]
    }

    /// A copy of this project with the same settings.
    fn duplicate(&self) -> Box<dyn CobolProject>;

    /// The copybook paths, for projects which implement [`CopybookPaths`].
    /// This replaces the `instanceof StandardCobolProject` checks in Java
    /// (e.g. in `SqlInclude`). `None` for projects without copybook paths.
    fn copybook_paths(&self) -> Option<&[PathBuf]> {
        None
    }

    /// The folders which the option INCLUDE= of Pro*COBOL gives for EXEC SQL INCLUDE, by the level
    /// where they were given (the lowest first, as the precompiler options have them), each level in
    /// its order. EXEC SQL INCLUDE looks in them after the current folder and before the copybook
    /// paths (Pro*COBOL Programmer's Guide 19c, 14.7.24, GUID-FEDE115B; 2.3.3.2, GUID-29FE45D4). A
    /// relative one is of [`CobolProject::working_folder`]. None unless set.
    fn sql_include_folders(&self) -> &[Vec<PathBuf>] {
        &[]
    }

    /// The folders of COBCPY, in their order, as the command line or the project gives them: the
    /// environment of this process is not read. An empty one is the current folder of the
    /// compiler ([`CobolProject::working_folder`]). Which dialects look in them, and where: see
    /// [`crate::Later`]. None unless set.
    fn cobcpy(&self) -> &[PathBuf] {
        &[]
    }
}

/// Define copybook locations by lookup paths. All paths should identify
/// folders, not files.
pub trait CopybookPaths {
    /// Adds a path. Fails if the path is not a folder (Java threw an
    /// `IllegalArgumentException`).
    fn add_copybook_path(&mut self, path: PathBuf) -> Result<(), String>;
    fn remove_copybook_path(&mut self, path: &Path);
    fn get_copybook_paths(&self) -> &[PathBuf];
}
