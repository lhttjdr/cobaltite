//! Runs a program of the project in the terminal at the bottom of the window.
//!
//! The command line tool executes it, as a process of its own: only so can a
//! program be stopped whatever it does, and it has a real terminal to talk to.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use cobaltite_api::ApiError;
use cobaltite_terminal::{Command, End, Event, Size, Terminal};
use serde::Serialize;
use tauri::ipc::{Channel, InvokeResponseBody};
use tauri::State;

use crate::{blocking, AppState, CmdResult};

/// The program which was started last. There is one terminal.
#[derive(Default, Clone)]
pub struct Running(Arc<Mutex<Last>>);

#[derive(Default)]
struct Last {
    id: u32,
    terminal: Option<Arc<Terminal>>,
}

impl Running {
    /// `None` if another one has taken its place.
    fn get(&self, id: u32) -> Option<Arc<Terminal>> {
        let last = self.0.lock().unwrap();
        last.terminal.clone().filter(|_| last.id == id)
    }
}

#[derive(Serialize)]
pub struct Started {
    id: u32,
    folder: String,
    called: Vec<String>,
}

#[derive(Serialize)]
struct Ended {
    code: Option<u32>,
    reason: Option<String>,
}

/// The command line tool, which is next to this application.
fn tool() -> CmdResult<PathBuf> {
    let name = format!("cobaltite{}", std::env::consts::EXE_SUFFIX);
    let file = std::env::current_exe()?.with_file_name(name);
    match file.is_file() {
        true => Ok(file),
        false => Err(ApiError::new(format!("{} is missing. It executes the programs.", file.display()))),
    }
}

/// As the tool is to show it: below the project, if it is in there.
fn shown<'a>(root: &Path, file: &'a str) -> &'a Path {
    let file = Path::new(file);
    file.strip_prefix(root).unwrap_or(file)
}

/// Runs a file with those it calls, in the folder of the project. The channel
/// gets the output as bytes, and at the end how it ended.
#[tauri::command]
pub async fn run_program(
    state: State<'_, AppState>,
    path: String,
    columns: u16,
    rows: u16,
    events: Channel<InvokeResponseBody>,
) -> CmdResult<Started> {
    let (running, open) = (state.running.clone(), state.open.clone());
    blocking(move || {
        let tool = tool()?;
        let (root, called) = open.with(|o| (o.workspace.project().root().to_path_buf(), o.workspace.called_from(&path)))?;
        let mut arguments = vec!["run".into(), "--project".into(), ".".into()];
        arguments.extend([&path].into_iter().chain(&called).map(|f| shown(&root, f).into()));
        let command = Command { program: tool, arguments, folder: root.clone() };
        let on_event = move |e: Event| {
            let body = match e {
                Event::Output(bytes) => InvokeResponseBody::Raw(bytes),
                Event::Ended(end) => {
                    let (code, reason) = match end {
                        End::Code(c) => (Some(c), None),
                        End::Stopped => (None, None),
                        End::Broken(why) => (None, Some(why)),
                    };
                    InvokeResponseBody::Json(serde_json::to_string(&Ended { code, reason }).expect("is plain"))
                }
            };
            // The page may be gone.
            let _ = events.send(body);
        };
        let mut last = running.0.lock().unwrap();
        // The one before is stopped.
        last.terminal = None;
        last.id += 1;
        last.terminal = Some(Arc::new(Terminal::start(command, Size { columns, rows }, on_event)?));
        Ok(Started { id: last.id, folder: root.to_string_lossy().into_owned(), called })
    })
    .await
}

#[tauri::command]
pub fn terminal_input(state: State<'_, AppState>, id: u32, text: String) -> CmdResult<()> {
    state.running.get(id).map_or(Ok(()), |t| t.write(text.as_bytes())).map_err(ApiError::from)
}

#[tauri::command]
pub fn terminal_resize(state: State<'_, AppState>, id: u32, columns: u16, rows: u16) -> CmdResult<()> {
    state.running.get(id).map_or(Ok(()), |t| t.resize(Size { columns, rows })).map_err(ApiError::from)
}

/// The page has shown so many bytes, so there can be more.
#[tauri::command]
pub fn terminal_seen(state: State<'_, AppState>, id: u32, bytes: usize) {
    if let Some(t) = state.running.get(id) {
        t.seen(bytes);
    }
}

/// Stops whatever runs.
#[tauri::command]
pub fn stop_program(state: State<'_, AppState>) {
    let running = state.running.0.lock().unwrap().terminal.clone();
    if let Some(t) = running {
        t.stop();
    }
}
