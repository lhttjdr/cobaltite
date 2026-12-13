//! A language server for COBOL: diagnostics, the outline, and go to
//! definition. All analysis is that of `cobaltite-backend`, with the settings
//! of `cobaltite.toml` as in the desktop application.
//!
//! Files are analyzed as they are in the editor, once no message has come for
//! a moment, or earlier if the editor asks about them. Copybooks are read from
//! disk, so changes to these show in programs when they are saved.

mod analysis;
mod projects;
mod text;

use std::collections::BTreeMap;
use std::error::Error;
use std::path::PathBuf;
use std::time::Duration;

use cobaltite_api::Severity;
use cobaltite_backend::CobaltiteBackend;
use cobaltite_core::sources::canonical_name;
use cobaltite_project::{ConfigError, FILE_NAME};
use crossbeam_channel::RecvTimeoutError;
use lsp_server::{Connection, ErrorCode, Message, Notification, Request, Response};
use lsp_types::notification::{self as note, Notification as _};
use lsp_types::request::{self, Request as _};
use lsp_types::{
    Diagnostic, DidChangeTextDocumentParams, DidChangeWatchedFilesParams, DidChangeWatchedFilesRegistrationOptions,
    DidChangeWorkspaceFoldersParams, DidCloseTextDocumentParams, DidOpenTextDocumentParams, DidSaveTextDocumentParams,
    DocumentSymbolParams, DocumentSymbolResponse, FileSystemWatcher, GlobPattern, GotoDefinitionParams, GotoDefinitionResponse,
    InitializeParams, InitializeResult, OneOf, Position, PublishDiagnosticsParams, Range, Registration, RegistrationParams,
    ServerCapabilities, ServerInfo, TextDocumentSyncCapability, TextDocumentSyncKind, TextDocumentSyncOptions, Url,
    WorkspaceFolder, WorkspaceFoldersServerCapabilities, WorkspaceServerCapabilities,
};
use serde_json::{from_value, to_value, Value};

use analysis::{diagnostic, Analysis};
use projects::Projects;

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

/// How long nothing has to come from the editor before files are analyzed.
const PAUSE: Duration = Duration::from_millis(250);

struct Document {
    text: String,
    version: i32,
    /// `None` if it has to be done (again).
    analysis: Option<Analysis>,
}

struct Server {
    connection: Connection,
    backend: CobaltiteBackend,
    projects: Projects,
    documents: BTreeMap<Url, Document>,
    /// The mistakes in `cobaltite.toml` files which the editor shows.
    config_errors: BTreeMap<PathBuf, ConfigError>,
}

/// Serves an editor until it asks to stop.
pub fn run(connection: Connection) -> Result<()> {
    let (id, params) = connection.initialize_start()?;
    let params: InitializeParams = from_value(params)?;
    let server_info = ServerInfo { name: "cobaltite-lsp".into(), version: Some(env!("CARGO_PKG_VERSION").into()) };
    let result = InitializeResult { capabilities: capabilities(), server_info: Some(server_info) };
    connection.initialize_finish(id, to_value(result)?)?;

    #[allow(deprecated)] // Older editors send nothing else.
    let root = params.root_uri;
    let folders = match params.workspace_folders {
        Some(all) => all.into_iter().map(|f| f.uri).collect(),
        None => Vec::from_iter(root),
    };
    let mut server = Server {
        connection,
        backend: CobaltiteBackend::new(),
        projects: Projects::new(folders.iter().filter_map(|u| u.to_file_path().ok()).collect()),
        documents: BTreeMap::new(),
        config_errors: BTreeMap::new(),
    };
    let watched = params.capabilities.workspace.and_then(|w| w.did_change_watched_files);
    if watched.and_then(|w| w.dynamic_registration) == Some(true) {
        server.watch()?;
    }
    server.serve()
}

fn capabilities() -> ServerCapabilities {
    ServerCapabilities {
        text_document_sync: Some(TextDocumentSyncCapability::Options(TextDocumentSyncOptions {
            open_close: Some(true),
            change: Some(TextDocumentSyncKind::FULL),
            save: Some(true.into()),
            ..Default::default()
        })),
        document_symbol_provider: Some(OneOf::Left(true)),
        definition_provider: Some(OneOf::Left(true)),
        workspace: Some(WorkspaceServerCapabilities {
            workspace_folders: Some(WorkspaceFoldersServerCapabilities {
                supported: Some(true),
                change_notifications: Some(OneOf::Left(true)),
            }),
            file_operations: None,
        }),
        ..Default::default()
    }
}

/// The path of a document. One which was never saved only has a name.
fn path_of(uri: &Url) -> PathBuf {
    uri.to_file_path().unwrap_or_else(|()| PathBuf::from(uri.path()))
}

impl Server {
    fn serve(&mut self) -> Result<()> {
        loop {
            let waiting = self.documents.values().any(|d| d.analysis.is_none());
            let message = if waiting {
                self.connection.receiver.recv_timeout(PAUSE)
            } else {
                self.connection.receiver.recv().map_err(|_| RecvTimeoutError::Disconnected)
            };
            match message {
                Ok(Message::Request(r)) => {
                    if self.connection.handle_shutdown(&r)? {
                        return Ok(());
                    }
                    let response = self.answer(r);
                    self.connection.sender.send(response.into())?;
                }
                Ok(Message::Notification(n)) => {
                    let method = n.method.clone();
                    if let Err(e) = self.take(n) {
                        eprintln!("cobaltite-lsp: {method}: {e}");
                    }
                }
                // Only to the request to watch files; without that, files
                // which are saved in the editor are still noticed.
                Ok(Message::Response(_)) => {}
                Err(RecvTimeoutError::Timeout) => self.catch_up()?,
                Err(RecvTimeoutError::Disconnected) => return Ok(()),
            }
        }
    }

    /// Analyzes what has changed, as long as the editor has nothing new.
    fn catch_up(&mut self) -> Result<()> {
        let waiting = self.documents.iter().filter(|(_, d)| d.analysis.is_none());
        for uri in waiting.map(|(uri, _)| uri.clone()).collect::<Vec<_>>() {
            if !self.connection.receiver.is_empty() {
                break;
            }
            self.analysis(&uri)?;
        }
        Ok(())
    }

    /// The analysis of an open document as it is now.
    fn analysis(&mut self, uri: &Url) -> Result<Option<&Analysis>> {
        let Some(document) = self.documents.get_mut(uri) else { return Ok(None) };
        if document.analysis.is_none() {
            let path = path_of(uri);
            let settings = self.projects.settings(&path);
            let new = Analysis::new(&self.backend, canonical_name(&path).to_string(), document.text.clone(), settings);
            let (diagnostics, version) = (new.diagnostics.clone(), document.version);
            document.analysis = Some(new);
            self.publish(uri.clone(), diagnostics, Some(version))?;
            self.publish_config_errors()?;
        }
        Ok(self.documents.get(uri).and_then(|d| d.analysis.as_ref()))
    }

    fn publish(&self, uri: Url, diagnostics: Vec<Diagnostic>, version: Option<i32>) -> Result<()> {
        let params = PublishDiagnosticsParams { uri, diagnostics, version };
        Ok(self.connection.sender.send(Notification::new(note::PublishDiagnostics::METHOD.into(), params).into())?)
    }

    fn publish_config_errors(&mut self) -> Result<()> {
        let now = self.projects.errors();
        let before = std::mem::replace(&mut self.config_errors, now.clone());
        let changed = now.iter().filter(|(file, e)| before.get(*file) != Some(e)).map(|(file, e)| (file, Some(e)));
        let gone = before.keys().filter(|f| !now.contains_key(*f)).map(|file| (file, None));
        for (file, error) in changed.chain(gone) {
            let show = |e: &ConfigError| {
                let line = e.line.unwrap_or(1).saturating_sub(1);
                let range = Range::new(Position::new(line, 0), Position::new(line + 1, 0));
                diagnostic(range, Severity::Error, e.message.clone())
            };
            if let Ok(uri) = Url::from_file_path(file) {
                self.publish(uri, error.map(show).into_iter().collect(), None)?;
            }
        }
        Ok(())
    }

    /// Asks the editor to tell about files which are changed outside of it.
    fn watch(&self) -> Result<()> {
        let any_case = |e: &str| e.chars().map(|c| format!("[{c}{}]", c.to_ascii_uppercase())).collect::<String>();
        let extensions = ["cpy", "copy", "cbl", "cob", "cobol", "pco"].map(any_case).join(",");
        let watchers = [format!("**/{FILE_NAME}"), format!("**/*.{{{extensions}}}")]
            .map(|glob| FileSystemWatcher { glob_pattern: GlobPattern::String(glob), kind: None });
        let registration = Registration {
            id: "files".into(),
            method: note::DidChangeWatchedFiles::METHOD.into(),
            register_options: Some(to_value(DidChangeWatchedFilesRegistrationOptions { watchers: watchers.into() })?),
        };
        let params = RegistrationParams { registrations: vec![registration] };
        let request = Request::new("watch".to_string().into(), request::RegisterCapability::METHOD.into(), params);
        Ok(self.connection.sender.send(request.into())?)
    }

    fn answer(&mut self, request: Request) -> Response {
        let Request { id, method, params } = request;
        let result = match method.as_str() {
            request::DocumentSymbolRequest::METHOD => self.symbols(params),
            request::GotoDefinition::METHOD => self.definition(params),
            _ => return Response::new_err(id, ErrorCode::MethodNotFound as i32, format!("{method} is not supported")),
        };
        match result {
            Ok(value) => Response::new_ok(id, value),
            Err(e) => {
                let code = if e.is::<serde_json::Error>() { ErrorCode::InvalidParams } else { ErrorCode::InternalError };
                Response::new_err(id, code as i32, e.to_string())
            }
        }
    }

    fn symbols(&mut self, params: Value) -> Result<Value> {
        let params: DocumentSymbolParams = from_value(params)?;
        let Some(a) = self.analysis(&params.text_document.uri)? else { return Ok(Value::Null) };
        Ok(to_value(DocumentSymbolResponse::Nested(a.symbols.clone()))?)
    }

    fn definition(&mut self, params: Value) -> Result<Value> {
        let at = from_value::<GotoDefinitionParams>(params)?.text_document_position_params;
        let uri = at.text_document.uri;
        let Some(a) = self.analysis(&uri)? else { return Ok(Value::Null) };
        Ok(to_value(GotoDefinitionResponse::Array(a.definitions(&uri, at.position)))?)
    }

    fn take(&mut self, n: Notification) -> Result<()> {
        match n.method.as_str() {
            note::DidOpenTextDocument::METHOD => {
                let d = from_value::<DidOpenTextDocumentParams>(n.params)?.text_document;
                self.documents.insert(d.uri, Document { text: d.text, version: d.version, analysis: None });
            }
            note::DidChangeTextDocument::METHOD => {
                let p: DidChangeTextDocumentParams = from_value(n.params)?;
                // Each change is the whole text.
                let change = p.content_changes.into_iter().next_back();
                if let (Some(d), Some(change)) = (self.documents.get_mut(&p.text_document.uri), change) {
                    *d = Document { text: change.text, version: p.text_document.version, analysis: None };
                }
            }
            note::DidCloseTextDocument::METHOD => {
                let uri = from_value::<DidCloseTextDocumentParams>(n.params)?.text_document.uri;
                self.documents.remove(&uri);
                self.publish(uri, Vec::new(), None)?;
            }
            note::DidSaveTextDocument::METHOD => {
                let p: DidSaveTextDocumentParams = from_value(n.params)?;
                self.files_changed(&[p.text_document.uri])?;
            }
            note::DidChangeWatchedFiles::METHOD => {
                let p: DidChangeWatchedFilesParams = from_value(n.params)?;
                self.files_changed(&p.changes.into_iter().map(|c| c.uri).collect::<Vec<_>>())?;
            }
            note::DidChangeWorkspaceFolders::METHOD => {
                let event = from_value::<DidChangeWorkspaceFoldersParams>(n.params)?.event;
                let paths = |all: Vec<WorkspaceFolder>| -> Vec<PathBuf> {
                    all.into_iter().filter_map(|f| f.uri.to_file_path().ok()).collect()
                };
                let removed = paths(event.removed);
                self.projects.folders.retain(|f| !removed.contains(f));
                self.projects.folders.extend(paths(event.added));
                self.reload()?;
            }
            _ => {}
        }
        Ok(())
    }

    fn reload(&mut self) -> Result<()> {
        self.projects.reload();
        self.documents.values_mut().for_each(|d| d.analysis = None);
        self.publish_config_errors()
    }

    /// Files on disk were changed, added or removed.
    fn files_changed(&mut self, files: &[Url]) -> Result<()> {
        let paths: Vec<PathBuf> = files.iter().filter_map(|u| u.to_file_path().ok()).collect();
        if paths.iter().any(|p| p.file_name().is_some_and(|n| n == FILE_NAME)) {
            return self.reload();
        }
        let names: Vec<_> = paths.iter().map(|p| canonical_name(p)).collect();
        for d in self.documents.values_mut() {
            if d.analysis.as_ref().is_some_and(|a| names.iter().any(|n| a.depends_on(n))) {
                d.analysis = None;
            }
        }
        Ok(())
    }
}
