//! `cobaltite coverage jacoco <report.xml> <classes> [--record <file>] [options] <sources>`: the report of JaCoCo for the
//! Java translation, mapped back to the COBOL, as the same file of coverage as `run --coverage` writes.
//!
//! JaCoCo does not read the SMAP of JSR-45 in the classes, so its report names the lines of the Java
//! files. Each class of `cobaltite java --classes` has in its SMAP, in the vendor section `cobaltite`,
//! the place `file:line:column` of the statement, or of the phrase of one, which each line of Java was written for.
//! What a line tells is in [`jacoco_lines`](crate::jacoco_lines), and the rules are in design/coverage.md.
//!
//! JaCoCo tells whether, not how often: a count is 1 or 0. What is not known is left out of the file, and told on the standard error.
//! Conditions (C2) and MC/DC are not in its report and are left out too.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::process::ExitCode;

use cobaltite_ir::{Operation, Position, Probe, Program};
use serde_json::Value;

use crate::jacoco_lines::{self, Lines, Session, State, Why};

/// The lines of a JaCoCo XML report: for each source file, its lines with `mi` (missed
/// instructions) and `ci` (covered ones); and the runs which it has.
pub fn report(xml: &str) -> (HashMap<String, Lines>, Vec<Session>) {
    let (mut out, mut sessions): (HashMap<String, Lines>, Vec<Session>) = Default::default();
    let mut file: Option<String> = None;
    for tag in xml.split('<').skip(1) {
        let tag = tag.split('>').next().unwrap_or_default();
        let number = |name: &str| attribute(tag, name).and_then(|v| v.parse::<u64>().ok());
        if tag.starts_with("sourcefile ") {
            file = attribute(tag, "name");
        } else if tag.starts_with("/sourcefile") {
            file = None;
        } else if tag.starts_with("sessioninfo ") {
            if let (Some(id), Some(start), Some(dump)) = (attribute(tag, "id"), number("start"), number("dump")) {
                sessions.push(Session { id, start, dump });
            }
        } else if let (true, Some(f)) = (tag.starts_with("line "), &file) {
            if let (Some(nr), Some(mi), Some(ci)) = (number("nr"), number("mi"), number("ci")) {
                out.entry(f.clone()).or_default().push((nr as u32, mi, ci));
            }
        }
    }
    (out, sessions)
}

/// The value of an attribute of a tag of XML.
fn attribute(tag: &str, name: &str) -> Option<String> {
    let start = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    let end = tag[start..].find('"')? + start;
    Some(tag[start..end].replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").replace("&apos;", "'").replace("&amp;", "&"))
}

/// A place as the Java translation names it, of a program whose source is `file`.
fn place_in(file: &str, at: &Position) -> String {
    let f = at.file.as_deref().map_or_else(|| file.to_string(), crate::run::from_here);
    format!("{f}:{}:{}", at.line, at.column)
}

/// The places which more than one of these programs has, as in a copybook.
fn shared(programs: &[Program], files: &[String]) -> HashSet<String> {
    let (mut all, mut out) = (HashSet::new(), HashSet::new());
    for (p, file) in programs.iter().zip(files) {
        let blocks = p.blocks.iter().flat_map(|b| b.operations.iter().map(|(_, at)| at).chain([&b.end_position]));
        let own: HashSet<String> = p.statements.iter().map(|s| &s.position).chain(blocks).map(|at| place_in(file, at)).collect();
        for at in own {
            if !all.insert(at.clone()) {
                out.insert(at);
            }
        }
    }
    out
}

/// What each probe of a program counted, as far as the places in the classes tell. `file` is the source of the program, as the Java
/// translation names it. `shared`: the places which another program has too.
fn probes(p: &Program, file: &str, places: &HashMap<String, Vec<State>>, shared: &HashSet<String>, bad_text: Option<&str>) -> Vec<State> {
    let name = |at: &Position| place_in(file, at);
    // A statement of a copybook which is copied several times is there once, as the first copy has it, and is counted in each.
    let mut counted: HashMap<usize, usize> = HashMap::new();
    for (o, _) in p.blocks.iter().flat_map(|b| &b.operations) {
        if let Operation::Count(k) = o {
            if let Probe::Statement(s) = p.probes[*k] {
                *counted.entry(s).or_default() += 1;
            }
        }
    }
    let is_copied = |s: usize| counted.get(&s).is_some_and(|n| *n > 1);
    let of_copies = |s: usize| is_copied(s) || shared.contains(&name(&p.statements[s].position));
    let mut statements = jacoco_lines::statements(&p.statements, &name, places, shared, &is_copied);
    if let Some(class) = bad_text {
        // The text of this class is not there, or is of another translation: a statement without a place in the classes is not known for that too.
        let why = State::Unknown(Why::NoText(class.to_string()));
        for s in &mut statements {
            if *s == State::Unknown(Why::NoCode) {
                *s = why.clone();
            }
        }
    }
    let edges = jacoco_lines::edges(p, &statements, &of_copies);
    let procedures = jacoco_lines::procedures(p, &statements, &of_copies);
    if !p.statements.iter().any(|s| places.contains_key(&name(&s.position))) && statements.iter().all(|s| *s == State::Unknown(Why::NoCode)) {
        return vec![State::Unknown(Why::NoClass); p.probes.len()];
    }
    p.probes
        .iter()
        .enumerate()
        .map(|(k, probe)| match probe {
            Probe::Statement(s) => statements[*s].clone(),
            Probe::Procedure(i) => procedures[*i].clone(),
            Probe::Branch { .. } => edges[&k].clone(),
        })
        .collect()
}

/// How many statements, edges and procedures of a program are not known, by the reason.
pub type NotKnown = BTreeMap<Why, [usize; 3]>;

/// The file of coverage for these programs, from the state of each place: as [`crate::coverage::counted`]
/// writes it, without the probes of which nothing is known, and without decisions; and what is not known of each program.
pub fn mapped(programs: &[Program], files: &[std::path::PathBuf], texts: &[String], program_ids: &[String], places: &jacoco_lines::Places) -> (Value, Vec<NotKnown>) {
    let names: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
    let shared = shared(programs, &names);
    // The class name of a program's outermost program, as the Java translation names its class (before a suffix for a name already taken).
    let expected_class = |i: usize| {
        let mut outer = i;
        while let Some(parent) = programs[outer].parent {
            outer = parent;
        }
        let p = &programs[outer];
        cobaltite_java::class_name(if p.name_without_as.is_some() { &p.name } else { &p.written_name })
    };
    let bad_text = |i: usize, file: &str| -> Option<String> {
        let want = expected_class(i);
        let all: Vec<&(String, HashSet<String>)> = places
            .without_text
            .iter()
            .filter(|(class, _)| class == &want || class.strip_prefix(&want).is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit())))
            .collect();
        let by_file: Vec<&String> = all.iter().filter(|(_, files)| files.contains(file)).map(|(class, _)| class).collect();
        match by_file.as_slice() {
            [one] => Some((*one).clone()),
            [] => (all.len() == 1).then(|| all[0].0.clone()),
            _ => None,
        }
    };
    let states: Vec<Vec<State>> = programs.iter().enumerate().zip(&names).map(|((i, p), file)| probes(p, file, &places.states, &shared, bad_text(i, file).as_deref())).collect();
    let coverage = cobaltite_interp::Coverage { counts: states.iter().map(|all| all.iter().map(|s| u64::from(*s == State::Executed)).collect()).collect(), vectors: Vec::new() };
    let mut all = crate::coverage::counted(programs, files, texts, program_ids, &coverage, None);
    for (i, program) in all["programs"].as_array_mut().into_iter().flatten().enumerate() {
        let (p, states) = (&programs[i], &states[i]);
        // What has no probe is never counted, as a section for debugging which is a comment.
        let is_known = |probe: &Probe| p.probes.iter().position(|q| q == probe).is_none_or(|k| !matches!(states[k], State::Unknown(_)));
        let keep = |list: &mut Value, probe: &dyn Fn(usize) -> Probe| {
            if let Some(list) = list.as_array_mut() {
                let mut n = 0;
                list.retain(|_| {
                    n += 1;
                    is_known(&probe(n - 1))
                });
            }
        };
        keep(&mut program["procedures"], &Probe::Procedure);
        keep(&mut program["statements"], &Probe::Statement);
        let branches: Vec<Probe> = p.probes.iter().filter(|q| matches!(q, Probe::Branch { .. })).cloned().collect();
        keep(&mut program["branches"], &|n| branches[n].clone());
        program["decisions"] = Value::Array(Vec::new());
    }
    let not_known = programs.iter().zip(&states).map(|(p, states)| {
        let mut out = NotKnown::new();
        for (probe, state) in p.probes.iter().zip(states) {
            if let State::Unknown(why) = state {
                let kind = match probe {
                    Probe::Statement(_) => 0,
                    Probe::Branch { .. } => 1,
                    Probe::Procedure(_) => 2,
                };
                out.entry(why.clone()).or_default()[kind] += 1;
            }
        }
        out
    });
    let not_known = not_known.collect();
    (all, not_known)
}

/// The message on what is not known of a program, for one reason.
fn told(program: &str, why: &Why, counts: &[usize; 3]) -> String {
    let count = |n: usize, one: &str, more: &str| (n > 0).then(|| format!("{n} {}", if n == 1 { one } else { more }));
    let all = [count(counts[0], "statement", "statements"), count(counts[1], "edge", "edges"), count(counts[2], "section or paragraph", "sections and paragraphs")];
    format!("{program}: not known: {}. {}", all.into_iter().flatten().collect::<Vec<_>>().join(", "), why.text())
}

/// `cobaltite coverage jacoco <report.xml> <classes> [--record <file>] [-o <file>] [options] <sources>`
pub fn cmd_jacoco(args: &[String]) -> ExitCode {
    let usage = "usage: cobaltite coverage jacoco <report.xml> <classes> [--record <file>] [-o <file>] [options] <sources>";
    let wrong = |text: String| {
        eprintln!("{text}");
        ExitCode::from(2)
    };
    let [xml, folder, rest @ ..] = args else { return wrong(usage.into()) };
    // An option of this command alone.
    let (mut record, mut others, mut rest) = (None, Vec::new(), rest.iter());
    while let Some(a) = rest.next() {
        match a.strip_prefix("--record") {
            Some("") => match rest.next() {
                Some(file) => record = Some(file.clone()),
                None => return wrong(format!("--record needs a file\n{usage}")),
            },
            Some(file) if file.starts_with('=') => record = Some(file[1..].to_string()),
            _ => others.push(a.clone()),
        }
    }
    let mut o = match crate::parse_args(&others) {
        Ok(o) => o,
        Err(e) => return wrong(format!("{e}\n{usage}")),
    };
    let output = o.output.take().unwrap_or_else(|| std::path::PathBuf::from(crate::coverage::COVERAGE_FILE));
    let read = |file: &str| std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"));
    let (lines, sessions) = match read(xml) {
        Ok(text) => report(&text),
        Err(e) => return wrong(e),
    };
    let runs = match record.map(|file| read(&file).and_then(|text| jacoco_lines::record(&text).map_err(|e| format!("{file}: {e}")))).transpose() {
        Ok(runs) => runs,
        Err(e) => return wrong(e),
    };
    let places = match jacoco_lines::places(&lines, Path::new(folder), &jacoco_lines::runs_of(&sessions, runs.as_deref())) {
        Ok(places) => places,
        Err(e) => return wrong(format!("{folder}: {e}")),
    };
    let all = match crate::run::lowered_with(&o, true, &mut crate::json::Sink::Text) {
        Ok(all) => all,
        Err(code) => return code,
    };
    let (counted, not_known) = mapped(&all.programs, &all.sources, &all.texts, &all.ids, &places);
    for (id, reasons) in all.ids.iter().zip(&not_known) {
        reasons.iter().for_each(|(why, counts)| eprintln!("{}", told(id, why, counts)));
    }
    match crate::coverage::write(&output, counted, true) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{}: {e}", output.display());
            ExitCode::from(1)
        }
    }
}
