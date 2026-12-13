//! `cobaltite run` and `cobaltite ir`: executes programs.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use cobaltite_interp::description::Description;
use cobaltite_interp::{Described, Failure, World};
use cobaltite_ir::{Position, Program};
use cobaltite_rules::Rules;
use cobaltite_semantics::Model;

use crate::{inputs, make_parser, report_messages, Options};

/// Programs which can be executed.
pub struct Lowered {
    pub programs: Vec<Program>,
    /// The file of each.
    sources: Vec<PathBuf>,
    /// Those of each file, with the same programs in the same order.
    pub models: Vec<(PathBuf, Model)>,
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
    p.file.as_deref().map_or_else(|| file.display().to_string(), str::to_string)
}

/// Tells on which rules it depends what the program does.
pub fn report_assumed(rules: &Rules) {
    let all: Vec<&str> = rules.assumed().filter(|k| k.starts_with("run.") || k.starts_with("storage.")).collect();
    if !all.is_empty() {
        eprintln!("What the program does may depend on rules which are only assumed: {}", all.join(", "));
    }
}

/// Reports whatever is not supported.
pub fn lowered(o: &Options) -> Result<Lowered, ExitCode> {
    if !o.storage_known {
        eprintln!("The storage rules of {} are not known.", o.syntax.title);
        return Err(ExitCode::from(2));
    }
    let files = inputs(o, 0)?;
    let parser = make_parser(o, false).map_err(|e| {
        eprintln!("{}", e);
        ExitCode::from(2)
    })?;
    let utf8 = cobaltite_core::util::source_encoding().is_none_or(|e| matches!(e.to_lowercase().as_str(), "utf-8" | "utf8"));
    let (mut lowered, mut sources, mut models) = (Vec::new(), Vec::new(), Vec::new());
    let mut code = 0;
    for file in &files {
        let results = parser.parse_file(file).map_err(|e| {
            eprintln!("{}: {}", file.display(), e);
            ExitCode::from(3)
        })?;
        report_messages(file, &results);
        let Some(tree) = results.tree.as_ref().filter(|_| results.valid) else {
            eprintln!("Could not parse {}", file.display());
            code = 1;
            continue;
        };
        if o.strict && !o.syntax.check(&results.dialect_uses, Some(tree)).is_empty() {
            code = 1;
            continue;
        }
        let model = cobaltite_semantics::analyze(tree, cobaltite_semantics::Options { rules: o.rules.clone(), ..Default::default() });
        match cobaltite_ir::lower(&model, cobaltite_ir::Options { rules: o.rules.clone(), utf8 }) {
            Ok(programs) => {
                sources.extend(programs.iter().map(|_| file.clone()));
                lowered.push(programs);
                models.push((file.clone(), model));
            }
            Err(errors) => {
                for e in errors {
                    eprintln!("{}:{}", place(file, &e.position), e);
                }
                code = 1;
            }
        }
    }
    if code != 0 {
        return Err(ExitCode::from(code));
    }
    Ok(Lowered { programs: cobaltite_ir::join(lowered), sources, models })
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
    let all = lowered(o)?;
    report_assumed(&o.rules);
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let mut input = std::io::stdin().lock();
    let errors = &mut std::io::stderr();
    let world = World { input: &mut input, out: &mut out, errors, now: &cobaltite_interp::now, described: described.as_mut() };
    let result = cobaltite_interp::run_in(&all.programs, world);
    // What it displayed before comes first.
    let _ = out.flush();
    if let Err(e) = &result {
        eprintln!("{}", all.explained(e));
    }
    described.iter().for_each(report_unused);
    Ok(result.map_or(ExitCode::from(3), |code| ExitCode::from(code as u8)))
}
