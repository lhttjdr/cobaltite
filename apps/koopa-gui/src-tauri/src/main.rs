// Prevents an additional console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Koopa desktop GUI: thin Tauri command layer over a `koopa_api::Backend`.
//!
//! The backend is `koopa_backend::KoopaBackend` (the real parser). Set the
//! environment variable `KOOPA_MOCK=1` to use the heuristic `MockBackend`
//! instead. Any other `Backend` implementation can be plugged in in `main`;
//! nothing else here needs to change.

use std::sync::Arc;

use koopa_api::{
    ApiError, Backend, BackendInfo, BatchProgress, BatchRequest, BatchSummary, CancelFlag, Dialect, GrammarText, MockBackend,
    ParseId, ParseRequest, ParseResult, ParserSettings, QueryResult, Semantics,
};
use koopa_backend::KoopaBackend;
use tauri::{Emitter, State};

struct AppState {
    backend: Arc<dyn Backend>,
    batch_cancel: CancelFlag,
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
fn default_settings() -> ParserSettings {
    ParserSettings::default()
}

#[tauri::command]
async fn parse_file(state: State<'_, AppState>, path: String, settings: ParserSettings) -> CmdResult<ParseResult> {
    let backend = state.backend.clone();
    blocking(move || backend.parse(&ParseRequest { path, settings })).await
}

#[tauri::command]
async fn query_xpath(state: State<'_, AppState>, parse_id: ParseId, xpath: String) -> CmdResult<QueryResult> {
    let backend = state.backend.clone();
    blocking(move || backend.query_xpath(parse_id, &xpath)).await
}

#[tauri::command]
async fn semantics(state: State<'_, AppState>, parse_id: ParseId, dialect: Dialect) -> CmdResult<Semantics> {
    let backend = state.backend.clone();
    blocking(move || backend.semantics(parse_id, dialect)).await
}

#[tauri::command]
fn release_parse(state: State<'_, AppState>, parse_id: ParseId) {
    state.backend.release(parse_id);
}

/// Batch-parses a folder. Emits a `batch-progress` event (`BatchProgress`)
/// per file and resolves with the summary when done or cancelled.
#[tauri::command]
async fn batch_parse(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    path: String,
    settings: ParserSettings,
) -> CmdResult<BatchSummary> {
    let backend = state.backend.clone();
    let cancel = state.batch_cancel.clone();
    cancel.reset();
    blocking(move || {
        let mut on_progress = |p: BatchProgress| {
            let _ = app.emit("batch-progress", p);
        };
        backend.batch_parse(&BatchRequest { path, settings }, &mut on_progress, &cancel)
    })
    .await
}

#[tauri::command]
fn cancel_batch(state: State<'_, AppState>) {
    state.batch_cancel.cancel();
}

#[tauri::command]
async fn grammar(state: State<'_, AppState>, settings: ParserSettings) -> CmdResult<GrammarText> {
    let backend = state.backend.clone();
    blocking(move || backend.grammar(&settings)).await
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
    let backend: Arc<dyn Backend> = if std::env::var_os("KOOPA_MOCK").is_some_and(|v| !v.is_empty() && v != "0") {
        Arc::new(MockBackend::new())
    } else {
        Arc::new(KoopaBackend::new())
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .manage(AppState { backend, batch_cancel: CancelFlag::new() })
        .invoke_handler(tauri::generate_handler![
            backend_info,
            default_settings,
            parse_file,
            query_xpath,
            semantics,
            is_folder,
            release_parse,
            batch_parse,
            cancel_batch,
            grammar,
            write_text_file,
        ])
        .run(tauri::generate_context!())
        .expect("error while running the Koopa GUI");
}
