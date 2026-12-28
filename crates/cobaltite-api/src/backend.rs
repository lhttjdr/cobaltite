use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use cobaltite_core::class_headings::Headings;

use crate::types::*;

/// Shared cancellation flag for long-running operations (batch parsing).
#[derive(Debug, Clone, Default)]
pub struct CancelFlag(Arc<AtomicBool>);

impl CancelFlag {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
    pub fn reset(&self) {
        self.0.store(false, Ordering::SeqCst);
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// The sources of a project which have classes, for those of a file which get data of another class by WITH DATA: that is
/// looked for in them (`cobaltite_semantics::with_data`).
pub trait ClassSources: Send + Sync {
    /// Each program of the project which has a class, or may get one from a copybook, with its settings.
    fn jobs(&self) -> &[IndexJob];

    /// What the bytes of each of them say of its classes, so that only those which can have a class are parsed for it.
    fn headings(&self) -> &[Headings];

    /// Another one when these are other files, have other settings, or say something else of their classes: what was
    /// found in a file whose classes have WITH DATA has [`CLASS_SOURCES`] with it among the variables
    /// of its [`ReadInputs`], and is right only as long as it is the same.
    fn fingerprint(&self) -> &str;
}

/// What stands before [`ClassSources::fingerprint`] among the variables of [`ReadInputs`]. It is no environment variable.
pub const CLASS_SOURCES: &str = "CLASS-SOURCES=";

/// What stands before the hash of the preprocessing problems of a unit among the variables of its [`ReadInputs`], where
/// it has any: the problems are no environment variable. A change of a problem changes the key of the unit.
pub const PREPROCESSING_PROBLEMS: &str = "PREPROCESSING-PROBLEMS=";

/// A parsing backend as seen by a GUI.
///
/// Implementations must be thread-safe: the GUI calls them from worker
/// threads. Parses are retained (by [`ParseId`]) until [`Backend::release`]
/// so that follow-up queries can run against the tree.
pub trait Backend: Send + Sync {
    fn info(&self) -> BackendInfo;

    /// Where the classes are looked for from now on whose data those of a file get by WITH DATA; `None` for the file only,
    /// as without a project. To be given again when files of the project were changed, added or removed.
    fn set_class_sources(&self, _sources: Option<Arc<dyn ClassSources>>) {}

    /// Parse one file, keeping its tree for later queries.
    fn parse(&self, request: &ParseRequest) -> Result<ParseResult, ApiError>;

    /// Evaluate an XPath expression against a retained parse tree.
    fn query_xpath(&self, parse_id: ParseId, xpath: &str) -> Result<QueryResult, ApiError>;

    /// Resolve the names and work out the record layouts of a retained parse.
    fn semantics(&self, parse_id: ParseId, settings: &ParserSettings) -> Result<Semantics, ApiError> {
        self.semantics_with(parse_id, settings, &[])
    }

    /// As [`Backend::semantics`], with what was seen when its programs were
    /// executed. An error if that does not fit the parse.
    fn semantics_with(&self, _parse_id: ParseId, _settings: &ParserSettings, _executed: &[ExecutedSql]) -> Result<Semantics, ApiError> {
        Err(ApiError::new("semantic analysis is not supported by this backend"))
    }

    /// Forget a retained parse.
    fn release(&self, parse_id: ParseId);

    /// List the COBOL source files under `path` (recursively), honouring
    /// `settings.source_extensions`.
    fn list_sources(&self, path: &str, settings: &ParserSettings) -> Result<Vec<String>, ApiError>;

    /// Parse every source file under `request.path`, calling `progress`
    /// after each file. Parses are *not* retained. Stops early (with
    /// `cancelled: true`) when `cancel` is set.
    fn batch_parse(
        &self,
        request: &BatchRequest,
        progress: &mut dyn FnMut(BatchProgress),
        cancel: &CancelFlag,
    ) -> Result<BatchSummary, ApiError> {
        let start = std::time::Instant::now();
        let files = self.list_sources(&request.path, &request.settings)?;
        let total = files.len();
        let mut summary = BatchSummary { total, ..Default::default() };
        for (i, file) in files.iter().enumerate() {
            if cancel.is_cancelled() {
                summary.cancelled = true;
                break;
            }
            let row = self.batch_row(file, &request.settings);
            match row.status {
                FileStatus::Ok => summary.ok += 1,
                FileStatus::Warning => summary.warnings += 1,
                FileStatus::Error => summary.errors += 1,
            }
            progress(BatchProgress { done: i + 1, total, row });
        }
        summary.elapsed_ms = start.elapsed().as_millis() as u64;
        Ok(summary)
    }

    /// Parse one file into an overview row (used by the default
    /// `batch_parse`). The default parses, evaluates custom columns and
    /// releases.
    fn batch_row(&self, file: &str, settings: &ParserSettings) -> BatchRow {
        let path = std::path::Path::new(file);
        let name = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let dir = path.parent().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        match self.parse(&ParseRequest { path: file.to_string(), settings: settings.clone() }) {
            Ok(result) => {
                let custom = settings
                    .custom_columns
                    .iter()
                    .map(|c| match self.query_xpath(result.parse_id, &c.xpath) {
                        Ok(q) => match q.hits.len() {
                            0 => None,
                            1 => Some(q.hits[0].text.clone()),
                            _ => Some(format!(
                                "[{}]",
                                q.hits.iter().map(|h| h.text.as_str()).collect::<Vec<_>>().join(", ")
                            )),
                        },
                        Err(e) => Some(e.message),
                    })
                    .collect();
                self.release(result.parse_id);
                let errors = result.messages.iter().filter(|m| m.severity == Severity::Error).count();
                let warnings = result.messages.len() - errors;
                BatchRow {
                    file: file.to_string(),
                    name,
                    dir,
                    status: if errors > 0 || !result.valid_input {
                        FileStatus::Error
                    } else if warnings > 0 {
                        FileStatus::Warning
                    } else {
                        FileStatus::Ok
                    },
                    errors,
                    warnings,
                    metrics: result.metrics,
                    elapsed_ms: result.elapsed_ms,
                    custom,
                    messages: result.messages,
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

    /// Index the programs of a project, calling `progress` after each file.
    /// Parses are not retained. Stops early when `cancel` is set. The
    /// default only knows about the parse itself.
    fn index(&self, jobs: Vec<IndexJob>, progress: &mut dyn FnMut(IndexProgress), cancel: &CancelFlag) {
        let total = jobs.len();
        for (i, job) in jobs.iter().enumerate() {
            if cancel.is_cancelled() {
                break;
            }
            let row = self.batch_row(&job.file, &job.settings);
            let entry = FileIndex {
                lines: row.metrics.loc,
                row,
                programs: Vec::new(),
                calls: Vec::new(),
                copies: Vec::new(),
                skipped: Vec::new(),
                tables: Vec::new(),
                names: Vec::new(),
                between: Vec::new(),
                read: Default::default(),
            };
            progress(IndexProgress { done: i + 1, total, entry });
        }
    }

    /// Checks the calls between the programs in some files, as they were when
    /// last indexed. Gives those files for which there is something to report.
    fn link(&self, _files: &[String]) -> Vec<(String, Vec<Message>)> {
        Vec::new()
    }

    /// The grammar source shown in the grammar view, if available, for the
    /// given settings (which may name a folder of grammar files).
    fn grammar(&self, _settings: &ParserSettings) -> Result<GrammarText, ApiError> {
        Err(ApiError::new("grammar view not supported by this backend"))
    }

    /// For which compiler the file was written, by what is in it. The settings
    /// give how to read it; their dialect does not matter.
    fn detect_dialect(&self, _path: &str, _settings: &ParserSettings) -> Result<DetectedDialect, ApiError> {
        Err(ApiError::new("detecting the dialect is not supported by this backend"))
    }
}
