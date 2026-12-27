//! Commands for the open project: opening, indexing, its `cobaltite.toml`, and
//! telling the frontend when its files change.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cobaltite_api::{
    ApiError, Backend, CancelFlag, DetectedDialect, FileIndex, GrammarText, IndexProgress, ParseId, ParseRequest, ParseResult,
    ParserSettings, Semantics,
};
use cobaltite_project::{root_of, update, Config, ConfigError, ProjectInfo, Workspace, FILE_NAME};
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::{blocking, AppState, CmdResult};

/// The open project, if any.
#[derive(Default, Clone)]
pub struct Open(Arc<Mutex<Option<Opened>>>);

pub struct Opened {
    pub workspace: Workspace,
    /// Stops the indexing of this project.
    cancel: CancelFlag,
    /// Dropping it stops the watching.
    _watcher: Option<RecommendedWatcher>,
}

impl Open {
    pub fn with<R>(&self, f: impl FnOnce(&mut Opened) -> R) -> CmdResult<R> {
        self.0.lock().unwrap().as_mut().map(f).ok_or_else(|| ApiError::new("No project is open."))
    }

    fn settings(&self, path: &str) -> ParserSettings {
        self.with(|o| o.workspace.project().settings_for(Path::new(path))).unwrap_or_default()
    }
}

/// A project, and what is wrong with its `cobaltite.toml`.
#[derive(Serialize)]
pub struct OpenedProject {
    info: ProjectInfo,
    error: Option<ConfigProblem>,
}

#[derive(Serialize)]
pub struct ConfigProblem {
    message: String,
    line: Option<u32>,
}

impl From<ConfigError> for ConfigProblem {
    fn from(e: ConfigError) -> Self {
        ConfigProblem { message: e.message, line: e.line }
    }
}

fn api_error(e: ConfigError) -> ApiError {
    ApiError::new(e.to_string())
}

/// Tells the frontend about changes below the project, in bunches.
fn watch(app: AppHandle, workspace: &Workspace) -> Option<RecommendedWatcher> {
    let root = workspace.project().root().to_path_buf();
    let (tx, rx) = channel::<PathBuf>();
    let mut watcher = notify::recommended_watcher(move |e: notify::Result<notify::Event>| {
        if let Ok(e) = e {
            if !matches!(e.kind, EventKind::Access(_)) {
                e.paths.into_iter().for_each(|p| drop(tx.send(p)));
            }
        }
    })
    .ok()?;
    watcher.watch(&root, RecursiveMode::Recursive).ok()?;
    for folder in workspace.project().copybook_folders() {
        if !folder.starts_with(&root) {
            let _ = watcher.watch(&folder, RecursiveMode::NonRecursive);
        }
    }
    std::thread::spawn(move || {
        // Ends when the watcher, which has the other end, is dropped.
        while let Ok(first) = rx.recv() {
            let mut paths = vec![first];
            loop {
                match rx.recv_timeout(Duration::from_millis(300)) {
                    Ok(p) => paths.push(p),
                    Err(RecvTimeoutError::Timeout) => break,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
            paths.sort();
            paths.dedup();
            let hidden = |p: &PathBuf| {
                let below = p.strip_prefix(&root).unwrap_or(p);
                below.components().any(|c| c.as_os_str().to_string_lossy().starts_with('.'))
            };
            let paths: Vec<String> =
                paths.iter().filter(|p| !hidden(p)).map(|p| p.to_string_lossy().into_owned()).collect();
            if !paths.is_empty() {
                let _ = app.emit("files-changed", paths);
            }
        }
    });
    Some(watcher)
}

/// The folder to open for a file: that of its project, or else the one it is in.
#[tauri::command]
pub fn folder_of(path: String) -> String {
    let path = Path::new(&path);
    root_of(path).or(path.parent()).unwrap_or(path).to_string_lossy().into_owned()
}

/// Opens a folder as a project, in place of the one which is open.
#[tauri::command]
pub async fn open_project(app: AppHandle, state: State<'_, AppState>, root: String) -> CmdResult<OpenedProject> {
    let (open, backend) = (state.open.clone(), state.backend.clone());
    blocking(move || {
        let root = PathBuf::from(&root);
        if !root.is_dir() {
            return Err(ApiError::new(format!("{}: not a folder", root.display())));
        }
        let (workspace, error) = match Workspace::open(&root) {
            Ok(w) => (w, None),
            Err(e) => (Workspace::open_with_defaults(&root).map_err(api_error)?, Some(e.into())),
        };
        let info = workspace.info();
        let classes = workspace.class_sources();
        let opened = Opened { _watcher: watch(app, &workspace), workspace, cancel: CancelFlag::new() };
        let mut open = open.0.lock().unwrap();
        if let Some(old) = open.replace(opened) {
            old.cancel.cancel();
        }
        backend.set_class_sources(Some(classes));
        Ok(OpenedProject { info, error })
    })
    .await
}

#[tauri::command]
pub fn close_project(state: State<'_, AppState>) {
    if let Some(old) = state.open.0.lock().unwrap().take() {
        old.cancel.cancel();
        state.backend.set_class_sources(None);
    }
}

/// Checks the calls between the programs, of which some have changed. Emits a
/// `calls-checked` event with the messages for each file which has any.
fn check_calls(app: &AppHandle, open: &Open, backend: &dyn Backend, cancel: &CancelFlag) {
    let Ok(files) = open.with(|o| o.workspace.indexed()) else { return };
    let found = backend.link(&files);
    // Another project may have been opened in the meantime.
    if !cancel.is_cancelled() {
        let _ = open.with(|o| o.workspace.set_between(&found));
        let _ = app.emit("calls-checked", found);
    }
}

/// Indexes files, or all programs. Emits an `index-progress` event per file.
/// Resolves with whether it got to the end.
#[tauri::command]
pub async fn index_project(app: AppHandle, state: State<'_, AppState>, files: Option<Vec<String>>) -> CmdResult<bool> {
    let (open, backend) = (state.open.clone(), state.backend.clone());
    blocking(move || {
        let (jobs, cancel) = open.with(|o| {
            let files = files.unwrap_or_else(|| o.workspace.programs());
            (o.workspace.jobs(&files), o.cancel.clone())
        })?;
        let mut add = |p: IndexProgress| {
            if !cancel.is_cancelled() {
                let _ = open.with(|o| o.workspace.add(p.entry.clone()));
                let _ = app.emit("index-progress", p);
            }
        };
        backend.index(jobs, &mut add, &cancel);
        check_calls(&app, &open, &*backend, &cancel);
        Ok(!cancel.is_cancelled())
    })
    .await
}

#[derive(Serialize)]
pub struct Refreshed {
    info: ProjectInfo,
    /// Programs which have to be indexed (again).
    stale: Vec<String>,
    /// What was being indexed has been given up.
    restart: bool,
    error: Option<ConfigProblem>,
}

/// Takes in changes to the files of the project.
#[tauri::command]
pub async fn refresh_project(app: AppHandle, state: State<'_, AppState>, changed: Vec<String>) -> CmdResult<Refreshed> {
    let (open, backend) = (state.open.clone(), state.backend.clone());
    blocking(move || {
        let refreshed = open.with(|o| match o.workspace.refresh(&changed) {
            Ok(r) => {
                if r.restart {
                    o.cancel.cancel();
                    o.cancel = CancelFlag::new();
                }
                // Before what is stale is read again, which the page asks for next.
                backend.set_class_sources(Some(o.workspace.class_sources()));
                Refreshed { info: o.workspace.info(), stale: r.stale, restart: r.restart, error: None }
            }
            Err(e) => Refreshed { info: o.workspace.info(), stale: Vec::new(), restart: false, error: Some(e.into()) },
        })?;
        // Programs may be gone, without another one to index.
        let cancel = open.with(|o| o.cancel.clone())?;
        check_calls(&app, &open, &*backend, &cancel);
        Ok(refreshed)
    })
    .await
}

/// What the index has so far.
#[tauri::command]
pub async fn project_index(state: State<'_, AppState>) -> CmdResult<Vec<FileIndex>> {
    state.open.with(|o| o.workspace.index().cloned().collect())
}

#[derive(Serialize)]
pub struct Checked {
    config: Option<Config>,
    error: Option<ConfigProblem>,
}

/// Reads the text of a `cobaltite.toml`.
#[tauri::command]
pub fn check_config(text: String) -> Checked {
    let project = Config::parse(&text).and_then(|c| cobaltite_project::Project::new(Path::new("."), c));
    match project {
        Ok(p) => Checked { config: Some(p.config().clone()), error: None },
        Err(e) => Checked { config: None, error: Some(e.into()) },
    }
}

/// The text of a `cobaltite.toml` with other settings.
#[tauri::command]
pub fn update_config(text: String, config: Config) -> CmdResult<String> {
    update(&text, &config).map_err(api_error)
}

/// Writes the `cobaltite.toml` of the project.
#[tauri::command]
pub async fn save_config(state: State<'_, AppState>, text: String) -> CmdResult<()> {
    Config::parse(&text).map_err(api_error)?;
    let file = state.open.with(|o| o.workspace.project().root().join(FILE_NAME))?;
    std::fs::write(file, text).map_err(ApiError::from)
}

/// Parses a file with the settings the project has for it.
#[tauri::command]
pub async fn parse_file(state: State<'_, AppState>, path: String) -> CmdResult<ParseResult> {
    let (backend, settings) = (state.backend.clone(), state.open.settings(&path));
    blocking(move || backend.parse(&ParseRequest { path, settings })).await
}

/// For which compiler a file was written, by what is in it, with the dialect the
/// project has for it.
#[tauri::command]
pub async fn detect_dialect(state: State<'_, AppState>, path: String) -> CmdResult<DetectedDialect> {
    let (backend, settings) = (state.backend.clone(), state.open.settings(&path));
    blocking(move || backend.detect_dialect(&path, &settings)).await
}

#[tauri::command]
pub async fn semantics(state: State<'_, AppState>, parse_id: ParseId, path: String) -> CmdResult<Semantics> {
    let (backend, settings) = (state.backend.clone(), state.open.settings(&path));
    let executed = state.open.with(|o| o.workspace.executed(&path)).unwrap_or_default();
    blocking(move || backend.semantics_with(parse_id, &settings, &executed)).await
}

#[tauri::command]
pub async fn grammar(state: State<'_, AppState>) -> CmdResult<GrammarText> {
    let (backend, settings) = (state.backend.clone(), state.open.settings(""));
    blocking(move || backend.grammar(&settings)).await
}
