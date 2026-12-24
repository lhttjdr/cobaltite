use std::path::{Path, PathBuf};

use crate::files::CobolFiles;
use crate::project::{CobolProject, ParserKind};
use crate::sources::SourceFormat;
use crate::util::TabStops;

/// A project which only tracks defaults and returns them for all files. It
/// does not resolve copybooks (`koopa.cobol.projects.BasicCobolProject`).
#[derive(Clone, Debug)]
pub struct BasicCobolProject {
    default_format: SourceFormat,
    default_tab_length: i32,
    tab_stops: TabStops,
    default_preprocessing: bool,
}

impl Default for BasicCobolProject {
    fn default() -> BasicCobolProject {
        BasicCobolProject {
            default_format: SourceFormat::FIXED,
            default_tab_length: 1,
            tab_stops: TabStops::new(),
            default_preprocessing: false,
        }
    }
}

impl BasicCobolProject {
    pub fn new() -> BasicCobolProject {
        BasicCobolProject::default()
    }
}

/// `parserFor` as implemented by `BasicCobolProject`.
pub(crate) fn parser_for(file: Option<&Path>) -> ParserKind {
    let is_copybook = file.map(|f| CobolFiles::with_current(|c| c.is_copybook_file(f))).unwrap_or(false);
    if is_copybook {
        ParserKind::Copybook
    } else {
        ParserKind::CompilationGroup
    }
}

pub(crate) fn check_tab_length(tab_length: i32) -> Result<(), String> {
    if tab_length < 1 {
        Err(format!("Tab length must be 1 or greater. Got: {}", tab_length))
    } else {
        Ok(())
    }
}

impl CobolProject for BasicCobolProject {
    fn locate_copybook(&self, _text_name: &str, _library_name: Option<&str>, _source_file: Option<&Path>)
        -> Option<PathBuf> {
        None
    }

    fn locate_copybook_in_order(
        &self,
        _text_name: &str,
        _library_name: Option<&str>,
        _source_file: Option<&Path>,
        _first: crate::copybooks::FirstFolder,
        _extensions: &crate::copybooks::Extensions,
        _later: &crate::copybooks::Later,
    ) -> Result<Option<PathBuf>, String> {
        Ok(None)
    }

    fn parser_for(&self, file: Option<&Path>) -> ParserKind {
        parser_for(file)
    }

    fn default_format(&self) -> SourceFormat {
        self.default_format
    }

    fn set_default_format(&mut self, format: SourceFormat) {
        self.default_format = format;
    }

    fn format(&self, _file: Option<&Path>) -> SourceFormat {
        self.default_format
    }

    fn default_tab_length(&self) -> i32 {
        self.default_tab_length
    }

    fn set_default_tab_length(&mut self, tab_length: i32) -> Result<(), String> {
        check_tab_length(tab_length)?;
        self.default_tab_length = tab_length;
        Ok(())
    }

    fn tab_length(&self, _file: Option<&Path>) -> i32 {
        self.default_tab_length
    }

    fn default_tab_stops(&self) -> &TabStops {
        &self.tab_stops
    }

    fn set_default_tab_stops(&mut self, tab_stops: TabStops) {
        self.tab_stops = tab_stops;
    }

    fn tab_stops(&self, _file: Option<&Path>) -> &TabStops {
        &self.tab_stops
    }

    fn is_default_preprocessing(&self) -> bool {
        self.default_preprocessing
    }

    fn set_default_preprocessing(&mut self, preprocessing: bool) {
        self.default_preprocessing = preprocessing;
    }

    fn is_preprocessing(&self, _file: Option<&Path>) -> bool {
        self.default_preprocessing
    }

    fn duplicate(&self) -> Box<dyn CobolProject> {
        Box::new(self.clone())
    }
}
