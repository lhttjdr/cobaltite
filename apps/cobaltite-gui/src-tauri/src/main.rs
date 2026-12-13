// Prevents an additional console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Cobaltite desktop GUI: thin Tauri command layer over a `cobaltite_api::Backend`.
//!
//! The backend is `cobaltite_backend::CobaltiteBackend` (the real parser). Set the
//! environment variable `COBALTITE_MOCK=1` to use the heuristic `MockBackend`
//! instead. Any other `Backend` implementation can be plugged in in `main`;
//! nothing else here needs to change.

mod project;

use std::sync::Arc;

use cobaltite_api::{ApiError, Backend, BackendInfo, MockBackend, ParseId, QueryResult};
use cobaltite_backend::CobaltiteBackend;
use tauri::State;

struct AppState {
    backend: Arc<dyn Backend>,
    open: project::Open,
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
        Arc::new(CobaltiteBackend::new())
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .manage(AppState { backend, open: project::Open::default() })
        .invoke_handler(tauri::generate_handler![
            backend_info,
            query_xpath,
            release_parse,
            is_folder,
            write_text_file,
            project::open_project,
            project::close_project,
            project::index_project,
            project::refresh_project,
            project::project_index,
            project::check_config,
            project::update_config,
            project::save_config,
            project::parse_file,
            project::semantics,
            project::grammar,
        ])
        .run(tauri::generate_context!())
        .expect("error while running the Cobaltite GUI");
}
