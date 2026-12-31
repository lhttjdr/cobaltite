//! A language server for COBOL: diagnostics, the outline, go to definition,
//! also from a CALL to the program, hover and completion. All analysis is that of `cobaltite-backend`, with the settings
//! of `cobaltite.toml` as in the desktop application.
//!
//! Files are analyzed as they are in the editor, once no message has come for
//! a moment, or earlier if the editor asks about them. After a change, only the
//! sentences and records around it are parsed again, see
//! [`cobaltite_core::parse::Parse::keeping`]. Copybooks are read from disk, so
//! changes to these show in programs when they are saved. The other programs of
//! a project are read in the background, see [`projects`].

mod analysis;
mod encoding;
mod projects;
mod text;
mod words;

use std::collections::BTreeMap;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use cobaltite_api::Severity;
use cobaltite_core::sources::canonical_name;
use cobaltite_project::{ConfigError, FILE_NAME};
use crossbeam_channel::{select, unbounded, Receiver};
use lsp_server::{Connection, ErrorCode, Message, Notification, Request, RequestId, Response};
use lsp_types::notification::{self as note, Notification as _};
use lsp_types::request::{self, Request as _};
use lsp_types::{
    CancelParams, CompletionList, CompletionOptions, CompletionParams, CompletionResponse, Diagnostic,
    DidChangeTextDocumentParams, DidChangeWatchedFilesParams, DidChangeWatchedFilesRegistrationOptions,
    DidChangeWorkspaceFoldersParams, DidCloseTextDocumentParams, DidOpenTextDocumentParams, DidSaveTextDocumentParams,
    DocumentSymbolParams, DocumentSymbolResponse, FileSystemWatcher, GlobPattern, GotoDefinitionParams, GotoDefinitionResponse,
    HoverParams, HoverProviderCapability, InitializeParams, InitializeResult, Location, NumberOrString, OneOf, Position,
    PublishDiagnosticsParams, Range, Registration, RegistrationParams,
    ServerCapabilities, ServerInfo, TextDocumentSyncCapability, TextDocumentSyncKind, TextDocumentSyncOptions, Url,
    WorkspaceFolder, WorkspaceFoldersServerCapabilities, WorkspaceServerCapabilities,
};
use serde_json::{from_value, to_value, Value};

use analysis::{diagnostic, Analysis};
use projects::{Event, Projects};

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

/// How long nothing has to come from the editor before files are analyzed, at
/// most. The server cannot stop an analysis once begun, so one begun before the
/// editor sends the next change delays that change by up to what the analysis
/// takes. Waiting as long as the last analysis of the document took bounds that
/// loss by the wait (the break-even rule of ski rental); see [`pause_for`].
const PAUSE: Duration = Duration::from_millis(250);

/// The least wait, so that changes which the editor sends together (one edit
/// in several places, an undo) are analyzed once.
const LEAST_PAUSE: Duration = Duration::from_millis(50);

/// How long to wait after a change before a document is analyzed again: as
/// long as its last analysis took, between [`LEAST_PAUSE`] and [`PAUSE`];
/// [`PAUSE`] if it was not analyzed yet.
fn pause_for(cost: Option<Duration>) -> Duration {
    cost.map_or(PAUSE, |c| c.clamp(LEAST_PAUSE, PAUSE))
}

struct Document {
    /// What the parser calls the file.
    file: String,
    text: String,
    version: i32,
    /// The project it was analyzed in.
    root: Option<PathBuf>,
    /// `None` if it has to be done (again).
    analysis: Option<Analysis>,
    /// The calls between the programs were checked since the analysis.
    is_outdated: bool,
    /// How long its last analysis took.
    cost: Option<Duration>,
}

struct Server {
    connection: Connection,
    projects: Projects,
    events: Receiver<Event>,
    documents: BTreeMap<Url, Document>,
    /// For definitions which can only be found once the project has been read.
    waiting: Vec<Request>,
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
    let (sender, events) = unbounded();
    let mut server = Server {
        connection,
        projects: Projects::new(folders.iter().filter_map(|u| u.to_file_path().ok()).collect(), sender),
        events,
        documents: BTreeMap::new(),
        waiting: Vec::new(),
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
        hover_provider: Some(HoverProviderCapability::Simple(true)),
        completion_provider: Some(CompletionOptions::default()),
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

/// Whether the index has a file as it is in the editor.
fn is_open(documents: &BTreeMap<Url, Document>) -> impl Fn(&Path, &str) -> bool + '_ {
    |root, file| documents.values().any(|d| d.file == file && d.root.as_deref() == Some(root))
}

impl Server {
    fn serve(&mut self) -> Result<()> {
        let (messages, events) = (self.connection.receiver.clone(), self.events.clone());
        let mut last = Instant::now();
        loop {
            let pause = if self.is_waiting() { self.pause().saturating_sub(last.elapsed()) } else { Duration::MAX };
            // Events may come all the time, so these do not count.
            if pause.is_zero() && messages.is_empty() {
                self.catch_up()?;
                self.answer_waiting()?;
                continue;
            }
            let message = select! {
                recv(messages) -> m => m,
                recv(events) -> e => {
                    self.indexed(e?);
                    self.answer_waiting()?;
                    continue;
                }
                default(pause) => continue,
            };
            last = Instant::now();
            match message {
                Ok(Message::Request(r)) => {
                    if self.connection.handle_shutdown(&r)? {
                        return Ok(());
                    }
                    if let Some(response) = self.answer(r) {
                        self.connection.sender.send(response.into())?;
                    }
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
                Err(_) => return Ok(()),
            }
        }
    }

    fn is_waiting(&self) -> bool {
        self.documents.values().any(|d| d.analysis.is_none() || d.is_outdated) || self.projects.is_waiting()
    }

    /// How long nothing has to come from the editor before the server catches
    /// up: the longest wait of the documents to analyze; [`PAUSE`] if there are
    /// none and only the projects or the calls between programs are behind.
    fn pause(&self) -> Duration {
        let documents = self.documents.values().filter(|d| d.analysis.is_none());
        documents.map(|d| pause_for(d.cost)).max().unwrap_or(PAUSE)
    }

    /// Analyzes what has changed, as long as the editor has nothing new.
    fn catch_up(&mut self) -> Result<()> {
        let waiting = self.documents.iter().filter(|(_, d)| d.analysis.is_none());
        for uri in waiting.map(|(uri, _)| uri.clone()).collect::<Vec<_>>() {
            if !self.connection.receiver.is_empty() {
                return Ok(());
            }
            self.analysis(&uri)?;
        }
        for root in self.projects.catch_up() {
            self.outdate(&Some(root));
        }
        let outdated = self.documents.iter().filter(|(_, d)| d.is_outdated);
        for uri in outdated.map(|(uri, _)| uri.clone()).collect::<Vec<_>>() {
            if !self.connection.receiver.is_empty() {
                return Ok(());
            }
            self.check_again(&uri)?;
        }
        Ok(())
    }

    fn outdate(&mut self, root: &Option<PathBuf>) {
        let of_project = self.documents.values_mut().filter(|d| d.root == *root && d.analysis.is_some());
        of_project.for_each(|d| d.is_outdated = true);
    }

    /// Takes in what the calls between the programs say about a document.
    fn check_again(&mut self, uri: &Url) -> Result<()> {
        let Some(document) = self.documents.get_mut(uri) else { return Ok(()) };
        document.is_outdated = false;
        let Some(analysis) = &mut document.analysis else { return Ok(()) };
        if analysis.check(self.projects.between(&document.root, &document.file)) {
            let (diagnostics, version) = (analysis.diagnostics.clone(), document.version);
            self.publish(uri.clone(), diagnostics, Some(version))?;
        }
        Ok(())
    }

    /// The analysis of an open document as it is now.
    fn analysis(&mut self, uri: &Url) -> Result<Option<&Analysis>> {
        let Some(document) = self.documents.get_mut(uri) else { return Ok(None) };
        if document.analysis.is_none() {
            let start = Instant::now();
            let (path, file) = (path_of(uri), document.file.clone());
            let root = self.projects.root(&path);
            if root != document.root {
                let before = std::mem::replace(&mut document.root, root.clone());
                self.projects.close(&before, &file);
            }
            let settings = self.projects.settings(&root, &path, &document.text);
            let backend = self.projects.backend(&root, &file);
            let mut new = Analysis::new(backend, file.clone(), document.text.clone(), settings);
            if let Some(message) = self.projects.environment_disagrees(&root, &path) {
                new.disagreeing_environment(message);
            }
            let (between, are_all_checked) = self.projects.add(&root, &file, new.entry().cloned());
            new.check(&between);
            document.cost = Some(start.elapsed());
            let (diagnostics, version) = (new.diagnostics.clone(), document.version);
            document.analysis = Some(new);
            if are_all_checked {
                self.outdate(&root);
            }
            if let Some(document) = self.documents.get_mut(uri) {
                document.is_outdated = false;
            }
            self.publish(uri.clone(), diagnostics, Some(version))?;
            self.publish_config_errors()?;
        }
        Ok(self.documents.get(uri).and_then(|d| d.analysis.as_ref()))
    }

    /// Takes in what was read of a project.
    fn indexed(&mut self, event: Event) {
        let documents = &self.documents;
        if let Some(file) = self.projects.take(event, is_open(documents)) {
            self.analyze_again(&[file]);
        }
    }

    fn analyze_again(&mut self, files: &[String]) {
        self.documents.values_mut().filter(|d| files.contains(&d.file)).for_each(|d| d.analysis = None);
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
        // Those of Pro*COBOL are configuration files, which the settings are found from (Workspace::refresh).
        let configuration = format!("**/*.{}", any_case("cfg"));
        let watchers = [format!("**/{FILE_NAME}"), format!("**/*.{{{extensions}}}"), configuration]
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

    /// Tries again those which had to wait.
    fn answer_waiting(&mut self) -> Result<()> {
        for request in std::mem::take(&mut self.waiting) {
            if let Some(response) = self.answer(request) {
                self.connection.sender.send(response.into())?;
            }
        }
        Ok(())
    }

    /// `None` if the answer has to wait.
    fn answer(&mut self, request: Request) -> Option<Response> {
        let Request { id, method, params } = request;
        let result = match method.as_str() {
            request::DocumentSymbolRequest::METHOD => self.symbols(params),
            request::HoverRequest::METHOD => self.hover(params),
            request::Completion::METHOD => self.completion(params),
            request::GotoDefinition::METHOD => match self.definition(params.clone()).transpose() {
                Some(result) => result,
                None => {
                    self.waiting.push(Request { id, method, params });
                    return None;
                }
            },
            _ => return Some(Response::new_err(id, ErrorCode::MethodNotFound as i32, format!("{method} is not supported"))),
        };
        Some(match result {
            Ok(value) => Response::new_ok(id, value),
            Err(e) => {
                let code = if e.is::<serde_json::Error>() { ErrorCode::InvalidParams } else { ErrorCode::InternalError };
                Response::new_err(id, code as i32, e.to_string())
            }
        })
    }

    fn symbols(&mut self, params: Value) -> Result<Value> {
        let params: DocumentSymbolParams = from_value(params)?;
        let Some(a) = self.analysis(&params.text_document.uri)? else { return Ok(Value::Null) };
        Ok(to_value(DocumentSymbolResponse::Nested(a.symbols.clone()))?)
    }

    fn hover(&mut self, params: Value) -> Result<Value> {
        let at = from_value::<HoverParams>(params)?.text_document_position_params;
        let Some(a) = self.analysis(&at.text_document.uri)? else { return Ok(Value::Null) };
        Ok(to_value(a.hover(at.position))?)
    }

    /// All there is, which the editor narrows down to what is typed.
    fn completion(&mut self, params: Value) -> Result<Value> {
        let at = from_value::<CompletionParams>(params)?.text_document_position;
        let Some(a) = self.analysis(&at.text_document.uri)? else { return Ok(Value::Null) };
        let items = a.completions(at.position);
        Ok(to_value(CompletionResponse::List(CompletionList { is_incomplete: false, items }))?)
    }

    /// `None` if the program which is called may be in a file which was not read yet.
    fn definition(&mut self, params: Value) -> Result<Option<Value>> {
        let at = from_value::<GotoDefinitionParams>(params)?.text_document_position_params;
        let uri = at.text_document.uri;
        let Some(a) = self.analysis(&uri)? else { return Ok(Some(Value::Null)) };
        let mut found = a.definitions(&uri, at.position);
        if let (true, Some((name, around))) = (found.is_empty(), a.called_at(at.position)) {
            found = a.programs(&uri, name, around);
            // A contained program is in this file only.
            if found.is_empty() && around.is_none() {
                let name = name.to_string();
                found = self.programs(&uri, &name)?;
                let root = self.documents.get(&uri).and_then(|d| d.root.clone());
                if found.is_empty() && self.projects.is_reading(&root) {
                    return Ok(None);
                }
            }
        }
        Ok(Some(to_value(GotoDefinitionResponse::Array(found))?))
    }

    /// Where the programs are which a document calls by a name, in other files
    /// of its project.
    fn programs(&mut self, uri: &Url, name: &str) -> Result<Vec<Location>> {
        // Any of those which were just opened or changed may have it.
        for uri in self.documents.keys().cloned().collect::<Vec<_>>() {
            self.analysis(&uri)?;
        }
        let root = self.documents.get(uri).and_then(|d| d.root.clone());
        let mut out = Vec::new();
        for (file, on_disk) in self.projects.programs(&root, name) {
            let open = self.documents.iter().find(|(_, d)| d.file == file && d.root == root);
            match open.and_then(|(uri, d)| Some((uri, d.analysis.as_ref()?))) {
                Some((uri, a)) => out.extend(a.programs(uri, name, None)),
                None => out.extend(on_disk),
            }
        }
        Ok(out)
    }

    fn take(&mut self, n: Notification) -> Result<()> {
        match n.method.as_str() {
            note::DidOpenTextDocument::METHOD => {
                let d = from_value::<DidOpenTextDocumentParams>(n.params)?.text_document;
                let file = canonical_name(&path_of(&d.uri)).to_string();
                let (text, version) = (d.text, d.version);
                let new = Document { file, text, version, root: None, analysis: None, is_outdated: false, cost: None };
                self.documents.insert(d.uri, new);
            }
            note::DidChangeTextDocument::METHOD => {
                let p: DidChangeTextDocumentParams = from_value(n.params)?;
                // Each change is the whole text.
                let change = p.content_changes.into_iter().next_back();
                if let (Some(d), Some(change)) = (self.documents.get_mut(&p.text_document.uri), change) {
                    (d.text, d.version, d.analysis) = (change.text, p.text_document.version, None);
                }
            }
            note::DidCloseTextDocument::METHOD => {
                let uri = from_value::<DidCloseTextDocumentParams>(n.params)?.text_document.uri;
                if let Some(d) = self.documents.remove(&uri) {
                    self.projects.close(&d.root, &d.file);
                }
                self.publish(uri, Vec::new(), None)?;
            }
            note::DidSaveTextDocument::METHOD => {
                let p: DidSaveTextDocumentParams = from_value(n.params)?;
                self.files_changed(&[p.text_document.uri])?;
            }
            note::Cancel::METHOD => {
                let id = match from_value::<CancelParams>(n.params)?.id {
                    NumberOrString::Number(n) => RequestId::from(n),
                    NumberOrString::String(s) => RequestId::from(s),
                };
                if let Some(i) = self.waiting.iter().position(|r| r.id == id) {
                    let id = self.waiting.remove(i).id;
                    let response = Response::new_err(id, ErrorCode::RequestCanceled as i32, "canceled".into());
                    self.connection.sender.send(response.into())?;
                }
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

    /// The settings may be others now.
    fn reload(&mut self) -> Result<()> {
        self.projects.close_unused();
        self.documents.values_mut().for_each(|d| d.analysis = None);
        self.publish_config_errors()
    }

    /// Files on disk were changed, added or removed.
    fn files_changed(&mut self, files: &[Url]) -> Result<()> {
        let paths: Vec<PathBuf> = files.iter().filter_map(|u| u.to_file_path().ok()).collect();
        let names: Vec<String> = paths.iter().map(|p| canonical_name(p).to_string()).collect();
        let (again, others) = self.projects.refresh(&names, is_open(&self.documents));
        self.analyze_again(&again);
        // Also one which was saved together with a configuration file, and one which is no program of the project.
        let has_others = |d: &&mut Document| d.root.as_ref().is_some_and(|r| others.contains(r));
        self.documents.values_mut().filter(has_others).for_each(|d| d.analysis = None);
        if paths.iter().any(|p| p.file_name().is_some_and(|n| n == FILE_NAME)) {
            return self.reload();
        }
        for d in self.documents.values_mut() {
            if d.analysis.as_ref().is_some_and(|a| names.iter().any(|n| a.depends_on(n))) {
                d.analysis = None;
            }
        }
        self.publish_config_errors()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T0160: the wait after a change is as long as the last analysis of the
    /// document took, between 50 and 250 ms (docs/execution/performance.md, "Language
    /// server: the wait before an analysis").
    #[test]
    fn wait_after_a_change_follows_the_last_analysis() {
        let ms = Duration::from_millis;
        assert_eq!(pause_for(None), ms(250), "not analyzed yet: the longest wait");
        assert_eq!(pause_for(Some(ms(0))), ms(50));
        assert_eq!(pause_for(Some(ms(20))), ms(50), "changes sent together are analyzed once");
        assert_eq!(pause_for(Some(ms(50))), ms(50));
        assert_eq!(pause_for(Some(ms(180))), ms(180), "as long as a wasted analysis would cost");
        assert_eq!(pause_for(Some(ms(250))), ms(250));
        assert_eq!(pause_for(Some(ms(3000))), ms(250), "never longer than before");
    }
}
