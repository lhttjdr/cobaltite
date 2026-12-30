//! How `check` and `lint` read a file: by the options of the command line, or with `--project`
//! by the settings of the project for that file (docs/using/gui-features.md), and the settings of the linter
//! for it (docs/using/lint.md).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cobaltite_api::{ParserSettings, SqlPrecompiler};
use cobaltite_backend::convert;
use cobaltite_backend::grammars::{GrammarCache, GrammarSet};
use cobaltite_backend::session::{self, Session};
use cobaltite_copybooks::Precompiler;
use cobaltite_lint::Settings;
use cobaltite_parser::{CobolParser, Dialect, ParseResults};
use cobaltite_project::Project;
use cobaltite_semantics::ids;

use cobaltite_core::grammar::Grammars;
use cobaltite_parser::ParserConfig;

use crate::Options;

pub enum Reading {
    Options(CobolParser, Option<Box<dyn cobaltite_lint::Schema>>),
    Project(Project, Session, Option<Box<dyn cobaltite_lint::Schema>>),
}

/// A file as it was read.
pub struct Read {
    pub results: ParseResults,
    /// Its syntax, for strict mode.
    pub syntax: Dialect,
    pub strict: bool,
    pub semantics: cobaltite_semantics::Options,
    pub lint: Settings,
    /// Why the storage rules are not known at its version, where they are not (T0415): check warns and goes on.
    pub storage: Option<String>,
    /// Whether the file is a copybook by its extension or its folder, so that it is no fault that no program is in it.
    pub is_copybook: bool,
}

/// Whether a file is a copybook as the parser and the list of the files of a project have it ([`Project::files`]): by its
/// extension, or in a folder of copybooks without a PROGRAM-ID.
fn is_copybook<'a>(file: &Path, folders: impl IntoIterator<Item = &'a Path>) -> bool {
    let whole = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let folder = || file.parent().map(|f| whole(if f.as_os_str().is_empty() { Path::new(".") } else { f }));
    cobaltite_cobol::CobolFiles::with_current(|f| f.is_copybook_file(file))
        || folder().is_some_and(|here| folders.into_iter().any(|f| whole(f) == here)) && !cobaltite_core::util::is_program(file)
}

/// What went wrong, told, and the exit code.
pub struct Failed(pub String, pub u8);

/// The grammars which all threads of `check` or `lint` share, built once for the command
/// (docs/execution/performance.md): those of the options, or with `--project` those of the settings of the
/// project for the first file, with the project. A thread builds grammars of its own only for a
/// file whose settings ask for other grammars (another grammar folder or other word rules).
pub enum Shared {
    Options(Arc<Grammars>),
    Project { project: Project, grammars: Arc<GrammarSet>, settings: ParserSettings },
}

impl Shared {
    /// Builds the grammars for the files, of which `first` is the first.
    pub fn new(o: &Options, first: &Path) -> Result<Shared, Failed> {
        let Some(folder) = &o.project else {
            return crate::grammars_for(o).map(Shared::Options).map_err(|e| Failed(e, 2));
        };
        let project = open_project(folder)?;
        let full = crate::run::full_name(first);
        let settings = project.settings_for(Path::new(&*full));
        // As a file whose grammars cannot be built is told when it is read.
        let grammars = GrammarCache::default().get(&settings).map_err(|e| Failed(format!("{}: {}", first.display(), e.message), 3))?;
        Ok(Shared::Project { project, grammars, settings })
    }
}

impl Reading {
    /// With the grammars and a configuration which several threads share, and `need_schema` for
    /// lint when it needs the database.
    pub fn shared(o: &Options, shared: &Shared, config: ParserConfig, need_schema: bool) -> Result<Reading, Failed> {
        let schema = if need_schema { crate::schema::open(o)? } else { None };
        match shared {
            Shared::Options(grammars) => CobolParser::with_grammars(config, grammars.clone()).map(|p| Reading::Options(p, schema)).map_err(|e| Failed(e.to_string(), 2)),
            Shared::Project { project, grammars, settings } => {
                let session = Session::with_grammars(grammars.clone(), settings).map_err(|e| Failed(e.message, 2))?;
                Ok(Reading::Project(project.clone(), session, schema))
            }
        }
    }
}

/// Tells that COBALTITE_ENCODING is not the encoding of a file of a project, which its `cobaltite.toml` gives
/// (cobaltite_project::Project::environment_disagrees): the file is read in that. On standard error only for the
/// first such file, as a project may have thousands; [`settings_diagnostics`] has each.
pub fn tell_encoding(project: &Project, file: &Path) {
    static TOLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if let Some(text) = project.environment_disagrees(file) {
        if keep_setting(ids::ENCODING_ENVIRONMENT, &text) && !TOLD.swap(true, std::sync::atomic::Ordering::Relaxed) {
            eprintln!("warning: {text} (told once, for the first such file)");
        }
    }
}

/// What was told of the settings, by its ID, each text once: for the documents of `check`, `lint`, `run` and `test`.
static TOLD: std::sync::Mutex<Vec<(&'static str, String)>> = std::sync::Mutex::new(Vec::new());

/// Tells something of the settings on standard error, once, and keeps it for [`settings_diagnostics`].
pub fn tell_setting(id: &'static str, text: &str) {
    if keep_setting(id, text) {
        eprintln!("warning: {text}");
    }
}

/// Keeps it for [`settings_diagnostics`]; false where it was kept before.
fn keep_setting(id: &'static str, text: &str) -> bool {
    let mut told = TOLD.lock().unwrap_or_else(|e| e.into_inner());
    let new = !told.iter().any(|(_, t)| t == text);
    if new {
        told.push((id, text.to_string()));
    }
    new
}

/// What was told of the settings, as diagnostics without a place: it is of no file.
pub fn settings_diagnostics() -> Vec<serde_json::Value> {
    let mut told = TOLD.lock().unwrap_or_else(|e| e.into_inner()).clone();
    // Several threads read the files.
    told.sort();
    told.iter().map(|(id, text)| crate::json::diagnostic("warning", "uncertain", id, text, serde_json::Value::Null)).collect()
}

/// Tells on standard error, once, that a line `set COBCPY=...` of `cobopt` or COBOPT counts in place of the `cobcpy` of a project
/// (cobaltite_project::cobcpy_instead), as the command line tells it of --cobcpy; and that the syntax of the project is a patch which
/// is not listed (cobaltite_project::syntax_warning).
pub fn tell_settings(settings: &cobaltite_api::ParserSettings) {
    if let Some(text) = cobaltite_project::cobcpy_instead(settings) {
        tell_setting(ids::DIALECT_COBCPY, &text);
    }
    if let Some(text) = cobaltite_project::syntax_warning(settings) {
        tell_setting(ids::DIALECT_PATCH, &text);
    }
}

/// The project of `folder`, whose lint settings are checked.
fn open_project(folder: &std::path::PathBuf) -> Result<Project, Failed> {
    if !folder.is_dir() {
        return Err(Failed(format!("{}: not a folder", folder.display()), 2));
    }
    let file = folder.join(cobaltite_project::FILE_NAME);
    let project = Project::open(folder).map_err(|e| Failed(format!("{}: {e}", file.display()), 2))?;
    // The project does not know which IDs are rules: those of all files are checked here, as
    // a mistake in the file is one whichever files are read.
    let c = project.config();
    for lint in std::iter::once(&c.lint).chain(c.overrides.iter().filter_map(|o| o.lint.as_ref())) {
        for (source, severity) in &lint.sources {
            Settings::default().set_source(source, severity).map_err(|e| Failed(format!("{}: [lint]: {e}", file.display()), 2))?;
        }
        for (id, severity) in &lint.rules {
            Settings::default().set(id, severity).map_err(|e| Failed(format!("{}: [lint]: {e}", file.display()), 2))?;
        }
        for (id, options) in &lint.options {
            for (key, v) in options {
                Settings::default().set_option(id, key, crate::lint::value(v)).map_err(|e| Failed(format!("{}: [lint]: {e}", file.display()), 2))?;
            }
        }
    }
    Ok(project)
}

impl Reading {
    /// The database for the rules which need one, if lint was given one.
    pub fn schema(&mut self) -> Option<&mut dyn cobaltite_lint::Schema> {
        match self {
            Reading::Options(_, Some(schema)) | Reading::Project(_, _, Some(schema)) => Some(&mut **schema),
            _ => None,
        }
    }

    pub fn read(&mut self, o: &Options, file: &Path) -> Result<Read, Failed> {
        let io = |e: String| Failed(format!("{}: {e}", file.display()), 3);
        match self {
            Reading::Options(parser, _) => {
                let results = parser.parse_file(file).map_err(|e| io(e.to_string()))?;
                let semantics = cobaltite_semantics::Options {
                    rules: o.rules.clone(),
                    initialized: o.syntax.name == "GC",
                    hirdb: o.sql == Some(Precompiler::HiRdb),
                    pro_cobol: o.sql == Some(Precompiler::Oracle),
                    open_esql: o.sql == Some(Precompiler::OpenEsql),
                    oracle: o.oracle,
                    transactions: Arc::new(o.transactions.clone()),
                    directives: o.directives.clone(),
                    byte_order_mark: cobaltite_core::util::has_byte_order_mark(file),
                    source_bytes: Arc::new(results.source_bytes.clone()),
                    // That of the command line (--encoding, COBALTITE_ENCODING), as the parser read the file in it.
                    encoding: Some(convert::program_encoding(file, &ParserSettings { encoding: cobaltite_core::util::source_encoding().unwrap_or_default(), ..Default::default() }).map_err(|e| io(e.message))?),
                };
                let lint = crate::lint::settings(&[], &[], &[], &o.lint_rules).map_err(|e| Failed(e, 2))?;
                let is_copybook = is_copybook(file, o.config.copybook_paths.iter().chain(&o.config.cobcpy).map(PathBuf::as_path));
                Ok(Read { results, syntax: o.syntax, strict: o.strict, semantics, lint, storage: crate::unchecked_storage(o), is_copybook })
            }
            Reading::Project(project, session, _) => {
                let full = crate::run::full_name(file);
                // Those of the command line come after those of the project; PREPROCESS(cobsql) may choose Pro*COBOL.
                let mut settings = project.settings_with(Path::new(&*full), &o.precompiler_options);
                if let Some(why) = settings.refused.first() {
                    return Err(io(why.clone()));
                }
                // --unspecified, for the points met while the lines are read (Dialect::with_unspecified).
                settings.unspecified_command = o.unspecified_arguments.clone();
                tell_encoding(project, Path::new(&*full));
                tell_settings(&settings);
                // FORMAT=VARIABLE of them may give the format (Project::imply_format).
                project.imply_format(Path::new(&*full), &mut settings);
                let wrong = |e: cobaltite_api::ApiError| io(e.message);
                let checking = session.checking(&full, &settings).map_err(wrong)?;
                let results = checking.parser.parse_read(Some(file), &checking.text, &checking.read);
                // Those of the project, then those of --transaction which it does not have, as for run.
                let mut transactions: std::collections::HashMap<String, String> = project.config().cics.transactions.iter().map(|(id, program)| (id.to_uppercase(), program.to_uppercase())).collect();
                for (id, program) in &o.transactions {
                    transactions.entry(id.clone()).or_insert_with(|| program.clone());
                }
                let semantics = cobaltite_semantics::Options {
                    rules: crate::with_unspecified(session::rules(&settings).map_err(wrong)?, o),
                    initialized: checking.syntax.name == "GC",
                    hirdb: settings.sql == SqlPrecompiler::HiRdb,
                    pro_cobol: settings.sql == SqlPrecompiler::Oracle,
                    open_esql: settings.sql == SqlPrecompiler::OpenEsql,
                    oracle: session::oracle(&settings).map_err(wrong)?,
                    transactions: Arc::new(transactions),
                    directives: session::directives(&settings).map_err(wrong)?,
                    byte_order_mark: cobaltite_core::util::has_byte_order_mark(file),
                    source_bytes: Arc::new(results.source_bytes.clone()),
                    encoding: Some(convert::program_encoding(Path::new(&*full), &settings).map_err(wrong)?),
                };
                let lint = crate::lint::settings(&project.lint_sources_for(Path::new(&*full)), &project.lint_for(Path::new(&*full)), &project.lint_options_for(Path::new(&*full)), &o.lint_rules).map_err(|e| Failed(e, 2))?;
                let storage = cobaltite_project::storage_unknown(&settings);
                let is_copybook = is_copybook(file, settings.copybook_paths.iter().chain(&settings.cobcpy).map(Path::new));
                Ok(Read { results, syntax: checking.syntax, strict: settings.strict, semantics, lint, storage, is_copybook })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of two programs, with a project file if `project` is given.
    fn programs(name: &str, project: Option<&str>) -> (std::path::PathBuf, Vec<String>) {
        let dir = std::env::temp_dir().join(format!("cobaltite-reading-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        if let Some(text) = project {
            std::fs::write(dir.join(cobaltite_project::FILE_NAME), text).unwrap();
        }
        let files = ["A", "B"].map(|p| {
            let file = dir.join(format!("{p}.cbl"));
            std::fs::write(&file, format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. {p}.\n       PROCEDURE DIVISION.\n           STOP RUN.\n")).unwrap();
            file.to_string_lossy().into_owned()
        });
        (dir, files.to_vec())
    }

    /// The grammars which a way of reading parses with, for the file.
    fn grammars_of(o: &Options, reading: &mut Reading, file: &str) -> Arc<Grammars> {
        assert!(reading.read(o, Path::new(file)).is_ok_and(|r| r.results.valid), "{file} is read");
        match reading {
            Reading::Options(parser, _) => parser.grammars().clone(),
            Reading::Project(project, session, _) => {
                let full = crate::run::full_name(Path::new(file));
                let settings = project.settings_for(Path::new(&*full));
                session.checking(&full, &settings).ok().expect("checking").parser.grammars().clone()
            }
        }
    }

    /// `check` and `lint` build the grammars once for all their threads, with `--project` too,
    /// where they were built for the options and again in each thread (T0146, docs/execution/performance.md
    /// "Memory at real size").
    #[test]
    fn threads_share_the_grammars_built_once() {
        for (name, project) in [("options", None), ("project", Some("[source]\nformat = \"fixed\"\n"))] {
            let (dir, files) = programs(name, project);
            let mut args: Vec<String> = Vec::new();
            if project.is_some() {
                args.extend(["--project".to_string(), dir.to_string_lossy().into_owned()]);
            }
            args.extend(files.iter().cloned());
            let o = crate::parse_args(&args).expect("options");
            let shared = Shared::new(&o, Path::new(&files[0])).ok().expect("grammars");
            let built = match &shared {
                Shared::Options(g) => g.clone(),
                Shared::Project { grammars, .. } => grammars.grammars.clone(),
            };
            assert_eq!(matches!(shared, Shared::Project { .. }), project.is_some(), "{name}");
            let (o, shared) = (&o, &shared);
            let used: Vec<Arc<Grammars>> = std::thread::scope(|s| {
                let threads: Vec<_> = files
                    .iter()
                    .map(|file| {
                        s.spawn(move || {
                            let mut reading = Reading::shared(o, shared, crate::config_for(o, false, false, cobaltite_parser::CodeTarget::Native), false).ok().expect("reading");
                            grammars_of(o, &mut reading, file)
                        })
                    })
                    .collect();
                threads.into_iter().map(|t| t.join().unwrap()).collect()
            });
            for g in &used {
                assert!(Arc::ptr_eq(g, &built), "{name}: a thread parsed with grammars of its own");
            }
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}
