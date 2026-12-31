//! The real [`Backend`] for the desktop application.
//!
//! [`CobaltiteBackend`] parses COBOL with the Koopa grammars (built-in, or loaded
//! from a folder of `.kg` files, see [`ParserSettings::grammar_dir`]), maps
//! tokens, syntax trees, outlines, messages and metrics onto the
//! `cobaltite_api` model, and answers XPath queries with `cobaltite-xpath`
//! (standard XPath 1.0, or Java/Jaxen compatible when
//! [`ParserSettings::java_xpath`] is set).
//!
//! The grammars and trees use `Rc`, so they cannot cross threads. Parses
//! which are kept for queries therefore live on a worker thread, which the
//! backend talks to through a channel. Batch parses run on a second worker
//! thread, so a batch does not hold up the files open in the GUI. Projects are
//! indexed on several more.
//!
//! The parsing itself sits behind [`parser::Parser`]: the plain grammar
//! parser, or `cobaltite_parser::CobolParser` when preprocessing is on.

mod class_sources;
pub mod convert;
pub mod grammars;
mod index;
pub mod parser;
mod semantics;
pub mod session;

use std::collections::{HashMap, HashSet, VecDeque};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

pub use cobaltite_parser::Platforms;
use cobaltite_api::{
    ApiError, Backend, BackendInfo, BatchRow, CallEntry, CancelFlag, ClassSources, CopyEntry, DetectedDialect, ExecutedSql, FileIndex, FileStatus, GrammarText, IndexJob,
    IndexProgress, Message, Metrics, ParseId, ParseRequest, ParseResult, ParserSettings, Place,
    ProgramEntry, QueryHit, QueryResult, ReadInputs, Semantics, Severity, SkippedEntry, TableEntry, PREPROCESSING_PROBLEMS,
};
use cobaltite_parser::KeptParse;
use cobaltite_rules::unspecified::take_reached;
use cobaltite_rules::Rules;
use cobaltite_semantics::calls::{link_all, summarize, Finding, Settled, Unit};
use cobaltite_semantics::Model;

use crate::class_sources::ClassTrees;
use crate::convert::Retained;
pub use crate::semantics::Names;
use crate::semantics::Outside;
use crate::session::Session;

type Job = Box<dyn FnOnce(&mut Worker) + Send>;

/// What all workers have in common.
#[derive(Clone, Default)]
struct Shared {
    /// Those of [`Backend::set_class_sources`].
    class_sources: Arc<Mutex<Option<Arc<dyn ClassSources>>>>,
    /// See [`CobaltiteBackend::with_index_of`].
    index_platforms: Platforms,
}

/// State of the worker thread.
#[derive(Default)]
struct Worker {
    session: Session,
    next_id: ParseId,
    parses: HashMap<ParseId, Retained>,
    /// Of files which are being changed, what makes the next parse faster.
    kept: HashMap<String, KeptParse>,
    /// Those which were made for [`CobaltiteBackend::index_parsed`], by the rules
    /// which apply to them.
    models: HashMap<ParseId, (Arc<Rules>, Model)>,
    shared: Shared,
    /// Read when a file first needs them.
    classes: Option<ClassTrees>,
}

impl Worker {
    /// Gives the classes of a file which was just parsed the data which they get by WITH DATA, before a model is made of it.
    fn inherit(&mut self, parsed: &mut session::Parsed, settings: &ParserSettings) -> Result<(), ApiError> {
        if !parsed.retained.tree.as_ref().is_some_and(cobaltite_semantics::inherited::needs_earlier) {
            return Ok(());
        }
        let sources = self.shared.class_sources.lock().unwrap().clone();
        ClassTrees::inherit(&mut self.classes, sources, &mut self.session, parsed);
        // The other files were read with settings of their own.
        session::set_thread(settings)
    }

    /// The model of a parse. It takes as long to make as a small change takes to
    /// parse, so it is kept as long as the parse is.
    fn model(&mut self, id: ParseId, settings: &ParserSettings) -> Result<(&Retained, &Model), ApiError> {
        let retained = self.parses.get(&id).ok_or_else(|| unknown(id))?;
        let rules = session::rules(settings)?;
        if !self.models.get(&id).is_some_and(|(r, _)| *r == rules) {
            let model = semantics::model(retained, rules.clone());
            self.models.insert(id, (rules, model));
        }
        Ok((retained, &self.models[&id].1))
    }
}

fn unknown(id: ParseId) -> ApiError {
    ApiError::new(format!("Unknown parse id {id}."))
}

/// Stack size of the worker threads: parsing COBOL recurses deeply.
const STACK_SIZE: usize = 64 * 1024 * 1024;

/// A thread running [`Job`]s on its own [`Worker`].
struct WorkerThread {
    jobs: Mutex<Sender<Job>>,
}

fn panic_text(e: Box<dyn std::any::Any + Send>) -> String {
    e.downcast_ref::<&str>()
        .map(|s| s.to_string())
        .or_else(|| e.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown error".into())
}

impl WorkerThread {
    fn spawn(name: &str, shared: &Shared) -> WorkerThread {
        Self::spawn_with(name, None, shared)
    }

    fn spawn_with(name: &str, session: Option<Session>, shared: &Shared) -> WorkerThread {
        let (tx, rx) = channel::<Job>();
        let shared = shared.clone();
        std::thread::Builder::new()
            .name(name.into())
            .stack_size(STACK_SIZE)
            .spawn(move || {
                let mut worker = Worker { session: session.unwrap_or_default(), shared, ..Default::default() };
                while let Ok(job) = rx.recv() {
                    job(&mut worker);
                }
            })
            .expect("cannot start a parser thread");
        WorkerThread { jobs: Mutex::new(tx) }
    }

    fn send(&self, job: Job) -> Result<(), ApiError> {
        self.jobs.lock().unwrap().send(job).map_err(|_| ApiError::new("The parser thread has stopped."))
    }

    /// Runs `f` on the thread and waits for its result. Panics in `f`
    /// become errors (the thread survives them).
    fn call<R: Send + 'static>(
        &self,
        f: impl FnOnce(&mut Worker) -> Result<R, ApiError> + Send + 'static,
    ) -> Result<R, ApiError> {
        let (tx, rx) = channel();
        self.send(Box::new(move |w| {
            let r = catch_unwind(AssertUnwindSafe(|| f(w)))
                .unwrap_or_else(|e| Err(ApiError::new(format!("Internal parser error: {}", panic_text(e)))));
            let _ = tx.send(r);
        }))?;
        rx.recv().map_err(|_| ApiError::new("The parser thread has stopped."))?
    }
}

/// See the crate documentation.
pub struct CobaltiteBackend {
    /// Parses files opened in the GUI and keeps them for queries.
    main: WorkerThread,
    /// Batch parses (not kept), so that a batch does not hold up the files
    /// open in the GUI.
    batch: WorkerThread,
    /// These index projects; started when first needed.
    indexers: OnceLock<Vec<WorkerThread>>,
    /// For the files indexed so far: what other programs need to know of those
    /// in it. Empty for what could not be parsed.
    units: Arc<Mutex<HashMap<String, Vec<Unit<Place>>>>>,
    /// What came of the last [`Backend::link`].
    linked: Arc<Mutex<Linked>>,
    shared: Shared,
}

#[derive(Default)]
struct Linked {
    files: HashSet<String>,
    programs: Arc<Settled>,
}

impl Default for CobaltiteBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl CobaltiteBackend {
    pub fn new() -> Self {
        let shared = Shared::default();
        CobaltiteBackend {
            main: WorkerThread::spawn("cobaltite-parser", &shared),
            batch: WorkerThread::spawn("cobaltite-batch", &shared),
            indexers: OnceLock::new(),
            units: Arc::default(),
            linked: Arc::default(),
            shared,
        }
    }

    /// Which text the files of [`Backend::index`] are read as, all branches unless set: before the first index. One platform is for the editor and the
    /// desktop application, which show the findings of the index ([`FileIndex::names`]), the refusal for the platform among them.
    pub fn with_index_of(mut self, platforms: Platforms) -> Self {
        self.shared.index_platforms = platforms;
        self
    }

    /// A backend whose worker threads share the grammars of the set, built for the settings, with
    /// other backends; a file whose settings need other grammars builds them as usual.
    pub fn with_grammars(grammars: Arc<grammars::GrammarSet>, settings: &ParserSettings) -> Result<Self, ApiError> {
        let main = Session::with_grammars(grammars.clone(), settings)?;
        let batch = Session::with_grammars(grammars, settings)?;
        let shared = Shared::default();
        Ok(CobaltiteBackend {
            main: WorkerThread::spawn_with("cobaltite-parser", Some(main), &shared),
            batch: WorkerThread::spawn_with("cobaltite-batch", Some(batch), &shared),
            indexers: OnceLock::new(),
            units: Arc::default(),
            linked: Arc::default(),
            shared,
        })
    }

    /// Parses text as the contents of `path` and keeps the parse.
    pub fn parse_text(&self, path: &str, text: String, settings: &ParserSettings) -> Result<ParseResult, ApiError> {
        self.parse_kept(path, text, None, settings)
    }

    /// As [`CobaltiteBackend::parse_text`], for text read with [`session::read_source_checked`]:
    /// `read` is what reading found of its bytes: the bad ones, which the messages tell, and the codes of the
    /// characters with more than one.
    pub fn parse_read(&self, path: &str, text: String, read: cobaltite_core::util::ReadBytes, settings: &ParserSettings) -> Result<ParseResult, ApiError> {
        self.parse_kept(path, text, Some(read), settings)
    }

    /// Parses and keeps the parse; `read` for text read from the file.
    fn parse_kept(&self, path: &str, text: String, read: Option<cobaltite_core::util::ReadBytes>, settings: &ParserSettings) -> Result<ParseResult, ApiError> {
        let path = path.to_string();
        let settings = settings.clone();
        self.main.call(move |w| {
            let mut parsed = match read {
                Some(read) => w.session.parse_read(&path, text, read, &settings)?,
                None => w.session.parse_text(&path, text, &settings)?,
            };
            w.inherit(&mut parsed, &settings)?;
            w.next_id += 1;
            let id = w.next_id;
            w.parses.insert(id, parsed.retained);
            Ok(ParseResult { parse_id: id, ..parsed.result })
        })
    }

    /// As [`CobaltiteBackend::parse_text`], for a file which is being changed in
    /// an editor: only what is not the same as the last time gets parsed. To be
    /// ended by [`CobaltiteBackend::forget`]. The result has no tree, and no
    /// categories and tags of the tokens.
    pub fn parse_again(&self, path: &str, text: String, settings: &ParserSettings) -> Result<ParseResult, ApiError> {
        let path = path.to_string();
        let settings = settings.clone();
        self.main.call(move |w| {
            let mut kept = w.kept.remove(&path).unwrap_or_default();
            let parsed = w.session.parse_again(&path, text, &settings, &mut kept);
            w.kept.insert(path, kept);
            let mut parsed = parsed?;
            w.inherit(&mut parsed, &settings)?;
            w.next_id += 1;
            let id = w.next_id;
            w.parses.insert(id, parsed.retained);
            Ok(ParseResult { parse_id: id, ..parsed.result })
        })
    }

    /// A file is not being changed any more.
    pub fn forget(&self, path: &str) {
        let path = path.to_string();
        let _ = self.main.send(Box::new(move |w| drop(w.kept.remove(&path))));
    }

    /// What the names in a parse stand for. The same as in [`Backend::semantics`],
    /// without all the rest.
    pub fn names(&self, parse_id: ParseId, settings: &ParserSettings) -> Result<Names, ApiError> {
        let settings = settings.clone();
        self.main.call(move |w| {
            let (retained, model) = w.model(parse_id, &settings)?;
            let mut names = semantics::names(retained, model);
            if let Some(why) = cobaltite_project::storage_unknown(&settings) {
                withhold_storage(why, &mut names.definitions, &mut [], &mut names.messages);
            }
            Ok(names)
        })
    }

    /// Takes a retained parse into the index, in place of the file on disk: for
    /// what is being changed in an editor. `settings` are those it was parsed
    /// with.
    pub fn index_parsed(&self, result: &ParseResult, settings: &ParserSettings) -> Result<FileIndex, ApiError> {
        let (id, own) = (result.parse_id, settings.clone());
        let found = self.main.call(move |w| {
            let (retained, model) = w.model(id, &own)?;
            let mut read = retained.read_for_classes.clone();
            if let Some(hash) = problems_fingerprint(&retained.preprocessing) {
                read.variables.push(format!("{PREPROCESSING_PROBLEMS}{hash}"));
                read.variables.sort();
            }
            Ok((find(retained, model, &own)?, read))
        })?;
        let (found, read) = found;
        let (mut entry, units) = found.entry(result, settings);
        // What the parse read is not known here, but the classes of other files, for `Workspace::refresh`.
        entry.read = read;
        self.units.lock().unwrap().insert(result.file.clone(), units);
        Ok(entry)
    }

    /// The graph of the programs of a file, as JSON lines (`docs/ai/graph-export/README.md`), with what was
    /// read for it besides the file. `unit` is the path of the file in the project, `root` the
    /// folder of the project.
    pub fn graph(&self, job: &IndexJob, root: &Path, unit: &str) -> (Result<cobaltite_graph::Unit, ApiError>, ReadInputs) {
        self.graph_with(job, root, unit, true)
    }

    /// [`Self::graph`]; `with_reaches` false neither computes nor writes the reaching definitions
    /// (`Definitions`, `DEFINES_INTO`, `REACHES`; [`cobaltite_graph::unit_with`]).
    pub fn graph_with(&self, job: &IndexJob, root: &Path, unit: &str, with_reaches: bool) -> (Result<cobaltite_graph::Unit, ApiError>, ReadInputs) {
        self.graph_shared(job, root, unit, with_reaches, &[])
    }

    /// [`Self::graph_with`], where the programs of `shared_names` are also in other files of the
    /// project, so that their ids get `@<unit>` ([`cobaltite_graph::Source::shared_names`]).
    pub fn graph_shared(&self, job: &IndexJob, root: &Path, unit: &str, with_reaches: bool, shared_names: &[String]) -> (Result<cobaltite_graph::Unit, ApiError>, ReadInputs) {
        let (job, root, unit, shared_names) = (job.clone(), root.to_path_buf(), unit.to_string(), shared_names.to_vec());
        let answer = self.batch.call(move |w| {
            let (lines, read) = cobaltite_core::inputs::recorded(|| -> Result<cobaltite_graph::Unit, ApiError> {
                // The points accepted for an earlier file of this thread are not those of this one.
                take_reached();
                let mut parsed = w.session.parse_file_as_check(&job.file, &job.settings)?;
                w.inherit(&mut parsed, &job.settings)?;
                let session::Parsed { result, retained, endings, told, platforms: _ } = parsed;
                // As for check: a copybook which cannot be read alone is no fault.
                let is_copybook = session::is_copybook_of(Path::new(&job.file), &job.settings);
                let is_part = result.is_only_part;
                // A file which could not be parsed has the programs before the place of the error, as far as the parser
                // matched them. As for check, only what reading reached counts for it, not what its model reaches.
                let is_broken = !result.valid_input;
                let failed = (is_broken && !is_part).then(|| format!("{}: could not be parsed", job.file));
                let read_until_error = is_broken.then(take_reached);
                let mut model = semantics::model(&retained, session::rules(&job.settings)?);
                let reached = read_until_error.unwrap_or_else(take_reached);
                cobaltite_semantics::return_code::add_return_code(&mut model);
                cobaltite_semantics::registers::add_registers(&mut model);
                cobaltite_semantics::areas::add_areas(&mut model);
                let parse_sql = |sql: &str| w.session.parse_sql(sql);
                // Where the storage rules of the version are not known, the graph tells no offsets, lengths or sizes
                // either, and says why (T0436), as names and semantics_with do ([`withhold_storage`]).
                let storage = cobaltite_project::storage_unknown(&job.settings);
                let source = cobaltite_graph::Source { unit: &unit, root: &root, file: Path::new(&job.file), parse_sql: &parse_sql, shared_names: &shared_names, storage_unknown: storage.as_deref(), is_broken };
                let mut graph = match &retained.tree {
                    Some(tree) => cobaltite_graph::unit_with(tree, &model, &source, with_reaches),
                    None => cobaltite_graph::Unit { lines: Vec::new(), interface: Vec::new(), bad_bytes: Vec::new(), warnings: Vec::new(), failed: None, is_only_part: false },
                };
                graph.failed = failed;
                graph.is_only_part = is_part;
                graph.warnings = noticed(reached, &job.file);
                // Bytes which are no character of the encoding, which the graph has as U+FFFD (cobaltite_parser::bad_bytes).
                graph.bad_bytes = result
                    .messages
                    .iter()
                    .filter(|m| cobaltite_parser::bad_bytes::is_message(&m.text))
                    .map(|m| cobaltite_graph::BadBytes {
                        file: m.resource.clone().unwrap_or_else(|| job.file.clone()),
                        line: m.line.unwrap_or(0),
                        column: m.column.unwrap_or(0),
                        text: m.text.clone(),
                        in_comment: cobaltite_parser::bad_bytes::is_in_comment(&m.text),
                    })
                    .collect();
                // The errors and warnings of the parser, such as a line which is not supported.
                graph.warnings.extend(told.iter().map(|m| {
                    let warning = told_warning(m, &retained.file, &job.file);
                    match is_part && warning.is_error {
                        true => cobaltite_graph::Warning { is_error: false, is_info: true, id: cobaltite_semantics::ids::SYNTAX_COPYBOOK_PART.to_string(), text: cobaltite_semantics::source_units::copybook_part(&m.text), ..warning },
                        false => warning,
                    }
                }));
                // The warnings of its line endings, a point accepted as `check --json` names it (T0429).
                graph.warnings.extend(endings.into_iter().map(|e| {
                    let warning = match &e.notice {
                        Some(n) => notice_warning(n),
                        None => cobaltite_graph::Warning { id: cobaltite_semantics::ids::SOURCE_LONE_CR.to_string(), kind: "source".to_string(), ..Default::default() },
                    };
                    cobaltite_graph::Warning { file: e.file, line: Some(e.line), column: Some(e.column), text: e.text, ..warning }
                }));
                // A class whose data is not known, so that names of it have no edges (HRLHLHOOXT02).
                graph.warnings.extend(retained.lacks().iter().map(|i| {
                    let at = semantics::place(&retained, &i.node);
                    cobaltite_graph::Warning {
                        file: at.resource.unwrap_or_else(|| job.file.clone()),
                        line: Some(at.line.unwrap_or(0)),
                        column: Some(at.column.unwrap_or(0)),
                        id: i.id.to_string(),
                        kind: if i.certainty == cobaltite_semantics::Certainty::Sure { "problem" } else { "uncertain" }.to_string(),
                        text: i.text.clone(),
                        ..Default::default()
                    }
                }));
                // Which of its units are no program, or do nothing though another one is meant.
                graph.warnings.extend(semantics::told_of_programs(&retained, &model, &job.file, is_copybook));
                // The problems of preprocessing, such as a missing or refused copybook, at the place of the
                // statement they are about, as `check --json` names them (`check.preprocessing.problem`).
                graph.warnings.extend(retained.preprocessing.iter().map(|p| {
                    let (file, line, column) = match &p.place {
                        Some(at) => (at.file.clone(), Some(at.line), Some(at.column)),
                        None => (job.file.clone(), None, None),
                    };
                    cobaltite_graph::Warning { file, line, column, id: cobaltite_semantics::ids::PREPROCESSING.to_string(), kind: "preprocessing".to_string(), text: p.text.clone(), ..Default::default() }
                }));
                record_problems(&retained.preprocessing);
                Ok(graph)
            });
            let shown = |paths: std::collections::BTreeSet<std::path::PathBuf>| paths.into_iter().map(|p| p.to_string_lossy().into_owned()).collect();
            Ok((lines, ReadInputs { folders: shown(read.folders), files: shown(read.files), variables: read.variables.into_iter().collect() }))
        });
        answer.unwrap_or_else(|e| (Err(e), ReadInputs::default()))
    }

    /// The ids of the programs of a file which are in no other program, without `@<unit>`
    /// ([`cobaltite_graph::top_program_ids`]), with what was read for them besides the file, as
    /// [`Self::graph_shared`] gives it, so that a cache of the names can tell whether they are still right.
    pub fn top_program_ids(&self, job: &IndexJob) -> (Result<Vec<String>, ApiError>, ReadInputs) {
        let job = job.clone();
        let answer = self.batch.call(move |w| {
            let (names, read) = cobaltite_core::inputs::recorded(|| -> Result<Vec<String>, ApiError> {
                let session::Parsed { retained, .. } = w.session.parse_file_as_check(&job.file, &job.settings)?;
                let model = semantics::model(&retained, session::rules(&job.settings)?);
                Ok(cobaltite_graph::top_program_ids(&model))
            });
            let shown = |paths: std::collections::BTreeSet<std::path::PathBuf>| paths.into_iter().map(|p| p.to_string_lossy().into_owned()).collect();
            Ok((names, ReadInputs { folders: shown(read.folders), files: shown(read.files), variables: read.variables.into_iter().collect() }))
        });
        answer.unwrap_or_else(|e| (Err(e), ReadInputs::default()))
    }

    /// Number of parses currently kept (for tests).
    pub fn retained_count(&self) -> usize {
        self.main.call(|w| Ok(w.parses.len())).unwrap_or(0)
    }
}

fn collect_sources(dir: &Path, exts: &[String], out: &mut Vec<String>) -> Result<(), ApiError> {
    for entry in std::fs::read_dir(dir)? {
        let p = entry?.path();
        if p.is_dir() {
            collect_sources(&p, exts, out)?;
        } else if let Some(ext) = p.extension() {
            if exts.iter().any(|e| *e == ext.to_string_lossy().to_lowercase()) {
                out.push(p.to_string_lossy().into_owned());
            }
        }
    }
    Ok(())
}

/// The value of a custom overview column (as the default `batch_row`).
fn column_value(hits: Result<Vec<QueryHit>, String>) -> Option<String> {
    match hits {
        Ok(hits) => match hits.len() {
            0 => None,
            1 => Some(hits[0].text.clone()),
            _ => Some(format!("[{}]", hits.iter().map(|h| h.text.as_str()).collect::<Vec<_>>().join(", "))),
        },
        Err(e) => Some(e),
    }
}

fn values(retained: &Retained, settings: &ParserSettings) -> Vec<Option<String>> {
    settings.custom_columns.iter().map(|c| column_value(retained.query(&c.xpath))).collect()
}

/// The overview row for a file.
fn row(file: &str, settings: &ParserSettings, parsed: Result<(&ParseResult, Vec<Option<String>>), ApiError>) -> BatchRow {
    let path = Path::new(file);
    let name = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let dir = path.parent().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    match parsed {
        Ok((result, custom)) => {
            let (status, errors, warnings) = result.status();
            BatchRow {
                file: file.to_string(),
                name,
                dir,
                status,
                errors,
                warnings,
                metrics: result.metrics.clone(),
                elapsed_ms: result.elapsed_ms,
                custom,
                messages: result.messages.clone(),
            }
        }
        Err(e) => BatchRow {
            file: file.to_string(),
            name,
            dir,
            status: FileStatus::Error,
            errors: 1,
            warnings: 0,
            metrics: Metrics::default(),
            elapsed_ms: 0,
            custom: settings.custom_columns.iter().map(|_| None).collect(),
            messages: vec![Message {
                severity: Severity::Error,
                text: e.message,
                line: None,
                column: None,
                start: None,
                end: None,
                token_text: None,
                resource: Some(file.to_string()),
            }],
        },
    }
}

/// Withholds where data items are and how long they are, at a version of a dialect where its storage rules are not
/// known to hold (T0415, `cobaltite_project::storage_unknown`, which gives `why`): `layout` and `run` refuse such a
/// version, and the hover of the language server and the desktop application show no offsets or lengths there
/// either. The names, their clauses and the rows of the records stay; one warning, without a place, says why.
fn withhold_storage(why: String, definitions: &mut [cobaltite_api::DefinitionInfo], layouts: &mut [cobaltite_api::ProgramLayout], messages: &mut Vec<Message>) {
    definitions.iter_mut().for_each(|d| d.layout = None);
    for row in layouts.iter_mut().flat_map(|p| p.rows.iter_mut()) {
        (row.offset, row.size, row.moves, row.assumed) = (None, None, false, false);
    }
    let text = format!("{why} Offsets and lengths of data items are not shown.");
    messages.push(Message { severity: Severity::Warning, text, line: None, column: None, start: None, end: None, token_text: None, resource: None });
}

/// The points of behaviour no manual settles which were accepted for `file`, as `check --json` tells them, without a place in it.
fn noticed(reached: Vec<(cobaltite_rules::unspecified::Notice, u64)>, file: &str) -> Vec<cobaltite_graph::Warning> {
    reached.iter().map(|(n, _)| cobaltite_graph::Warning { file: file.to_string(), ..notice_warning(n) }).collect()
}

/// The warning of an accepted point, without its place.
fn notice_warning(n: &cobaltite_rules::unspecified::Notice) -> cobaltite_graph::Warning {
    cobaltite_graph::Warning {
        id: n.code.clone(),
        kind: "unspecified".to_string(),
        name: Some(n.name.clone()),
        class: Some(n.class.name().to_string()),
        level: Some(n.level.name().to_string()),
        source: n.source.as_ref().map(|s| (s.name.clone(), s.version.clone())),
        text: n.text.clone(),
        ..Default::default()
    }
}

/// The line and column of a position.
fn point(p: &cobaltite_core::data::Position) -> (u32, u32) {
    (p.linenumber.max(0) as u32, p.position_in_line.max(0) as u32)
}

/// The COPY statements which a word came through, the outermost first: file, line and column.
fn copied_through(token: &cobaltite_core::data::TokenRef, main: &convert::MainFile) -> Vec<(String, u32, u32)> {
    let mut copy = Vec::new();
    let mut at = token.replaced();
    while let Some(r) = at {
        let (line, column) = point(&r.start);
        copy.push((main.name_at(&r.start).to_string(), line, column));
        at = r.context.as_ref();
    }
    copy.reverse();
    copy
}

/// A message of the parser for the graph, with the place which `check --json` gives it: that of its word, with the COPY
/// statements it came through.
fn told_warning(m: &parser::Told, main: &convert::MainFile, file: &str) -> cobaltite_graph::Warning {
    let mut warning = cobaltite_graph::Warning { is_error: m.severity == Severity::Error, file: file.to_string(), id: m.id.to_string(), kind: m.kind.to_string(), text: m.text.clone(), ..Default::default() };
    if let Some(token) = &m.token {
        let (line, column) = point(token.start());
        warning.file = main.name_at(token.start()).to_string();
        (warning.line, warning.column, warning.end) = (Some(line), Some(column), Some(point(token.end())));
        warning.copy = copied_through(token, main);
    }
    warning
}

/// Records the preprocessing problems of a file among the inputs read from it, as `PREPROCESSING-PROBLEMS=<hash>`
/// in `read.variables` (no env variable; `key_of` of the index cache hashes it), so that the key of a unit changes
/// when a problem does, in the manifest of the graph and in the index of `export` and `find` alike.
fn record_problems(problems: &[cobaltite_parser::Problem]) {
    if let Some(hash) = problems_fingerprint(problems) {
        cobaltite_core::inputs::variable(&format!("{PREPROCESSING_PROBLEMS}{hash}"));
    }
}

/// A short hash of the preprocessing problems of a unit (their texts, with the files, lines and columns
/// they are at), which its key keeps in `read.variables`: another hash when a problem changes, none
/// where the unit has no problem. 64 bits of FNV-1a, as `cobaltite_graph::edge_key`.
fn problems_fingerprint(problems: &[cobaltite_parser::Problem]) -> Option<String> {
    if problems.is_empty() {
        return None;
    }
    fn fnv(h: &mut u64, bytes: &[u8]) {
        for &b in bytes {
            *h ^= u64::from(b);
            *h = (*h).wrapping_mul(0x100000001b3);
        }
    }
    let mut h: u64 = 0xcbf29ce484222325;
    for p in problems {
        fnv(&mut h, p.text.as_bytes());
        fnv(&mut h, &[0x1f]);
        if let Some(at) = &p.place {
            fnv(&mut h, at.file.as_bytes());
            fnv(&mut h, &[0u8]);
            fnv(&mut h, &at.line.to_le_bytes());
            fnv(&mut h, &at.column.to_le_bytes());
        }
        fnv(&mut h, &[0u8]);
    }
    Some(format!("{h:016x}"))
}

/// To be done before looking for copybooks. Parsing only does it when it
/// expands them.
fn set_copybook_extensions(settings: &ParserSettings) {
    if !settings.preprocessing {
        let all = settings.copybook_extensions_or_default();
        let extensions: Vec<&str> = all.iter().map(|e| e.trim().trim_start_matches('.')).collect();
        cobaltite_cobol::CobolFiles::set_thread_copybook_extensions(Some(&extensions));
    }
}

/// What the syntax tree of a file tells the index.
struct Found {
    programs: Vec<ProgramEntry>,
    calls: Vec<CallEntry>,
    copies: Vec<CopyEntry>,
    skipped: Vec<SkippedEntry>,
    tables: Vec<TableEntry>,
    names: Vec<Message>,
    custom: Vec<Option<String>>,
    units: Vec<Unit<Place>>,
}

fn find(retained: &Retained, model: &Model, settings: &ParserSettings) -> Result<Found, ApiError> {
    set_copybook_extensions(settings);
    Ok(Found {
        programs: index::programs(retained, model),
        calls: index::calls(retained, model),
        copies: index::copies(retained, settings)?,
        skipped: index::skipped(retained),
        tables: index::tables(retained, model),
        names: semantics::messages(retained, model),
        custom: values(retained, settings),
        units: summarize(model).iter().map(|u| u.at(&|n| semantics::place(retained, n))).collect(),
    })
}

impl Found {
    fn entry(mut self, result: &ParseResult, settings: &ParserSettings) -> (FileIndex, Vec<Unit<Place>>) {
        index::add_sql_includes(result, &mut self.copies);
        let entry = FileIndex {
            lines: result.text.lines().count(),
            programs: self.programs,
            calls: self.calls,
            copies: self.copies,
            skipped: self.skipped,
            tables: self.tables,
            names: self.names,
            between: Vec::new(),
            read: Default::default(),
            row: row(&result.file, settings, Ok((result, self.custom))),
        };
        (entry, self.units)
    }
}

fn index_file(w: &mut Worker, job: &IndexJob) -> Result<(FileIndex, Vec<Unit<Place>>), ApiError> {
    let mut parsed = w.session.parse_file_for(&job.file, &job.settings, w.shared.index_platforms)?;
    w.inherit(&mut parsed, &job.settings)?;
    let session::Parsed { result, retained, .. } = parsed;
    record_problems(&retained.preprocessing);
    let model = semantics::model(&retained, session::rules(&job.settings)?);
    Ok(find(&retained, &model, &job.settings)?.entry(&result, &job.settings))
}

/// As [`index_file`]; a file which cannot be parsed still gets an entry. With what was read for it
/// besides the file (`cobaltite_core::inputs`), so that a cache of the entry can tell whether it is still right.
fn index_or_error(w: &mut Worker, job: &IndexJob) -> (FileIndex, Vec<Unit<Place>>) {
    let ((mut entry, units), read) = cobaltite_core::inputs::recorded(|| indexed_or_error(w, job));
    let shown = |paths: std::collections::BTreeSet<std::path::PathBuf>| paths.into_iter().map(|p| p.to_string_lossy().into_owned()).collect();
    entry.read = ReadInputs { folders: shown(read.folders), files: shown(read.files), variables: read.variables.into_iter().collect() };
    (entry, units)
}

fn indexed_or_error(w: &mut Worker, job: &IndexJob) -> (FileIndex, Vec<Unit<Place>>) {
    let parsed = catch_unwind(AssertUnwindSafe(|| index_file(w, job)))
        .unwrap_or_else(|e| Err(ApiError::new(format!("Internal parser error: {}", panic_text(e)))));
    parsed.unwrap_or_else(|e| {
        let entry = FileIndex {
            row: row(&job.file, &job.settings, Err(e)),
            lines: 0,
            programs: Vec::new(),
            calls: Vec::new(),
            copies: Vec::new(),
            skipped: Vec::new(),
            tables: Vec::new(),
            names: Vec::new(),
            between: Vec::new(),
            read: Default::default(),
        };
        (entry, Vec::new())
    })
}

impl Backend for CobaltiteBackend {
    fn set_class_sources(&self, sources: Option<Arc<dyn ClassSources>>) {
        *self.shared.class_sources.lock().unwrap() = sources;
    }

    /// Parses on several threads, so the entries come in any order.
    fn index(&self, jobs: Vec<IndexJob>, progress: &mut dyn FnMut(IndexProgress), cancel: &CancelFlag) {
        let workers = self.indexers.get_or_init(|| {
            let n = std::thread::available_parallelism().map_or(1, |n| n.get().saturating_sub(1).clamp(1, 8));
            (0..n).map(|i| WorkerThread::spawn(&format!("cobaltite-index-{i}"), &self.shared)).collect()
        });
        let total = jobs.len();
        let queue = Arc::new(Mutex::new(VecDeque::from(jobs)));
        let (tx, rx) = channel();
        for worker in workers {
            let (queue, tx, cancel, all) = (queue.clone(), tx.clone(), cancel.clone(), self.units.clone());
            let _ = worker.send(Box::new(move |w| {
                while !cancel.is_cancelled() {
                    let Some(job) = queue.lock().unwrap().pop_front() else { break };
                    let (entry, units) = index_or_error(w, &job);
                    all.lock().unwrap().insert(job.file, units);
                    if tx.send(entry).is_err() {
                        break;
                    }
                }
            }));
        }
        drop(tx);
        for (i, entry) in rx.into_iter().enumerate() {
            progress(IndexProgress { done: i + 1, total, entry });
        }
    }

    fn link(&self, files: &[String]) -> Vec<(String, Vec<Message>)> {
        let all = self.units.lock().unwrap();
        let units: Vec<Vec<Unit<Place>>> = files.iter().map(|f| all.get(f).cloned().unwrap_or_default()).collect();
        drop(all);
        let messages = |found: Vec<Finding<Place>>| {
            let mut out: Vec<Message> = found.into_iter().map(|f| semantics::message(f.place, f.certainty, f.text)).collect();
            out.sort_by_key(|m| m.severity == Severity::Warning);
            out
        };
        let (found, programs) = link_all(&units);
        *self.linked.lock().unwrap() = Linked { files: files.iter().cloned().collect(), programs: Arc::new(programs) };
        files.iter().cloned().zip(found.into_iter().map(messages)).filter(|(_, m)| !m.is_empty()).collect()
    }

    fn info(&self) -> BackendInfo {
        BackendInfo { name: "Cobaltite".into(), version: env!("CARGO_PKG_VERSION").into(), mock: false }
    }

    fn parse(&self, request: &ParseRequest) -> Result<ParseResult, ApiError> {
        let (text, bad) = session::read_source_checked(&request.path, &request.settings)?;
        self.parse_read(&request.path, text, bad, &request.settings)
    }

    fn query_xpath(&self, parse_id: ParseId, xpath: &str) -> Result<QueryResult, ApiError> {
        let xpath = xpath.to_string();
        self.main.call(move |w| {
            let started = Instant::now();
            let retained =
                w.parses.get(&parse_id).ok_or_else(|| unknown(parse_id))?;
            let hits = retained.query(&xpath).map_err(ApiError::new)?;
            Ok(QueryResult { hits, elapsed_ms: started.elapsed().as_millis() as u64 })
        })
    }

    fn semantics_with(&self, parse_id: ParseId, settings: &ParserSettings, executed: &[ExecutedSql]) -> Result<Semantics, ApiError> {
        let rules = session::rules(settings)?;
        let storage = cobaltite_project::storage_unknown(settings);
        let executed = executed.to_vec();
        let linked = self.linked.clone();
        self.main.call(move |w| {
            let Worker { session, parses, .. } = w;
            let retained =
                parses.get(&parse_id).ok_or_else(|| unknown(parse_id))?;
            // Others only matter to a file which is in the same project.
            let programs = {
                let linked = linked.lock().unwrap();
                if linked.files.contains(&retained.file.name) { linked.programs.clone() } else { Arc::default() }
            };
            let parse_sql = |sql: &str| session.parse_sql(sql);
            let mut s = semantics::semantics(retained, rules, &Outside { programs: &programs, parse_sql: &parse_sql, executed: &executed })?;
            if let Some(why) = storage {
                withhold_storage(why.clone(), &mut s.definitions, &mut s.layouts, &mut s.messages);
                s.storage_unknown = Some(why);
            }
            Ok(s)
        })
    }

    fn release(&self, parse_id: ParseId) {
        let _ = self.main.send(Box::new(move |w| {
            w.parses.remove(&parse_id);
            w.models.remove(&parse_id);
        }));
    }

    fn list_sources(&self, path: &str, settings: &ParserSettings) -> Result<Vec<String>, ApiError> {
        let root = Path::new(path);
        if root.is_file() {
            return Ok(vec![path.to_string()]);
        }
        if !root.is_dir() {
            return Err(ApiError::new(format!("{path}: not a file or folder")));
        }
        let exts: Vec<String> =
            settings.source_extensions.iter().map(|e| e.trim().trim_start_matches('.').to_lowercase()).collect();
        let mut out = Vec::new();
        collect_sources(root, &exts, &mut out)?;
        out.sort();
        Ok(out)
    }

    /// Parses on the batch thread; the parse is not kept.
    fn batch_row(&self, file: &str, settings: &ParserSettings) -> BatchRow {
        let parsed = {
            let (file, settings) = (file.to_string(), settings.clone());
            self.batch.call(move |w| {
                let parsed = w.session.parse_file(&file, &settings)?;
                let custom = values(&parsed.retained, &settings);
                Ok((parsed.result, custom))
            })
        };
        row(file, settings, parsed.as_ref().map(|(result, custom)| (result, custom.clone())).map_err(Clone::clone))
    }

    /// The COBOL grammar (`Cobol.kg`) for the settings: the built-in one, or
    /// the one in the grammar folder.
    fn grammar(&self, settings: &ParserSettings) -> Result<GrammarText, ApiError> {
        let sources = grammars::sources(settings)?;
        let cobol = sources.cobol;
        Ok(GrammarText { rules: grammars::rule_lines(&cobol.text), name: cobol.name, text: cobol.text })
    }

    fn detect_dialect(&self, path: &str, settings: &ParserSettings) -> Result<DetectedDialect, ApiError> {
        let (path, settings) = (path.to_string(), settings.clone());
        self.main.call(move |w| w.session.detect_dialect(&path, &settings))
    }
}
