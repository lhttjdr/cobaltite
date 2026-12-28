//! `cobaltite export` and `cobaltite find`: what the index of a project knows, the
//! same index as that of the desktop application and the language server.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use cobaltite_api::{Backend, CallEntry, CancelFlag, CopyEntry, FileIndex, IndexJob, Place};
use cobaltite_backend::CobaltiteBackend;
use cobaltite_project::Workspace;

use crate::index_cache::{Kept, Tool};
use crate::targets::{self, Made};
use crate::Options;

/// The index of the project of `--project`, or of the current folder. Before it is made and kept, `targets`, which the
/// command writes afterwards, are checked with the file of `--index`.
fn indexed(o: &Options, mut targets: Vec<(PathBuf, Made)>) -> Result<Index, ExitCode> {
    let root = o.project.clone().unwrap_or_else(|| PathBuf::from("."));
    let mut workspace = Workspace::open(&root).map_err(|e| {
        eprintln!("{}: {e}", root.display());
        ExitCode::from(2)
    })?.with_precompiler_options(&o.precompiler_options);
    let root = workspace.project().root().to_path_buf();
    let jobs = workspace.jobs(&workspace.programs());
    jobs.iter().for_each(|j| crate::reading::tell_settings(&j.settings));
    // One at the default place in `.cobaltite` is of cobaltite, whatever it holds.
    if let Some(file) = o.index.as_ref().filter(|_| !o.no_cache) {
        targets.push((file.clone(), Made::Index));
    }
    let sources: Vec<PathBuf> = jobs.iter().map(|j| PathBuf::from(&j.file)).collect();
    targets::checked(&targets, &sources).map_err(|e| {
        eprintln!("{e}");
        ExitCode::from(2)
    })?;
    // What is kept from the runs before: the files for which nothing changed are not indexed again.
    let kept = (!o.no_cache).then(|| Kept::load(&o.index.clone().unwrap_or_else(|| root.join(".cobaltite").join("index.json"))));
    let tool = if kept.is_some() { Tool::of(&workspace) } else { Tool::default() };
    let mut kept = kept;
    let this_run = kept.as_ref().map_or(0, |k| k.runs + 1);
    let (mut done, mut todo) = (Vec::new(), Vec::new());
    for job in jobs {
        match kept.as_mut().and_then(|k| k.take(&job, &tool)) {
            Some((entry, run)) => done.push((job, entry, run)),
            None => todo.push(job),
        }
    }
    let mut by_file: HashMap<String, IndexJob> = todo.iter().map(|j| (j.file.clone(), j.clone())).collect();
    let backend = CobaltiteBackend::new();
    backend.set_class_sources(Some(workspace.class_sources()));
    // One whose job is not known by its file is used, but not kept.
    let mut not_kept = Vec::new();
    backend.index(todo, &mut |p| match by_file.remove(&p.entry.row.file) {
        Some(job) => done.push((job, p.entry, this_run)),
        None => not_kept.push(p.entry),
    }, &CancelFlag::new());
    if let Some(k) = &kept {
        if let Err(e) = k.save(&done, &tool) {
            eprintln!("{}: {e}", k.path.display());
        }
    }
    for e in done.into_iter().map(|(_, e, _)| e).chain(not_kept) {
        for m in e.row.messages.iter().filter(|m| m.severity == cobaltite_api::Severity::Error).take(1) {
            eprintln!("{}: {}", e.row.file, m.text);
        }
        // The warnings of the line endings of a file read, an accepted point USR001 or USR002 among them (T0429):
        // export and find have no document, so they are told here, as check tells them.
        for m in e.row.messages.iter().filter(|m| m.severity == cobaltite_api::Severity::Warning && cobaltite_semantics::line_endings::is_warning(&m.text)) {
            let file = m.resource.as_deref().unwrap_or(&e.row.file);
            eprintln!("{file}:{}:{}: warning: {}", m.line.unwrap_or(0), m.column.unwrap_or(0), m.text);
        }
        workspace.add(e);
    }
    Ok(Index { files: workspace.index().cloned().collect(), root })
}

struct Index {
    files: Vec<FileIndex>,
    root: PathBuf,
}

/// A call, with where it is.
struct Call<'a> {
    file: &'a str,
    entry: &'a CallEntry,
}

impl Index {
    /// A path as it is shown: in the project, relative to its folder.
    fn shown(&self, path: &str) -> String {
        let p = Path::new(path);
        p.strip_prefix(&self.root).unwrap_or(p).to_string_lossy().replace('\\', "/")
    }

    fn calls(&self) -> impl Iterator<Item = Call<'_>> {
        self.files.iter().flat_map(|f| f.calls.iter().map(move |entry| Call { file: &f.row.file, entry }))
    }

    /// The programs which other files can call, with the files they are in.
    fn programs(&self) -> BTreeMap<String, Vec<&str>> {
        let mut out: BTreeMap<String, Vec<&str>> = BTreeMap::new();
        for f in &self.files {
            for p in f.programs.iter().filter(|p| !p.is_nested) {
                out.entry(p.name.clone()).or_default().push(&f.row.file);
            }
        }
        out
    }

    /// Those which a file has, also the nested ones.
    fn own(&self, file: &str) -> Vec<&str> {
        self.files.iter().filter(|f| f.row.file == file).flat_map(|f| f.programs.iter().map(|p| p.name.as_str())).collect()
    }

    fn line(&self, place: &Place) -> String {
        place.line.map(|l| l.to_string()).unwrap_or_default()
    }

    /// The file a copybook is copied in, which can be another copybook.
    fn copied_in(&self, file: &str, c: &CopyEntry) -> String {
        self.shown(c.place.resource.as_deref().unwrap_or(file))
    }
}

/// A row of CSV, after RFC 4180.
fn row(fields: &[&str]) -> String {
    let field = |f: &&str| {
        if f.contains([',', '"', '\n', '\r']) { format!("\"{}\"", f.replace('"', "\"\"")) } else { f.to_string() }
    };
    let mut out = fields.iter().map(field).collect::<Vec<_>>().join(",");
    out.push('\n');
    out
}

fn table(header: &[&str], rows: Vec<Vec<String>>) -> String {
    let mut out = row(header);
    for r in rows {
        out.push_str(&row(&r.iter().map(String::as_str).collect::<Vec<_>>()));
    }
    out
}

/// `static` if the name is a literal, `dynamic` if it is in an item.
fn kind(c: &CallEntry) -> &'static str {
    if c.text.starts_with(['\'', '"']) { "static" } else { "dynamic" }
}

/// `yes` if the programs of a call are known, `partly` if some are (at least these, `unknown` tells why there
/// can be others), `no` if none are.
fn known(c: &CallEntry) -> &'static str {
    match (c.programs.is_empty(), c.unknown.is_some()) {
        (false, false) => "yes",
        (false, true) => "partly",
        (true, _) => "no",
    }
}

const CALLS: [&str; 9] = ["file", "line", "caller", "callee", "kind", "name", "found", "unknown", "known"];

/// The calls, one row for each program which each can call.
fn call_rows(index: &Index, calls: &[Call]) -> Vec<Vec<String>> {
    let defined = index.programs();
    let mut out = Vec::new();
    for c in calls {
        let e = c.entry;
        let base = |callee: &str, found: &str| {
            vec![index.shown(c.file), index.line(&e.place), e.caller.clone(), callee.to_string(), kind(e).to_string(), e.text.clone(), found.to_string()]
        };
        if e.programs.is_empty() {
            let mut r = base("", "");
            r.push(e.unknown.clone().unwrap_or_else(|| "it is only known at run time".to_string()));
            r.push(known(e).to_string());
            out.push(r);
        }
        for p in &e.programs {
            let found = defined.get(p).map(|files| files.iter().map(|f| index.shown(f)).collect::<Vec<_>>().join(" ")).unwrap_or_default();
            let mut r = base(p, &found);
            r.push(e.unknown.clone().unwrap_or_default());
            r.push(known(e).to_string());
            out.push(r);
        }
    }
    out
}

/// The call graph: one row for each program which calls another one, with how many calls lead there and
/// whether all are known (`yes`) or only as candidates (`partly`), as `known` of `calls.csv`.
fn graph_rows(index: &Index) -> Vec<Vec<String>> {
    let mut edges: BTreeMap<(String, String), (usize, bool)> = BTreeMap::new();
    for c in index.calls() {
        for p in &c.entry.programs {
            let e = edges.entry((c.entry.caller.clone(), p.clone())).or_insert((0, false));
            e.0 += 1;
            e.1 |= c.entry.unknown.is_none();
        }
    }
    edges.into_iter().map(|((caller, callee), (n, sure))| vec![caller, callee, n.to_string(), if sure { "yes" } else { "partly" }.to_string()]).collect()
}

/// The tables of `export`, each with its first row, the names of its columns.
const TABLES: [(&str, &[&str]); 5] = [
    ("calls.csv", &CALLS),
    ("call-graph.csv", &["caller", "callee", "calls", "known"]),
    ("external.csv", &["program", "caller", "file", "line"]),
    ("missing-copybooks.csv", &["copybook", "library", "file", "programs", "copied in", "line"]),
    ("copybooks.csv", &["copybook", "path", "file", "programs", "copied in", "line"]),
];

pub fn cmd_export(o: &Options) -> ExitCode {
    let Some(folder) = &o.output else {
        eprintln!("Use -o <folder> for the CSV files.");
        return ExitCode::from(2);
    };
    let known = TABLES.iter().map(|(name, header)| (folder.join(name), Made::Shape(row(header), ""))).collect();
    let index = match indexed(o, known) {
        Ok(i) => i,
        Err(code) => return code,
    };
    let calls: Vec<Call> = index.calls().collect();
    let defined = index.programs();
    let external = calls.iter().flat_map(|c| c.entry.programs.iter().map(move |p| (p, c))).filter(|(p, _)| !defined.contains_key(*p));
    let external = external.map(|(p, c)| vec![p.clone(), c.entry.caller.clone(), index.shown(c.file), index.line(&c.entry.place)]).collect();
    let copies = index.files.iter().flat_map(|f| f.copies.iter().map(move |c| (f, c)));
    let (mut missing, mut found) = (Vec::new(), Vec::new());
    for (f, c) in copies {
        let programs = index.own(&f.row.file).join(" ");
        let at = vec![index.shown(&f.row.file), programs, index.copied_in(&f.row.file, c), index.line(&c.place)];
        match &c.path {
            Some(path) => found.push([vec![c.name.clone(), index.shown(path)], at].concat()),
            None => missing.push([vec![c.name.clone(), c.library.clone().unwrap_or_default()], at].concat()),
        }
    }
    let rows = [call_rows(&index, &calls), graph_rows(&index), external, missing, found];
    if let Err(e) = std::fs::create_dir_all(folder) {
        eprintln!("{}: {e}", folder.display());
        return ExitCode::from(1);
    }
    for ((name, header), rows) in TABLES.iter().zip(rows) {
        let path = folder.join(name);
        if let Err(e) = targets::write(&path, table(header, rows).as_bytes()) {
            eprintln!("{}: {e}", path.display());
            return ExitCode::from(1);
        }
    }
    ExitCode::SUCCESS
}

const FIND: &str = "Use: find callers <program>, find callees <program>, find path <program> <program>, \
find table <table> [<operation>], find copies <copybook>, find copybooks <program> or find unresolved, with --project <folder>.";

pub fn cmd_find(o: &Options) -> ExitCode {
    let args: Vec<String> = o.args.iter().map(|a| a.to_uppercase()).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    // Checked before the index is made, which takes time.
    if !matches!(words.as_slice(), ["CALLERS" | "CALLEES" | "COPIES" | "COPYBOOKS", _] | ["UNRESOLVED"] | ["PATH", _, _] | ["TABLE", _] | ["TABLE", _, _]) {
        eprintln!("{FIND}");
        return ExitCode::from(2);
    }
    let index = match indexed(o, Vec::new()) {
        Ok(i) => i,
        Err(code) => return code,
    };
    let text = match words.as_slice() {
        ["CALLERS", program] => {
            let calls: Vec<Call> = index.calls().filter(|c| c.entry.programs.iter().any(|p| p == program)).collect();
            let mut rows = call_rows(&index, &calls);
            rows.retain(|r| r[3] == *program);
            table(&CALLS, rows)
        }
        ["CALLEES", program] => {
            let calls: Vec<Call> = index.calls().filter(|c| c.entry.caller == *program).collect();
            table(&CALLS, call_rows(&index, &calls))
        }
        // Those of which no program is known, and those of which only some are.
        ["UNRESOLVED"] => {
            let calls: Vec<Call> = index.calls().filter(|c| known(c.entry) != "yes").collect();
            table(&CALLS, call_rows(&index, &calls))
        }
        ["PATH", from, to] => match path(&index, from, to) {
            Some(rows) => table(&["step", "program", "file", "line"], rows),
            None => {
                eprintln!("No calls which are known lead from {from} to {to}.");
                return ExitCode::from(1);
            }
        },
        ["TABLE", name, rest @ ..] => {
            let is = |t: &str| t == *name || t.rsplit_once('.').is_some_and(|(_, last)| last == *name);
            let all = index.files.iter().flat_map(|f| f.tables.iter().map(move |t| (f, t)));
            let wanted = all.filter(|(_, t)| is(&t.table) && rest.first().is_none_or(|op| t.operation == *op));
            let rows = wanted.map(|(f, t)| vec![t.program.clone(), t.table.clone(), t.operation.clone(), index.shown(&f.row.file), index.line(&t.place)]);
            table(&["program", "table", "operation", "file", "line"], rows.collect())
        }
        ["COPIES", name] => {
            let stem = |n: &str| Path::new(n.trim_matches(['\'', '"'])).file_stem().unwrap_or_default().to_string_lossy().to_uppercase();
            let all = index.files.iter().flat_map(|f| f.copies.iter().map(move |c| (f, c)));
            let rows = all.filter(|(_, c)| stem(&c.name) == stem(name)).map(|(f, c)| {
                let path = c.path.as_deref().map(|p| index.shown(p)).unwrap_or_default();
                vec![c.name.clone(), path, index.shown(&f.row.file), index.own(&f.row.file).join(" "), index.copied_in(&f.row.file, c), index.line(&c.place)]
            });
            table(&["copybook", "path", "file", "programs", "copied in", "line"], rows.collect())
        }
        // The other way round: the copybooks which a program copies, also those which were not found.
        ["COPYBOOKS", program] => {
            let files = index.files.iter().filter(|f| f.programs.iter().any(|p| p.name == *program));
            let all = files.flat_map(|f| f.copies.iter().map(move |c| (f, c)));
            let rows = all.map(|(f, c)| {
                let path = c.path.as_deref().map(|p| index.shown(p)).unwrap_or_default();
                vec![c.name.clone(), path, index.shown(&f.row.file), index.own(&f.row.file).join(" "), index.copied_in(&f.row.file, c), index.line(&c.place)]
            });
            table(&["copybook", "path", "file", "programs", "copied in", "line"], rows.collect())
        }
        _ => unreachable!("checked above"),
    };
    print!("{text}");
    ExitCode::SUCCESS
}

/// The shortest chain of calls which are known from one program to another: each step
/// with the call which leads to the next one.
fn path(index: &Index, from: &str, to: &str) -> Option<Vec<Vec<String>>> {
    let mut edges: HashMap<&str, Vec<Call>> = HashMap::new();
    for c in index.calls() {
        // Only calls whose programs are all known.
        if c.entry.unknown.is_some() {
            continue;
        }
        edges.entry(c.entry.caller.as_str()).or_default().push(c);
    }
    let mut before: HashMap<String, (String, String, String)> = HashMap::new();
    let mut seen: BTreeSet<String> = BTreeSet::from([from.to_string()]);
    let mut todo = VecDeque::from([from.to_string()]);
    while let Some(p) = todo.pop_front() {
        if p == to {
            break;
        }
        for c in edges.get(p.as_str()).into_iter().flatten() {
            for next in &c.entry.programs {
                if seen.insert(next.clone()) {
                    before.insert(next.clone(), (p.clone(), index.shown(c.file), index.line(&c.entry.place)));
                    todo.push_back(next.clone());
                }
            }
        }
    }
    if from != to && !before.contains_key(to) {
        return None;
    }
    let mut chain = vec![(to.to_string(), String::new(), String::new())];
    let mut at = to.to_string();
    while let Some((p, file, line)) = before.get(&at) {
        chain.push((p.clone(), file.clone(), line.clone()));
        at = p.clone();
    }
    chain.reverse();
    Some(chain.into_iter().enumerate().map(|(i, (p, file, line))| vec![(i + 1).to_string(), p, file, line]).collect())
}
