//! Which project a file belongs to, and so how it is to be read; and the index
//! of the programs of each project, by which calls between them are checked.
//!
//! The index has the files which are open as they are in the editor. The
//! others are read from disk, on a thread which sends [`Event`]s.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use cobaltite_api::{Backend, CancelFlag, FileIndex, Message, ParserSettings, SourceFormat};
use cobaltite_backend::CobaltiteBackend;
use cobaltite_core::sources::canonical_name;
use cobaltite_project::{root_of, ConfigError, Workspace, FILE_NAME};
use crossbeam_channel::Sender;
use lsp_types::Location;

use crate::analysis::OnDisk;

pub struct Projects {
    /// The folders open in the editor.
    pub folders: Vec<PathBuf>,
    open: BTreeMap<PathBuf, Opened>,
    /// For files which are not among the programs of a project.
    others: Arc<CobaltiteBackend>,
    events: Sender<Event>,
    /// The number of the last [`Run`].
    last_run: u64,
}

/// From a thread which reads the programs of a project.
pub enum Event {
    Indexed { run: u64, entry: Box<FileIndex> },
    Done { run: u64 },
}

struct Opened {
    workspace: Workspace,
    /// What is wrong with its `cobaltite.toml`, which is not in use then.
    error: Option<ConfigError>,
    backend: Arc<CobaltiteBackend>,
    programs: BTreeSet<String>,
    /// Programs which have to be read from disk.
    todo: BTreeSet<String>,
    run: Option<Run>,
    /// All programs have been read once. Before that, nothing is said about
    /// calls to other files.
    is_complete: bool,
    /// Something has changed since the calls were checked.
    is_stale: bool,
    /// What there is to report about calls, for each file.
    between: HashMap<String, Vec<Message>>,
}

struct Run {
    number: u64,
    files: BTreeSet<String>,
    /// These were changed in the meantime.
    again: BTreeSet<String>,
    cancel: CancelFlag,
}

impl Drop for Run {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

fn same(a: &Path, b: &Path) -> bool {
    a == b || canonical_name(a) == canonical_name(b)
}

impl Opened {
    fn new(workspace: Workspace, error: Option<ConfigError>) -> Opened {
        let programs: BTreeSet<String> = workspace.programs().into_iter().collect();
        let backend = CobaltiteBackend::new().with_index_of(cobaltite_backend::Platforms::One);
        backend.set_class_sources(Some(workspace.class_sources()));
        Opened {
            workspace,
            error,
            // Not that of before: a thread may still be adding to it what it
            // read with other settings.
            backend: Arc::new(backend),
            todo: programs.clone(),
            programs,
            run: None,
            is_complete: false,
            is_stale: false,
            between: HashMap::new(),
        }
    }

    /// Opens a project. With a mistake in its `cobaltite.toml`, the settings are
    /// the default ones.
    fn load(root: &Path) -> Option<Opened> {
        match Workspace::open(root) {
            Ok(w) => Some(Opened::new(w, None)),
            Err(e) => Some(Opened::new(Workspace::open_with_defaults(root).ok()?, Some(e))),
        }
    }

    fn from_disk(&mut self, file: String) {
        if let Some(run) = &mut self.run {
            run.again.insert(file.clone());
        }
        self.todo.insert(file);
    }

    fn link(&mut self) {
        self.between = self.backend.link(&self.workspace.indexed()).into_iter().collect();
        self.is_stale = false;
    }

    fn has_to_start(&self) -> bool {
        self.run.is_none() && !(self.todo.is_empty() && self.is_complete)
    }

    /// Takes in that files were changed, added or removed. Also gives those
    /// which have to be read again, or are no longer programs, and whether the settings are others.
    fn refresh(mut self, root: &Path, changed: &[String]) -> (Opened, BTreeSet<String>, bool) {
        let anew = |w: Workspace| {
            let o = Opened::new(w, None);
            let all = o.programs.clone();
            (o, all, true)
        };
        if self.error.is_some() {
            // It stays as it was as long as there is a mistake.
            return match Workspace::open(root) {
                Ok(w) => anew(w),
                Err(e) => (Opened { error: Some(e), ..self }, BTreeSet::new(), false),
            };
        }
        let stale = match self.workspace.refresh(changed) {
            Ok(r) if r.restart => return anew(self.workspace),
            Ok(r) => r.stale,
            Err(e) => return (Opened { error: Some(e), ..self }, BTreeSet::new(), false),
        };
        self.backend.set_class_sources(Some(self.workspace.class_sources()));
        let programs = self.workspace.programs().into_iter().collect();
        let before = std::mem::replace(&mut self.programs, programs);
        self.todo.retain(|f| self.programs.contains(f));
        let gone: Vec<String> = before.difference(&self.programs).cloned().collect();
        self.is_stale |= self.is_complete && !gone.is_empty();
        (self, stale.into_iter().chain(gone).collect(), false)
    }
}

impl Projects {
    pub fn new(folders: Vec<PathBuf>, events: Sender<Event>) -> Projects {
        Projects { folders, open: BTreeMap::new(), others: Arc::new(CobaltiteBackend::new().with_index_of(cobaltite_backend::Platforms::One)), events, last_run: 0 }
    }

    /// The project of a file, which is opened if need be. It is the nearest
    /// folder around it with a `cobaltite.toml`, else the folder which is open in
    /// the editor.
    pub fn root(&mut self, file: &Path) -> Option<PathBuf> {
        let mut around = file.ancestors().skip(1).filter(|p| !p.as_os_str().is_empty());
        let root =
            root_of(file).or_else(|| around.find(|p| self.folders.iter().any(|f| same(f, p))))?.to_path_buf();
        if !self.open.contains_key(&root) {
            self.open.insert(root.clone(), Opened::load(&root)?);
        }
        Some(root)
    }

    fn get(&self, root: &Option<PathBuf>) -> Option<&Opened> {
        self.open.get(root.as_ref()?)
    }

    /// The settings for an open document whose text in the editor is `text`: PREPROCESS(cobsql) at its start
    /// counts before it is saved. A change of a file they are found from is seen by [`Projects::refresh`], also where
    /// all programs are open and none is read from disk (`cobaltite_project::Workspace::settings_of_text`).
    pub fn settings(&self, root: &Option<PathBuf>, file: &Path, text: &str) -> ParserSettings {
        match self.get(root) {
            Some(o) => o.workspace.settings_of_text(file, text),
            // All there is to go by is the file itself, which is compiled where it is: its folder
            // is the current one of the compiler, where IBM and Pro*COBOL look for copybooks
            // first. Not that of this server, which says nothing about the file.
            None => ParserSettings {
                format: SourceFormat::Auto,
                preprocessing: true,
                directives_folder: file.parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(),
                // COBALTITE_ENCODING which is no encoding is refused, never read as UTF-8 (T0308).
                refused: cobaltite_core::util::environment_encoding().err().into_iter().collect(),
                ..Default::default()
            },
        }
    }

    /// What to tell where COBALTITE_ENCODING names another encoding than the `cobaltite.toml` of the project
    /// gives the file, which it is read in (`cobaltite_project::Project::environment_disagrees`).
    pub fn environment_disagrees(&self, root: &Option<PathBuf>, file: &Path) -> Option<String> {
        self.get(root)?.workspace.project().environment_disagrees(file)
    }

    /// What has to parse a file so that it can be taken into the index.
    pub fn backend(&self, root: &Option<PathBuf>, file: &str) -> Arc<CobaltiteBackend> {
        self.get(root).filter(|o| o.programs.contains(file)).map_or(&self.others, |o| &o.backend).clone()
    }

    /// Takes a file into the index as it is in the editor; without an entry if
    /// it could not be parsed. Gives what there is to report about its calls,
    /// and whether those of other files were checked as well.
    pub fn add(&mut self, root: &Option<PathBuf>, file: &str, entry: Option<FileIndex>) -> (Vec<Message>, bool) {
        let alone = |b: &CobaltiteBackend| b.link(&[file.to_string()]).into_iter().flat_map(|(_, m)| m).collect();
        let opened = root.as_ref().and_then(|r| self.open.get_mut(r)).filter(|o| o.programs.contains(file));
        let Some(o) = opened else { return (alone(&self.others), false) };
        o.todo.remove(file);
        if let Some(entry) = entry {
            o.workspace.add(entry);
        }
        if !o.is_complete {
            return (alone(&o.backend), false);
        }
        o.link();
        (o.between.get(file).cloned().unwrap_or_default(), true)
    }

    /// A file is no longer open, so what is on disk counts.
    pub fn close(&mut self, root: &Option<PathBuf>, file: &str) {
        self.others.forget(file);
        let opened = root.as_ref().and_then(|r| self.open.get_mut(r));
        if let Some(o) = &opened {
            o.backend.forget(file);
        }
        if let Some(o) = opened.filter(|o| o.programs.contains(file)) {
            o.from_disk(file.to_string());
        }
    }

    /// What there is to report about the calls of a file, as it was last found.
    pub fn between(&self, root: &Option<PathBuf>, file: &str) -> &[Message] {
        self.get(root).and_then(|o| o.between.get(file)).map_or(&[], |m| m)
    }

    /// Whether [`Projects::catch_up`] has something to do.
    pub fn is_waiting(&self) -> bool {
        self.open.values().any(|o| o.is_stale || o.has_to_start())
    }

    /// Starts to read what is missing in the index, and checks the calls in
    /// projects where something has changed, which it gives.
    pub fn catch_up(&mut self) -> Vec<PathBuf> {
        for o in self.open.values_mut().filter(|o| o.has_to_start()) {
            if o.todo.is_empty() {
                (o.is_complete, o.is_stale) = (true, true);
                continue;
            }
            self.last_run += 1;
            let number = self.last_run;
            let jobs = o.workspace.jobs(&o.todo.iter().cloned().collect::<Vec<_>>());
            let cancel = CancelFlag::new();
            o.run = Some(Run { number, files: o.todo.clone(), again: BTreeSet::new(), cancel: cancel.clone() });
            let (backend, events) = (o.backend.clone(), self.events.clone());
            // Nobody listens once the server has stopped.
            std::thread::spawn(move || {
                let send = |entry| drop(events.send(Event::Indexed { run: number, entry: Box::new(entry) }));
                backend.index(jobs, &mut |p| send(p.entry), &cancel);
                drop(events.send(Event::Done { run: number }));
            });
        }
        let stale = self.open.iter_mut().filter(|(_, o)| o.is_stale);
        stale
            .map(|(root, o)| {
                o.link();
                root.clone()
            })
            .collect()
    }

    /// Takes in what a thread has found. Gives the file if it is one which
    /// `is_open`: it has to be analyzed again, as it was read from disk.
    pub fn take(&mut self, event: Event, is_open: impl Fn(&Path, &str) -> bool) -> Option<String> {
        let (Event::Indexed { run: number, .. } | Event::Done { run: number }) = event;
        let has_run = |o: &Opened| o.run.as_ref().is_some_and(|r| r.number == number);
        // Otherwise it was given up.
        let (root, o) = self.open.iter_mut().find(|(_, o)| has_run(o))?;
        match event {
            Event::Indexed { entry, .. } => {
                let file = entry.row.file.clone();
                if is_open(root, &file) {
                    return Some(file);
                }
                if o.programs.contains(&file) {
                    o.workspace.add(*entry);
                }
            }
            Event::Done { .. } => {
                if let Some(run) = o.run.take() {
                    o.todo.retain(|f| !run.files.contains(f) || run.again.contains(f));
                }
                o.is_stale = o.is_complete;
            }
        }
        None
    }

    /// Takes in that files were changed, added or removed on disk. Gives those
    /// which `is_open` and have to be analyzed again, and the projects with other
    /// settings, of which each open file has to be.
    pub fn refresh(&mut self, changed: &[String], is_open: impl Fn(&Path, &str) -> bool) -> (Vec<String>, Vec<PathBuf>) {
        let (mut out, mut others) = (Vec::new(), Vec::new());
        for (root, o) in std::mem::take(&mut self.open) {
            let project = o.workspace.project();
            let (folder, copybooks) = (project.root(), project.copybook_folders());
            let concerns = |f: &Path| f.starts_with(folder) || copybooks.iter().any(|c| f.parent() == Some(c));
            if !changed.iter().any(|f| concerns(Path::new(f))) {
                self.open.insert(root, o);
                continue;
            }
            let had = o.programs.clone();
            let (mut o, files, has_other_settings) = o.refresh(&root, changed);
            if has_other_settings {
                others.push(root.clone());
            }
            for f in files {
                let is_program = o.programs.contains(&f);
                if is_open(&root, &f) {
                    // If it was saved, that is what is in the editor.
                    if !(changed.contains(&f) && had.contains(&f) && is_program) {
                        out.push(f);
                    }
                } else if is_program {
                    o.from_disk(f);
                }
            }
            self.open.insert(root, o);
        }
        (out, others)
    }

    /// Whether there are programs of a project which have not been read yet.
    pub fn is_reading(&self, root: &Option<PathBuf>) -> bool {
        self.get(root).is_some_and(|o| o.run.is_some() || o.has_to_start())
    }

    /// Closes the projects whose `cobaltite.toml` is gone, or whose folder is no
    /// longer open.
    pub fn close_unused(&mut self) {
        let Projects { folders, open, .. } = self;
        open.retain(|root, _| root.join(FILE_NAME).is_file() || folders.iter().any(|f| same(f, root)));
    }

    /// The files with programs of that name which others can call, and where
    /// these are on disk.
    pub fn programs(&self, root: &Option<PathBuf>, name: &str) -> Vec<(String, Vec<Location>)> {
        let Some(o) = self.get(root) else { return Vec::new() };
        let mut out = Vec::new();
        for entry in o.workspace.index() {
            let mut named = entry.programs.iter().filter(|p| p.name == name && !p.is_nested).peekable();
            if named.peek().is_some() {
                let settings = o.workspace.project().settings_for(Path::new(&entry.row.file));
                let mut on_disk = OnDisk::new(&settings);
                let found = named.filter_map(|p| on_disk.location_of(&p.place)).collect();
                out.push((entry.row.file.clone(), found));
            }
        }
        out
    }

    /// Each `cobaltite.toml` with a mistake in it.
    pub fn errors(&self) -> BTreeMap<PathBuf, ConfigError> {
        let error = |(root, o): (&PathBuf, &Opened)| Some((root.join(FILE_NAME), o.error.clone()?));
        self.open.iter().filter_map(error).collect()
    }
}
