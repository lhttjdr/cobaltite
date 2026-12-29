//! `cobaltite sql`: finds the SQL which programs put together, by executing
//! them.

use std::io::sink;
use std::path::Path;
use std::process::ExitCode;
use std::rc::Rc;

use cobaltite_api::ExecutedSql;
use cobaltite_core::trees::Tree;
use cobaltite_interp::{Described, Statement, World};
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_semantics::dataflow::{self, Context, DataFlow, Executed, StoreKind, Transfer};
use cobaltite_semantics::flow::StepKind;
use cobaltite_semantics::{text_of, Model, Program};

use crate::run::{description, full_name, lowered, report_assumed, report_unused, warn_as_first, Lowered};
use crate::terminal::complain;
use crate::{parser_with, semantic, Options};

pub fn cmd_sql(o: &Options) -> ExitCode {
    sql(o).unwrap_or_else(|code| code)
}

/// What happened with an input.
struct Run {
    name: String,
    statements: Vec<Statement>,
}

fn sql(o: &Options) -> Result<ExitCode, ExitCode> {
    if o.inputs.is_empty() {
        eprintln!("sql needs at least one --input, see docs/using/input/README.md.");
        return Err(ExitCode::from(2));
    }
    let mut descriptions = o.inputs.iter().map(|p| description(p)).collect::<Result<Vec<_>, _>>()?;
    // They are told apart by their names.
    let names: Vec<String> = descriptions.iter().map(|d| d.name.clone()).collect();
    for (d, path) in descriptions.iter_mut().zip(&o.inputs) {
        if names.iter().filter(|n| **n == d.name).count() > 1 {
            d.name = path.display().to_string();
        }
    }
    let (all, inputs) = cobaltite_core::inputs::recorded(|| lowered(o));
    let all = all?;
    if let Some(file) = &o.output {
        // Before anything is executed.
        let read: Vec<_> = all.sources.iter().chain(&o.inputs).chain(&inputs.files).cloned().collect();
        crate::targets::checked(&[(file.clone(), crate::targets::Made::Named)], &read).map_err(|e| {
            complain(&e);
            ExitCode::from(2)
        })?;
    }
    let parser = parser_with(o, ParserConfig { format: SourceFormat::FREE, ..Default::default() }).map_err(|e| {
        eprintln!("{e}");
        ExitCode::from(2)
    })?;
    warn_as_first(&all, &mut crate::json::Sink::Text);
    report_assumed(&all, &mut crate::json::Sink::Text);

    let mut code = ExitCode::SUCCESS;
    let mut runs = Vec::new();
    for d in descriptions {
        let name = d.name.clone();
        let mut system = crate::run::described_system(&d, all.programs.first().and_then(|p| p.source_encoding.as_deref()))?;
        let mut d = Described::recording(d);
        let mut input = std::io::stdin().lock();
        // What the program displays is not shown, nor what its commands write.
        let _kept = cobaltite_runtime::pipes::keep_output();
        let world = World { input: &mut input, out: &mut sink(), errors: &mut sink(), now: &cobaltite_interp::now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: system.as_mut().map(|s| s as &mut dyn cobaltite_mcs::Control), described: Some(&mut d), terminal: None };
        if let Err(e) = cobaltite_interp::run_in(&all.programs, world) {
            eprintln!("{name}: {}", all.explained(&e));
            eprintln!("{name}: what comes after this was not executed");
            code = ExitCode::from(3);
        }
        report_unused(&d, &mut crate::json::Sink::Text);
        runs.push(Run { name, statements: d.statements().to_vec() });
    }

    if o.all {
        runs.iter().for_each(|r| print_all(&all, r));
    }
    // The number of the first program of each file.
    let mut first = 0;
    for (file, model) in &all.models {
        // The prototypes of Micro Focus are not among the programs which are executed, and its functions of the user are behind the others.
        let order = cobaltite_ir::activations::lowered_order(model);
        for (id, p) in model.programs.iter().enumerate() {
            let executed = order.iter().position(|&i| i == id).map_or_else(Vec::new, |at| of_program(&runs, first + at));
            print_program(file, model, id, p, &executed, &parser);
        }
        first += order.len();
    }
    println!("Other inputs can lead to other SQL.");
    if let Some(file) = &o.output {
        let text = serde_json::to_string_pretty(&found(&all, &runs)).expect("is plain");
        if let Err(e) = std::fs::write(file, text) {
            complain(&format!("{}: {e}", file.display()));
            return Err(ExitCode::from(3));
        }
    }
    Ok(code)
}

/// The dynamic SQL which was executed, each with the same input only once.
fn found(all: &Lowered, runs: &[Run]) -> Vec<ExecutedSql> {
    let mut out = Vec::new();
    let mut first = 0;
    for (file, model) in &all.models {
        let file = full_name(file).to_string();
        for id in cobaltite_ir::activations::lowered_order(model) {
            let p = &model.programs[id];
            let is_at = |step: usize, at: &cobaltite_ir::Position| {
                let StepKind::Statement(node) = &p.flow.steps[step].kind else { return false };
                let here = node.start_position();
                here.is_some_and(|p| (p.resource().map(|r| &**r), p.linenumber, p.position_in_line) == (at.file.as_deref(), at.line, at.column))
            };
            for (input, s) in of_program(runs, first) {
                let Some(text) = &s.executes else { continue };
                let one = ExecutedSql {
                    file: file.clone(),
                    program: id,
                    resource: s.position.file.as_deref().unwrap_or(&file).to_string(),
                    line: s.position.line,
                    column: s.position.column,
                    nth: (0..s.step).filter(|&other| is_at(other, &s.position)).count(),
                    text: text.clone(),
                    input: input.to_string(),
                };
                if !out.contains(&one) {
                    out.push(one);
                }
            }
            first += 1;
        }
    }
    out
}

/// The statements of a program, with the name of the input which led to each.
fn of_program(runs: &[Run], program: usize) -> Vec<(&str, &Statement)> {
    runs.iter().flat_map(|r| r.statements.iter().filter(move |s| s.program == program).map(|s| (r.name.as_str(), s))).collect()
}

/// Characters which cannot be seen would be a riddle. A part which is not known is `…`.
fn shown(text: &str) -> String {
    let one = |c: char| match c {
        dataflow::UNKNOWN_PART => "…".to_string(),
        c if c.is_control() => c.escape_unicode().to_string(),
        c => c.to_string(),
    };
    text.chars().map(one).collect()
}

fn print_all(all: &Lowered, run: &Run) {
    println!("{}", run.name);
    for s in &run.statements {
        println!("  {}: {}", all.place(s.program, &s.position), shown(&s.text));
        if let Some(text) = s.dynamic.as_ref().or(s.executes.as_ref()) {
            println!("      is {}", shown(text));
        }
        for (name, value) in &s.values {
            println!("      {name} = {}", value.as_ref().map_or("NULL".into(), |v| format!("'{}'", shown(v))));
        }
        match s.code {
            Some(code) => println!("      SQLCODE {code}"),
            None if s.partial => println!("      only part of its text is known, so what it does is not"),
            None => println!("      ended with an error"),
        }
    }
    println!();
}

/// Adds to what is already there for the same text.
fn add<'a>(found: &mut Vec<(&'a str, Vec<&'a str>)>, text: &'a str, input: &'a str) {
    match found.iter_mut().find(|(t, _)| *t == text) {
        Some((_, inputs)) if inputs.contains(&input) => {}
        Some((_, inputs)) => inputs.push(input),
        None => found.push((text, vec![input])),
    }
}

fn print_program(file: &Path, model: &Model, id: usize, p: &Program, executed: &[(&str, &Statement)], parser: &CobolParser) {
    let mut lines = Vec::new();
    for (step, s) in p.flow.steps.iter().enumerate() {
        let StepKind::Statement(node) = &s.kind else { continue };
        let kinds = ["prepareStatement", "executeImmediateStatement"];
        let Some(s) = kinds.iter().find_map(|k| node.descendant(&["execSQLStatement", "sqlStatement", k])) else { continue };
        lines.push(format!("  {}: {}", semantic::place(file, node), cobaltite_rules::password::in_statement(&text_of(&s))));
        let mut found = Vec::new();
        for (input, s) in executed.iter().filter(|(_, s)| s.step == step) {
            s.dynamic.iter().for_each(|text| add(&mut found, text, input));
        }
        if found.is_empty() {
            lines.push("      was not executed".into());
        }
        for (text, inputs) in found {
            lines.push(format!("      {}", shown(text)));
            lines.push(format!("          with {}", inputs.join(", ")));
        }
    }

    let mut seen: Vec<Executed> = Vec::new();
    for (input, s) in executed {
        let Some(text) = &s.executes else { continue };
        let e = Executed { step: s.step, text: text.clone(), input: input.to_string() };
        if !seen.contains(&e) {
            seen.push(e);
        }
    }
    let parse_sql = |sql: &str| parse(parser, sql);
    // What calls do with their arguments is not shown here.
    let passed = vec![cobaltite_semantics::calls::Passed::default(); p.calls.len()];
    let data = dataflow::analyze(&model.programs, id, &Context { passed: &passed, parse_sql: &parse_sql, executed: &seen, oracle: model.pro_cobol, varchar: model.oracle.varchar });
    let of_sql = |t: &&Transfer| {
        use StoreKind::*;
        matches!(data.stores[t.store].kind, Table | Cursor | DynamicSql | SqlProcedure)
    };
    let (told, found): (Vec<_>, Vec<_>) = data.transfers.iter().filter(of_sql).partition(|t| t.inputs.is_empty());
    if lines.is_empty() && told.is_empty() {
        return;
    }
    println!("PROGRAM {}", p.name);
    lines.iter().for_each(|l| println!("{l}"));
    for (title, transfers) in [("as the program itself tells", told), ("only known from these inputs", found)] {
        if !transfers.is_empty() {
            println!("  Tables, {title}:");
            transfers.iter().for_each(|t| println!("      {}", transfer(p, &data, t)));
        }
    }
    println!();
}

fn transfer(p: &Program, data: &DataFlow, t: &Transfer) -> String {
    let store = &data.stores[t.store];
    let what = match (t.reads, t.writes) {
        (true, true) => "reads and writes",
        (true, false) => "reads",
        (false, true) => "writes",
        (false, false) => "executes",
    };
    let name = match store.kind {
        StoreKind::DynamicSql => "SQL which is not known".to_string(),
        StoreKind::Cursor => format!("the cursor {}, of which the tables are not known", store.name),
        StoreKind::SqlProcedure => format!("the procedure {}", store.name),
        _ => store.name.clone(),
    };
    // Of Oracle.
    let name = if store.detail.is_empty() { name } else { format!("{name} through the database link {}", store.detail) };
    let name = if store.database.is_empty() { name } else { format!("{name} at the database {}", store.database) };
    let from = t.procedure.map_or("(start)", |i| p.procedures[i].name.as_str());
    let never = if t.reached { "" } else { "  (never executed)" };
    let with = if t.inputs.is_empty() { String::new() } else { format!(", with {}", t.inputs.join(", ")) };
    let part = if t.partial && store.kind != StoreKind::DynamicSql { ", from part of the text" } else { "" };
    format!("{from} {what} {name}{part}{with}{never}")
}

/// The `execSQLStatement` for the text of an SQL statement.
fn parse(parser: &CobolParser, sql: &str) -> Option<Rc<Tree>> {
    fn first(node: &Rc<Tree>) -> Option<Rc<Tree>> {
        node.children().iter().find_map(|c| if c.is_node_named("execSQLStatement") { Some(c.clone()) } else { first(c) })
    }
    let text = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nPROCEDURE DIVISION.\nEXEC SQL\n{sql}\nEND-EXEC.\n");
    first(&parser.parse_string(&text).tree?)
}
