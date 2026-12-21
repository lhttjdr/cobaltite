//! How `check` and `lint` read a file: by the options of the command line, or with `--project`
//! by the settings of the project for that file (docs/project.md), and the settings of the linter
//! for it (docs/lint.md).

use std::path::Path;
use std::sync::Arc;

use cobaltite_api::SqlPrecompiler;
use cobaltite_backend::session::{self, Session};
use cobaltite_copybooks::Precompiler;
use cobaltite_lint::Settings;
use cobaltite_parser::{CobolParser, Dialect, ParseResults};
use cobaltite_project::Project;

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
}

/// What went wrong, told, and the exit code.
pub struct Failed(pub String, pub u8);

impl Reading {
    /// With grammars and a configuration which several threads share, and `need_schema` for lint
    /// when it needs the database. With a project, the grammars of its backend are used instead.
    pub fn shared(o: &Options, grammars: Arc<Grammars>, config: ParserConfig, need_schema: bool) -> Result<Reading, Failed> {
        let schema = if need_schema { crate::schema::open(o)? } else { None };
        let Some(folder) = &o.project else {
            return CobolParser::with_grammars(config, grammars).map(|p| Reading::Options(p, schema)).map_err(|e| Failed(e.to_string(), 2));
        };
        Reading::with_project(folder, schema)
    }

    fn with_project(folder: &std::path::PathBuf, schema: Option<Box<dyn cobaltite_lint::Schema>>) -> Result<Reading, Failed> {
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
        Ok(Reading::Project(project, Session::default(), schema))
    }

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
                };
                let lint = crate::lint::settings(&[], &[], &[], &o.lint_rules).map_err(|e| Failed(e, 2))?;
                Ok(Read { results, syntax: o.syntax, strict: o.strict, semantics, lint })
            }
            Reading::Project(project, session, _) => {
                let full = crate::run::full_name(file);
                let mut settings = project.settings_for(Path::new(&*full));
                // Those of the command line come after those of the project.
                if !o.precompiler_options.is_empty() {
                    settings.precompiler_options.push(o.precompiler_options.clone());
                }
                // FORMAT=VARIABLE of them may give the format (Project::imply_format).
                project.imply_format(Path::new(&*full), &mut settings);
                let wrong = |e: cobaltite_api::ApiError| io(e.message);
                let checking = session.checking(&full, &settings).map_err(wrong)?;
                let results = checking.parser.parse_text(Some(file), &checking.text);
                // Those of the project, then those of --transaction which it does not have, as for run.
                let mut transactions: std::collections::HashMap<String, String> = project.config().cics.transactions.iter().map(|(id, program)| (id.to_uppercase(), program.to_uppercase())).collect();
                for (id, program) in &o.transactions {
                    transactions.entry(id.clone()).or_insert_with(|| program.clone());
                }
                let semantics = cobaltite_semantics::Options {
                    rules: session::rules(&settings).map_err(wrong)?,
                    initialized: checking.syntax.name == "GC",
                    hirdb: settings.sql == SqlPrecompiler::HiRdb,
                    pro_cobol: settings.sql == SqlPrecompiler::Oracle,
                    open_esql: settings.sql == SqlPrecompiler::OpenEsql,
                    oracle: session::oracle(&settings).map_err(wrong)?,
                    transactions: Arc::new(transactions),
                    directives: session::directives(&settings).map_err(wrong)?,
                    byte_order_mark: cobaltite_core::util::has_byte_order_mark(file),
                };
                let lint = crate::lint::settings(&project.lint_sources_for(Path::new(&*full)), &project.lint_for(Path::new(&*full)), &project.lint_options_for(Path::new(&*full)), &o.lint_rules).map_err(|e| Failed(e, 2))?;
                Ok(Read { results, syntax: checking.syntax, strict: settings.strict, semantics, lint })
            }
        }
    }
}
