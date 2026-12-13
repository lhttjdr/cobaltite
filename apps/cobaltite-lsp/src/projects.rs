//! Which project a file belongs to, and so how it is to be read.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use cobaltite_api::{ParserSettings, SourceFormat};
use cobaltite_core::sources::canonical_name;
use cobaltite_project::{Config, ConfigError, Project, FILE_NAME};

pub struct Projects {
    /// The folders open in the editor.
    pub folders: Vec<PathBuf>,
    open: BTreeMap<PathBuf, Opened>,
}

struct Opened {
    project: Project,
    /// What is wrong with its `cobaltite.toml`, which is not in use then.
    error: Option<ConfigError>,
}

fn same(a: &Path, b: &Path) -> bool {
    a == b || canonical_name(a) == canonical_name(b)
}

impl Projects {
    pub fn new(folders: Vec<PathBuf>) -> Projects {
        Projects { folders, open: BTreeMap::new() }
    }

    /// The project of a file is the nearest folder around it with a
    /// `cobaltite.toml`, else the folder which is open in the editor.
    fn root(&self, file: &Path) -> Option<PathBuf> {
        let around = || file.ancestors().skip(1).filter(|p| !p.as_os_str().is_empty());
        around()
            .find(|p| p.join(FILE_NAME).is_file())
            .or_else(|| around().find(|p| self.folders.iter().any(|f| same(f, p))))
            .map(Path::to_path_buf)
    }

    pub fn settings(&mut self, file: &Path) -> ParserSettings {
        let Some(root) = self.root(file) else {
            // All there is to go by is the file itself.
            return ParserSettings { format: SourceFormat::Auto, preprocessing: true, ..Default::default() };
        };
        if !self.open.contains_key(&root) {
            self.load(root.clone(), None);
        }
        self.open.get(&root).map(|o| o.project.settings_for(file)).unwrap_or_default()
    }

    /// Opens a project. With a mistake in its `cobaltite.toml` the settings
    /// stay as they were, or are the default ones.
    fn load(&mut self, root: PathBuf, before: Option<Project>) {
        let (project, error) = match Project::open(&root) {
            Ok(p) => (Some(p), None),
            Err(e) => (before.or_else(|| Project::new(&root, Config::default()).ok()), Some(e)),
        };
        if let Some(project) = project {
            self.open.insert(root, Opened { project, error });
        }
    }

    /// Takes in that a `cobaltite.toml` or the open folders have changed.
    pub fn reload(&mut self) {
        for (root, old) in std::mem::take(&mut self.open) {
            if root.join(FILE_NAME).is_file() || self.folders.iter().any(|f| same(f, &root)) {
                self.load(root, Some(old.project));
            }
        }
    }

    /// Each `cobaltite.toml` with a mistake in it.
    pub fn errors(&self) -> BTreeMap<PathBuf, ConfigError> {
        let error = |(root, o): (&PathBuf, &Opened)| Some((root.join(FILE_NAME), o.error.clone()?));
        self.open.iter().filter_map(error).collect()
    }
}
