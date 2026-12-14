//! `cobaltite run` and `cobaltite ir`: executes programs.

use std::io::{BufWriter, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::Arc;

use cobaltite_backend::session::{self, Session};
use cobaltite_core::data::TokenRef;
use cobaltite_core::trees::Tree;
use cobaltite_interp::description::Description;
use cobaltite_interp::{Described, Failure, World};
use cobaltite_ir::{Position, Program};
use cobaltite_parser::CobolParser;
use cobaltite_project::Project;
use cobaltite_rules::Rules;
use cobaltite_semantics::Model;

use crate::terminal::{complain, Characters};
use crate::{executing_parser, inputs, report_messages, Options};

/// Programs which can be executed.
pub struct Lowered {
    pub programs: Vec<Program>,
    /// The file of each.
    sources: Vec<PathBuf>,
    /// Those of each file, with the same programs in the same order.
    pub models: Vec<(PathBuf, Model)>,
    /// Of each file.
    rules: Vec<Arc<Rules>>,
}

impl Lowered {
    /// `file:line:column`
    pub fn place(&self, program: usize, p: &Position) -> String {
        format!("{}:{}:{}", place(&self.sources[program], p), p.line, p.column)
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

/// Without the current folder, if it is in there.
fn from_here(file: &str) -> String {
    let here = std::env::current_dir().ok();
    let rest = here.as_ref().and_then(|h| Path::new(file).strip_prefix(h).ok());
    rest.map_or_else(|| file.to_string(), |r| r.display().to_string())
}

/// The sources are read as the options say, or as a project does.
enum Reader<'a> {
    Options(&'a Options, CobolParser),
    Project(Project, Session),
}

/// A source without mistakes.
struct Source {
    tree: Rc<Tree>,
    rules: Arc<Rules>,
    /// Whether the file is in UTF-8.
    utf8: bool,
}

impl Reader<'_> {
    fn new(o: &Options) -> Result<Reader<'_>, ExitCode> {
        let wrong = |e: String| {
            complain(&e);
            ExitCode::from(2)
        };
        let Some(folder) = &o.project else {
            if !o.storage_known {
                return Err(wrong(format!("The storage rules of {} are not known.", o.syntax.title)));
            }
            return Ok(Reader::Options(o, executing_parser(o).map_err(wrong)?));
        };
        if !folder.is_dir() {
            return Err(wrong(format!("{}: not a folder", folder.display())));
        }
        let project = Project::open(folder);
        let project = project.map_err(|e| wrong(format!("{}: {e}", folder.join(cobaltite_project::FILE_NAME).display())))?;
        Ok(Reader::Project(project, Session::default()))
    }

    /// Reports the mistakes.
    fn read(&mut self, file: &Path) -> Result<Option<Source>, ExitCode> {
        match self {
            Reader::Options(o, parser) => {
                let results = parser.parse_file(file).map_err(|e| {
                    complain(&format!("{}: {e}", file.display()));
                    ExitCode::from(3)
                })?;
                report_messages(file, &results);
                let Some(tree) = results.tree.as_ref().filter(|_| results.valid) else {
                    complain(&format!("Could not parse {}", file.display()));
                    return Ok(None);
                };
                if o.strict && !o.syntax.check(&results.dialect_uses, Some(tree)).is_empty() {
                    return Ok(None);
                }
                let encoding = cobaltite_core::util::source_encoding().unwrap_or_default();
                Ok(Some(Source { tree: tree.clone(), rules: o.rules.clone(), utf8: is_utf8(&encoding) }))
            }
            Reader::Project(project, session) => {
                let full = std::path::absolute(file).unwrap_or_else(|_| file.to_path_buf());
                let full = cobaltite_core::sources::canonical_name(&full);
                let settings = project.settings_for(Path::new(&*full));
                let failed = |e: cobaltite_api::ApiError| {
                    complain(&e.message);
                    ExitCode::from(3)
                };
                let rules = session::rules(&settings).map_err(failed)?;
                let outcome = session.outcome(&full, &settings).map_err(failed)?;
                let told = |(token, text): &(Option<TokenRef>, String)| match token.as_ref().map(|t| t.start()) {
                    Some(p) => {
                        let name = p.resource().map_or_else(|| file.display().to_string(), |r| from_here(r));
                        format!("{name}:{}:{}: {text}", p.linenumber, p.position_in_line)
                    }
                    None => format!("{}: {text}", file.display()),
                };
                outcome.errors.iter().for_each(|e| complain(&told(e)));
                outcome.warnings.iter().for_each(|w| eprintln!("{}", told(w)));
                let Some(tree) = outcome.tree.filter(|_| outcome.accepted) else {
                    complain(&format!("Could not parse {}", file.display()));
                    return Ok(None);
                };
                Ok(Some(Source { tree, rules, utf8: is_utf8(&settings.encoding) }))
            }
        }
    }
}

fn is_utf8(encoding: &str) -> bool {
    matches!(encoding.trim().to_lowercase().as_str(), "" | "utf-8" | "utf8")
}

/// Tells on which rules it depends what the program does.
pub fn report_assumed(all: &Lowered) {
    let rules = all.rules.iter().flat_map(|r| r.assumed());
    let mut all: Vec<&str> = rules.filter(|k| k.starts_with("run.") || k.starts_with("storage.")).collect();
    all.sort();
    all.dedup();
    if !all.is_empty() {
        eprintln!("What the program does may depend on rules which are only assumed: {}", all.join(", "));
    }
}

/// Reports whatever is not supported.
pub fn lowered(o: &Options) -> Result<Lowered, ExitCode> {
    let mut reader = Reader::new(o)?;
    let files = inputs(o, 0)?;
    let (mut lowered, mut sources, mut models, mut all_rules) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut code = 0;
    for file in &files {
        let Some(Source { tree, rules, utf8 }) = reader.read(file)? else {
            code = 1;
            continue;
        };
        let model = cobaltite_semantics::analyze(&tree, cobaltite_semantics::Options { rules: rules.clone(), ..Default::default() });
        match cobaltite_ir::lower(&model, cobaltite_ir::Options { rules: rules.clone(), utf8 }) {
            Ok(programs) => {
                sources.extend(programs.iter().map(|_| file.clone()));
                lowered.push(programs);
                models.push((file.clone(), model));
                all_rules.push(rules);
            }
            Err(errors) => {
                for e in errors {
                    complain(&format!("{}:{}", place(file, &e.position), e));
                }
                code = 1;
            }
        }
    }
    if code != 0 {
        return Err(ExitCode::from(code));
    }
    Ok(Lowered { programs: cobaltite_ir::join(lowered), sources, models, rules: all_rules })
}

pub fn description(path: &Path) -> Result<Description, ExitCode> {
    Description::read(path).map_err(|e| {
        eprintln!("{e}");
        ExitCode::from(2)
    })
}

/// Tells what is in the description, but was not needed.
pub fn report_unused(d: &Described) {
    for what in d.unused() {
        eprintln!("{}: not used: {what}", d.description().name);
    }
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

pub fn cmd_run(o: &Options) -> ExitCode {
    run(o).unwrap_or_else(|code| code)
}

fn run(o: &Options) -> Result<ExitCode, ExitCode> {
    let mut described = match o.inputs.as_slice() {
        [] => None,
        [one] => Some(Described::new(description(one)?)),
        _ => {
            eprintln!("run takes only one --input.");
            return Err(ExitCode::from(2));
        }
    };
    if described.is_some() && o.switches.is_some() {
        eprintln!("With --input the switches are in that file, so --switches cannot be used.");
        return Err(ExitCode::from(2));
    }
    if described.is_some() && o.debugging {
        eprintln!("With --input this is in that file, as debugging = true, so --debugging cannot be used.");
        return Err(ExitCode::from(2));
    }
    let all = lowered(o)?;
    report_assumed(&all);
    // Whoever looks at a terminal wants to see every line at once.
    let stdout = std::io::stdout().lock();
    let mut out: Box<dyn Write> = if stdout.is_terminal() { Box::new(Characters::new(stdout)) } else { Box::new(BufWriter::new(stdout)) };
    let stderr = std::io::stderr();
    let mut errors: Box<dyn Write> = if stderr.is_terminal() { Box::new(Characters::new(stderr)) } else { Box::new(stderr) };
    let mut input = std::io::stdin().lock();
    let world = World { input: &mut input, out: &mut out, errors: &mut errors, now: &cobaltite_interp::now, switches: o.switches.clone().unwrap_or_default(), debugging: o.debugging, described: described.as_mut() };
    let result = cobaltite_interp::run_in(&all.programs, world);
    // What it displayed before comes first.
    let _ = out.flush();
    if let Err(e) = &result {
        complain(&all.explained(e));
    }
    described.iter().for_each(report_unused);
    Ok(result.map_or(ExitCode::from(3), |code| ExitCode::from(code as u8)))
}
