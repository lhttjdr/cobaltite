//! `cobaltite run` and `cobaltite ir`: executes programs.

use std::io::{BufWriter, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::Arc;

use cobaltite_backend::session::{self, Session};
use cobaltite_api::SqlPrecompiler;
use cobaltite_copybooks::Precompiler;
use cobaltite_core::data::TokenRef;
use cobaltite_core::trees::Tree;
use cobaltite_interp::description::Description;
use cobaltite_interp::{moment, Described, Failure, Terminal, World};
use cobaltite_ir::{Position, Program};
use cobaltite_mcs::{Configuration, Control, Local, Names, Remote};
use cobaltite_parser::{CobolParser, CodeTarget};
use cobaltite_project::Project;
use cobaltite_rules::Rules;
use cobaltite_semantics::{ids, Model};

use crate::json::{self, Sink};
use crate::terminal::{complain, Characters};
use crate::{executing_parser, inputs, Options};

/// Programs which can be executed.
pub struct Lowered {
    pub programs: Vec<Program>,
    /// The file of each.
    pub(crate) sources: Vec<PathBuf>,
    /// The text of the source of each, after COPY and REPLACE, for coverage.
    pub(crate) texts: Vec<String>,
    /// The name of each in the ids of the graph export and of coverage ([`cobaltite_graph::program_ids`]).
    pub(crate) ids: Vec<String>,
    /// Those of each file, with the same programs in the same order.
    pub models: Vec<(PathBuf, Model)>,
}

impl Lowered {
    /// `file:line:column`
    pub fn place(&self, program: usize, p: &Position) -> String {
        format!("{}:{}:{}", place(&self.sources[program], p), p.line, p.column)
    }

    /// The file of a program, as positions in it are shown.
    pub fn file(&self, program: usize) -> String {
        self.sources[program].display().to_string()
    }

    /// The file which a position is in, of a program in `file`.
    pub fn file_of(&self, p: &Position, file: &str) -> String {
        p.file.as_deref().map_or_else(|| file.to_string(), from_here)
    }

    /// Where a run-time error is, for `--json`.
    pub fn json_position(&self, paths: &json::Paths, program: usize, p: &Position) -> serde_json::Value {
        json::ir_position(paths, &self.sources[program], p)
    }

    /// Why one did not come to its end.
    pub fn explained(&self, failure: &Failure) -> String {
        match failure {
            Failure::Program { program, position, .. } => format!("{}:{failure}", place(&self.sources[*program], position)),
            Failure::Input(_) | Failure::Output(_) => failure.to_string(),
        }
    }
}

/// The file which a position is in.
fn place(file: &Path, p: &Position) -> String {
    p.file.as_deref().map_or_else(|| file.display().to_string(), from_here)
}

pub use cobaltite_core::sources::from_here;

/// The sources are read as the options say, or as a project does.
pub enum Reader<'a> {
    Options(&'a Options, CobolParser),
    /// With the options of the command line (those of Pro*COBOL, --unspecified), and what the programs are compiled to.
    Project(Project, Session, &'a Options, CodeTarget),
}

/// A source without mistakes.
#[derive(Clone)]
pub struct Source {
    pub tree: Rc<Tree>,
    pub rules: Arc<Rules>,
    /// Whether the file is in UTF-8.
    pub utf8: bool,
    /// Its encoding, as `--encoding` or the project gives it: the bytes of its literals.
    pub encoding: String,
    /// The same name as it was written, without spaces around it: for messages, which name it so (T0372); `encoding`
    /// is in small letters, for comparisons.
    pub encoding_name: String,
    /// Whether the SQL is for the preprocessor of HiRDB.
    pub hirdb: bool,
    /// Whether the SQL is for the precompiler of Db2.
    pub db2: bool,
    /// Whether the SQL is for Pro*COBOL.
    pub pro_cobol: bool,
    /// Whether the SQL is for OpenESQL of Micro Focus.
    pub open_esql: bool,
    /// Its options, where it is.
    pub oracle: cobaltite_rules::oracle::OracleOptions,
    /// The directives of Micro Focus from outside the source.
    pub directives: Arc<cobaltite_semantics::Directives>,
    /// Whether the file began with a byte order mark, see `cobaltite_semantics::Options::byte_order_mark`.
    pub byte_order_mark: Option<bool>,
    /// The codes of its characters which the encoding has more than one code for, see `cobaltite_semantics::Options::source_bytes`.
    pub source_bytes: Arc<cobaltite_core::sources::SourceBytes>,
}

impl Reader<'_> {
    /// For programs which are compiled to `target`, see [`ParserConfig::target`](cobaltite_parser::ParserConfig::target).
    pub fn new(o: &Options, target: CodeTarget) -> Result<Reader<'_>, ExitCode> {
        let wrong = |e: String| {
            complain(&e);
            ExitCode::from(2)
        };
        let Some(folder) = &o.project else {
            if !o.storage_known {
                return Err(wrong(crate::storage_unknown(o)));
            }
            return Ok(Reader::Options(o, executing_parser(o, target).map_err(wrong)?));
        };
        if !folder.is_dir() {
            return Err(wrong(format!("{}: not a folder", folder.display())));
        }
        let project = Project::open(folder);
        let project = project.map_err(|e| wrong(format!("{}: {e}", folder.join(cobaltite_project::FILE_NAME).display())))?;
        Ok(Reader::Project(project, Session::default(), o, target))
    }

    /// As [`Reader::new`], with the grammars which the threads of a command share.
    pub fn sharing<'a>(o: &'a Options, shared: &crate::reading::Shared, target: CodeTarget) -> Result<Reader<'a>, String> {
        match shared {
            crate::reading::Shared::Options(grammars) => {
                if !o.storage_known {
                    return Err(crate::storage_unknown(o));
                }
                let config = crate::config_for(o, false, crate::Purpose::Execution, target);
                CobolParser::with_grammars(config, grammars.clone()).map(|p| Reader::Options(o, p)).map_err(|e| e.to_string())
            }
            crate::reading::Shared::Project { project, grammars, settings } => {
                let session = Session::with_grammars(grammars.clone(), settings).map_err(|e| e.message)?;
                Ok(Reader::Project(project.clone(), session, o, target))
            }
        }
    }

    /// Reports the mistakes, to `sink`. A file whose lines do not all end alike is decided here, for every
    /// command which reads with this (run, compile, java, test): refused, it is told and `None`; accepted, the
    /// warning of its point (T0411, `cobaltite_ir::line_endings`).
    /// It is decided right after the parse, before any message of it and before whether it parsed: nothing of a
    /// reading which is refused is told, the refusal is told even where that reading does not parse.
    pub fn read(&mut self, file: &Path, sink: &mut Sink) -> Result<Option<Source>, ExitCode> {
        match self {
            Reader::Options(o, parser) => {
                let results = parser.parse_file(file).map_err(|e| {
                    complain(&format!("{}: {e}", file.display()));
                    ExitCode::from(3)
                })?;
                if !line_endings_decided(file, &results.source_bytes, &o.rules, results.tree.as_ref(), &o.directives, sink) {
                    return Ok(None);
                }
                let tree = results.tree.as_ref().filter(|_| results.valid);
                let strict = match tree {
                    Some(t) if o.strict => o.syntax.check(&results.dialect_uses, Some(t), &[]),
                    _ => Vec::new(),
                };
                sink.parsed(file, &results, &strict);
                let Some(tree) = tree else {
                    let text = format!("Could not parse {}", file.display());
                    sink.error(&text, "syntax", ids::SYNTAX_UNPARSABLE, &text, |p| p.file(file));
                    return Ok(None);
                };
                if !strict.is_empty() {
                    return Ok(None);
                }
                // UTF-8 for a file with the byte order mark of UTF-8, which overrides SOURCE-ENCODING (GUID-8D8BB85B).
                let encoding = cobaltite_core::util::program_encoding(file, &cobaltite_core::util::source_encoding().unwrap_or_default());
                Ok(Some(Source { tree: tree.clone(), rules: o.rules.clone(), utf8: is_utf8(&encoding), encoding: encoding.trim().to_lowercase(), encoding_name: encoding.trim().to_string(), hirdb: o.sql == Some(Precompiler::HiRdb), db2: o.sql == Some(Precompiler::Db2), pro_cobol: o.sql == Some(Precompiler::Oracle), open_esql: o.sql == Some(Precompiler::OpenEsql), oracle: o.oracle, directives: o.directives.clone(), byte_order_mark: cobaltite_core::util::has_byte_order_mark(file), source_bytes: Arc::new(results.source_bytes.clone()) }))
            }
            Reader::Project(project, session, o, target) => {
                let full = full_name(file);
                // Those of the command line come after those of the project; PREPROCESS(cobsql) may choose Pro*COBOL.
                let mut settings = project.settings_with(Path::new(&*full), &o.precompiler_options);
                // --unspecified, for the points met while the lines are read (Dialect::with_unspecified).
                settings.unspecified_command = o.unspecified_arguments.clone();
                // A version whose storage rules are not known, as --dialect MF:LEVEL-12 (T0415): nothing is read or run.
                if let Some(why) = cobaltite_project::storage_unknown(&settings) {
                    complain(&format!("{}: {why}", file.display()));
                    return Err(ExitCode::from(2));
                }
                crate::reading::tell_encoding(project, Path::new(&*full));
                crate::reading::tell_settings(&settings);
                if let Some(why) = settings.refused.first() {
                    complain(&format!("{}: {why}", file.display()));
                    return Err(ExitCode::from(3));
                }
                // FORMAT=VARIABLE of them may give the format (Project::imply_format).
                project.imply_format(Path::new(&*full), &mut settings);
                let failed = |e: cobaltite_api::ApiError| {
                    complain(&e.message);
                    ExitCode::from(3)
                };
                let rules = crate::with_unspecified(session::rules(&settings).map_err(failed)?, o);
                let directives = session::directives(&settings).map_err(failed)?;
                let oracle = session::oracle(&settings).map_err(failed)?;
                let outcome = session.outcome(&full, &settings, *target).map_err(failed)?;
                if !line_endings_decided(file, &outcome.source_bytes, &rules, outcome.tree.as_ref(), &directives, sink) {
                    return Ok(None);
                }
                let told = |(token, text): &(Option<TokenRef>, String)| match token.as_ref().map(|t| t.start()) {
                    Some(p) => {
                        let name = p.resource().map_or_else(|| file.display().to_string(), |r| from_here(r));
                        format!("{name}:{}:{}: {text}", p.linenumber, p.position_in_line)
                    }
                    None => format!("{}: {text}", file.display()),
                };
                fn at<'a>(file: &'a Path, token: &'a Option<TokenRef>) -> impl FnOnce(&json::Paths) -> serde_json::Value + 'a {
                    move |p| token.as_ref().map_or_else(|| p.file(file), |t| p.token(file, t))
                }
                let bytes = |text: &str| cobaltite_parser::bad_bytes::is_message(text);
                outcome.errors.iter().for_each(|e| match bytes(&e.1) {
                    true => sink.error(&told(e), "encoding", ids::ENCODING_BYTES, &e.1, at(file, &e.0)),
                    false => sink.error(&told(e), "syntax", ids::SYNTAX_ERROR, &e.1, at(file, &e.0)),
                });
                outcome.warnings.iter().for_each(|w| match bytes(&w.1) {
                    true => sink.warning(&told(w), "encoding", ids::ENCODING_BYTES, &w.1, at(file, &w.0)),
                    false => sink.warning(&told(w), "syntax", ids::SYNTAX_WARNING, &w.1, at(file, &w.0)),
                });
                let Some(tree) = outcome.tree.filter(|_| outcome.accepted) else {
                    let text = format!("Could not parse {}", file.display());
                    sink.error(&text, "syntax", ids::SYNTAX_UNPARSABLE, &text, |p| p.file(file));
                    return Ok(None);
                };
                // UTF-8 for a file with the byte order mark of UTF-8, which overrides SOURCE-ENCODING (GUID-8D8BB85B).
                let encoding = cobaltite_core::util::program_encoding(file, &settings.encoding);
                Ok(Some(Source { tree, rules, utf8: is_utf8(&encoding), encoding: encoding.trim().to_lowercase(), encoding_name: encoding.trim().to_string(), hirdb: settings.sql == SqlPrecompiler::HiRdb, db2: settings.sql == SqlPrecompiler::Db2, pro_cobol: settings.sql == SqlPrecompiler::Oracle, open_esql: settings.sql == SqlPrecompiler::OpenEsql, oracle, directives, byte_order_mark: cobaltite_core::util::has_byte_order_mark(file), source_bytes: Arc::new(outcome.source_bytes) }))
            }
        }
    }
}

/// As a project calls the file.
pub fn full_name(file: &Path) -> std::rc::Rc<str> {
    let full = std::path::absolute(file).unwrap_or_else(|_| file.to_path_buf());
    cobaltite_core::sources::canonical_name(&full)
}

fn is_utf8(encoding: &str) -> bool {
    matches!(encoding.trim().to_lowercase().as_str(), "" | "utf-8" | "utf8")
}

/// The points which the policy accepted for what only a run that starts with the first program meets, as warnings of its
/// file, but one which the file was warned of already.
pub fn warn_as_first(all: &Lowered, sink: &mut Sink) {
    let Some(first) = all.programs.first() else { return };
    let of_file = || all.programs.iter().filter(|p| p.source == first.source).flat_map(|p| &p.unspecified_notices);
    accepted_notices(first.as_first.notices.iter().filter(|n| !of_file().any(|t| t.code == n.code)), &all.sources[0], sink);
}

/// Names each CALL and SET ... TO ENTRY of a routine of the library which Cobaltite does not have, before the first statement:
/// the run ends at one which is reached. Not those which the description of the input answers.
pub fn warn_of_library(all: &Lowered, description: Option<&Description>, sink: &mut Sink) {
    let is_answered = |p: &Program, name: &str| description.is_some_and(|d| cobaltite_interp::description::given::tells_of(d, name, p.rules.program_names.has_case()));
    for (program, position, text) in cobaltite_ir::programs::missing_routines(&[&all.programs], &is_answered) {
        let line = format!("{}: warning: {text}", all.place(program, &position));
        sink.warning(&line, "library", ids::RUN_LIBRARY, &text, |paths| crate::json::ir_position(paths, &all.sources[program], &position));
    }
    for (program, position, text) in not_given(all, &is_answered) {
        let line = format!("{}: warning: {text}", all.place(program, &position));
        sink.warning(&line, "uncertain", ids::RUN_NOT_GIVEN, &text, |paths| crate::json::ir_position(paths, &all.sources[program], &position));
    }
    for (program, position, text) in addresses_of_routines(all, &is_answered) {
        let line = format!("{}: warning: {text}", all.place(program, &position));
        sink.warning(&line, "not-executable", ids::RUN_ROUTINE_ADDRESS, &text, |paths| crate::json::ir_position(paths, &all.sources[program], &position));
    }
}

/// [MF] Each SET ... TO ENTRY with the literal of a routine of the run-time system, whose address no CALL can use (HRLHLHPDFC03).
pub fn addresses_of_routines(all: &Lowered, is_answered: &dyn Fn(&Program, &str) -> bool) -> Vec<(usize, Position, String)> {
    cobaltite_ir::programs::addresses_of_routines(&[&all.programs], is_answered, &cobaltite_interp::description::services::warned_of_entry)
}

/// [MF] Each ADDRESS OF PROGRAM with a literal which is NULL, as no such program was given (HRLHLHCLANU045F012).
pub fn not_given(all: &Lowered, is_answered: &dyn Fn(&Program, &str) -> bool) -> Vec<(usize, Position, String)> {
    let is_answered = |p: &Program, name: &str| is_answered(p, name) || cobaltite_interp::description::services::no_address(name).is_some();
    cobaltite_ir::programs::missing_programs(&[&all.programs], &is_answered)
}

/// The warnings which only the run could give, beside the points it reached: each with the count and, in the document, its first position.
fn tell_of_run(all: &Lowered, reached: &Reached, sink: &mut Sink) {
    for t in &reached.told {
        debug_assert!([ids::RUN_NOT_GIVEN, ids::RUN_UNDEFINED_BYTES, ids::RUN_SQLDA_ORDER].contains(&t.id), "{} is told by a run", t.id);
        let (program, position) = &t.position;
        sink.warning(&told_line(t), "uncertain", t.id, &t.text, |paths| all.json_position(paths, *program, position));
    }
}

/// The line of one, after what the program wrote.
pub fn told_line<P>(t: &cobaltite_rules::unspecified::Told<P>) -> String {
    format!("warning: {} (reached {} times)", t.text, t.count)
}

/// Tells on which rules it depends what the program does. A rule of which pages settle a part is only told if a program uses the rest:
/// `run.moved-floats` if one gives a floating-point item a number (`moves_floats` of the IR), and those of `unsettled`.
pub fn report_assumed(all: &Lowered, sink: &mut Sink) {
    if let Some(text) = assumed(all.models.iter().map(|(_, m)| m), all.programs.iter()) {
        tell_assumed(&text, sink);
    }
}

/// The text of [`report_assumed`], from the models and what they were lowered to; `None` where nothing is assumed.
pub fn assumed<'m, 'p>(models: impl Iterator<Item = &'m cobaltite_semantics::Model>, programs: impl Iterator<Item = &'p Program>) -> Option<String> {
    let programs: Vec<&Program> = programs.collect();
    let rules = models.flat_map(|m| &m.programs).flat_map(|p| p.settings.rules.assumed());
    let is_used = |k: &str| match k {
        "run.moved-floats" => programs.iter().any(|p| p.moves_floats),
        "run.program-names" | "run.byte-order" | "run.display-comp-5" | "run.display-numbers" => programs.iter().any(|p| p.unsettled.contains(k)),
        _ => true,
    };
    let mut all: Vec<&str> = rules.filter(|k| (k.starts_with("run.") || k.starts_with("storage.")) && is_used(k)).collect();
    all.sort();
    all.dedup();
    (!all.is_empty()).then(|| format!("What the program does may depend on rules which are only assumed: {}", all.join(", ")))
}

pub fn tell_assumed(text: &str, sink: &mut Sink) {
    sink.note(text, "assumed", ids::RUN_ASSUMED, text);
}

/// Reports whatever is not supported.
pub fn lowered(o: &Options) -> Result<Lowered, ExitCode> {
    lowered_into(o, &mut Sink::Text)
}

/// As [`lowered`], reporting to `sink`.
pub fn lowered_into(o: &Options, sink: &mut Sink) -> Result<Lowered, ExitCode> {
    lowered_with(o, o.coverage.is_some(), sink)
}

/// As [`lowered`], with coverage counted or not (`Options::coverage`).
pub fn lowered_with(o: &Options, coverage: bool, sink: &mut Sink) -> Result<Lowered, ExitCode> {
    lowered_as(o, coverage, false, sink)
}

/// As [`lowered_into`], of the test suite which the first program is, and what it calls.
pub fn lowered_suite(o: &Options, sink: &mut Sink) -> Result<Lowered, ExitCode> {
    lowered_as(o, o.coverage.is_some(), true, sink)
}

fn lowered_as(o: &Options, coverage: bool, has_suite: bool, sink: &mut Sink) -> Result<Lowered, ExitCode> {
    let mut reader = Reader::new(o, CodeTarget::Native)?;
    let files = inputs(o, 0)?;
    // Coverage has the ids of `analyze`, `@<unit>` included (docs/ai/graph-export/README.md, "Names of
    // programs"), which only the whole project tells.
    let shared_ids = match (&o.project, coverage) {
        (Some(folder), true) => crate::coverage::SharedIds::of_project(folder, &o.precompiler_options).map_err(|e| {
            complain(&format!("{}: {e}", folder.display()));
            ExitCode::from(2)
        })?,
        _ => crate::coverage::SharedIds::default(),
    };
    let each = each_lowered(&files, 0, coverage, has_suite, &shared_ids, sink, |file, sink| reader.read(file, sink))?;
    lowered_together(each, sink)
}

/// Sources of a run, each lowered by itself.
#[derive(Default)]
pub struct Each {
    lowered: Vec<Vec<Program>>,
    sources: Vec<PathBuf>,
    models: Vec<(PathBuf, Model)>,
    texts: Vec<String>,
    ids: Vec<String>,
    /// The exit code, not 0 if one of them is refused.
    code: u8,
}

impl Each {
    /// Adds those which come after these.
    pub fn append(&mut self, mut more: Each) {
        self.lowered.append(&mut more.lowered);
        self.sources.append(&mut more.sources);
        self.models.append(&mut more.models);
        self.texts.append(&mut more.texts);
        self.ids.append(&mut more.ids);
        self.code = self.code.max(more.code);
    }
}

/// [MF OO COBOL] Copies into the classes WITH DATA of a source the data of the class each names, from the sources before it, which
/// `before` has. `false` where that is not possible, which is told.
pub fn has_data_of_classes(before: &[Rc<Tree>], tree: &Rc<Tree>, file: &Path, sink: &mut Sink) -> bool {
    let done = cobaltite_semantics::inherited::inherit_data(before, tree);
    if let Err(e) = &done {
        sink.error(&format!("{}: {e}", file.display()), "problem", ids::RUN_INHERITED_DATA, e, |p| p.file(file));
    }
    done.is_ok()
}

/// The model of a source of a run. `is_later`: another one comes before it, so it does not start the run.
pub fn model_of(tree: &Rc<Tree>, options: cobaltite_semantics::Options, is_later: bool) -> Model {
    let mut model = cobaltite_semantics::analyze(tree, options);
    if is_later {
        cobaltite_semantics::source_units::is_not_the_start(&mut model);
    }
    model
}

/// Lowers each of the files, which `read` reads, telling `sink` what is refused. With `has_suite` the first program of the first one
/// is a test suite. `before`: how many sources of the run come before them.
#[allow(clippy::too_many_arguments)]
pub fn each_lowered(files: &[PathBuf], before: usize, coverage: bool, has_suite: bool, shared_ids: &crate::coverage::SharedIds, sink: &mut Sink, mut read: impl FnMut(&Path, &mut Sink) -> Result<Option<Source>, ExitCode>) -> Result<Each, ExitCode> {
    let (mut lowered, mut sources, mut models, mut trees, mut texts, mut ids) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut code = 0;
    for (k, file) in files.iter().enumerate() {
        let Some(Source { tree, rules, utf8, encoding, encoding_name: _, hirdb, db2, pro_cobol, open_esql, oracle, directives, byte_order_mark, source_bytes }) = read(file, sink)? else {
            // Those of its lines are told of it, not of the next file.
            tell_reached(file, sink);
            code = 1;
            continue;
        };
        if !has_data_of_classes(&trees, &tree, file, sink) {
            tell_reached(file, sink);
            code = 1;
            continue;
        }
        trees.push(tree.clone());
        // Without `..Default::default()`: what a new field of the options is has to be told here.
        let options = cobaltite_semantics::Options {
            rules: rules.clone(),
            hirdb,
            db2,
            pro_cobol,
            open_esql,
            oracle,
            directives,
            byte_order_mark,
            source_bytes,
            encoding: Some(encoding),
            initialized: false,
            transactions: Arc::default(),
        };
        let model = model_of(&tree, options, before + k > 0);
        let ir_options = cobaltite_ir::Options { utf8, coverage };
        let (lowering, lost) = if has_suite && k == 0 {
            cobaltite_ir::lower_suite_noting(&model, ir_options, true)
        } else {
            cobaltite_ir::lower_debugging_noting(&model, ir_options, true)
        };
        tell_reached(file, sink);
        match lowering {
            // [MF] `cobaltite test` does not take the functions of the user yet.
            Ok(programs) if has_suite && !cobaltite_ir::activations::in_unit_test(&programs).is_empty() => {
                for e in cobaltite_ir::activations::in_unit_test(&programs) {
                    not_executable(&e, file, &rules.unspecified, sink);
                }
                code = 1;
            }
            Ok(programs) => {
                accepted_points(&programs, file, sink);
                tell_reported(programs.iter().flat_map(|p| &p.reported), file, sink);
                warn_as_check(&model, file, sink);
                sources.extend(programs.iter().map(|_| file.clone()));
                let text = tree.program_text();
                texts.extend(programs.iter().map(|_| text.clone()));
                // lower gives one program for each of the model, but none for the prototypes of Micro Focus, and its functions of the user
                // behind the others.
                let (unit, shared) = shared_ids.of_file(file);
                let all = cobaltite_graph::program_ids_in(&model, &unit, shared);
                let names: Vec<String> = cobaltite_ir::activations::lowered_order(&model).into_iter().map(|i| all[i].clone()).collect();
                assert_eq!(names.len(), programs.len(), "{}: one program of the model for each lowered one", file.display());
                ids.extend(names);
                lowered.push(programs);
                models.push((file.clone(), model));
            }
            Err(errors) => {
                accepted_notices(lost.iter(), file, sink);
                warn_of_text(&model, file, sink);
                for e in errors {
                    not_executable(&e, file, &rules.unspecified, sink);
                }
                code = 1;
            }
        }
    }
    Ok(Each { lowered, sources, models, texts, ids, code })
}

/// The points of behaviour no manual settles which were accepted while the file was read, analysed and lowered, as warnings
/// of it (docs/using/json.md, "Behaviour no manual settles"). They wait in the thread, so this comes after each file,
/// whatever became of it.
fn tell_reached(file: &Path, sink: &mut Sink) {
    for (notice, _) in cobaltite_rules::unspecified::take_reached() {
        let line = format!("{}: warning: {}", file.display(), notice.text);
        sink.made(&line, false, |p| cobaltite_cli::unspecified::noticed(&notice, p.file(file)));
    }
}

/// The sources of a run together, if none of them was refused.
pub fn lowered_together(each: Each, sink: &mut Sink) -> Result<Lowered, ExitCode> {
    let Each { lowered, sources, models, texts, ids, mut code } = each;
    // [MF OO COBOL] What only all classes of the run together tell.
    if code == 0 {
        let faults = cobaltite_ir::check_classes(&lowered);
        for (k, (file, _)) in models.iter().enumerate() {
            accepted_notices(faults.notices.iter().filter(|(source, _)| *source == k).map(|(_, notice)| notice), file, sink);
        }
        for (k, e) in faults.of_run() {
            not_executable(e, &models[*k].0, &lowered[*k][0].unspecified, sink);
            code = 1;
        }
    }
    if code != 0 {
        return Err(ExitCode::from(code));
    }
    Ok(Lowered { programs: cobaltite_ir::join(lowered), sources, texts, ids, models })
}

/// Warnings of `check` which a command that executes or translates the program gives too, as it goes on: the SQLCA is moved as a
/// whole or passed on, though the copy can be asked for fields which are not filled (docs/using/input/sql.md); and VALUE OF FILE-ID
/// overrides the name in ASSIGN (docs/using/file-id.md); and the program shows the digits of a RETURN-CODE whose size is not told
/// (docs/using/directives.md); and a program does nothing, or lacks a header which is in a comment, though it may
/// be meant otherwise, as the text before the program in a source which does not start the run (docs/using/source-units.md).
pub fn warn_as_check(model: &Model, file: &Path, sink: &mut Sink) {
    use cobaltite_cli::semantic;
    for (_, id, node, text) in semantic::issues(model).filter(|(_, id, _, _)| [ids::SQL_SQLCA_NOT_FILLED, ids::FILES_ID_OVERRIDES, ids::LAYOUT_RETURN_CODE, ids::PROGRAM_DOES_NOTHING, ids::PROGRAM_LOST_HEADER, ids::PROGRAM_LOST_TEXT].contains(id)) {
        sink.warning(&format!("{}: warning: {text}", semantic::place(file, node)), "uncertain", id, text, |p| p.node(file, node));
    }
}

/// [MF] The text before the first unit of a source which does not start the run ([`model_of`]), where that source is refused for another
/// reason, which can come from it: a class behind it lacks the CLASS-CONTROL there.
pub fn warn_of_text(model: &Model, file: &Path, sink: &mut Sink) {
    use cobaltite_cli::semantic;
    for (_, id, node, text) in semantic::issues(model).filter(|(certainty, id, _, _)| *id == ids::PROGRAM_LOST_TEXT && *certainty == cobaltite_semantics::Certainty::Unsure) {
        sink.warning(&format!("{}: warning: {text}", semantic::place(file, node)), "uncertain", id, text, |p| p.node(file, node));
    }
}

/// [MF] What the manual has the compiler report as an error, and with what result: a warning, as the program is executed. `check`
/// has it as a problem.
pub fn tell_reported<'e>(errors: impl Iterator<Item = &'e cobaltite_ir::Error>, file: &Path, sink: &mut Sink) {
    for e in errors {
        let line = format!("{}:{}:{}: warning: {}", place(file, &e.position), e.position.line, e.position.column, e.text);
        sink.warning(&line, "uncertain", ids::MOVES_NOT_INTEGER, &e.text, |p| json::ir_position(p, file, &e.position));
    }
}

/// Why the programs of `file` cannot be executed. A point which the policy refuses has the kind `unspecified`, with its
/// code as the ID.
fn not_executable(e: &cobaltite_ir::Error, file: &Path, policy: &cobaltite_rules::unspecified::Policy, sink: &mut Sink) {
    let line = format!("{}:{}", place(file, &e.position), e);
    match e.code().and_then(|code| cobaltite_cli::unspecified::refusal_of(code, policy)) {
        Some((point, level)) => sink.made(&line, true, |p| cobaltite_cli::unspecified::refused(point, level, &e.text, json::ir_position(p, file, &e.position))),
        None => sink.error(&line, "not-executable", ids::RUN_NOT_EXECUTABLE, &e.text, |p| json::ir_position(p, file, &e.position)),
    }
}

/// The points of behaviour no manual settles which the policy accepted when the programs of `file` were
/// lowered: a warning of kind `unspecified` each, once for the file (docs/using/json.md, "Behaviour no manual
/// settles").
fn accepted_points(programs: &[Program], file: &Path, sink: &mut Sink) {
    accepted_notices(programs.iter().flat_map(|p| &p.unspecified_notices), file, sink);
}

/// The same for these notices.
fn accepted_notices<'n>(notices: impl Iterator<Item = &'n cobaltite_rules::unspecified::Notice>, file: &Path, sink: &mut Sink) {
    use cobaltite_rules::unspecified::Decision;
    let mut seen = std::collections::HashSet::new();
    for notice in notices.filter(|n| seen.insert(n.code.clone())) {
        match sink {
            Sink::Text => eprintln!("{}: warning: {}", file.display(), notice.text),
            Sink::Json(paths, found) => {
                let decision = Decision::Accept { value: &notice.value, notice: notice.clone() };
                found.push(cobaltite_cli::unspecified::diagnostic(&decision, serde_json::json!({ "file": paths.name(&file.to_string_lossy()) })));
            }
        }
    }
}

pub fn description(path: &Path) -> Result<Description, ExitCode> {
    Description::read(path).map_err(|e| {
        eprintln!("{e}");
        ExitCode::from(2)
    })
}

/// Tells what is in the description, but was not needed.
pub fn report_unused(d: &Described, sink: &mut Sink) {
    for what in d.unused() {
        sink.note(&format!("{}: not used: {what}", d.description().name), "unused", ids::RUN_UNUSED, &format!("{}: {what}", d.description().name));
    }
}

/// `ORDERS/EAST`: a queue and its sub-queues.
pub fn names(text: &str) -> Result<Names, String> {
    cobaltite_mcs::queue_names(text)
}

/// The message control system which a description has.
/// Its messages are in `encoding`, that in which the source of the programs is read.
pub fn described_system(d: &Description, encoding: Option<&str>) -> Result<Option<Local>, ExitCode> {
    d.communication(&cobaltite_interp::now, encoding).map_err(|e| {
        eprintln!("{e}");
        ExitCode::from(2)
    })
}

/// Tells what became of messages which nobody got.
pub fn report_left(system: Option<&Local>, sink: &mut Sink) {
    system.iter().flat_map(|s| s.left()).for_each(|what| sink.note(&format!("not used: {what}"), "unused", ids::RUN_UNUSED, &what.to_string()));
}

pub fn cmd_ir(o: &Options) -> ExitCode {
    match lowered(o) {
        Ok(all) => {
            all.programs.iter().for_each(|p| print!("{p}"));
            ExitCode::SUCCESS
        }
        Err(code) => code,
    }
}

/// The return code of the run where the system takes all of it, as Windows does and `ExitCode` cannot give.
static ENDED: std::sync::OnceLock<i32> = std::sync::OnceLock::new();

/// What the system keeps of a return code: on Windows the number, elsewhere its low 8 bits.
fn kept(code: i32) -> i32 {
    if cfg!(windows) { code } else { i32::from(code as u8) }
}

/// The end of a run with this return code.
fn ends(code: i32) -> ExitCode {
    if cfg!(windows) {
        let _ = ENDED.set(code);
    }
    ExitCode::from(code as u8)
}

/// The number with which the process has to end, where `ExitCode` cannot give it. Asked at the very end, when all is closed.
pub fn ended() -> Option<i32> {
    ENDED.get().copied()
}

pub fn cmd_run(o: &Options) -> ExitCode {
    run(o).unwrap_or_else(|code| code)
}

fn run(o: &Options) -> Result<ExitCode, ExitCode> {
    let mut described = match o.inputs.as_slice() {
        [] => None,
        // With --json the SQL statements are kept for the summary of the document.
        [one] if o.json => Some(Described::recording(with_transactions(o, description(one)?)?)),
        [one] => Some(Described::new(with_transactions(o, description(one)?)?)),
        _ => {
            eprintln!("run takes only one --input.");
            return Err(ExitCode::from(2));
        }
    };
    if described.is_some() && o.switches.is_some() {
        eprintln!("With --input the switches are in that file, so --switches cannot be used.");
        return Err(ExitCode::from(2));
    }
    if described.is_some() && !o.arguments.is_empty() {
        eprintln!("With --input the arguments are in that file, so there cannot be any after --.");
        return Err(ExitCode::from(2));
    }
    let wrong = |e: String| {
        eprintln!("{e}");
        ExitCode::from(2)
    };
    // The messages of the description are made when the encoding of the programs is known, after they are lowered.
    let has_described_one = described.as_ref().is_some_and(|d| d.description().communication.is_some());
    let mut remote = None;
    let mut local = match &o.mcs {
        Some(_) if has_described_one => return Err(wrong("The description of the input has communication already, so --mcs cannot be used.".into())),
        Some(address) if crate::mcs::is_address(address) => {
            remote = Some(Remote::connect(address, o.started.clone()).map_err(wrong)?);
            None
        }
        Some(file) => {
            let configuration = Configuration::read(Path::new(file)).map_err(|e| wrong(e.to_string()))?;
            Some(Local::new(&configuration, moment(&cobaltite_interp::now()), o.started.clone()).map_err(wrong)?)
        }
        None if o.started.is_some() => return Err(wrong("--started-by needs --mcs.".into())),
        None => None,
    };
    if described.is_some() && o.debugging {
        eprintln!("With --input this is in that file, as debugging = true, so --debugging cannot be used.");
        return Err(ExitCode::from(2));
    }
    let mut sink = Sink::new(o.json, o.project.as_deref());
    // The agent of coverage: --coverage[=<file>], or COBALTITE_COVERAGE.
    let agent = match &o.coverage {
        Some(path) => Some(crate::coverage::Agent { destfile: path.to_string_lossy().into_owned(), append: true, session: crate::coverage::Agent::from_env().and_then(|a| a.session), output: None, address: "127.0.0.1:6300".into() }),
        None => crate::coverage::Agent::from_env(),
    };
    if agent.is_some() && crate::flow_trace::file().is_some() {
        return Err(wrong("COBALTITE_FLOW_TRACE cannot be used with --coverage or COBALTITE_COVERAGE: a run records the one or the other.".into()));
    }
    let all = match lowered_with(o, agent.is_some(), &mut sink) {
        Ok(all) => all,
        // Not executed, as a source has mistakes.
        Err(code) if o.json && code == ExitCode::from(1) => return run_document(o, sink, None, None, &[], &[]),
        Err(code) => return Err(code),
    };
    warn_as_first(&all, &mut sink);
    warn_of_library(&all, described.as_ref().map(Described::description), &mut sink);
    report_assumed(&all, &mut sink);
    if let Some(file) = crate::flow_trace::reads_file() {
        return crate::flow_trace::write_reads(&file, &all).map(|()| ExitCode::SUCCESS).map_err(|e| wrong(format!("{}: {e}", file.display())));
    }
    if let (true, Some(d)) = (has_described_one, &described) {
        let encoding = all.programs.first().and_then(|p| p.source_encoding.as_deref());
        local = described_system(d.description(), encoding)?;
    }
    // The server of output=tcpserver listens before the program starts, or nothing runs.
    let mut listener = match &agent {
        Some(a) if a.output.as_deref() == Some("tcpserver") => match crate::coverage::listen(&a.address) {
            Ok(l) => Some(l),
            Err(e) => {
                complain(&e);
                return Err(ExitCode::from(2));
            }
        },
        _ => None,
    };
    // With --json what the program writes goes into the document.
    let (mut written, mut written_errors) = (Vec::new(), Vec::new());
    // So does what a command writes which the name of a file starts (BKFHFHNAMES013).
    let _kept = o.json.then(cobaltite_runtime::pipes::keep_output);
    // Whoever looks at a terminal wants to see every line at once.
    let stdout = std::io::stdout().lock();
    let mut out: Box<dyn Write + '_> = if o.json {
        Box::new(&mut written)
    } else if stdout.is_terminal() {
        Box::new(Characters::new(stdout))
    } else {
        Box::new(BufWriter::new(stdout))
    };
    let stderr = std::io::stderr();
    let mut errors: Box<dyn Write + '_> = if o.json {
        Box::new(&mut written_errors)
    } else if stderr.is_terminal() {
        Box::new(Characters::new(stderr))
    } else {
        Box::new(stderr)
    };
    let mut input = std::io::stdin().lock();
    let mut console = (!o.json && std::io::stdin().is_terminal() && std::io::stdout().is_terminal()).then(cobaltite_console::Console::default);
    let mcs = match &mut remote {
        Some(r) => Some(r as &mut dyn Control),
        None => local.as_mut().map(|l| l as &mut dyn Control),
    };
    let world = World { input: &mut input, out: &mut out, errors: &mut errors, now: &cobaltite_interp::now, switches: o.switches.clone().unwrap_or_default(), arguments: o.arguments.clone(), debugging: o.debugging, mcs, described: described.as_mut(), terminal: console.as_mut().map(|c| c as &mut dyn Terminal) };
    let mut counts = cobaltite_interp::Coverage::default();
    let recorded = crate::flow_trace::file();
    let mut flow = cobaltite_interp::Flow::default();
    let result = match &agent {
        Some(a) if listener.is_some() => {
            let listener = listener.take().expect("listening");
            // The counts may be dumped over TCP while the program runs (`cobaltite coverage dump`).
            let shared = std::sync::Arc::new(std::sync::Mutex::new(counts));
            let stop = std::sync::atomic::AtomicBool::new(false);
            let meta = crate::coverage::dumpable(&all.programs, &all.sources, &all.texts, &all.ids);
            let session = a.session.clone();
            let r = std::thread::scope(|scope| {
                let serve = scope.spawn(|| {
                    crate::coverage::serve_tcp(listener, &stop, |command| {
                        let mut cov = shared.lock().unwrap();
                        let doc = crate::coverage::dumped(&meta, &cov, session.as_deref());
                        if command == "dump-reset" {
                            for c in cov.counts.iter_mut() {
                                c.fill(0);
                            }
                            cov.vectors.iter_mut().for_each(|v| v.clear());
                        }
                        serde_json::to_string(&doc).unwrap_or_default().into_bytes()
                    });
                });
                let r = cobaltite_interp::run_counted_shared(&all.programs, world, &shared);
                stop.store(true, std::sync::atomic::Ordering::Relaxed);
                let _ = serve.join();
                r
            });
            counts = shared.lock().unwrap().clone();
            r
        }
        Some(_) => cobaltite_interp::run_counted(&all.programs, world, &mut counts),
        None if recorded.is_some() => cobaltite_interp::run_recording(&all.programs, world, crate::flow_trace::report_places(&all), &mut flow),
        None => cobaltite_interp::run_in(&all.programs, world),
    };
    drop(console);
    if let Some(file) = &recorded {
        if let Err(e) = crate::flow_trace::write(file, &all, &flow) {
            complain(&format!("{}: {e}", file.display()));
        }
    }
    // The points of behaviour no manual settles which the run reached and accepted.
    let reached = cobaltite_interp::reached();
    // Also after a failure, as JaCoCo writes at the end of the run, whatever its end.
    if let Some(agent) = &agent {
        let counted = crate::coverage::counted(&all.programs, &all.sources, &all.texts, &all.ids, &counts, agent.session.as_deref());
        if let Err(e) = crate::coverage::write(&agent.path(), counted, agent.append) {
            complain(&format!("{}: {e}", agent.path().display()));
        }
    }
    // What it displayed before comes first.
    let _ = out.flush();
    drop((out, errors));
    if let (Err(e), false) = (&result, o.json) {
        complain(&all.explained(e));
    }
    if !o.json {
        // After what the program wrote (docs/unspecified-behaviour.md, "JSON").
        cobaltite_cli::unspecified::lines(&reached).iter().for_each(|l| eprintln!("{l}"));
    }
    tell_of_run(&all, &reached, &mut sink);
    // What the program asked for of its SQL and did not get, as the traces of SET TRACELEVEL.
    for what in cobaltite_interp::description::sql::take_warnings() {
        sink.warning(&format!("warning: {what}"), "not-done", ids::RUN_NOT_DONE, what, |_| serde_json::Value::Null);
    }
    described.iter().for_each(|d| report_unused(d, &mut sink));
    report_left(local.as_ref(), &mut sink);
    if o.json {
        return run_document(o, sink, Some((&all, &result, &reached)), described.as_ref(), &written, &written_errors);
    }
    Ok(result.map_or_else(|f| ExitCode::from(f.status() as u8), ends))
}

/// The points of behaviour no manual settles which a run reached, with the program and the position.
type Reached = cobaltite_rules::unspecified::Notices<(usize, Position)>;

/// The document of `run --json` (docs/using/json.md). Without `ran` nothing was executed, as a source
/// has mistakes.
fn run_document(o: &Options, sink: Sink, ran: Option<(&Lowered, &Result<i32, Failure>, &Reached)>, described: Option<&Described>, written: &[u8], written_errors: &[u8]) -> Result<ExitCode, ExitCode> {
    let Sink::Json(paths, mut diagnostics) = sink else { unreachable!("run_document is only for --json") };
    diagnostics.splice(0..0, crate::reading::settings_diagnostics());
    let files = inputs(o, 0)?;
    let (end, return_code, failure, exit) = match ran {
        None => ("not-run", None, None, i32::from(json::exit::FOUND)),
        Some((_, Ok(code), _)) => ("returned", Some(*code), None, kept(*code)),
        Some((all, Err(f), _)) => {
            let (end, position) = match f {
                Failure::Program { program, position, .. } => ("error", all.json_position(&paths, *program, position)),
                Failure::Input(_) => ("input", serde_json::Value::Null),
                // The end of the run closed a pipe, whose command failed (UFI020).
                Failure::Output(_) if f.id().is_some() => ("error", serde_json::Value::Null),
                Failure::Output(_) => ("output", serde_json::Value::Null),
            };
            let text = match f {
                Failure::Program { text, .. } => text.clone(),
                other => other.to_string(),
            };
            (end, None, Some(serde_json::json!({ "text": text, "id": f.id(), "position": position })), f.status())
        }
    };
    let mut document = serde_json::Map::new();
    document.insert("version".into(), json::VERSION.into());
    document.insert("command".into(), "run".into());
    document.insert("files".into(), files.iter().map(|f| paths.name(&f.to_string_lossy())).collect());
    document.insert("diagnostics".into(), diagnostics.into());
    document.insert("end".into(), end.into());
    document.insert("return_code".into(), return_code.into());
    document.insert("failure".into(), failure.into());
    let unspecified = match ran {
        Some((all, _, reached)) => cobaltite_cli::unspecified::reached(reached, |(program, position)| all.json_position(&paths, *program, position)),
        None => serde_json::Value::Array(Vec::new()),
    };
    document.insert("unspecified".into(), unspecified);
    let sql = match (ran, described) {
        (Some((all, _, _)), Some(d)) => sql_summary(all, &paths, d),
        _ => serde_json::Value::Null,
    };
    document.insert("sql".into(), sql);
    json::written(&mut document, "output", written);
    json::written(&mut document, "errors", written_errors);
    document.insert("exit".into(), exit.into());
    json::print(&serde_json::Value::Object(document)).map_err(|_| ExitCode::from(json::exit::IO))?;
    // The program ended with a return code, or its exit is that of an error (`Failure::status`).
    Ok(return_code.map_or(ExitCode::from(exit as u8), ends))
}

/// What the EXEC SQL statements which were executed ended with, for `run --json` (docs/using/json.md):
/// how many ended with each SQLCODE and SQLSTATE, as the program got them, and the last one with
/// an error, SQLCODE below 0. `null` if none was executed.
fn sql_summary(all: &Lowered, paths: &json::Paths, d: &Described) -> serde_json::Value {
    let statements = d.statements();
    if statements.is_empty() {
        return serde_json::Value::Null;
    }
    let mut counts = std::collections::BTreeMap::<(Option<i32>, Option<&str>), usize>::new();
    let mut last_error = serde_json::Value::Null;
    for s in statements {
        let ending = s.ending.as_ref();
        *counts.entry((ending.map(|e| e.code), ending.and_then(|e| e.state.as_deref()))).or_default() += 1;
        if let Some(e) = ending.filter(|e| e.code < 0) {
            let position = all.json_position(paths, s.program, &s.position);
            last_error = serde_json::json!({ "sqlcode": e.code, "sqlstate": e.state, "message": e.message, "statement": s.text, "position": position });
        }
    }
    let codes: Vec<_> = counts.into_iter().map(|((code, state), count)| serde_json::json!({ "sqlcode": code, "sqlstate": state, "count": count })).collect();
    serde_json::json!({ "executed": statements.len(), "codes": codes, "last_error": last_error })
}

/// The description, with the programs of the transactions of `cobaltite.toml` and of
/// `--transaction` which it does not have itself.
fn with_transactions(o: &Options, mut d: Description) -> Result<Description, ExitCode> {
    let Some(cics) = d.cics.as_mut() else { return Ok(d) };
    if let Some(folder) = &o.project {
        let project = Project::open(folder).map_err(|e| {
            complain(&format!("{}: {e}", folder.join(cobaltite_project::FILE_NAME).display()));
            ExitCode::from(2)
        })?;
        for (id, program) in &project.config().cics.transactions {
            cics.transactions.entry(id.to_uppercase()).or_insert_with(|| program.to_uppercase());
        }
    }
    for (id, program) in &o.transactions {
        cics.transactions.entry(id.clone()).or_insert_with(|| program.clone());
    }
    Ok(d)
}

/// The line endings of a file read, which USR001 (Micro Focus) or USR002 decides (T0411): told to `sink`;
/// `false` if refused, when nothing of the file may be executed, translated or told.
pub(crate) fn line_endings_decided(file: &Path, bytes: &cobaltite_core::sources::SourceBytes, rules: &Rules, tree: Option<&Rc<Tree>>, directives: &cobaltite_semantics::Directives, sink: &mut Sink) -> bool {
    let terminal = tree.is_some_and(|t| cobaltite_semantics::names_terminal_format(t, directives));
    let found = cobaltite_ir::line_endings::line_endings(bytes, rules, terminal);
    for e in &found.refused {
        let line = format!("{}:{}", place(file, &e.position), e);
        match e.code().and_then(|code| cobaltite_cli::unspecified::refusal_of(code, &rules.unspecified)) {
            Some((point, level)) => sink.made(&line, true, |p| cobaltite_cli::unspecified::refused(point, level, &e.text, json::ir_position(p, file, &e.position))),
            None => unreachable!("a refusal of USR001 or USR002 names it"),
        }
    }
    if !found.refused.is_empty() {
        return false;
    }
    for (notice, at) in &found.accepted {
        let line = format!("{}:{}:{}: warning: {}", place(file, at), at.line, at.column, notice.text);
        sink.made(&line, false, |p| cobaltite_cli::unspecified::noticed(notice, json::ir_position(p, file, at)));
    }
    for w in &found.warnings {
        let line = format!("{}:{}:{}: warning: {}", place(file, &w.position), w.position.line, w.position.column, w.text);
        sink.warning(&line, "source", ids::SOURCE_LONE_CR, &w.text, |p| json::ir_position(p, file, &w.position));
    }
    true
}
