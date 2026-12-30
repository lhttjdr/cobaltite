//! An open project: its files, and the index of its programs.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use cobaltite_api::{CallEntry, ClassSources, ExecutedSql, FileIndex, IndexJob, Message, ParserSettings, ProjectFile, ProjectFileKind, CLASS_SOURCES};
use cobaltite_core::sources::canonical_name;
use serde::Serialize;

use crate::{detect, Config, ConfigError, Project, ProjectClasses, FILE_NAME};

pub struct Workspace {
    project: Project,
    config_text: Option<String>,
    files: Vec<ProjectFile>,
    index: BTreeMap<String, FileIndex>,
    proposal: Option<String>,
    /// What was seen when programs were executed, of files which are still the same.
    executed: Vec<ExecutedSql>,
    /// Counts the changes to what the programs are made of.
    changes: usize,
    /// The options of Pro*COBOL of the command line, for [`Workspace::jobs`].
    command_line: Vec<String>,
    /// The files which the settings of [`Workspace::jobs`] and [`Workspace::settings_of_text`] were found from, besides
    /// `cobaltite.toml`, with all they had when they were read, `None` where one was not there: the configuration files
    /// of Pro*COBOL (cobaltite_rules::oracle_config), those of the directives from outside the sources, and rule files.
    settings_from: Mutex<BTreeMap<PathBuf, BTreeSet<Option<Vec<u8>>>>>,
    /// See [`Workspace::class_sources`].
    classes: Mutex<Option<Arc<ProjectClasses>>>,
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
pub(crate) fn key(path: &str) -> String {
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
        Ok(Workspace {
            project,
            config_text,
            files,
            index: BTreeMap::new(),
            proposal,
            executed: Vec::new(),
            changes: 0,
            command_line: Vec::new(),
            settings_from: Mutex::default(),
            classes: Mutex::default(),
        })
    }

    /// With options of Pro*COBOL from the command line (`--precompiler-option`), which come after those of the project
    /// ([`Project::settings_with`]).
    pub fn with_precompiler_options(mut self, command_line: &[String]) -> Workspace {
        self.command_line = command_line.to_vec();
        self.classes = Mutex::default();
        self
    }

    /// Opens a folder whose `cobaltite.toml` cannot be used with the default
    /// settings, so that it can be corrected.
    pub fn open_with_defaults(root: &Path) -> Result<Workspace, ConfigError> {
        let project = Project::new(root, Config::default())?;
        Ok(Workspace {
            project,
            config_text: read_config(root),
            files: Vec::new(),
            index: BTreeMap::new(),
            proposal: None,
            executed: Vec::new(),
            changes: 0,
            command_line: Vec::new(),
            settings_from: Mutex::default(),
            classes: Mutex::default(),
        })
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
    /// Those in `also` come first, for what the index does not know.
    pub fn called_from(&self, file: &str, also: &[String]) -> Vec<String> {
        let folder = |f: &str| Path::new(f).parent().map(Path::to_path_buf);
        let has = |e: &FileIndex, name: &str| e.programs.iter().any(|p| !p.is_nested && p.name == name);
        let mut found = vec![file.to_string()];
        for f in also {
            if !found.contains(f) {
                found.push(f.clone());
            }
        }
        let mut next = 0;
        while let Some(caller) = found.get(next).cloned() {
            next += 1;
            let Some(entry) = self.index.get(&caller) else { continue };
            // A contained program is in the file of the call, and no other one reaches it.
            for name in entry.calls.iter().flat_map(|c| c.programs.iter().filter(|name| c.around(name).is_none())) {
                let is_there = |f: &String| self.index.get(f).is_some_and(|e| has(e, name));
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

    /// The calls in some files for which it is not known which program it is, or not all.
    pub fn unknown_calls(&self, files: &[String]) -> Vec<(String, CallEntry)> {
        let mut out = Vec::new();
        for (file, entry) in files.iter().filter_map(|f| Some((f, self.index.get(f)?))) {
            let unknown = entry.calls.iter().filter(|c| c.programs.is_empty() || c.unknown.is_some());
            out.extend(unknown.map(|c| (file.clone(), c.clone())));
        }
        out
    }

    /// Goes up when what is executed from now on is something else than before.
    pub fn changes(&self) -> usize {
        self.changes
    }

    /// Takes in what was seen when programs were executed. For the files which were
    /// executed, it takes the place of what was there before.
    pub fn set_executed(&mut self, files: &[String], found: Vec<ExecutedSql>) {
        self.executed.retain(|e| !files.contains(&e.file));
        self.executed.extend(found);
    }

    pub fn executed(&self, file: &str) -> Vec<ExecutedSql> {
        self.executed.iter().filter(|e| e.file == file).cloned().collect()
    }

    /// The programs which have classes, for [`cobaltite_api::Backend::set_class_sources`]: the same ones until
    /// [`Workspace::refresh`] finds that files were changed.
    pub fn class_sources(&self) -> Arc<ProjectClasses> {
        let mut classes = self.classes.lock().unwrap_or_else(|e| e.into_inner());
        let anew = || Arc::new(ProjectClasses::new(self.project.clone(), self.command_line.clone(), self.programs()));
        classes.get_or_insert_with(anew).clone()
    }

    pub fn jobs(&self, files: &[String]) -> Vec<IndexJob> {
        let job = |f: &String| IndexJob { file: f.clone(), settings: self.project.settings_with(Path::new(f), &self.command_line) };
        self.noting_files(|| files.iter().map(job).collect())
    }

    /// The settings for a file whose text in an editor is `text` ([`Project::settings_of_text`]). A change of the files
    /// they are found from is seen by [`Workspace::refresh`], as for [`Workspace::jobs`].
    pub fn settings_of_text(&self, file: &Path, text: &str) -> ParserSettings {
        self.noting_files(|| self.project.settings_of_text(file, text))
    }

    /// Finds settings, and keeps what they are found from for [`Workspace::refresh`]: the bytes which were read, as a
    /// file can be written while the settings are found, also between two programs.
    pub(crate) fn noting_files<T>(&self, find: impl FnOnce() -> T) -> T {
        let (found, read) = cobaltite_core::inputs::recorded(find);
        let mut contents = read.contents;
        let mut from = self.settings_from.lock().unwrap_or_else(|e| e.into_inner());
        for file in read.files {
            // One which was told without its bytes was not read, such as a second `cobol.dir`.
            let had = contents.remove(&file).unwrap_or_else(|| BTreeSet::from([std::fs::read(&file).ok()]));
            from.entry(file).or_default().extend(had);
        }
        found
    }

    /// Whether settings were found from a file with something else than it has now.
    fn settings_changed(&self) -> bool {
        self.settings_from.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|(f, had)| {
            let now = std::fs::read(f).ok();
            had.iter().any(|h| *h != now)
        })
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
        if *self.project.config() != before || self.settings_changed() {
            self.settings_from = Mutex::default();
            self.classes = Mutex::default();
            self.index.clear();
            self.executed.clear();
            self.changes += 1;
            return Ok(Refresh { stale: programs, restart: true });
        }
        let changed: HashSet<String> = changed.iter().map(|p| key(p)).collect();
        let classes = Arc::new(self.class_sources().after(self.project.clone(), &changed, programs.clone()));
        self.classes = Mutex::new(Some(classes.clone()));
        // A new copybook may be one which was missing, or come before
        // another one with the same name.
        let new_copybooks: HashSet<String> = self
            .files
            .iter()
            .filter(|f| f.kind == ProjectFileKind::Copybook && !had.contains(&key(&f.path)))
            .filter_map(|f| PathBuf::from(&f.path).file_stem().map(|s| s.to_string_lossy().to_lowercase()))
            .collect();
        // One whose classes have WITH DATA: another class can be the one which is looked for now, or one of those which were
        // read for it has other data. A copybook which was missing in one of them can be there now.
        let has_other_classes = |entry: &FileIndex| {
            let had = entry.read.variables.iter().find_map(|v| v.strip_prefix(CLASS_SOURCES));
            let is_changed = |f: &String| changed.contains(&key(f)) || changed.contains(&key(&canonical_name(Path::new(f))));
            had.is_some_and(|had| !new_copybooks.is_empty() || entry.read.files.iter().any(is_changed) || had != classes.fingerprint())
        };
        let stale = |file: &String| {
            let Some(entry) = self.index.get(file) else { return true };
            changed.contains(&key(file))
                || has_other_classes(entry)
                || entry.copies.iter().any(|c| {
                    let stem = Path::new(&c.name).file_stem().unwrap_or_default().to_string_lossy().to_lowercase();
                    c.path.as_ref().is_some_and(|p| changed.contains(&key(p))) || new_copybooks.contains(&stem)
                })
        };
        let stale: Vec<String> = programs.iter().filter(|f| stale(f)).cloned().collect();
        self.executed.retain(|e| present.contains(&e.file) && !stale.contains(&e.file));
        if !stale.is_empty() {
            self.changes += 1;
        }
        Ok(Refresh { stale, restart: false })
    }
}

fn read_config(root: &Path) -> Option<String> {
    std::fs::read_to_string(root.join(FILE_NAME)).ok()
}
