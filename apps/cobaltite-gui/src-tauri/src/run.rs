//! Runs a program of the project in the terminal at the bottom of the window,
//! translates it to Java there, or finds the SQL which it puts together.
//!
//! The command line tool does all of this, as a process of its own: only so can
//! a program be stopped whatever it does, and it has a real terminal to talk to.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use cobaltite_api::{ApiError, ExecutedSql};
use cobaltite_terminal::{Command, End, Event, Size, Terminal};
use serde::{Deserialize, Serialize};
use tauri::ipc::{Channel, InvokeResponseBody};
use tauri::State;

use crate::project::Open;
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
    /// Where programs are called of which only the run tells the name.
    unknown: Vec<String>,
}

/// What a program is to be run with, as chosen for it.
#[derive(Default, Deserialize)]
pub struct RunOptions {
    /// The description of what it gets, see docs/using/input/README.md.
    input: Option<String>,
    /// What it is called with. Not together with a description, which has them.
    arguments: Vec<String>,
    /// Files with programs it calls, for what the index does not know.
    also: Vec<String>,
    /// What UPSI-0 and those after it are at first, as 0s and 1s, for `--switches`; empty for
    /// none. Not together with a description, which has them.
    #[serde(default)]
    switches: String,
    /// The message control system, for `--mcs`: an address, or a file of queues.
    #[serde(default)]
    mcs: Option<String>,
    /// For `--debugging`. Not together with a description, which has it.
    #[serde(default)]
    debugging: bool,
}

#[derive(Serialize)]
struct Ended {
    code: Option<u32>,
    reason: Option<String>,
    /// How many statements were found, if that was what it was for.
    found: Option<usize>,
}

/// The command line tool, which is next to this application.
fn tool() -> CmdResult<PathBuf> {
    let name = format!("cobaltite{}", std::env::consts::EXE_SUFFIX);
    let file = std::env::current_exe()?.with_file_name(name);
    match file.is_file() {
        true => Ok(file),
        false => Err(ApiError::new(format!("{} is missing. It executes and translates the programs.", file.display()))),
    }
}

/// As the tool is to show it: below the project, if it is in there.
fn shown<'a>(root: &Path, file: &'a str) -> &'a Path {
    let file = Path::new(file);
    match file.strip_prefix(root) {
        Ok(below) if below.as_os_str().is_empty() => Path::new("."),
        Ok(below) => below,
        Err(_) => file,
    }
}

/// What the tool is to do with the files.
enum Task {
    Run(RunOptions),
    /// Into this folder.
    Translate(String),
    /// With these descriptions, one after the other.
    FindSql(Vec<String>),
}

/// The arguments of the tool. What was found goes to `result`.
fn arguments(task: &Task, root: &Path, files: &[String], result: &Path) -> Vec<OsString> {
    let name = match task {
        Task::Run(_) => "run",
        Task::Translate(_) => "java",
        Task::FindSql(_) => "sql",
    };
    let mut out: Vec<OsString> = vec![name.into(), "--project".into(), ".".into()];
    let inputs: Vec<&String> = match task {
        Task::Run(options) => options.input.iter().collect(),
        Task::Translate(_) => Vec::new(),
        Task::FindSql(inputs) => inputs.iter().collect(),
    };
    for input in inputs {
        out.extend(["--input".into(), shown(root, input).into()]);
    }
    match task {
        Task::Run(options) => {
            if !options.switches.is_empty() {
                out.extend(["--switches".into(), options.switches.as_str().into()]);
            }
            if let Some(mcs) = &options.mcs {
                // An address stays as it is.
                out.extend(["--mcs".into(), shown(root, mcs).into()]);
            }
            if options.debugging {
                out.push("--debugging".into());
            }
        }
        Task::Translate(folder) => out.extend(["-o".into(), shown(root, folder).into()]),
        Task::FindSql(_) => out.extend(["-o".into(), result.into()]),
    }
    out.extend(files.iter().map(|f| shown(root, f).into()));
    if let Task::Run(RunOptions { arguments, .. }) = task {
        if !arguments.is_empty() {
            out.push("--".into());
            out.extend(arguments.iter().map(OsString::from));
        }
    }
    out
}

/// Takes in what was found. `None` if the tool did not get that far.
fn take_found(open: &Open, root: &Path, files: &[String], changes: usize, result: &Path) -> CmdResult<Option<usize>> {
    let text = match std::fs::read_to_string(result) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    std::fs::remove_file(result)?;
    let found: Vec<ExecutedSql> = serde_json::from_str(&text).map_err(|e| ApiError::new(e.to_string()))?;
    let count = found.len();
    open.with(|o| {
        let w = &mut o.workspace;
        if w.project().root() != root || w.changes() != changes {
            return Err(ApiError::new("The sources have changed in the meantime."));
        }
        w.set_executed(files, found);
        Ok(Some(count))
    })?
}

/// Runs a file with those it calls, in the folder of the project. The channel
/// gets the output as bytes, and at the end how it ended.
#[tauri::command]
pub async fn run_program(
    state: State<'_, AppState>,
    path: String,
    options: RunOptions,
    size: (u16, u16),
    events: Channel<InvokeResponseBody>,
) -> CmdResult<Started> {
    let also = options.also.clone();
    start(state, path, also, Task::Run(options), size, events).await
}

/// Translates a file with those it calls to Java, into a folder.
#[tauri::command]
pub async fn translate_program(
    state: State<'_, AppState>,
    path: String,
    also: Vec<String>,
    folder: String,
    size: (u16, u16),
    events: Channel<InvokeResponseBody>,
) -> CmdResult<Started> {
    start(state, path, also, Task::Translate(folder), size, events).await
}

/// Executes a file once with each description, to find the SQL which it puts
/// together. [`crate::project::semantics`] has it after that.
#[tauri::command]
pub async fn find_sql(
    state: State<'_, AppState>,
    path: String,
    also: Vec<String>,
    inputs: Vec<String>,
    size: (u16, u16),
    events: Channel<InvokeResponseBody>,
) -> CmdResult<Started> {
    start(state, path, also, Task::FindSql(inputs), size, events).await
}

/// Whether there are Java sources in a folder, which a translation could replace.
#[tauri::command]
pub async fn has_java(folder: String) -> CmdResult<bool> {
    blocking(move || {
        let files = std::fs::read_dir(&folder)?.collect::<Result<Vec<_>, _>>()?;
        Ok(files.iter().any(|f| f.path().extension().is_some_and(|e| e.eq_ignore_ascii_case("java"))))
    })
    .await
}

async fn start(
    state: State<'_, AppState>,
    path: String,
    also: Vec<String>,
    task: Task,
    (columns, rows): (u16, u16),
    events: Channel<InvokeResponseBody>,
) -> CmdResult<Started> {
    let (running, open) = (state.running.clone(), state.open.clone());
    blocking(move || {
        let tool = tool()?;
        let (root, files, unknown, changes) = open.with(|o| {
            let w = &o.workspace;
            let files: Vec<String> = [path.clone()].into_iter().chain(w.called_from(&path, &also)).collect();
            let unknown = w.unknown_calls(&files);
            (w.project().root().to_path_buf(), files, unknown, w.changes())
        })?;
        let mut last = running.0.lock().unwrap();
        // The one before is stopped.
        last.terminal = None;
        last.id += 1;
        let result = std::env::temp_dir().join(format!("cobaltite-sql-{}-{}.json", std::process::id(), last.id));
        let command = Command { program: tool, arguments: arguments(&task, &root, &files, &result), folder: root.clone() };
        let called = files[1..].to_vec();
        let unknown = unknown.into_iter().map(|(file, c)| {
            let line = c.place.line.map(|l| format!(":{l}")).unwrap_or_default();
            format!("{}{line}: {}", shown(&root, c.place.resource.as_ref().unwrap_or(&file)).display(), c.text)
        });
        let unknown = unknown.collect();
        let folder = root.to_string_lossy().into_owned();
        let on_event = move |e: Event| {
            let body = match e {
                Event::Output(bytes) => InvokeResponseBody::Raw(bytes),
                Event::Ended(end) => {
                    let (code, mut reason) = match end {
                        End::Code(c) => (Some(c), None),
                        End::Stopped => (None, None),
                        End::Broken(why) => (None, Some(why)),
                    };
                    let found = match (&task, code) {
                        (Task::FindSql(_), Some(_)) => take_found(&open, &root, &files, changes, &result),
                        _ => Ok(None),
                    };
                    let found = found.unwrap_or_else(|e| {
                        reason = Some(e.message);
                        None
                    });
                    InvokeResponseBody::Json(serde_json::to_string(&Ended { code, reason, found }).expect("is plain"))
                }
            };
            // The page may be gone.
            let _ = events.send(body);
        };
        last.terminal = Some(Arc::new(Terminal::start(command, Size { columns, rows }, on_event)?));
        Ok(Started { id: last.id, folder, called, unknown })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_of_the_tool() {
        let root = std::env::temp_dir().join("project");
        let path = |name: &str| root.join(name).to_string_lossy().into_owned();
        let files = [path("A.cbl"), path("B.cbl")];
        let result = Path::new("found.json");
        let of = |task: Task| {
            let all = arguments(&task, &root, &files, result);
            all.iter().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>().join(" ")
        };
        assert_eq!(of(Task::Run(RunOptions::default())), "run --project . A.cbl B.cbl");
        let options = RunOptions { arguments: vec!["x y".into(), "--input".into()], ..Default::default() };
        assert_eq!(of(Task::Run(options)), "run --project . A.cbl B.cbl -- x y --input");
        let options = RunOptions { input: Some(path("in.toml")), ..Default::default() };
        assert_eq!(of(Task::Run(options)), "run --project . --input in.toml A.cbl B.cbl");
        let options = RunOptions { switches: "101".into(), mcs: Some(path("queues.toml")), debugging: true, ..Default::default() };
        assert_eq!(of(Task::Run(options)), "run --project . --switches 101 --mcs queues.toml --debugging A.cbl B.cbl");
        let options = RunOptions { mcs: Some("127.0.0.1:7585".into()), ..Default::default() };
        assert_eq!(of(Task::Run(options)), "run --project . --mcs 127.0.0.1:7585 A.cbl B.cbl");
        assert_eq!(of(Task::Translate(path("java"))), "java --project . -o java A.cbl B.cbl");
        let inputs = vec![path("1.toml"), path("2.toml")];
        assert_eq!(of(Task::FindSql(inputs)), "sql --project . --input 1.toml --input 2.toml -o found.json A.cbl B.cbl");
        // Into the folder of the project itself.
        assert_eq!(of(Task::Translate(root.to_string_lossy().into_owned())), "java --project . -o . A.cbl B.cbl");
    }
}
