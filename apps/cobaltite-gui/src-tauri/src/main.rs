// Prevents an additional console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Cobaltite desktop GUI: thin Tauri command layer over a `cobaltite_api::Backend`.
//!
//! The backend is `cobaltite_backend::CobaltiteBackend` (the real parser). Set the
//! environment variable `COBALTITE_MOCK=1` to use the heuristic `MockBackend`
//! instead. Any other `Backend` implementation can be plugged in in `main`;
//! nothing else here needs to change.

mod project;
mod run;

use std::sync::{Arc, Mutex};

use cobaltite_api::{ApiError, Backend, BackendInfo, MockBackend, ParseId, QueryResult};
use cobaltite_backend::CobaltiteBackend;
use tauri::{AppHandle, Emitter, Manager, State};

struct AppState {
    backend: Arc<dyn Backend>,
    open: project::Open,
    running: run::Running,
    /// The file or folder it was started with, until that is opened.
    started_with: Mutex<Option<String>>,
}

type CmdResult<T> = Result<T, ApiError>;

/// Runs blocking backend work off the main thread.
async fn blocking<T: Send + 'static>(f: impl FnOnce() -> CmdResult<T> + Send + 'static) -> CmdResult<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| ApiError::new(e.to_string()))?
}

#[tauri::command]
fn backend_info(state: State<'_, AppState>) -> BackendInfo {
    state.backend.info()
}

#[tauri::command]
async fn query_xpath(state: State<'_, AppState>, parse_id: ParseId, xpath: String) -> CmdResult<QueryResult> {
    let backend = state.backend.clone();
    blocking(move || backend.query_xpath(parse_id, &xpath)).await
}

#[tauri::command]
fn release_parse(state: State<'_, AppState>, parse_id: ParseId) {
    state.backend.release(parse_id);
}

/// The file or folder which is to be opened at the start, or as it was started
/// again. Only the first call gets it, as the page can be loaded again.
#[tauri::command]
fn started_with(state: State<'_, AppState>) -> Option<String> {
    state.started_with.lock().unwrap().take()
}

/// The first argument, as a full path.
fn argument() -> Option<String> {
    let path = std::env::args_os().nth(1)?;
    // It only fails for an empty one.
    Some(std::path::absolute(path).ok()?.to_string_lossy().into_owned())
}

/// The same for another process, which was started in `folder`.
fn argument_of(arguments: &[String], folder: &str) -> Option<String> {
    let path = arguments.get(1).filter(|p| !p.is_empty())?;
    let path = std::path::absolute(std::path::Path::new(folder).join(path)).ok()?;
    Some(path.to_string_lossy().into_owned())
}

/// It was started while it is running already: that process only leaves its
/// arguments here.
fn started_again(app: &AppHandle, arguments: Vec<String>, folder: String) {
    if let Some(window) = app.get_webview_window("main") {
        // It is no harm if the system does not allow it.
        _ = window.unminimize();
        _ = window.set_focus();
    }
    if let Some(path) = argument_of(&arguments, &folder) {
        *app.state::<AppState>().started_with.lock().unwrap() = Some(path);
        // If the page is not there yet, it asks for it when it is.
        app.emit("started-again", ()).expect("has nothing which cannot be written");
    }
}

/// Whether a path dropped onto the window is a folder.
#[tauri::command]
fn is_folder(path: String) -> bool {
    std::path::Path::new(&path).is_dir()
}

/// Writes a text file chosen by the user through a save dialog
/// (CSV export of the overview, XML export of a syntax tree).
#[tauri::command]
async fn write_text_file(path: String, contents: String) -> CmdResult<()> {
    blocking(move || std::fs::write(&path, contents).map_err(ApiError::from)).await
}

fn main() {
    let backend: Arc<dyn Backend> = if std::env::var_os("COBALTITE_MOCK").is_some_and(|v| !v.is_empty() && v != "0") {
        Arc::new(MockBackend::new())
    } else {
        Arc::new(CobaltiteBackend::new().with_index_of(cobaltite_backend::Platforms::One))
    };

    tauri::Builder::default()
        // The first one, so that nothing else is started for nothing.
        .plugin(tauri_plugin_single_instance::init(started_again))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .manage(AppState { backend, open: project::Open::default(), running: run::Running::default(), started_with: Mutex::new(argument()) })
        .invoke_handler(tauri::generate_handler![
            backend_info,
            query_xpath,
            release_parse,
            started_with,
            is_folder,
            write_text_file,
            project::folder_of,
            project::open_project,
            project::close_project,
            project::index_project,
            project::refresh_project,
            project::project_index,
            project::check_config,
            project::update_config,
            project::save_config,
            project::parse_file,
            project::detect_dialect,
            project::semantics,
            project::grammar,
            run::run_program,
            run::translate_program,
            run::find_sql,
            run::has_java,
            run::terminal_input,
            run::terminal_resize,
            run::terminal_seen,
            run::stop_program,
        ])
        .run(tauri::generate_context!())
        .expect("error while running the Cobaltite GUI");
}

#[cfg(test)]
mod tests {
    use super::argument_of;

    #[test]
    fn arguments_of_another_process() {
        let folder = std::env::temp_dir();
        let of = |path: &str| argument_of(&["cobaltite-gui".into(), path.into()], folder.to_str().unwrap());
        assert_eq!(of("A.cbl"), Some(folder.join("A.cbl").to_string_lossy().into_owned()));
        let full = folder.join("other").join("B.cbl").to_string_lossy().into_owned();
        assert_eq!(of(&full), Some(full));
        assert_eq!((of(""), argument_of(&["cobaltite-gui".into()], "")), (None, None));
    }
}
