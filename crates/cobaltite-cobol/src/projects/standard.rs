use std::path::{Path, PathBuf};

use super::basic::BasicCobolProject;
use crate::copybooks::locate_by_name;
use crate::project::{CobolProject, CopybookPaths, ParserKind};
use crate::sources::SourceFormat;
use crate::util::TabStops;

/// A [`BasicCobolProject`] which resolves copybooks by means of copybook
/// paths (`koopa.cobol.projects.StandardCobolProject`).
#[derive(Clone, Debug, Default)]
pub struct StandardCobolProject {
    basic: BasicCobolProject,
    copybook_paths: Vec<PathBuf>,
    defines: Vec<String>,
    symbols: Vec<String>,
    working_folder: Option<PathBuf>,
    explicit_copybook_extensions: Vec<String>,
    sql_include_folders: Vec<Vec<PathBuf>>,
    cobcpy: Vec<PathBuf>,
}

impl StandardCobolProject {
    pub fn new() -> StandardCobolProject {
        StandardCobolProject::default()
    }

    /// Sets the folder which the compiler would have as its current one; `None` for the current
    /// folder of this process (see [`CobolProject::working_folder`]).
    pub fn set_working_folder(&mut self, folder: Option<PathBuf>) {
        self.working_folder = folder;
    }

    /// Sets the extensions of copybooks which the project or the command line set (see
    /// [`CobolProject::explicit_copybook_extensions`]).
    pub fn set_explicit_copybook_extensions(&mut self, extensions: Vec<String>) {
        self.explicit_copybook_extensions = extensions;
    }

    /// Sets the folders of INCLUDE= of Pro*COBOL, by level (see [`CobolProject::sql_include_folders`]).
    pub fn set_sql_include_folders(&mut self, folders: Vec<Vec<PathBuf>>) {
        self.sql_include_folders = folders;
    }

    /// Sets the folders of COBCPY (see [`CobolProject::cobcpy`]).
    pub fn set_cobcpy(&mut self, folders: Vec<PathBuf>) {
        self.cobcpy = folders;
    }

    /// Sets the variables for conditional compilation.
    pub fn set_defines(&mut self, defines: Vec<String>) {
        self.defines = defines;
    }

    /// Symbols of Pro*COBOL alone.
    pub fn set_symbols(&mut self, symbols: Vec<String>) {
        self.symbols = symbols;
    }
}

impl CopybookPaths for StandardCobolProject {
    fn add_copybook_path(&mut self, path: PathBuf) -> Result<(), String> {
        if !path.is_dir() {
            return Err(format!("Not a folder: {}", path.display()));
        }
        self.copybook_paths.push(path);
        Ok(())
    }

    fn remove_copybook_path(&mut self, path: &Path) {
        if let Some(i) = self.copybook_paths.iter().position(|p| p == path) {
            self.copybook_paths.remove(i);
        }
    }

    fn get_copybook_paths(&self) -> &[PathBuf] {
        &self.copybook_paths
    }
}

impl CobolProject for StandardCobolProject {
    fn locate_copybook(&self, text_name: &str, library_name: Option<&str>, source_file: Option<&Path>)
        -> Option<PathBuf> {
        locate_by_name(text_name, library_name, source_file, &self.copybook_paths)
    }

    fn locate_copybook_in_order(
        &self,
        text_name: &str,
        library_name: Option<&str>,
        source_file: Option<&Path>,
        first: crate::copybooks::FirstFolder,
        extensions: &crate::copybooks::Extensions,
        later: &crate::copybooks::Later,
    ) -> Result<Option<PathBuf>, String> {
        let working = self.working_folder();
        crate::copybooks::locate_in_order(text_name, library_name, source_file, first, working.as_deref(), &self.copybook_paths, extensions, later)
    }

    fn parser_for(&self, file: Option<&Path>) -> ParserKind {
        self.basic.parser_for(file)
    }

    fn default_format(&self) -> SourceFormat {
        self.basic.default_format()
    }

    fn set_default_format(&mut self, format: SourceFormat) {
        self.basic.set_default_format(format)
    }

    fn format(&self, file: Option<&Path>) -> SourceFormat {
        self.basic.format(file)
    }

    fn default_tab_length(&self) -> i32 {
        self.basic.default_tab_length()
    }

    fn set_default_tab_length(&mut self, tab_length: i32) -> Result<(), String> {
        self.basic.set_default_tab_length(tab_length)
    }

    fn tab_length(&self, file: Option<&Path>) -> i32 {
        self.basic.tab_length(file)
    }

    fn default_tab_stops(&self) -> &TabStops {
        self.basic.default_tab_stops()
    }

    fn set_default_tab_stops(&mut self, tab_stops: TabStops) {
        self.basic.set_default_tab_stops(tab_stops)
    }

    fn tab_stops(&self, file: Option<&Path>) -> &TabStops {
        self.basic.tab_stops(file)
    }

    fn is_default_preprocessing(&self) -> bool {
        self.basic.is_default_preprocessing()
    }

    fn set_default_preprocessing(&mut self, preprocessing: bool) {
        self.basic.set_default_preprocessing(preprocessing)
    }

    fn is_preprocessing(&self, file: Option<&Path>) -> bool {
        self.basic.is_preprocessing(file)
    }

    fn defines(&self) -> &[String] {
        &self.defines
    }

    fn symbols(&self) -> &[String] {
        &self.symbols
    }

    fn duplicate(&self) -> Box<dyn CobolProject> {
        Box::new(self.clone())
    }

    fn copybook_paths(&self) -> Option<&[PathBuf]> {
        Some(&self.copybook_paths)
    }

    fn working_folder(&self) -> Option<PathBuf> {
        self.working_folder.clone().or_else(|| std::env::current_dir().ok())
    }

    fn explicit_copybook_extensions(&self) -> &[String] {
        &self.explicit_copybook_extensions
    }

    fn sql_include_folders(&self) -> &[Vec<PathBuf>] {
        &self.sql_include_folders
    }

    fn cobcpy(&self) -> &[PathBuf] {
        &self.cobcpy
    }
}
