//! An open project: its files, and the index of its programs.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use cobaltite_api::{FileIndex, IndexJob, Message, ProjectFile, ProjectFileKind};
use serde::Serialize;

use crate::{detect, Config, ConfigError, Project, FILE_NAME};

pub struct Workspace {
    project: Project,
    config_text: Option<String>,
    files: Vec<ProjectFile>,
    index: BTreeMap<String, FileIndex>,
    proposal: Option<String>,
}

/// A project as shown to the user.
#[derive(Debug, Clone, Serialize)]
pub struct ProjectInfo {
    pub root: String,
    pub name: String,
    /// The text of its `cobaltite.toml`, if it has one.
    pub config_text: Option<String>,
    pub config: Config,
    /// Folders which the configuration names, but which are not there.
    pub missing_folders: Vec<String>,
    pub files: Vec<ProjectFile>,
    /// A `cobaltite.toml` for a project which has none.
    pub proposal: Option<String>,
}

/// What a change to the files of a project leads to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refresh {
    /// Programs which have to be indexed (again).
    pub stale: Vec<String>,
    /// The settings are different, so what is being indexed is of no use.
    pub restart: bool,
}

/// File names are the same in any case on Windows.
fn key(path: &str) -> String {
    if cfg!(windows) {
        path.replace('/', "\\").to_lowercase()
    } else {
        path.to_string()
    }
}

impl Workspace {
    pub fn open(root: &Path) -> Result<Workspace, ConfigError> {
        let config_text = read_config(root);
        let (project, proposal) = match &config_text {
            Some(_) => (Project::open(root)?, None),
            None => {
                let found = detect(root);
                (Project::new(root, found.config)?, Some(found.text))
            }
        };
        let files = project.files();
        Ok(Workspace { project, config_text, files, index: BTreeMap::new(), proposal })
    }

    /// Opens a folder whose `cobaltite.toml` cannot be used with the default
    /// settings, so that it can be corrected.
    pub fn open_with_defaults(root: &Path) -> Result<Workspace, ConfigError> {
        let project = Project::new(root, Config::default())?;
        Ok(Workspace { project, config_text: read_config(root), files: Vec::new(), index: BTreeMap::new(), proposal: None })
    }

    pub fn project(&self) -> &Project {
        &self.project
    }

    pub fn info(&self) -> ProjectInfo {
        ProjectInfo {
            root: self.project.root().to_string_lossy().into_owned(),
            name: self.project.name(),
            config_text: self.config_text.clone(),
            config: self.project.config().clone(),
            missing_folders: self.project.missing_folders(),
            files: self.files.clone(),
            proposal: self.proposal.clone().filter(|_| self.config_text.is_none()),
        }
    }

    pub fn index(&self) -> impl Iterator<Item = &FileIndex> {
        self.index.values()
    }

    pub fn add(&mut self, entry: FileIndex) {
        self.index.insert(entry.row.file.clone(), entry);
    }

    /// The files which have an entry in the index.
    pub fn indexed(&self) -> Vec<String> {
        self.index.keys().cloned().collect()
    }

    /// Takes in what there is to report about the calls between all files.
    pub fn set_between(&mut self, found: &[(String, Vec<Message>)]) {
        self.index.values_mut().for_each(|e| e.between.clear());
        for (file, messages) in found {
            if let Some(e) = self.index.get_mut(file) {
                e.between = messages.clone();
            }
        }
    }

    /// The files with the programs which those in a file call, and which these
    /// call in turn, as far as the index knows. Of several programs with the
    /// same name, one next to the caller is taken, or else the first one.
    pub fn called_from(&self, file: &str) -> Vec<String> {
        let folder = |f: &str| Path::new(f).parent().map(Path::to_path_buf);
        let has = |e: &FileIndex, name: &str| e.programs.iter().any(|p| !p.is_nested && p.name == name);
        let mut found = vec![file.to_string()];
        let mut next = 0;
        while let Some(caller) = found.get(next).cloned() {
            next += 1;
            let Some(entry) = self.index.get(&caller) else { continue };
            for name in entry.calls.iter().filter_map(|c| c.program.as_deref()) {
                let is_there = |f: &String| self.index.get(f).is_some_and(|e| e.programs.iter().any(|p| p.name == name));
                if found.iter().any(is_there) {
                    continue;
                }
                let all = || self.index.iter().filter(|(_, e)| has(e, name)).map(|(f, _)| f);
                if let Some(f) = all().find(|f| folder(f) == folder(&caller)).or_else(|| all().next()) {
                    found.push(f.clone());
                }
            }
        }
        found.remove(0);
        found
    }

    pub fn jobs(&self, files: &[String]) -> Vec<IndexJob> {
        files
            .iter()
            .map(|f| IndexJob { file: f.clone(), settings: self.project.settings_for(Path::new(f)) })
            .collect()
    }

    pub fn programs(&self) -> Vec<String> {
        self.files.iter().filter(|f| f.kind == ProjectFileKind::Program).map(|f| f.path.clone()).collect()
    }

    /// Takes in that files were changed, added or removed.
    pub fn refresh(&mut self, changed: &[String]) -> Result<Refresh, ConfigError> {
        let before = self.project.config().clone();
        let text = read_config(self.project.root());
        // Also if it has a mistake: that is to be corrected in the new text.
        let had_text = std::mem::replace(&mut self.config_text, text).is_some();
        // Without a cobaltite.toml, the settings stay as they were found at first.
        if had_text || self.config_text.is_some() {
            self.project = Project::open(self.project.root())?;
        }
        let had: HashSet<String> = self.files.iter().map(|f| key(&f.path)).collect();
        self.files = self.project.files();
        let programs = self.programs();
        let present: HashSet<&String> = programs.iter().collect();
        self.index.retain(|f, _| present.contains(f));
        if *self.project.config() != before {
            self.index.clear();
            return Ok(Refresh { stale: programs, restart: true });
        }
        let changed: HashSet<String> = changed.iter().map(|p| key(p)).collect();
        // A new copybook may be one which was missing, or come before
        // another one with the same name.
        let new_copybooks: HashSet<String> = self
            .files
            .iter()
            .filter(|f| f.kind == ProjectFileKind::Copybook && !had.contains(&key(&f.path)))
            .filter_map(|f| PathBuf::from(&f.path).file_stem().map(|s| s.to_string_lossy().to_lowercase()))
            .collect();
        let stale = |file: &String| {
            let Some(entry) = self.index.get(file) else { return true };
            changed.contains(&key(file))
                || entry.copies.iter().any(|c| {
                    let stem = Path::new(&c.name).file_stem().unwrap_or_default().to_string_lossy().to_lowercase();
                    c.path.as_ref().is_some_and(|p| changed.contains(&key(p))) || new_copybooks.contains(&stem)
                })
        };
        Ok(Refresh { stale: programs.iter().filter(|f| stale(f)).cloned().collect(), restart: false })
    }
}

fn read_config(root: &Path) -> Option<String> {
    std::fs::read_to_string(root.join(FILE_NAME)).ok()
}
