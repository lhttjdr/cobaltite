//! `cobaltite export` and `cobaltite find`: what the index of a project knows, the
//! same index as that of the desktop application and the language server.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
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

/// Where a name of a call goes: the files with that program, none if it reaches none, and the programs around it.
struct Target<'a> {
    files: Vec<&'a str>,
    around: &'a [String],
}

/// The programs which other files can call, with the files they are in.
type Separate<'a> = BTreeMap<&'a str, Vec<&'a str>>;

/// The one answer to where a name of a call goes, for each table and each form of `find` (design/index.md, "Steps").
fn target<'a>(separate: &Separate<'a>, call: &Call<'a>, name: &str) -> Target<'a> {
    match call.entry.around(name) {
        Some(around) => Target { files: vec![call.file], around },
        None => Target { files: separate.get(name).cloned().unwrap_or_default(), around: &[] },
    }
}

/// `OUTER`, or `OUTER/MID` two levels down; empty for a separate program. The names are those by which a CALL finds the programs, so the one
/// after AS counts, and around a method is only its class: the ids of the graph differ in both.
fn within(around: &[String]) -> String {
    around.join("/")
}

/// A program as `find` is asked for it: `INNER` is each program of the name, `OUTER/INNER` the one with just these programs around it.
/// A literal can give a program a name with a `/`, so the whole argument is a name too.
struct Asked<'a> {
    whole: &'a str,
    /// The programs around it and its name, if there is a `/`.
    contained: Option<(&'a str, &'a str)>,
}

impl<'a> Asked<'a> {
    fn new(argument: &'a str) -> Self {
        Asked { whole: argument, contained: argument.rsplit_once('/') }
    }

    fn is(&self, name: &str, around: &[String]) -> bool {
        // `/INNER` is no separate INNER.
        name == self.whole || self.contained.is_some_and(|(w, n)| n == name && !around.is_empty() && w == within(around))
    }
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

    fn separate(&self) -> Separate<'_> {
        let mut out = Separate::new();
        for f in &self.files {
            for p in f.programs.iter().filter(|p| !p.is_nested) {
                out.entry(&p.name).or_default().push(&f.row.file);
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

const CALLS: [&str; 11] = ["file", "line", "caller", "callee", "kind", "name", "found", "unknown", "known", "within", "caller within"];

/// The calls, one row for each program which each can call; only those of the callee which `find callers` is asked for, if it is.
fn call_rows(index: &Index, calls: &[Call], callee: Option<&Asked>) -> Vec<Vec<String>> {
    let separate = index.separate();
    let mut out = Vec::new();
    for c in calls {
        let e = c.entry;
        let row = |callee: &str, found: String, unknown: String, around: &[String]| {
            vec![
                index.shown(c.file),
                index.line(&e.place),
                e.caller.clone(),
                callee.to_string(),
                kind(e).to_string(),
                e.text.clone(),
                found,
                unknown,
                known(e).to_string(),
                within(around),
                within(&e.caller_around),
            ]
        };
        if e.programs.is_empty() && callee.is_none() {
            out.push(row("", String::new(), e.unknown.clone().unwrap_or_else(|| "it is only known at run time".to_string()), &[]));
        }
        for p in &e.programs {
            let to = target(&separate, c, p);
            if callee.is_none_or(|asked| asked.is(p, to.around)) {
                let found = to.files.iter().map(|f| index.shown(f)).collect::<Vec<_>>().join(" ");
                out.push(row(p, found, e.unknown.clone().unwrap_or_default(), to.around));
            }
        }
    }
    out
}

/// The call graph: one row for each program which calls another one, each of the two with the programs around it, with how many
/// calls lead there and whether all are known (`yes`) or only as candidates (`partly`), as `known` of `calls.csv`.
fn graph_rows(index: &Index) -> Vec<Vec<String>> {
    let separate = index.separate();
    let mut edges: BTreeMap<[String; 4], (usize, bool)> = BTreeMap::new();
    for c in index.calls() {
        for p in &c.entry.programs {
            let to = within(target(&separate, &c, p).around);
            let e = edges.entry([c.entry.caller.clone(), p.clone(), to, within(&c.entry.caller_around)]).or_insert((0, false));
            e.0 += 1;
            e.1 |= c.entry.unknown.is_none();
        }
    }
    let row = |([caller, callee, to, from], (n, sure)): ([String; 4], (usize, bool))| vec![caller, callee, n.to_string(), if sure { "yes" } else { "partly" }.to_string(), to, from];
    edges.into_iter().map(row).collect()
}

/// The tables of `export`, each with its first row, the names of its columns, and those it had in earlier versions, by which
/// a file of one of them is known.
const TABLES: [(&str, &[&str], &[&[&str]]); 5] = [
    ("calls.csv", &CALLS, &[&["file", "line", "caller", "callee", "kind", "name", "found", "unknown", "known"]]),
    ("call-graph.csv", &["caller", "callee", "calls", "known", "within", "caller within"], &[&["caller", "callee", "calls", "known"]]),
    ("external.csv", &["program", "caller", "file", "line"], &[]),
    ("missing-copybooks.csv", &["copybook", "library", "file", "programs", "copied in", "line"], &[]),
    ("copybooks.csv", &["copybook", "path", "file", "programs", "copied in", "line"], &[]),
];

pub fn cmd_export(o: &Options) -> ExitCode {
    let Some(folder) = &o.output else {
        eprintln!("Use -o <folder> for the CSV files.");
        return ExitCode::from(2);
    };
    let known = TABLES.iter().map(|(name, header, earlier)| (folder.join(name), Made::Table([header].into_iter().chain(*earlier).map(|h| row(h)).collect()))).collect();
    let index = match indexed(o, known) {
        Ok(i) => i,
        Err(code) => return code,
    };
    let calls: Vec<Call> = index.calls().collect();
    let separate = index.separate();
    let external = calls.iter().flat_map(|c| c.entry.programs.iter().map(move |p| (p, c))).filter(|(p, c)| target(&separate, c, p).files.is_empty());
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
    let rows = [call_rows(&index, &calls, None), graph_rows(&index), external, missing, found];
    if let Err(e) = std::fs::create_dir_all(folder) {
        eprintln!("{}: {e}", folder.display());
        return ExitCode::from(1);
    }
    for ((name, header, _), rows) in TABLES.iter().zip(rows) {
        let path = folder.join(name);
        if let Err(e) = targets::write(&path, table(header, rows).as_bytes()) {
            eprintln!("{}: {e}", path.display());
            return ExitCode::from(1);
        }
    }
    ExitCode::SUCCESS
}

const FIND: &str = "Use: find callers <program>, find callees <program>, find path <program> <program>, \
find table <table> [<operation>], find copies <copybook>, find copybooks <program> or find unresolved, with --project <folder>. \
A program in another one is <program>/<program>.";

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
            let calls: Vec<Call> = index.calls().collect();
            table(&CALLS, call_rows(&index, &calls, Some(&Asked::new(program))))
        }
        ["CALLEES", program] => {
            let asked = Asked::new(program);
            let calls: Vec<Call> = index.calls().filter(|c| asked.is(&c.entry.caller, &c.entry.caller_around)).collect();
            table(&CALLS, call_rows(&index, &calls, None))
        }
        // Those of which no program is known, and those of which only some are.
        ["UNRESOLVED"] => {
            let calls: Vec<Call> = index.calls().filter(|c| known(c.entry) != "yes").collect();
            table(&CALLS, call_rows(&index, &calls, None))
        }
        ["PATH", from, to] => match path(&index, from, to) {
            Some(rows) => table(&["step", "program", "file", "line", "within"], rows),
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
            let asked = Asked::new(program);
            let files = index.files.iter().filter(|f| f.programs.iter().any(|p| asked.is(&p.name, &p.around)));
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

/// A program in a chain: its name, the programs around it and, for a contained one, its file. A separate name is one, whatever
/// files have it, as the source does not tell which of them is loaded.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Node<'a> {
    name: &'a str,
    around: &'a [String],
    file: &'a str,
}

impl<'a> Node<'a> {
    fn new(name: &'a str, around: &'a [String], file: &'a str) -> Self {
        Node { name, around, file: if around.is_empty() { "" } else { file } }
    }
}

/// The shortest chain of calls which are known from one program to another: each step
/// with the call which leads to the next one. It goes from program to program, not from name to name: a CALL
/// which does not reach the program of its name leads no further.
fn path<'a>(index: &'a Index, from: &'a str, to: &'a str) -> Option<Vec<Vec<String>>> {
    let separate = index.separate();
    let mut edges: HashMap<Node, Vec<Call>> = HashMap::new();
    for c in index.calls() {
        // Only calls whose programs are all known.
        if c.entry.unknown.is_some() {
            continue;
        }
        edges.entry(Node::new(&c.entry.caller, &c.entry.caller_around, c.file)).or_default().push(c);
    }
    // The programs of the project which are asked for. Only if there is none, the name is that of a program outside of it.
    let asked = |argument: &'a str| -> Vec<Node<'a>> {
        let asked = Asked::new(argument);
        let all = index.files.iter().flat_map(|f| f.programs.iter().map(move |p| (f, p)));
        let found: Vec<Node> = all.filter(|(_, p)| asked.is(&p.name, &p.around)).map(|(f, p)| Node::new(&p.name, &p.around, &f.row.file)).collect();
        if found.is_empty() { vec![Node::new(argument, &[], "")] } else { found }
    };
    let (starts, ends) = (asked(from), asked(to));
    let mut before: HashMap<Node, (Node, String, String)> = HashMap::new();
    let mut seen: HashSet<Node> = starts.iter().cloned().collect();
    let mut todo = VecDeque::from(starts);
    let mut end = None;
    while let Some(p) = todo.pop_front() {
        if ends.contains(&p) {
            end = Some(p);
            break;
        }
        for c in edges.get(&p).into_iter().flatten() {
            for name in &c.entry.programs {
                let next = Node::new(name, target(&separate, c, name).around, c.file);
                if seen.insert(next.clone()) {
                    before.insert(next.clone(), (p.clone(), index.shown(c.file), index.line(&c.entry.place)));
                    todo.push_back(next);
                }
            }
        }
    }
    let mut at = end?;
    let mut chain = vec![(at.clone(), String::new(), String::new())];
    while let Some((p, file, line)) = before.get(&at) {
        chain.push((p.clone(), file.clone(), line.clone()));
        at = p.clone();
    }
    chain.reverse();
    Some(chain.into_iter().enumerate().map(|(i, (p, file, line))| vec![(i + 1).to_string(), p.name.to_string(), file, line, within(p.around)]).collect())
}
