//! `cobaltite analyze`: the graph of the programs of a project, control flow and data flow, as
//! JSON lines for a graph database (docs/ai/graph-export/README.md).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::SystemTime;

use cobaltite_api::{Backend, IndexJob, ReadInputs};
use cobaltite_backend::CobaltiteBackend;
use cobaltite_project::Workspace;
use flate2::read::{GzDecoder, MultiGzDecoder};
use flate2::write::GzEncoder;
use flate2::Compression;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::analyze_output::{self, Output};
use crate::index_cache::{self, Tool};
use cobaltite_cli::scan::on_threads;
use crate::Options;

/// The vertex types of the graph, for schema.sql.
const VERTEX_TYPES: [&str; 15] = ["Program", "Routine", "Section", "Paragraph", "Statement", "BasicBlock", "DataItem", "Definitions", "FileDescription", "File", "Table", "Column", "Copybook", "Container", "Transaction"];
/// The edge types of the graph.
const EDGE_TYPES: [&str; 20] = [
    "CONTAINS", "HAS_BLOCK", "FLOWS_TO", "PERFORMS", "DEFINES", "HAS_PART", "HAS_RECORD", "REDEFINES", "OVERLAPS", "USES", "DEFINES_INTO", "REACHES", "READS", "WRITES", "ASSIGNED_TO", "COPIES", "CALLS", "PASSES", "STARTS", "RUNS",
];
/// The vertex types of a unit: those deleted by `DELETE FROM <type> WHERE unit = ...`.
const UNIT_TYPES: [&str; 8] = ["Program", "Section", "Paragraph", "Statement", "BasicBlock", "DataItem", "Definitions", "FileDescription"];
const PROGRAM_PREFIX: &str = "{\"type\":\"node\",\"id\":\"program:";
const NODE_PREFIX: &str = "{\"type\":\"node\",\"id\":\"";
const STATEMENT_PREFIX: &str = "{\"type\":\"node\",\"id\":\"statement:";
const NODE_TYPE: &str = "{\"type\":\"node\"";
const EDGE_TYPE: &str = "{\"type\":\"relationship\"";

pub fn cmd_analyze(o: &Options) -> ExitCode {
    let Some(out) = o.output.clone() else {
        eprintln!("analyze needs -o <folder>.");
        return ExitCode::from(2);
    };
    let root = o.project.clone().unwrap_or_else(|| PathBuf::from("."));
    let workspace = match Workspace::open(&root) {
        Ok(w) => w.with_precompiler_options(&o.precompiler_options),
        Err(e) => {
            eprintln!("{}: {e}", root.display());
            return ExitCode::from(2);
        }
    };
    let root = workspace.project().root().to_path_buf();
    let units = if o.units_plain { Units::Plain } else { Units::Binary };
    let gzip = match o.compress.as_deref() {
        None | Some("gzip") => true,
        Some("none") => false,
        Some(other) => {
            eprintln!("analyze --compress takes gzip or none (ArcadeDB IMPORT DATABASE reads gzip, not {other}).");
            return ExitCode::from(2);
        }
    };
    let level = match o.level.as_deref() {
        None | Some("full") => Level::Full,
        Some("control") => Level::Control,
        Some("summary") => Level::Summary,
        Some(other) => {
            eprintln!("analyze --level takes full, control or summary, not {other}.");
            return ExitCode::from(2);
        }
    };
    if o.program.is_some() && o.base.is_some() {
        eprintln!("analyze --program writes a base layer: it cannot be used with --base.");
        return ExitCode::from(2);
    }
    if let (Some(_), Level::Summary | Level::Control) = (&o.program, level) {
        eprintln!("analyze --program writes the full graph: it cannot be used with --level {}.", level.name());
        return ExitCode::from(2);
    }
    let jobs = Some(o.jobs.unwrap_or_else(default_jobs));
    let result = match &o.base {
        Some(base) => write_upper(base, &workspace, &root, &out, jobs, o.whole_callers, units, gzip, o.apply_sql, level),
        None => write_base(&workspace, &root, &out, jobs, units, gzip, o.stats, level, o.program.as_deref()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{}: {e}", out.display());
            ExitCode::from(3)
        }
    }
}

/// The kind of a routine of the run-time system which a CALL can name, when no program of the
/// project has its name: those of the Micro Focus Unit Testing Framework (`unit-test`), of DL/I
/// (`dli`) and of Pro*COBOL (`oracle`), which `run` executes itself.
fn routine_kind(name: &str) -> Option<&'static str> {
    if cobaltite_runtime::unit_test::routine(name).is_some() {
        Some("unit-test")
    } else if cobaltite_interp::description::dli::exec::is_dli_call(name).is_some() {
        Some("dli")
    } else if cobaltite_interp::description::sql::is_oracle_routine(name) {
        Some("oracle")
    } else {
        None
    }
}

/// A path relative to the project, with `/`.
pub(crate) fn relative(root: &Path, path: &Path) -> String {
    let absolute = |p: &Path| std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    let (p, root) = (absolute(path), absolute(root));
    p.strip_prefix(&root).unwrap_or(&p).to_string_lossy().replace('\\', "/")
}

fn sha256_of(path: &Path) -> Value {
    std::fs::read(path).map_or(Value::Null, |b| json!(index_cache::hex(&Sha256::digest(&b))))
}

/// A reason in the list `unknown` of a vertex, as a line of JSON with the keys as they are: `linkage-memory` as the last one, as
/// it is with the reasons which the unit itself gives, any other as the first.
fn add_unknown(line: &str, reason: &str) -> String {
    let quoted = format!("\"{reason}\"");
    let line = line.trim_end_matches('\r');
    if let Some(at) = line.find("\"unknown\":[") {
        let start = at + "\"unknown\":[".len();
        let list = line[start..].split(']').next().unwrap_or_default();
        let end = start + list.len();
        if list.split(',').any(|r| r == quoted) {
            return line.to_string();
        }
        if reason == cobaltite_graph::LINKAGE_MEMORY && !list.is_empty() {
            return format!("{},{quoted}{}", &line[..end], &line[end..]);
        }
        return format!("{}{quoted},{}", &line[..start], &line[start..]);
    }
    let end = line.rfind("}}").unwrap_or(line.len());
    format!("{},\"unknown\":[{quoted}]{}", &line[..end], &line[end..])
}

/// The lines of a block of lines (bytes between the line ends, without the last `\n`).
fn for_each_line(part: &[u8], mut f: impl FnMut(&[u8]) -> io::Result<()>) -> io::Result<()> {
    let mut start = 0;
    for i in 0..=part.len() {
        if i == part.len() || part[i] == b'\n' {
            if i > start {
                f(&part[start..i])?;
            }
            start = i + 1;
        }
    }
    Ok(())
}

/// An edge line with the APOC id `e<number>`, a local key for the file: the number of the edge in
/// it. The unit files keep the hash of the edge id there; graph.ndjson and upsert.jsonl write this,
/// which gzip makes small, as the hash was noise.
fn with_local_edge_id(line: &[u8], n: u64) -> Vec<u8> {
    const PREFIX: &[u8] = b"{\"type\":\"relationship\",\"id\":\"";
    let mut out = Vec::with_capacity(line.len());
    if let Some(rest) = line.strip_prefix(PREFIX) {
        if let Some(q) = rest.iter().position(|&b| b == b'"') {
            out.extend_from_slice(PREFIX);
            out.extend_from_slice(format!("e{n}").as_bytes());
            out.extend_from_slice(&rest[q..]);
            return out;
        }
    }
    out.extend_from_slice(line);
    out
}

/// How much of the graph is written: everything, or the summary for a scan of a large repository.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Level {
    Full,
    Control,
    Summary,
}

impl Level {
    fn name(self) -> &'static str {
        match self {
            Level::Full => "full",
            Level::Control => "control",
            Level::Summary => "summary",
        }
    }
}

/// The label of a vertex line.
fn vertex_label(line: &str) -> Option<&str> {
    line.strip_prefix(NODE_TYPE)?;
    let at = line.find("\"labels\":[\"")?;
    let rest = &line[at + 11..];
    rest.find('"').map(|end| &rest[..end])
}

/// The label of an edge line: the `label` key, not `labels` of an end.
fn edge_label(line: &str) -> Option<&str> {
    if !line.starts_with(EDGE_TYPE) {
        return None;
    }
    let at = line.find("\"label\":\"")?;
    let rest = &line[at + 9..];
    rest.find('"').map(|end| &rest[..end])
}

/// The id of an end of an edge line: `start` or `end`.
fn end_id<'a>(line: &'a str, end: &str) -> Option<&'a str> {
    let key = format!(",\"{end}\":{{\"id\":\"");
    let at = line.find(&key)?;
    let rest = &line[at + key.len()..];
    rest.find('"').map(|e| &rest[..e])
}

/// Vertices of the summary level: the programs, the interface, the skeleton of sections and
/// paragraphs, and no data items, blocks or plain statements.
const SUMMARY_VERTICES: [&str; 12] = ["Program", "Routine", "Section", "Paragraph", "FileDescription", "File", "Table", "Column", "Copybook", "Container", "Transaction", "Statement"];

fn summary_vertex(line: &str) -> bool {
    let Some(label) = vertex_label(line) else { return false };
    if label == "Statement" {
        // CALL and EXEC CICS statements, which carry CALLS and STARTS.
        line.contains("\"verb\":\"CALL\"") || line.contains("\"verb\":\"EXEC CICS\"")
    } else {
        SUMMARY_VERTICES.contains(&label)
    }
}

/// Whether the file may hold the program: PROGRAM-ID and its name, in any case (bytes, ASCII).
/// A nested program is looked for by its own name, after the last `/`.
fn file_has_program_id(file: &str, want: &str) -> bool {
    let want = want.split_once('@').map_or(want, |(name, _)| name);
    let name = want.rsplit('/').next().unwrap_or(want);
    let has = |b: &[u8], needle: &str| b.windows(needle.len()).any(|w| w.iter().zip(needle.bytes()).all(|(x, y)| x.to_ascii_uppercase() == y));
    std::fs::read(file).is_ok_and(|b| has(&b, "PROGRAM-ID") && has(&b, name))
}

/// Whether the id of a program vertex of `unit` is `want`, or a nested program of that name. A `want`
/// without `@<unit>` is compared with the id without it, so that `--program T` finds `T@src/a.cbl`
/// too (and is refused when another unit has a `T` as well).
fn program_matches(program: &Value, unit: &str, want: &str) -> bool {
    let Some(body) = program.as_str().and_then(|s| s.strip_prefix("program:")) else { return false };
    let plain = body.replacen(&format!("@{unit}"), "", 1);
    let matches = |body: &str| body == want || body.ends_with(&format!("/{want}"));
    if want.contains('@') {
        matches(body)
    } else {
        matches(&plain)
    }
}

/// The links lines of a drill graph (--program): the Routine vertices and the edges with both
/// ends among the vertices of the unit, the shared vertices and the Routine vertices.
fn filter_drill_links(links: &[String], unit_lines: &[String], shared: &[String]) -> Vec<String> {
    const NODE_PREFIX: &str = "{\"type\":\"node\",\"id\":\"";
    let mut have: HashSet<String> = HashSet::new();
    for l in unit_lines.iter().chain(shared.iter()) {
        if l.starts_with(NODE_TYPE) {
            if let Some(id) = node_id(l, NODE_PREFIX) {
                have.insert(id.to_string());
            }
        }
    }
    let mut nodes = Vec::new();
    for l in links {
        if l.starts_with(NODE_TYPE) {
            if let Some(id) = node_id(l, NODE_PREFIX) {
                if vertex_label(l) == Some("Routine") || have.contains(id) {
                    have.insert(id.to_string());
                    nodes.push(l.clone());
                }
            }
        }
    }
    let mut edges = Vec::new();
    for l in links {
        if !l.starts_with(NODE_TYPE) {
            if let (Some(s), Some(e)) = (end_id(l, "start"), end_id(l, "end")) {
                if have.contains(s) && have.contains(e) {
                    edges.push(l.clone());
                }
            }
        }
    }
    nodes.extend(edges);
    nodes
}

/// The lines of a unit of the summary level: its programs, copybooks, files, tables and columns,
/// the skeleton of sections and paragraphs, and the calls: no plain statements, basic blocks,
/// data items, reaching definitions or USES.
fn filter_summary_lines(lines: &[String]) -> Vec<String> {
    let node_prefix = "{\"type\":\"node\",\"id\":\"";
    let mut keep: HashSet<&str> = HashSet::new();
    let mut out = Vec::new();
    for l in lines {
        if l.starts_with(NODE_TYPE) && summary_vertex(l) {
            if let Some(id) = node_id(l, node_prefix) {
                keep.insert(id);
                out.push(l.clone());
            }
        }
    }
    for l in lines {
        let Some(label) = edge_label(l) else { continue };
        let s = end_id(l, "start");
        let e = end_id(l, "end");
        let keep_edge = match label {
            "CONTAINS" => matches!((s, e), (Some(s), Some(e)) if keep.contains(s) && keep.contains(e)),
            "COPIES" | "ASSIGNED_TO" | "STARTS" => s.is_some_and(|s| keep.contains(s)),
            "DEFINES" => matches!((s, e), (Some(s), Some(e)) if keep.contains(s) && keep.contains(e)),
            _ => false,
        };
        if keep_edge {
            out.push(l.clone());
        }
    }
    out
}

/// The lines of the links unit of the summary level: the calls and the CICS transactions, not the
/// PASSES between data items.
fn filter_summary_links(lines: &[String]) -> Vec<String> {
    lines.iter().filter(|l| l.starts_with(NODE_TYPE) || matches!(edge_label(l), Some("CALLS") | Some("RUNS"))).cloned().collect()
}

/// The threads of analyze when --jobs is not given: one for each CPU, each holding the parse of
/// its unit (about 128 MB), within half of the memory available (MemAvailable) and 1.5 GB.
fn default_jobs() -> usize {
    let cpus = std::thread::available_parallelism().map_or(1, |n| n.get());
    let avail = std::fs::read_to_string("/proc/meminfo").ok().and_then(|t| {
        t.lines().find_map(|l| l.strip_prefix("MemAvailable:")).and_then(|r| r.split_whitespace().next()).and_then(|v| v.parse::<u64>().ok()).map(|kb| kb * 1024)
    });
    let budget = avail.map_or(1536 << 20, |a| (a / 2).min(1536 << 20));
    let by_memory = ((budget / (128 << 20)) as usize).max(1);
    cpus.min(by_memory).max(1)
}

/// The kind (`node` or `relationship`) and the type of a graph line.
fn line_kind(line: &str) -> (&'static str, &str) {
    let kind = if line.starts_with(NODE_TYPE) { "node" } else { "relationship" };
    let label_at = if kind == "node" { line.find("\"labels\":[\"") } else { line.find("\"label\":\"") };
    let label = label_at.map_or("", |at| {
        let rest = &line[at + if kind == "node" { 11 } else { 9 }..];
        rest.find('"').map_or("", |end| &rest[..end])
    });
    (kind, label)
}

/// The id of a line of a node type, from its prefix up to the next quote.
fn node_id<'a>(line: & 'a str, prefix: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(prefix)?;
    rest.find('"').map(|end| &rest[..end])
}

/// The key of a unit; `shared` are its programs whose ids have `@<unit>` because another unit has
/// a program of that id too (docs/ai/graph-export/README.md#ids). Without them the key is what it was before
/// ids could have `@<unit>`.
fn key_of(job: &IndexJob, read: &ReadInputs, tool: &Tool, kept: &Path, shared: &[String]) -> Option<String> {
    index_cache::key_of(job, read, tool, kept).map(|k| {
        let mut h = Sha256::new();
        h.update(k.as_bytes());
        h.update(cobaltite_graph::FORMAT.to_le_bytes());
        for name in shared {
            h.update(b"@");
            h.update((name.len() as u64).to_le_bytes());
            h.update(name.as_bytes());
        }
        index_cache::hex(&h.finalize())
    })
}

/// The ids of the programs of a unit which are in no other program, without `program:` and without
/// `@<unit>`, from the program ids of the unit (`programs` of its manifest entry), and those of
/// them which have `@<unit>`. The same for a unit analyzed in this run and one reused from a base.
fn top_programs(unit: &str, programs: &[Value]) -> (Vec<String>, Vec<String>) {
    let suffix = format!("@{unit}");
    let (mut top, mut shared) = (Vec::new(), Vec::new());
    for id in programs.iter().filter_map(Value::as_str).filter_map(|p| p.strip_prefix("program:")) {
        let (plain, has) = match id.strip_suffix(&suffix) {
            Some(plain) => (plain, true),
            None => (id, false),
        };
        // Those in another program are `OUTER/INNER`, or `OUTER@<unit>/INNER`.
        if plain.contains('/') || id.contains(&format!("{suffix}/")) {
            continue;
        }
        top.push(plain.to_string());
        if has {
            shared.push(plain.to_string());
        }
    }
    shared.sort();
    shared.dedup();
    (top, shared)
}

/// For each unit, the ids of its programs in no other one which another unit has too
/// ([`cobaltite_graph::shared_names`]), from the program ids of the units.
fn shared_of<'a>(units: impl IntoIterator<Item = (&'a str, &'a [Value])>) -> BTreeMap<String, Vec<String>> {
    let tops: Vec<(String, Vec<String>)> = units.into_iter().map(|(u, p)| (u.to_string(), top_programs(u, p).0)).collect();
    cobaltite_graph::shared_names(tops.iter().map(|(u, t)| (u.as_str(), t.as_slice())))
}

/// How the unit files are written.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Units {
    /// `.cgu.gz`: the binary unit file of [`crate::unit_file`], gzip at its fast level.
    Binary,
    /// `.jsonl`, for reading by eye (`--units-plain`).
    Plain,
}

impl Units {
    fn ext(self) -> &'static str {
        match self {
            Units::Binary => ".cgu.gz",
            Units::Plain => ".jsonl",
        }
    }
    fn rel(self, unit: &str) -> String {
        format!("units/{unit}{}", self.ext())
    }
    fn of(path: &Path) -> Units {
        if path.to_string_lossy().ends_with(".cgu.gz") { Units::Binary } else { Units::Plain }
    }
    /// What the manifest says of the unit files: their form and compression.
    fn manifest(self) -> Value {
        match self {
            Units::Binary => json!({"form": "cgu", "compression": "gzip"}),
            Units::Plain => json!({"form": "jsonl", "compression": "none"}),
        }
    }
}

/// A file written streamed: gzip by chunks on threads, or plain.
enum Out {
    Par(ParGz),
    Plain(BufWriter<File>),
}

impl Write for Out {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Out::Par(w) => w.write(buf),
            Out::Plain(w) => w.write(buf),
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        match self {
            Out::Par(w) => w.flush(),
            Out::Plain(w) => w.flush(),
        }
    }
}

impl Out {
    fn finish(self) -> io::Result<()> {
        match self {
            Out::Par(w) => w.finish(),
            Out::Plain(mut w) => w.flush(),
        }
    }
}

/// A gzip of several members, each a chunk of [`PAR_CHUNK`] bytes compressed on a thread of its
/// own: gzip at the default level of compression (better than level 1, which the unit files use)
/// at the speed of level 1. A reader of gzip reads the members as one stream. The chunks are cut
/// by the bytes written, so the output is the same with any number of threads.
struct ParGz {
    file: BufWriter<File>,
    buf: Vec<u8>,
    pending: std::collections::VecDeque<std::thread::JoinHandle<io::Result<Vec<u8>>>>,
    workers: usize,
}

const PAR_CHUNK: usize = 8 << 20;

fn gzip_chunk(data: Vec<u8>) -> io::Result<Vec<u8>> {
    let mut e = GzEncoder::new(Vec::with_capacity(data.len() / 10 + 64), Compression::default());
    e.write_all(&data)?;
    e.finish()
}

impl ParGz {
    fn new(file: BufWriter<File>, workers: usize) -> ParGz {
        ParGz { file, buf: Vec::with_capacity(PAR_CHUNK), pending: std::collections::VecDeque::new(), workers: workers.clamp(1, 16) }
    }
    fn drain(&mut self, all: bool) -> io::Result<()> {
        while !self.pending.is_empty() && (all || self.pending.len() > self.workers) {
            let done = self.pending.pop_front().unwrap();
            let bytes = done.join().map_err(|_| io::Error::new(io::ErrorKind::Other, "gzip: a thread panicked"))??;
            self.file.write_all(&bytes)?;
        }
        Ok(())
    }
    fn finish(mut self) -> io::Result<()> {
        // An empty file is still one empty member: a gzip of no bytes.
        let chunk = std::mem::take(&mut self.buf);
        self.pending.push_back(std::thread::spawn(move || gzip_chunk(chunk)));
        self.drain(true)?;
        self.file.flush()
    }
}

impl Write for ParGz {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let mut rest = data;
        while !rest.is_empty() {
            let take = (PAR_CHUNK - self.buf.len()).min(rest.len());
            self.buf.extend_from_slice(&rest[..take]);
            rest = &rest[take..];
            if self.buf.len() == PAR_CHUNK {
                let chunk = std::mem::replace(&mut self.buf, Vec::with_capacity(PAR_CHUNK));
                self.pending.push_back(std::thread::spawn(move || gzip_chunk(chunk)));
                self.drain(false)?;
            }
        }
        Ok(data.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The writer of graph.ndjson (.gz) and upsert.jsonl (.gz): gzip by chunks on threads.
fn writer_big(path: &Path, gz: bool, threads: Option<usize>) -> io::Result<Out> {
    if !gz {
        return Ok(Out::Plain(BufWriter::with_capacity(1 << 20, create(path)?)));
    }
    let workers = threads.unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get().min(8))).min(8);
    Ok(Out::Par(ParGz::new(BufWriter::with_capacity(1 << 20, create(path)?), workers)))
}

fn create(path: &Path) -> io::Result<File> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    File::create(path)
}

/// The bytes of a binary unit file, without its gzip. The gzip trailer gives the size (modulo 2^32),
/// so the bytes are read into one allocation.
fn read_unit(path: &Path) -> io::Result<Vec<u8>> {
    let raw = std::fs::read(path)?;
    let size = raw.len().checked_sub(4).map_or(0, |at| u32::from_le_bytes([raw[at], raw[at + 1], raw[at + 2], raw[at + 3]]) as usize);
    let mut data = Vec::with_capacity(size);
    GzDecoder::new(&raw[..]).read_to_end(&mut data)?;
    Ok(data)
}

/// Writes the lines of a unit, vertices first, as a file of the kind its name says.
fn write_lines(path: &Path, lines: &[String]) -> io::Result<()> {
    match Units::of(path) {
        Units::Binary => {
            let nodes = lines.iter().take_while(|l| l.starts_with(NODE_TYPE)).count();
            let mut w = GzEncoder::new(BufWriter::with_capacity(1 << 20, create(path)?), Compression::fast());
            w.write_all(&crate::unit_file::encode(lines, nodes))?;
            w.finish()?.flush()
        }
        Units::Plain => {
            let mut w = BufWriter::with_capacity(1 << 20, create(path)?);
            for line in lines {
                w.write_all(line.as_bytes())?;
                w.write_all(b"\n")?;
            }
            w.flush()
        }
    }
}

/// Calls `f` for each line of a file without the line end: a unit file of either kind, or JSON lines.
fn for_lines(path: &Path, mut f: impl FnMut(&str)) -> io::Result<()> {
    if Units::of(path) == Units::Binary {
        let data = read_unit(path)?;
        let mut bad = None;
        crate::unit_file::decode(&data, |line, _| match std::str::from_utf8(line) {
            Ok(s) => f(s),
            Err(e) => bad = Some(e),
        })?;
        return bad.map_or(Ok(()), |e| Err(io::Error::new(io::ErrorKind::InvalidData, e)));
    }
    let mut r = BufReader::with_capacity(1 << 20, File::open(path)?);
    let mut buf = String::new();
    loop {
        buf.clear();
        if r.read_line(&mut buf)? == 0 {
            break;
        }
        f(buf.trim_end_matches(['\r', '\n']));
    }
    Ok(())
}

fn unit_lines(path: &Path) -> io::Result<Vec<String>> {
    let mut lines = Vec::new();
    for_lines(path, |l| lines.push(l.to_string()))?;
    Ok(lines)
}

/// Copies a unit file, as the kind the name of `to` says.
fn copy_file(from: &Path, to: &Path) -> io::Result<()> {
    if Units::of(from) == Units::of(to) {
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent)?;
        }
        return std::fs::copy(from, to).map(|_| ());
    }
    write_lines(to, &unit_lines(from)?)
}

/// The vertex lines (`nodes`) or the edge lines of a unit file, each with its line end.
/// A unit file holds the lines of its unit as analysed, before the links: the statements whose
/// CALL finds no program in any unit are given `not-found` here, as the lines are read, and those of
/// `cobaltite_graph::Links::unknown_parameters` and `linkage_memory` their reasons.
fn unit_part(part: &UnitPart, nodes: bool) -> io::Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut put = |line: &[u8]| {
        let mut patched: Option<String> = None;
        if nodes && line.starts_with(STATEMENT_PREFIX.as_bytes()) {
            for (statements, reason) in [(&part.not_found, "not-found"), (&part.unknown_parameters, "parameter")] {
                let l = patched.as_deref().or_else(|| std::str::from_utf8(line).ok()).filter(|_| !statements.is_empty());
                let with = l.filter(|l| node_id(l, STATEMENT_PREFIX).is_some_and(|id| statements.contains(&format!("statement:{id}"))));
                if let Some(l) = with.map(|l| add_unknown(l, reason)) {
                    patched = Some(l);
                }
            }
        }
        if nodes && !part.linkage_memory.is_empty() {
            let l = patched.as_deref().or_else(|| std::str::from_utf8(line).ok());
            let with = l.filter(|l| node_id(l, NODE_PREFIX).is_some_and(|id| part.linkage_memory.contains(id)));
            if let Some(l) = with.map(|l| add_unknown(l, cobaltite_graph::LINKAGE_MEMORY)) {
                patched = Some(l);
            }
        }
        out.extend_from_slice(patched.as_ref().map_or(line, |p| p.as_bytes()));
        out.push(b'\n');
    };
    if Units::of(&part.path) == Units::Binary {
        let data = read_unit(&part.path)?;
        crate::unit_file::decode(&data, |line, node| {
            if node == nodes {
                put(line);
            }
        })?;
    } else {
        let kind = if nodes { NODE_TYPE } else { EDGE_TYPE };
        for_lines(&part.path, |line| {
            if line.starts_with(kind) {
                put(line.as_bytes());
            }
        })?;
    }
    Ok(out)
}

/// A unit file to read, with the statements of the unit which are not found or pass an item to an unknown parameter, and its vertices with
/// `linkage-memory`.
struct UnitPart {
    path: PathBuf,
    not_found: HashSet<String>,
    unknown_parameters: HashSet<String>,
    linkage_memory: HashSet<String>,
}

impl UnitPart {
    fn of(dir: &Path, s: &UnitState) -> UnitPart {
        let set = |all: &[String]| all.iter().cloned().collect();
        UnitPart { path: dir.join(&s.file), not_found: set(&s.not_found), unknown_parameters: set(&s.unknown_parameters), linkage_memory: set(&s.linkage_memory) }
    }
}

/// The most threads which read unit files for graph.ndjson and upsert.jsonl.
const READERS: usize = 8;

/// Reads the parts of the unit files on `threads` threads and gives them to `sink` in the order of
/// `paths`, so the output is the same with any number of threads. A part is read in tens of
/// milliseconds, so at most [`READERS`] threads read, and at most one part a thread waits: the memory
/// stays that of a few units.
fn ordered_parts(paths: &[UnitPart], nodes: bool, threads: Option<usize>, mut sink: impl FnMut(&[u8]) -> io::Result<()>) -> io::Result<()> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{mpsc, Condvar, Mutex};
    let n = paths.len();
    if n == 0 {
        return Ok(());
    }
    let workers = threads.unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get())).min(READERS).min(n).max(1);
    if workers == 1 {
        for p in paths {
            sink(&unit_part(p, nodes)?)?;
        }
        return Ok(());
    }
    let window = workers;
    let next = AtomicUsize::new(0);
    let written = (Mutex::new(0usize), Condvar::new());
    let (tx, rx) = mpsc::channel::<(usize, io::Result<Vec<u8>>)>();
    std::thread::scope(|scope| {
        for _ in 0..workers {
            let tx = tx.clone();
            let (next, written) = (&next, &written);
            scope.spawn(move || loop {
                let k = next.fetch_add(1, Ordering::Relaxed);
                if k >= n {
                    break;
                }
                {
                    let mut w = written.0.lock().unwrap_or_else(|e| e.into_inner());
                    // usize::MAX means the reader has stopped: the check comes first, as MAX + window
                    // would overflow.
                    while *w != usize::MAX && k >= *w + window {
                        w = written.1.wait(w).unwrap_or_else(|e| e.into_inner());
                    }
                    if *w == usize::MAX {
                        break;
                    }
                }
                if tx.send((k, unit_part(&paths[k], nodes))).is_err() {
                    break;
                }
            });
        }
        drop(tx);
        let mut waiting: BTreeMap<usize, Vec<u8>> = BTreeMap::new();
        let mut at = 0;
        let mut result = Ok(());
        let stop = |result: io::Result<()>| {
            *written.0.lock().unwrap_or_else(|e| e.into_inner()) = usize::MAX;
            written.1.notify_all();
            result
        };
        for (k, part) in rx.iter() {
            match part {
                Ok(p) => {
                    waiting.insert(k, p);
                }
                Err(e) => {
                    result = Err(io::Error::new(e.kind(), format!("{}: {e}", paths[k].path.display())));
                    break;
                }
            }
            while let Some(p) = waiting.remove(&at) {
                if let Err(e) = sink(&p) {
                    result = Err(e);
                    break;
                }
                at += 1;
            }
            if result.is_err() {
                break;
            }
            *written.0.lock().unwrap_or_else(|e| e.into_inner()) = at;
            written.1.notify_all();
        }
        if result.is_err() {
            return stop(result);
        }
        result
    })
}

/// What one unit gives, after its file is written.
struct Analyzed {
    unit: String,
    key: Option<String>,
    inputs: Vec<Value>,
    read: ReadInputs,
    interface: Vec<Value>,
    interface_hash: String,
    errors: Vec<String>,
    message: Option<String>,
    /// The bytes of the source and of what it includes which are no character of the encoding.
    bad_bytes: Vec<Value>,
    /// The warnings of what was read which the graph does not show (`cobaltite_graph::Warning`), such as a point
    /// of behaviour no manual settles which was accepted (T0429).
    warnings: Vec<Value>,
    /// The statements which copy a book and have no edge at their place (`cobaltite_graph::unplaced`).
    unplaced_copies: Vec<Value>,
    /// The source was refused or could not be parsed, so that programs of it may be missing.
    is_incomplete: bool,
    programs: Vec<Value>,
    file: String,
}

struct Context<'a> {
    root: &'a Path,
    kept: &'a Path,
    tool: &'a Tool,
    out: &'a Path,
    units: Units,
    level: Level,
    /// The ids of programs which more than one unit has, for each unit with one ([`shared_of`]).
    shared: &'a BTreeMap<String, Vec<String>>,
}

/// The hash of the interface summaries of a unit.
fn hash_of(interface: &[Value]) -> String {
    index_cache::hex(&Sha256::digest(serde_json::to_string(interface).unwrap_or_default().as_bytes()))
}

fn analyze_unit(job: &IndexJob, backend: &CobaltiteBackend, ctx: &Context, unit: &str) -> Analyzed {
    // The control and summary levels have no reaching definitions (Definitions, DEFINES_INTO,
    // REACHES): they are not computed.
    let shared: &[String] = ctx.shared.get(unit).map_or(&[], Vec::as_slice);
    // The key is computed from the files after the parse: none when one of them changed since the
    // parse began, so that a key never stands for files other than those parsed.
    let since = SystemTime::now();
    let (lines, read) = backend.graph_shared(job, ctx.root, unit, ctx.level == Level::Full, shared);
    let key = key_of(job, &read, ctx.tool, ctx.kept, shared).filter(|_| index_cache::unchanged_since(job, &read, since));
    let mut inputs = vec![json!({"path": unit, "sha256": sha256_of(Path::new(&job.file))})];
    let mut files: Vec<&String> = read.files.iter().collect();
    files.sort();
    files.dedup();
    files.retain(|f| relative(ctx.root, Path::new(f)) != unit);
    inputs.extend(files.into_iter().map(|f| json!({"path": relative(ctx.root, Path::new(f)), "sha256": sha256_of(Path::new(f))})));
    let file = ctx.units.rel(unit);
    let path = ctx.out.join(&file);
    // A source which was refused or could not be parsed: programs of it may be missing.
    let is_incomplete = lines.as_ref().map_or(true, |u| u.failed.is_some() || u.is_only_part);
    let (lines, interface, bad_bytes, warnings, unplaced_copies, mut errors, mut message) = match lines {
        Ok(u) => {
            let bad = u.bad_bytes.iter().map(|b| json!({"file": relative(ctx.root, Path::new(&b.file)), "line": b.line, "column": b.column, "text": b.text, "in": if b.in_comment { "comment" } else { "program" }})).collect();
            let warnings = u.warnings.iter().map(|w| warning(ctx.root, w)).collect();
            let message = u.failed.as_ref().map(|e| format!("{unit}: {e}"));
            (Some(u.lines), u.interface, bad, warnings, u.unplaced, u.failed.into_iter().collect(), message)
        }
        Err(e) => (None, Vec::new(), Vec::new(), Vec::new(), Vec::new(), vec![e.to_string()], Some(format!("{unit}: {e}"))),
    };
    let mut programs = Vec::new();
    if let Some(lines) = &lines {
        for line in lines {
            if let Some(id) = node_id(line, PROGRAM_PREFIX) {
                programs.push(Value::String(format!("program:{id}")));
            }
        }
    }
    let lines = lines.unwrap_or_default();
    let lines = match ctx.level {
        Level::Full => lines,
        // All except the reaching definitions of data (Definitions, DEFINES_INTO, REACHES), which
        // were not computed above. The schema still has their types.
        Level::Control => lines,
        Level::Summary => filter_summary_lines(&lines),
    };
    if let Err(e) = write_lines(&path, &lines) {
        errors.push(format!("{}: {e}", path.display()));
        message = Some(format!("{}: {e}", path.display()));
    }
    let interface_hash = hash_of(&interface);
    Analyzed { unit: unit.to_string(), key, inputs, read, interface, interface_hash, errors, bad_bytes, warnings, unplaced_copies, is_incomplete, message, programs, file }
}

fn shared_grammars(entries: &[(String, IndexJob)]) -> Result<Option<(std::sync::Arc<cobaltite_backend::grammars::GrammarSet>, cobaltite_api::ParserSettings)>, String> {
    let Some((_, first)) = entries.first() else {
        return Ok(None);
    };
    let mut cache = cobaltite_backend::grammars::GrammarCache::default();
    match cache.get(&first.settings) {
        Ok(set) => Ok(Some((set, first.settings.clone()))),
        Err(e) => Err(e.to_string()),
    }
}

/// Analyzes the units at `indices`, each on the threads; each writes its unit file in `ctx.out`.
fn analyze_indices(
    entries: &[(String, IndexJob)],
    indices: &[usize],
    ctx: &Context,
    shared: &Option<(std::sync::Arc<cobaltite_backend::grammars::GrammarSet>, cobaltite_api::ParserSettings)>,
    threads: Option<usize>,
) -> Result<Vec<Analyzed>, String> {
    let n = indices.len();
    if n == 0 {
        return Ok(Vec::new());
    }
    let workers = threads.unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get())).min(n).max(1);
    let mut results: Vec<Option<Analyzed>> = (0..n).map(|_| None).collect();
    let stopped = on_threads(
        workers,
        n,
        || {
            let backend = match shared {
                Some((set, settings)) => CobaltiteBackend::with_grammars(set.clone(), settings).map_err(|e| (e.to_string(), 2))?,
                None => CobaltiteBackend::new(),
            };
            backend.set_class_sources(ctx.tool.classes.clone().map(|c| c as _));
            Ok(backend)
        },
        |backend, k| {
            let i = indices[k];
            analyze_unit(&entries[i].1, backend, ctx, &entries[i].0)
        },
        |k, found| {
            if k >= n {
                if let Err((e, _)) = found {
                    eprintln!("{e}");
                }
                return Some(ExitCode::from(2));
            }
            match found {
                Ok(unit) => results[k] = Some(unit),
                Err((e, code)) => {
                    eprintln!("{e}");
                    return Some(ExitCode::from(code));
                }
            }
            None
        },
    );
    if stopped.is_some() {
        return Err("the threads could not start".into());
    }
    let mut out = Vec::new();
    for (k, r) in results.into_iter().enumerate() {
        if let Some(a) = r {
            out.push(a);
        } else {
            let _ = k;
        }
    }
    Ok(out)
}

/// The units of `analyzed` whose program ids have `@<unit>` other than `names` says, analyzed again
/// with `ctx.shared` (which is `names`); the others as they are, in the same order.
fn with_shared_names(
    analyzed: Vec<Analyzed>,
    names: &BTreeMap<String, Vec<String>>,
    entries: &[(String, IndexJob)],
    ctx: &Context,
    grammars: &Option<(std::sync::Arc<cobaltite_backend::grammars::GrammarSet>, cobaltite_api::ParserSettings)>,
    threads: Option<usize>,
) -> Result<Vec<Analyzed>, String> {
    let index: HashMap<&str, usize> = entries.iter().enumerate().map(|(i, (u, _))| (u.as_str(), i)).collect();
    let again: Vec<usize> = analyzed
        .iter()
        .filter(|a| top_programs(&a.unit, &a.programs).1 != names.get(&a.unit).cloned().unwrap_or_default())
        .filter_map(|a| index.get(a.unit.as_str()).copied())
        .collect();
    if again.is_empty() {
        return Ok(analyzed);
    }
    let mut redone: HashMap<String, Analyzed> = analyze_indices(entries, &again, ctx, grammars, threads)?.into_iter().map(|a| (a.unit.clone(), a)).collect();
    Ok(analyzed.into_iter().map(|a| redone.remove(&a.unit).unwrap_or(a)).collect())
}

/// The programs of a unit which the error of its source cut, by their summaries (`cobaltite_graph::Source::is_broken`).
fn cut_of(interface: &[Value]) -> Vec<Value> {
    interface.iter().filter(|s| s["cut"] == json!(true)).map(|s| s["program"].clone()).collect()
}

/// A unit of the run: analyzed now or reused from the base.
struct UnitState {
    unit: String,
    key: Option<String>,
    inputs: Vec<Value>,
    read: Option<ReadInputs>,
    interface: Vec<Value>,
    interface_hash: String,
    programs: Vec<Value>,
    errors: Vec<String>,
    /// See [`Analyzed::bad_bytes`].
    bad_bytes: Vec<Value>,
    /// See [`Analyzed::warnings`].
    warnings: Vec<Value>,
    /// See [`Analyzed::unplaced_copies`]; of a program in `kept` too ([`UnitState::keep_from`]).
    unplaced_copies: Vec<Value>,
    /// See [`Analyzed::is_incomplete`].
    is_incomplete: bool,
    /// Those of `programs` which are as the base has them ([`UnitState::keep_from`]).
    kept: Vec<Value>,
    file: String,
    not_found: Vec<String>,
    /// See `cobaltite_graph::Links::unknown_parameters`.
    unknown_parameters: Vec<String>,
    /// See `cobaltite_graph::Links::linkage_memory`.
    linkage_memory: Vec<String>,
    analyzed: bool,
    /// The unit file exists in `out` (analyzed or copied for --whole-callers).
    in_out: bool,
}

impl UnitState {
    fn entry(&self) -> Value {
        let mut m = Map::new();
        m.insert("key".into(), self.key.clone().map_or(Value::Null, Value::String));
        m.insert("programs".into(), Value::Array(self.programs.clone()));
        m.insert("inputs".into(), Value::Array(self.inputs.clone()));
        m.insert("interface".into(), Value::String(self.interface_hash.clone()));
        m.insert("file".into(), Value::String(self.file.clone()));
        m.insert("errors".into(), json!(self.errors));
        m.insert("bad_bytes".into(), Value::Array(self.bad_bytes.clone()));
        m.insert("warnings".into(), Value::Array(self.warnings.clone()));
        if !self.unplaced_copies.is_empty() {
            m.insert("unplaced_copies".into(), Value::Array(self.unplaced_copies.clone()));
        }
        if self.is_incomplete {
            m.insert("incomplete".into(), json!(true));
        }
        let cut = cut_of(&self.interface);
        if !cut.is_empty() {
            m.insert("cut".into(), Value::Array(cut));
        }
        if !self.kept.is_empty() {
            m.insert("kept".into(), Value::Array(self.kept.clone()));
        }
        if let Some(read) = &self.read {
            m.insert("read".into(), serde_json::to_value(read).unwrap_or(Value::Null));
        }
        m.insert("summary".into(), Value::Array(self.interface.clone()));
        m.insert("not_found".into(), json!(self.not_found));
        m.insert("unknown_parameters".into(), json!(self.unknown_parameters));
        m.insert("linkage_memory".into(), json!(self.linkage_memory));
        Value::Object(m)
    }

    /// For an incomplete unit of an upper layer: the programs which its entry in the base (`old`) has and which are missing now
    /// stay as the base has them, with their vertices, edges and summaries, since a source which cannot be read does not tell
    /// that they were removed. A program which the error cut and the base has whole is one of them, with the programs in it: what
    /// was read of it is left out. Not one which another unit has now (`elsewhere`, without `@<unit>`): it was moved there.
    fn keep_from(&mut self, old: &Value, base_dir: &Path, out: &Path, elsewhere: &BTreeSet<String>) -> Result<(), String> {
        let suffix = format!("@{}", self.unit);
        let plain = |id: &Value| id.as_str().unwrap_or_default().trim_start_matches("program:").replacen(&suffix, "", 1);
        let outermost = |id: &Value| plain(id).split('/').next().unwrap_or_default().to_string();
        let is_moved = |id: &Value| !id.as_str().is_some_and(|i| i.contains(&suffix)) && elsewhere.contains(&outermost(id));
        let programs = old["programs"].as_array().cloned().unwrap_or_default();
        let cut_in_base: Vec<Value> = old["cut"].as_array().cloned().unwrap_or_default();
        let whole: BTreeSet<String> = programs.iter().filter(|id| !plain(id).contains('/') && !cut_in_base.contains(id) && !is_moved(id)).map(plain).collect();
        let replaced: BTreeSet<String> = cut_of(&self.interface).iter().map(outermost).filter(|name| whole.contains(name)).collect();
        let (dropped, stay): (Vec<Value>, Vec<Value>) = std::mem::take(&mut self.programs).into_iter().partition(|id| replaced.contains(&outermost(id)));
        self.programs = stay;
        let now: BTreeSet<String> = self.programs.iter().map(plain).collect();
        let (kept, others): (Vec<Value>, Vec<Value>) = programs.into_iter().partition(|id| !now.contains(&plain(id)) && !is_moved(id));
        if kept.is_empty() {
            return Ok(());
        }
        const KEPT: &str = "kept";
        let owners = program_units(&[(KEPT.to_string(), kept.clone()), (String::new(), others)]);
        let is_kept = |id: &str| unit_of_id(id, &owners).is_some_and(|o| o == KEPT);
        let path = out.join(&self.file);
        let (mut nodes, mut edges): (Vec<String>, Vec<String>) = unit_lines(&path).map_err(|e| format!("{}: {e}", path.display()))?.into_iter().partition(|l| l.starts_with(NODE_TYPE));
        let parsed = |line: &str| serde_json::from_str::<Value>(line).map_err(|e| format!("{}: {e}", self.unit));
        let id_of = |v: &Value| v["id"].as_str().unwrap_or_default().to_string();
        if !dropped.is_empty() {
            self.interface.retain(|s| !dropped.contains(&s["program"]));
            let mut unplaced = Vec::new();
            const DROPPED: &str = "dropped";
            let owners = program_units(&[(DROPPED.to_string(), dropped), (String::new(), self.programs.clone())]);
            let is_dropped = |id: &str| unit_of_id(id, &owners).is_some_and(|o| o == DROPPED);
            for (list, ends) in [(&mut nodes, &[""][..]), (&mut edges, &["/start", "/end"][..])] {
                let mut left = Vec::with_capacity(list.len());
                for line in list.drain(..) {
                    let v = parsed(&line)?;
                    if !ends.iter().any(|end| v.pointer(end).is_some_and(|e| is_dropped(&id_of(e)))) {
                        left.push(line);
                    } else if let Some(p) = v["properties"].as_object().filter(|_| v["label"] == "COPIES") {
                        // The edges of the program which is kept are of the text of the base.
                        let mut copy = cobaltite_graph::unplaced(p, &id_of(&v["end"]));
                        // One which is new in it is in no program of the base.
                        if let Some(program) = kept.iter().find(|id| plain(id) == plain(&v["start"]["id"])) {
                            copy["program"] = program.clone();
                        }
                        unplaced.push(copy);
                    }
                }
                *list = left;
            }
            self.unplaced_copies.splice(0..0, unplaced);
        }
        let mut there = nodes.iter().map(|l| parsed(l).map(|v| id_of(&v))).collect::<Result<HashSet<String>, String>>()?;
        let base_file = base_dir.join(old["file"].as_str().unwrap_or_default());
        // The vertices come first in a unit file.
        for line in unit_lines(&base_file).map_err(|e| format!("{}: {e}", base_file.display()))? {
            let v = parsed(&line)?;
            if line.starts_with(NODE_TYPE) {
                let id = id_of(&v);
                if is_kept(&id) && there.insert(id) {
                    nodes.push(line);
                }
                continue;
            }
            // Its other end may be gone with a program which is read anew; one in no program is a shared vertex.
            let ends = [id_of(&v["start"]), id_of(&v["end"])];
            if ends.iter().any(|id| is_kept(id)) && ends.iter().all(|id| there.contains(id) || unit_of_id(id, &owners).is_none()) {
                edges.push(line);
            }
        }
        nodes.append(&mut edges);
        write_lines(&path, &nodes).map_err(|e| format!("{}: {e}", path.display()))?;
        self.interface.extend(old["summary"].as_array().into_iter().flatten().filter(|s| kept.contains(&s["program"])).cloned());
        self.interface_hash = hash_of(&self.interface);
        self.programs.extend(kept.iter().cloned());
        self.kept = kept;
        Ok(())
    }
}

/// A warning or error of what was read for a unit (`cobaltite_graph::Warning`), as `check --json` has it: a point accepted as
/// `cobaltite_cli::unspecified::noticed` gives it, another as `json::diagnostic` does (docs/using/json.md). `copy`
/// has the COPY statements for a message of the parser; it is empty for the others, as in check. `line` and `column` are left out
/// where the warning has none, as check --json leaves them out for a preprocessing problem which no statement tells.
fn warning(root: &Path, w: &cobaltite_graph::Warning) -> Value {
    let mut m = Map::new();
    m.insert("file".into(), json!(relative(root, Path::new(&w.file))));
    if let Some(line) = w.line {
        m.insert("line".into(), json!(line));
    }
    if let Some(column) = w.column {
        m.insert("column".into(), json!(column));
    }
    if let Some((line, column)) = w.end {
        m.insert("end_line".into(), json!(line));
        m.insert("end_column".into(), json!(column));
    }
    let copy = w.copy.iter().map(|(file, line, column)| json!({"file": relative(root, Path::new(file)), "line": line, "column": column})).collect();
    m.insert("copy".into(), Value::Array(copy));
    let mut d = json!({"severity": if w.is_error { "error" } else if w.is_info { "info" } else { "warning" }, "kind": w.kind, "id": w.id, "text": w.text, "position": Value::Object(m)});
    if w.kind == cobaltite_cli::unspecified::KIND {
        d["name"] = json!(w.name);
        d["class"] = json!(w.class);
        d["level"] = json!(w.level);
        d["source"] = w.source.as_ref().map_or(Value::Null, |(name, version)| json!({"name": name, "version": version}));
    }
    d
}

/// The warnings and errors of a unit analyzed (`Analyzed::warnings`) on standard error, a line each, as check tells them: without what is only information.
fn tell_warnings(warnings: &[Value]) {
    for w in warnings.iter().filter(|w| w["severity"] != "info") {
        let text = |v: &Value| v.as_str().map_or_else(|| v.to_string(), str::to_string);
        let p = &w["position"];
        let at = match (p["line"].as_u64(), p["column"].as_u64()) {
            (Some(line), Some(column)) => format!("{}:{line}:{column}", text(&p["file"])),
            _ => text(&p["file"]),
        };
        eprintln!("{at}: {}: {}", text(&w["severity"]), text(&w["text"]));
    }
}

/// The program ids (`program:X`), without the prefix, by unit, longest first.
fn program_units(units: &[(String, Vec<Value>)]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (unit, programs) in units {
        for p in programs {
            if let Some(id) = p.as_str() {
                out.push((id.trim_start_matches("program:").to_string(), unit.clone()));
            }
        }
    }
    out.sort_by_key(|(p, _)| std::cmp::Reverse(p.len()));
    out
}

/// The unit of a vertex id in a links edge (`statement:P/...#1`, `program:P`, `data:P/R...`).
fn unit_of_id(id: &str, program_units: &[(String, String)]) -> Option<String> {
    let body = id.split_once(':').map(|(_, b)| b).unwrap_or(id);
    for (program, unit) in program_units {
        if body == program || body.starts_with(&format!("{program}/")) || body.starts_with(&format!("{program}#")) {
            return Some(unit.clone());
        }
    }
    None
}

/// The ids of statements or data items by their unit.
fn ids_by_unit(ids: &[String], states: &[UnitState]) -> BTreeMap<String, Vec<String>> {
    let pu = program_units(&states.iter().map(|s| (s.unit.clone(), s.programs.clone())).collect::<Vec<_>>());
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for id in ids {
        if let Some(unit) = unit_of_id(id, &pu) {
            out.entry(unit).or_default().push(id.clone());
        }
    }
    for v in out.values_mut() {
        v.sort();
    }
    out
}

fn schema_sql() -> String {
    let mut s = String::from("-- The types and the indexes of the graph of `cobaltite analyze` (docs/ai/graph-export/README.md).\n");
    for t in VERTEX_TYPES {
        s.push_str(&format!("CREATE VERTEX TYPE {t} IF NOT EXISTS;\n"));
        s.push_str(&format!("CREATE PROPERTY {t}.id IF NOT EXISTS STRING;\n"));
        s.push_str(&format!("CREATE INDEX IF NOT EXISTS ON {t} (id) UNIQUE;\n"));
        s.push_str(&format!("CREATE PROPERTY {t}.unit IF NOT EXISTS STRING;\n"));
        s.push_str(&format!("CREATE INDEX IF NOT EXISTS ON {t} (unit) NOTUNIQUE;\n"));
    }
    for t in EDGE_TYPES {
        s.push_str(&format!("CREATE EDGE TYPE {t} IF NOT EXISTS;\n"));
        s.push_str(&format!("CREATE PROPERTY {t}.id IF NOT EXISTS STRING;\n"));
        s.push_str(&format!("CREATE INDEX IF NOT EXISTS ON {t} (id) UNIQUE;\n"));
        s.push_str(&format!("CREATE PROPERTY {t}.unit IF NOT EXISTS STRING;\n"));
        s.push_str(&format!("CREATE INDEX IF NOT EXISTS ON {t} (unit) NOTUNIQUE;\n"));
    }
    s
}

/// Where `analyze` keeps what it keeps in the project between runs: the names of the programs of
/// each file ([`NameCache`]). The keys leave it out of the listing of a folder which has it
/// ([`index_cache::key_of`]), so writing there changes no key.
fn kept_of(root: &Path) -> PathBuf {
    root.join(".cobaltite-analyze")
}

/// Changes when the form of `names.json` changes.
const NAMES_FORM: u64 = 1;

/// The names of the programs of a file found before ([`cobaltite_graph::top_program_ids`],
/// without those with `/`), with the key of the file then and what was read for it besides the
/// file ([`index_cache::key_of`]), and the run of the cache in which they were found.
struct Names {
    key: String,
    read: ReadInputs,
    names: Vec<String>,
    found_in: u64,
}

/// The names of the programs of each program file, kept in `<kept>/names.json` between runs, so
/// that a drill (`--program`) and `run --coverage --project` parse only the files whose key changed
/// for the `@<unit>` of the ids (docs/ai/graph-export/units.md, "Drill down to one program"). A file is
/// known by its unit; a unit no longer in the project is dropped when the cache is written.
struct NameCache {
    path: PathBuf,
    runs: u64,
    units: BTreeMap<String, Names>,
}

impl NameCache {
    /// What is kept in `kept`; nothing if it cannot be read or is of another form, so that every
    /// file is parsed again.
    fn load(kept: &Path) -> NameCache {
        let path = kept.join("names.json");
        let mut cache = NameCache { path, runs: 0, units: BTreeMap::new() };
        let Some(value) = std::fs::read_to_string(&cache.path).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else {
            return cache;
        };
        if value["form"].as_u64() != Some(NAMES_FORM) {
            return cache;
        }
        cache.runs = value["runs"].as_u64().unwrap_or(0);
        for (unit, v) in value["units"].as_object().into_iter().flatten() {
            let (Some(key), Some(found_in), Ok(read), Ok(names)) = (
                v["key"].as_str(),
                v["found_in"].as_u64(),
                serde_json::from_value::<ReadInputs>(v["read"].clone()),
                serde_json::from_value::<Vec<String>>(v["names"].clone()),
            ) else {
                continue;
            };
            cache.units.insert(unit.clone(), Names { key: key.to_string(), read, names, found_in });
        }
        cache
    }

    /// The names kept for `unit`, if its key is still the one they were found with.
    fn hit(&self, unit: &str, job: &IndexJob, tool: &Tool, kept: &Path) -> Option<&Names> {
        let names = self.units.get(unit)?;
        (index_cache::key_of(job, &names.read, tool, kept).as_deref() == Some(names.key.as_str())).then_some(names)
    }

    /// Keeps `now` (key, read, names by unit) for the units of the project: an entry whose key and
    /// names are those kept keeps its run, the others get this run. Writes the file only if
    /// something changed, through a temporary file, so that it is never half written. A cache which
    /// cannot be written is said and left: the names are then found again in the next run.
    fn update(self, now: BTreeMap<String, (String, ReadInputs, Vec<String>)>) {
        let run = self.runs + 1;
        let mut fresh = false;
        let mut units = BTreeMap::new();
        for (unit, (key, read, names)) in now {
            let found_in = match self.units.get(&unit) {
                Some(old) if old.key == key && old.names == names => old.found_in,
                _ => {
                    fresh = true;
                    run
                }
            };
            units.insert(unit, Names { key, read, names, found_in });
        }
        let dropped = self.units.keys().any(|u| !units.contains_key(u));
        if !fresh && !dropped {
            return;
        }
        let runs = if fresh { run } else { self.runs };
        let entries: Map<String, Value> = units
            .iter()
            .map(|(u, n)| (u.clone(), json!({"key": n.key, "found_in": n.found_in, "names": n.names, "read": n.read})))
            .collect();
        let text = json!({"form": NAMES_FORM, "runs": runs, "units": entries}).to_string();
        let write = || -> io::Result<()> {
            if let Some(folder) = self.path.parent() {
                std::fs::create_dir_all(folder)?;
            }
            let temporary = self.path.with_file_name(format!("names.json.{}.tmp", std::process::id()));
            std::fs::write(&temporary, text)?;
            std::fs::rename(&temporary, &self.path).inspect_err(|_| _ = std::fs::remove_file(&temporary))
        };
        if let Err(e) = write() {
            eprintln!("{}: {e}; the names of the programs are found again in the next run.", self.path.display());
        }
    }
}

/// The names of the programs of each unit of a run which parsed every unit (`analyzed` has them
/// all), into the [`NameCache`]: a drill after it parses no file for them. A unit with errors is
/// left out, as [`shared_names_of`] parses it for its names in its own way, and so is one of whose
/// files one changed after `since`, the time before the units were parsed
/// ([`index_cache::unchanged_since`]).
fn keep_names(analyzed: &[Analyzed], entries: &[(String, IndexJob)], tool: &Tool, kept: &Path, since: SystemTime) {
    let index: HashMap<&str, usize> = entries.iter().enumerate().map(|(i, (u, _))| (u.as_str(), i)).collect();
    let mut now = BTreeMap::new();
    for a in analyzed.iter().filter(|a| a.errors.is_empty()) {
        let Some(&i) = index.get(a.unit.as_str()) else { continue };
        if let Some(key) = index_cache::key_of(&entries[i].1, &a.read, tool, kept).filter(|_| index_cache::unchanged_since(&entries[i].1, &a.read, since)) {
            now.insert(a.unit.clone(), (key, a.read.clone(), top_programs(&a.unit, &a.programs).0));
        }
    }
    let cache = NameCache::load(kept);
    // Units with errors keep what was kept for them, if still right.
    for (unit, job) in entries {
        if !now.contains_key(unit) {
            if let Some(n) = cache.hit(unit, job, tool, kept) {
                now.insert(unit.clone(), (n.key.clone(), n.read.clone(), n.names.clone()));
            }
        }
    }
    cache.update(now);
}

/// For each unit of `entries`, the ids of its programs in no other one which another unit has too
/// ([`shared_of`]), as `analyze` finds them: each program file is parsed for the names of its
/// programs ([`cobaltite_graph::top_program_ids`]), not for its graph, unless the [`NameCache`] in
/// `kept` has them for its key. A file which cannot be parsed has no programs, as in `analyze`.
fn shared_names_of(entries: &[(String, IndexJob)], threads: Option<usize>, tool: &Tool, kept: &Path) -> Result<BTreeMap<String, Vec<String>>, String> {
    // Before any file is parsed: a file changed after this is not kept ([`index_cache::unchanged_since`]).
    let since = SystemTime::now();
    let cache = NameCache::load(kept);
    let n = entries.len();
    let mut tops: Vec<Vec<String>> = vec![Vec::new(); n];
    let mut now = BTreeMap::new();
    let mut misses = Vec::new();
    for (k, (unit, job)) in entries.iter().enumerate() {
        match cache.hit(unit, job, tool, kept) {
            Some(found) => {
                tops[k] = found.names.clone();
                now.insert(unit.clone(), (found.key.clone(), found.read.clone(), found.names.clone()));
            }
            None => misses.push(k),
        }
    }
    if !misses.is_empty() {
        let grammars = shared_grammars(entries)?;
        let m = misses.len();
        let workers = threads.unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get())).min(m).max(1);
        let stopped = on_threads(
            workers,
            m,
            || match &grammars {
                Some((set, settings)) => CobaltiteBackend::with_grammars(set.clone(), settings).map_err(|e| (e.to_string(), 2)),
                None => Ok(CobaltiteBackend::new()),
            },
            |backend, j| backend.top_program_ids(&entries[misses[j]].1),
            |j, found| match found {
                Ok((names, read)) if j < m => {
                    let k = misses[j];
                    // As [`top_programs`] reads them from the ids: a name with `/` is not told from a
                    // nested program there.
                    if let Ok(names) = names {
                        tops[k] = names.into_iter().filter(|n| !n.contains('/')).collect();
                        let (unit, job) = &entries[k];
                        if let Some(key) = index_cache::key_of(job, &read, tool, kept).filter(|_| index_cache::unchanged_since(job, &read, since)) {
                            now.insert(unit.clone(), (key, read, tops[k].clone()));
                        }
                    }
                    None
                }
                Ok(_) => None,
                Err((e, code)) => {
                    eprintln!("{e}");
                    Some(ExitCode::from(code))
                }
            },
        );
        if stopped.is_some() {
            return Err("the threads could not start".into());
        }
    }
    let names = cobaltite_graph::shared_names(entries.iter().zip(&tops).map(|((u, _), t)| (u.as_str(), t.as_slice())));
    cache.update(now);
    Ok(names)
}

/// The program files of the project in `folder`, each by its canonical path (symbolic links,
/// `.` and `..` resolved; on Windows the case of the file system), with its unit, and the
/// [`shared_names_of`] its units. For the ids of `run --coverage`, which must be those of `analyze`. With the
/// options of Pro*COBOL of the command line.
pub(crate) fn project_shared_names(folder: &Path, precompiler_options: &[String]) -> Result<(BTreeMap<PathBuf, String>, BTreeMap<String, Vec<String>>), String> {
    let workspace = Workspace::open(folder).map_err(|e| e.to_string())?.with_precompiler_options(precompiler_options);
    let root = workspace.project().root().to_path_buf();
    let entries = job_entries(&workspace, &root);
    let names = shared_names_of(&entries, None, &Tool::of(&workspace), &kept_of(&root))?;
    let mut files = BTreeMap::new();
    for (unit, job) in &entries {
        let path = std::fs::canonicalize(&job.file).map_err(|e| format!("{}: {e}", job.file))?;
        files.insert(path, unit.clone());
    }
    Ok((files, names))
}

fn job_entries(workspace: &Workspace, root: &Path) -> Vec<(String, IndexJob)> {
    let mut jobs = workspace.jobs(&workspace.programs());
    jobs.iter().for_each(|j| crate::reading::tell_settings(&j.settings));
    let mut entries: Vec<(String, IndexJob)> = jobs.drain(..).map(|j| (relative(root, Path::new(&j.file)), j)).collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    entries
}

/// A temporary folder of this run, which goes with it.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Scratch, String> {
        crate::targets::own_folder("cobaltite-analyze").map(Scratch).map_err(|e| format!("{}: {e}", std::env::temp_dir().display()))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write_base(workspace: &Workspace, root: &Path, out: &Path, threads: Option<usize>, units: Units, gzip: bool, stats: bool, level: Level, program: Option<&str>) -> Result<(), String> {
    let out = &analyze_output::checked(out, root, &[])?;
    let entries = job_entries(workspace, root);
    if entries.is_empty() {
        eprintln!("warning: the project has no source, so its graph is empty");
    }
    // A drill (`program`) is analysed in a folder of its own first: an earlier output goes only once the program is found.
    let (begun, scratch) = match program {
        None => (Some(Output::begin(out, &entries.iter().map(|(unit, _)| units.rel(unit)).collect::<Vec<_>>())?), None),
        Some(_) => (None, Some(Scratch::new()?)),
    };
    let work = scratch.as_ref().map_or(out.as_path(), |s| s.0.as_path());
    let tool = Tool::of(workspace);
    let kept = kept_of(root);
    let none = BTreeMap::new();
    let ctx = Context { root, kept: &kept, tool: &tool, out: work, units, level, shared: &none };
    let shared = shared_grammars(&entries)?;
    let want = program.map(|p| {
        // `NAME@<unit>`: the unit keeps its case.
        let p = p.trim();
        match p.split_once('@') {
            Some((name, unit)) => format!("{}@{unit}", name.trim_matches(|c| c == '"' || c == '\'').to_uppercase()),
            None => p.trim_matches(|c| c == '"' || c == '\'').to_uppercase(),
        }
    });
    let all: Vec<usize> = (0..entries.len()).collect();
    let indices: Vec<usize> = match &want {
        None => all,
        Some(w) => {
            let candidates: Vec<usize> = (0..entries.len()).filter(|&i| file_has_program_id(&entries[i].1.file, w)).collect();
            if candidates.is_empty() { all } else { candidates }
        }
    };
    let since = SystemTime::now();
    let analyzed = analyze_indices(&entries, &indices, &ctx, &shared, threads)?;
    // Programs of one id in more than one unit: those units again, with `@<unit>` in the ids. A
    // drill parsed only some units; the names of all the others decide too, so that its ids are
    // those of the full graph. Their names come from the name cache where the key of the file is
    // unchanged; a run which parsed every unit keeps their names there for the next drill.
    let names = if want.is_some() && indices.len() < entries.len() {
        shared_names_of(&entries, threads, &tool, &kept)?
    } else {
        keep_names(&analyzed, &entries, &tool, &kept, since);
        shared_of(analyzed.iter().map(|a| (a.unit.as_str(), a.programs.as_slice())))
    };
    let analyzed = with_shared_names(analyzed, &names, &entries, &Context { shared: &names, ..ctx }, &shared, threads)?;
    let (analyzed, output) = match (&want, begun) {
        (None, Some(begun)) => (analyzed, begun),
        (w, _) => {
            let w = w.as_deref().unwrap_or_default();
            let having: BTreeSet<String> = analyzed.iter().filter(|a| a.programs.iter().any(|p| program_matches(p, &a.unit, w))).map(|a| a.unit.clone()).collect();
            if having.is_empty() {
                return Err(format!("program {program:?} is not in the project"));
            }
            if having.len() > 1 {
                return Err(format!("program {program:?} is in more than one unit: {}; name one as NAME@<unit>", having.iter().cloned().collect::<Vec<_>>().join(", ")));
            }
            let keep = having.iter().next().unwrap().clone();
            let analyzed: Vec<Analyzed> = analyzed.into_iter().filter(|a| a.unit == keep).collect();
            let begun = Output::begin(out, &[units.rel(&keep)])?;
            for a in &analyzed {
                copy_file(&work.join(&a.file), &out.join(&a.file)).map_err(|e| format!("{}: {e}", a.file))?;
            }
            (analyzed, begun)
        }
    };
    let mut states = Vec::new();
    let mut summaries = Vec::new();
    for a in analyzed {
        if let Some(m) = &a.message {
            eprintln!("{m}");
        }
        tell_warnings(&a.warnings);
        summaries.extend(a.interface.iter().cloned());
        states.push(UnitState {
            unit: a.unit,
            key: a.key,
            inputs: a.inputs,
            read: Some(a.read),
            interface: a.interface,
            interface_hash: a.interface_hash,
            programs: a.programs,
            errors: a.errors,
            bad_bytes: a.bad_bytes,
            warnings: a.warnings,
            unplaced_copies: a.unplaced_copies,
            is_incomplete: a.is_incomplete,
            kept: Vec::new(),
            file: a.file,
            not_found: Vec::new(),
            unknown_parameters: Vec::new(),
            linkage_memory: Vec::new(),
            analyzed: true,
            in_out: true,
        });
    }
    let shared_lines = cobaltite_graph::shared(&summaries);
    let cobaltite_graph::Links { lines: links, not_found, unknown_parameters, linkage_memory } = cobaltite_graph::links(&summaries, &workspace.project().config().cics.transactions, &routine_kind);
    let links = if level == Level::Summary { filter_summary_links(&links) } else { links };
    let of_linkage = ids_by_unit(&linkage_memory, &states);
    for s in &mut states {
        s.linkage_memory = of_linkage.get(&s.unit).cloned().unwrap_or_default();
    }
    // Of a program which was found, so for the graph of one program too.
    let up_map = ids_by_unit(&unknown_parameters, &states);
    for s in &mut states {
        s.unknown_parameters = up_map.get(&s.unit).cloned().unwrap_or_default();
    }
    let links = match &want {
        None => {
            let nf_map = ids_by_unit(&not_found, &states);
            for s in &mut states {
                s.not_found = nf_map.get(&s.unit).cloned().unwrap_or_default();
            }
            links
        }
        Some(_) => {
            // The drill graph is the unit and what is made of it: links to vertices of this unit
            // or to a routine of the run-time system, not to programs of other units.
            let mut unit_lines_all = Vec::new();
            for s in &states {
                let path = out.join(&s.file);
                unit_lines_all.extend(unit_lines(&path).map_err(|e| format!("{}: {e}", path.display()))?);
            }
            filter_drill_links(&links, &unit_lines_all, &shared_lines)
        }
    };
    output.writes("links.jsonl")?;
    write_plain_lines(&out.join("links.jsonl"), &links)?;
    output.writes("shared.jsonl")?;
    write_plain_lines(&out.join("shared.jsonl"), &shared_lines)?;

    // graph.ndjson (or .gz): all vertices, then all edges, streamed from the unit files.
    let graph_file = if gzip { "graph.ndjson.gz" } else { "graph.ndjson" };
    output.writes(graph_file)?;
    let mut gw = writer_big(&out.join(graph_file), gzip, threads).map_err(|e| e.to_string())?;
    let kinds = [NODE_TYPE, EDGE_TYPE];
    let unit_paths: Vec<UnitPart> = states.iter().map(|s| UnitPart::of(out, s)).collect();
    let mut counts: BTreeMap<(&str, String), (u64, u64)> = BTreeMap::new();
    let put = |line: &[u8], gw: &mut Out, counts: &mut BTreeMap<(&str, String), (u64, u64)>| -> io::Result<()> {
        gw.write_all(line)?;
        gw.write_all(b"\n")?;
        if stats {
            if let Ok(l) = std::str::from_utf8(line) {
                let (kind, label) = line_kind(l);
                let e = counts.entry((kind, label.to_string())).or_default();
                e.0 += 1;
                e.1 += (line.len() + 1) as u64;
            }
        }
        Ok(())
    };
    let mut edge_n: u64 = 0;
    for (k, kind) in kinds.iter().enumerate() {
        let nodes = k == 0;
        ordered_parts(&unit_paths, nodes, threads, |part| {
            if nodes && !stats {
                return gw.write_all(part);
            }
            for_each_line(part, |line| {
                if nodes {
                    put(line, &mut gw, &mut counts)
                } else {
                    edge_n += 1;
                    let b = with_local_edge_id(line, edge_n);
                    put(&b, &mut gw, &mut counts)
                }
            })
        })
        .map_err(|e| e.to_string())?;
        for line in &links {
            if line.starts_with(kind) {
                if nodes {
                    put(line.as_bytes(), &mut gw, &mut counts).map_err(|e| e.to_string())?;
                } else {
                    edge_n += 1;
                    let b = with_local_edge_id(line.as_bytes(), edge_n);
                    put(&b, &mut gw, &mut counts).map_err(|e| e.to_string())?;
                }
            }
        }
        if k == 0 {
            for line in &shared_lines {
                put(line.as_bytes(), &mut gw, &mut counts).map_err(|e| e.to_string())?;
            }
        }
    }
    gw.finish().map_err(|e| e.to_string())?;
    if stats {
        let mut rows: Vec<((&str, String), (u64, u64))> = counts.into_iter().collect();
        rows.sort_by(|a, b| b.1 .1.cmp(&a.1 .1).then(a.0.cmp(&b.0)));
        let (lines, bytes) = rows.iter().fold((0u64, 0u64), |(l, b), (_, (c, n))| (l + c, b + n));
        println!("{:<8} {:<14} {:>12} {:>14} {:>8}", "kind", "label", "lines", "bytes", "MB");
        for ((kind, label), (c, n)) in &rows {
            println!("{:<8} {:<14} {:>12} {:>14} {:>8.1}", kind, label, c, n, *n as f64 / 1e6);
        }
        println!("{:<8} {:<14} {:>12} {:>14} {:>8.1}", "all", "", lines, bytes, bytes as f64 / 1e6);
    }
    output.writes("schema.sql")?;
    std::fs::write(out.join("schema.sql"), schema_sql()).map_err(|e| e.to_string())?;

    let mut manifest_units = Map::new();
    for s in &states {
        manifest_units.insert(s.unit.clone(), s.entry());
    }
    let manifest = json!({
        "format": cobaltite_graph::FORMAT,
        "cobaltite": format!("{}+{}", env!("CARGO_PKG_VERSION"), tool.hash),
        "layer": "base",
        "base": null,
        "units": manifest_units,
        "links": {"file": "links.jsonl"},
        "shared": {"file": "shared.jsonl"},
        "graph": {"file": graph_file},
        "level": level.name(),
        "unit_files": units.manifest(),
        "analyzed": states.iter().map(|s| s.unit.clone()).collect::<Vec<_>>(),
    });
    let mut manifest = manifest;
    if let Some(w) = &want {
        manifest["program"] = json!(w);
    }
    output.writes("manifest.json")?;
    std::fs::write(out.join("manifest.json"), serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())? + "\n").map_err(|e| e.to_string())?;
    output.finish()
}

fn write_plain_lines(path: &Path, lines: &[String]) -> Result<(), String> {
    let mut w = BufWriter::new(create(path).map_err(|e| e.to_string())?);
    for line in lines {
        w.write_all(line.as_bytes()).map_err(|e| e.to_string())?;
        w.write_all(b"\n").map_err(|e| e.to_string())?;
    }
    w.flush().map_err(|e| e.to_string())
}

fn read_lines(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path).map(|t| t.lines().map(|l| l.trim_end_matches('\r').to_string()).filter(|l| !l.is_empty()).collect()).unwrap_or_default()
}

fn label_of(v: &Value) -> String {
    if v["type"] == "node" {
        v["labels"][0].as_str().unwrap_or_default().to_string()
    } else {
        v["label"].as_str().unwrap_or_default().to_string()
    }
}

fn sql_string(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

fn sql_value(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => sql_string(s),
        Value::Array(a) => format!("[{}]", a.iter().map(sql_value).collect::<Vec<_>>().join(", ")),
        Value::Object(_) => sql_string(&v.to_string()),
    }
}

fn sql_props(props: &Map<String, Value>) -> String {
    props.iter().map(|(k, v)| format!("`{k}` = {}", sql_value(v))).collect::<Vec<_>>().join(", ")
}

/// One statement of upsert.jsonl as SQL, in `apply.sql`.
fn upsert_statement(line: &str) -> String {
    let v: Value = serde_json::from_str(line).unwrap_or_default();
    let empty = Map::new();
    let props = v["properties"].as_object().unwrap_or(&empty);
    let label = label_of(&v);
    if v["type"] == "node" {
        let id = v["id"].as_str().unwrap_or_default();
        format!("UPDATE {label} SET {} UPSERT WHERE id = {};\n", sql_props(props), sql_string(id))
    } else {
        let from_label = v["start"]["labels"][0].as_str().unwrap_or_default();
        let to_label = v["end"]["labels"][0].as_str().unwrap_or_default();
        let from = v["start"]["id"].as_str().unwrap_or_default();
        let to = v["end"]["id"].as_str().unwrap_or_default();
        format!(
            "CREATE EDGE {label} FROM (SELECT FROM {from_label} WHERE id = {}) TO (SELECT FROM {to_label} WHERE id = {}) SET {};\n",
            sql_string(from),
            sql_string(to),
            sql_props(props)
        )
    }
}

/// Reads lines of a text file, gzip or plain, as they are.
fn open_text(path: &Path) -> io::Result<Box<dyn BufRead>> {
    let file = BufReader::with_capacity(1 << 20, File::open(path)?);
    if path.extension().is_some_and(|e| e == "gz") {
        Ok(Box::new(BufReader::with_capacity(1 << 20, MultiGzDecoder::new(file))))
    } else {
        Ok(Box::new(file))
    }
}

/// The SQL of a block of lines of upsert.jsonl, one statement a line.
fn apply_sql_block(lines: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(lines.len());
    for line in lines.split(|&b| b == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.is_empty() {
            continue;
        }
        if let Ok(s) = std::str::from_utf8(line) {
            out.extend_from_slice(upsert_statement(s).as_bytes());
        }
    }
    out
}

/// The script of the layer for ArcadeDB: the deletes, then each line of upsert.jsonl as SQL.
/// `upsert.jsonl` may be gzip. The lines are independent, so blocks of them are converted on
/// `threads` threads and written in order: the output is the same with any number.
fn write_apply_sql(path: &Path, deletes: &[Value], upsert_path: &Path, threads: Option<usize>) -> Result<(), String> {
    let mut w = BufWriter::with_capacity(1 << 20, create(path).map_err(|e| e.to_string())?);
    let mut out = |s: &str| w.write_all(s.as_bytes()).map_err(|e| e.to_string());
    out(&format!("{} (docs/ai/graph-export/README.md).\nBEGIN;\n", analyze_output::APPLY_SQL))?;
    for d in deletes {
        if let Some(unit) = d["unit"].as_str() {
            for t in UNIT_TYPES {
                out(&format!("DELETE FROM {t} WHERE unit = {};\n", sql_string(unit)))?;
            }
        } else if let (Some(id), Some(label)) = (d["id"].as_str(), d["label"].as_str()) {
            out(&format!("DELETE FROM {label} WHERE id = {};\n", sql_string(id)))?;
        }
    }
    drop(out);
    let workers = threads.unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get())).clamp(1, 16);
    let mut r = open_text(upsert_path).map_err(|e| format!("{}: {e}", upsert_path.display()))?;
    if workers <= 1 {
        let mut block = Vec::new();
        loop {
            if !read_block(&mut r, &mut block).map_err(|e| e.to_string())? {
                break;
            }
            w.write_all(&apply_sql_block(&block)).map_err(|e| e.to_string())?;
        }
    } else {
        std::thread::scope(|scope| -> Result<(), String> {
            let mut pending: std::collections::VecDeque<std::thread::ScopedJoinHandle<'_, Vec<u8>>> = std::collections::VecDeque::new();
            loop {
                let mut block = Vec::new();
                if !read_block(&mut r, &mut block).map_err(|e| e.to_string())? {
                    break;
                }
                pending.push_back(scope.spawn(move || apply_sql_block(&block)));
                while pending.len() >= workers * 2 {
                    let done = pending.pop_front().unwrap();
                    let bytes = done.join().map_err(|_| "apply.sql: a thread panicked".to_string())?;
                    w.write_all(&bytes).map_err(|e| e.to_string())?;
                }
            }
            while let Some(done) = pending.pop_front() {
                let bytes = done.join().map_err(|_| "apply.sql: a thread panicked".to_string())?;
                w.write_all(&bytes).map_err(|e| e.to_string())?;
            }
            Ok(())
        })?;
    }
    w.write_all(b"COMMIT;\n").map_err(|e| e.to_string())?;
    w.flush().map_err(|e| e.to_string())
}

/// Reads lines of `r` into `block` up to about 8 MB, at a line end. False at the end.
fn read_block(r: &mut Box<dyn BufRead>, block: &mut Vec<u8>) -> io::Result<bool> {
    const BLOCK: usize = 8 << 20;
    block.clear();
    while block.len() < BLOCK {
        let n = r.read_until(b'\n', block)?;
        if n == 0 {
            break;
        }
    }
    Ok(!block.is_empty())
}

fn write_upper(base_path: &Path, workspace: &Workspace, root: &Path, out: &Path, threads: Option<usize>, whole_callers: bool, units: Units, gzip: bool, apply_sql: bool, level: Level) -> Result<(), String> {
    let base_bytes = std::fs::read(base_path).map_err(|e| format!("{}: {e}", base_path.display()))?;
    let base: Value = serde_json::from_slice(&base_bytes).map_err(|e| format!("{}: {e}", base_path.display()))?;
    if base["format"] != json!(cobaltite_graph::FORMAT) {
        return Err(format!(
            "base manifest is format {}, this cobaltite writes format {}: write a new base layer with analyze -o",
            base["format"],
            cobaltite_graph::FORMAT
        ));
    }
    if base["layer"] != json!("base") {
        return Err(format!(
            "{} is the manifest of an upper layer, which has only what differs from its base: give --base the manifest of a base layer, which analyze -o writes without --base",
            base_path.display()
        ));
    }
    let base_level = base.get("level").and_then(Value::as_str).unwrap_or("full");
    if base_level != level.name() {
        return Err(format!("base manifest is level {base_level}, this run is --level {}: write a new base layer with analyze -o", level.name()));
    }
    let base_dir = base_path.parent().unwrap_or_else(|| Path::new("."));
    let base_units: BTreeMap<String, Value> = base["units"].as_object().map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_default();
    let base_links_path = base_dir.join(base["links"]["file"].as_str().unwrap_or("links.jsonl"));
    let base_shared_path = base_dir.join(base["shared"]["file"].as_str().unwrap_or("shared.jsonl"));
    // The folders with files of the base: by the path given, by that of the file it leads to, and as the manifest names them.
    let base_file = std::fs::canonicalize(base_path).map_err(|e| format!("{}: {e}", base_path.display()))?;
    let base_folders = [Some(base_dir), base_file.parent(), base_links_path.parent(), base_shared_path.parent()];
    let base_folders: Vec<PathBuf> = base_folders.into_iter().flatten().map(|f| if f.as_os_str().is_empty() { PathBuf::from(".") } else { f.to_path_buf() }).collect();
    let out = &analyze_output::checked(out, root, &base_folders)?;
    let entries = job_entries(workspace, root);
    let n = entries.len();
    let tool = Tool::of(workspace);
    let kept = kept_of(root);
    let none = BTreeMap::new();
    let ctx = Context { root, kept: &kept, tool: &tool, out, units, level, shared: &none };
    let shared_grammars = shared_grammars(&entries)?;

    // Units whose key is that of the base are reused: not parsed again. The key of a unit with
    // `@<unit>` in its ids has those names (from the ids in the base).
    let mut reused: BTreeMap<usize, (String, ReadInputs, Vec<Value>)> = BTreeMap::new();
    for (i, (unit, job)) in entries.iter().enumerate() {
        let Some(old) = base_units.get(unit) else { continue };
        let (Some(read_val), Some(summary), Some(base_key), Some(nf)) = (old.get("read"), old.get("summary"), old["key"].as_str(), old.get("not_found")) else { continue };
        if !summary.is_array() || !nf.is_array() {
            continue;
        }
        let Ok(read): Result<ReadInputs, _> = serde_json::from_value(read_val.clone()) else { continue };
        let base_shared = top_programs(unit, old["programs"].as_array().map_or(&[][..], Vec::as_slice)).1;
        if key_of(job, &read, &tool, &kept, &base_shared).as_deref() == Some(base_key) {
            reused.insert(i, (base_key.to_string(), read, summary.as_array().cloned().unwrap_or_default()));
        }
    }
    let output = Output::begin(out, &entries.iter().map(|(unit, _)| units.rel(unit)).collect::<Vec<_>>())?;
    let first: Vec<usize> = (0..n).filter(|i| !reused.contains_key(i)).collect();
    let first_results = analyze_indices(&entries, &first, &ctx, &shared_grammars, threads)?;
    let mut analyzed_map: HashMap<usize, Analyzed> = HashMap::new();
    for k in 0..first.len() {
        if let Some(a) = first_results.get(k) {
            if let Some(m) = &a.message {
                eprintln!("{m}");
            }
            tell_warnings(&a.warnings);
            analyzed_map.insert(first[k], Analyzed { unit: a.unit.clone(), key: a.key.clone(), inputs: a.inputs.clone(), read: a.read.clone(), interface: a.interface.clone(), interface_hash: a.interface_hash.clone(), errors: a.errors.clone(), bad_bytes: a.bad_bytes.clone(), warnings: a.warnings.clone(), unplaced_copies: a.unplaced_copies.clone(), is_incomplete: a.is_incomplete, message: a.message.clone(), programs: a.programs.clone(), file: a.file.clone() });
        }
    }
    // Actually `analyze_indices` keeps the order of `indices`; map them directly.
    let mut states: Vec<UnitState> = Vec::new();
    let mut missing: Vec<usize> = Vec::new();
    for i in 0..n {
        let (unit, _) = &entries[i];
        if let Some((base_key, read, summary)) = reused.get(&i) {
            let old = &base_units[unit];
            states.push(UnitState {
                unit: unit.clone(),
                key: Some(base_key.clone()),
                inputs: old["inputs"].as_array().cloned().unwrap_or_default(),
                read: Some(read.clone()),
                interface: summary.clone(),
                interface_hash: old["interface"].as_str().unwrap_or_default().to_string(),
                programs: old["programs"].as_array().cloned().unwrap_or_default(),
                errors: old["errors"].as_array().cloned().unwrap_or_default().into_iter().filter_map(|v| v.as_str().map(String::from)).collect(),
                bad_bytes: old["bad_bytes"].as_array().cloned().unwrap_or_default(),
                warnings: old["warnings"].as_array().cloned().unwrap_or_default(),
                unplaced_copies: old["unplaced_copies"].as_array().cloned().unwrap_or_default(),
                is_incomplete: old["incomplete"] == json!(true),
                kept: Vec::new(),
                file: units.rel(unit),
                not_found: old["not_found"].as_array().cloned().unwrap_or_default().into_iter().filter_map(|v| v.as_str().map(String::from)).collect(),
                unknown_parameters: old["unknown_parameters"].as_array().cloned().unwrap_or_default().into_iter().filter_map(|v| v.as_str().map(String::from)).collect(),
                linkage_memory: old["linkage_memory"].as_array().cloned().unwrap_or_default().into_iter().filter_map(|v| v.as_str().map(String::from)).collect(),
                analyzed: false,
                in_out: false,
            });
        } else if let Some(a) = analyzed_map.remove(&i) {
            states.push(UnitState {
                unit: a.unit,
                key: a.key,
                inputs: a.inputs,
                read: Some(a.read),
                interface: a.interface,
                interface_hash: a.interface_hash,
                programs: a.programs,
                errors: a.errors,
                bad_bytes: a.bad_bytes,
                warnings: a.warnings,
                unplaced_copies: a.unplaced_copies,
                is_incomplete: a.is_incomplete,
                kept: Vec::new(),
                file: a.file,
                not_found: Vec::new(),
                unknown_parameters: Vec::new(),
                linkage_memory: Vec::new(),
                analyzed: true,
                in_out: true,
            });
        } else {
            missing.push(i);
        }
    }
    if !missing.is_empty() {
        return Err("internal error: units not analyzed".into());
    }
    // What an incomplete unit had in the base and has not now stays.
    let keep = |states: &mut Vec<UnitState>, i: usize| -> Result<(), String> {
        let Some(old) = base_units.get(&states[i].unit).filter(|_| states[i].analyzed && states[i].is_incomplete) else { return Ok(()) };
        let elsewhere = states.iter().enumerate().filter(|(k, _)| *k != i).flat_map(|(_, s)| top_programs(&s.unit, &s.programs).0).collect();
        states[i].keep_from(old, base_dir, out, &elsewhere)
    };
    for i in 0..states.len() {
        keep(&mut states, i)?;
    }
    // Programs of one id in more than one unit (docs/ai/graph-export/README.md#ids). A unit whose ids do not
    // have `@<unit>` as the project now asks is analyzed again: one analyzed above without it, and
    // one reused from the base where a second program of its id was added or the other removed,
    // which so becomes changed.
    let names = shared_of(states.iter().map(|s| (s.unit.as_str(), s.programs.as_slice())));
    let again: Vec<usize> = (0..n).filter(|&i| top_programs(&states[i].unit, &states[i].programs).1 != names.get(&states[i].unit).cloned().unwrap_or_default()).collect();
    for a in analyze_indices(&entries, &again, &Context { shared: &names, ..ctx }, &shared_grammars, threads)? {
        let Some(i) = again.iter().copied().find(|&i| entries[i].0 == a.unit) else { continue };
        states[i] = UnitState {
            unit: a.unit,
            key: a.key,
            inputs: a.inputs,
            read: Some(a.read),
            interface: a.interface,
            interface_hash: a.interface_hash,
            programs: a.programs,
            errors: a.errors,
            bad_bytes: a.bad_bytes,
            warnings: a.warnings,
            unplaced_copies: a.unplaced_copies,
            is_incomplete: a.is_incomplete,
            kept: Vec::new(),
            file: a.file,
            not_found: Vec::new(),
            unknown_parameters: Vec::new(),
            linkage_memory: Vec::new(),
            analyzed: true,
            in_out: true,
        };
        keep(&mut states, i)?;
    }
    for s in states.iter().filter(|s| !s.kept.is_empty()) {
        let names: Vec<&str> = s.kept.iter().filter_map(Value::as_str).collect();
        eprintln!("{}: kept as the base has them, as the source could not be read to its end: {}", s.unit, names.join(", "));
    }
    let mut summaries = Vec::new();
    for s in &states {
        summaries.extend(s.interface.iter().cloned());
    }
    let shared_lines = cobaltite_graph::shared(&summaries);
    let cobaltite_graph::Links { lines: links, not_found, unknown_parameters, linkage_memory } = cobaltite_graph::links(&summaries, &workspace.project().config().cics.transactions, &routine_kind);
    let links = if level == Level::Summary { filter_summary_links(&links) } else { links };
    let nf_map = ids_by_unit(&not_found, &states);
    let up_map = ids_by_unit(&unknown_parameters, &states);
    let of_linkage = ids_by_unit(&linkage_memory, &states);
    // A reused unit whose links changed (a callee was removed or added, or something in the project can leave an item of LINKAGE
    // now, or not any more, or a header has other parameters) has other statements with `not-found` or `parameter`, or other vertices
    // with `linkage-memory`. Its unit file holds its lines
    // before the links, so it is not parsed again: the file is copied from the base, and what is new is put in as it is read.
    let mut relinked: BTreeSet<String> = BTreeSet::new();
    for s in &mut states {
        let cur = nf_map.get(&s.unit).cloned().unwrap_or_default();
        let cur_parameters = up_map.get(&s.unit).cloned().unwrap_or_default();
        let cur_linkage = of_linkage.get(&s.unit).cloned().unwrap_or_default();
        if !s.analyzed && (cur != s.not_found || cur_parameters != s.unknown_parameters || cur_linkage != s.linkage_memory) {
            let old = &base_units[&s.unit];
            let src = base_dir.join(old["file"].as_str().unwrap_or_default());
            copy_file(&src, &out.join(&s.file)).map_err(|e| format!("{}: {e}", src.display()))?;
            s.in_out = true;
            relinked.insert(s.unit.clone());
        }
        s.not_found = cur;
        s.unknown_parameters = cur_parameters;
        s.linkage_memory = cur_linkage;
    }

    let current: BTreeMap<String, usize> = states.iter().enumerate().map(|(i, s)| (s.unit.clone(), i)).collect();

    // Links and shared vertices, by id, with their lines as written.
    let indexed = |lines: &[String]| -> BTreeMap<String, (Value, String)> {
        lines
            .iter()
            .filter_map(|l| {
                let v: Value = serde_json::from_str(l).ok()?;
                let id = if v["type"] == "relationship" { v["properties"]["id"].as_str()? } else { v["id"].as_str()? }.to_string();
                Some((id, (v, l.clone())))
            })
            .collect()
    };
    let base_links = indexed(&read_lines(&base_links_path));
    let base_shared = indexed(&read_lines(&base_shared_path));
    let cur_links = indexed(&links);
    let cur_shared = indexed(&shared_lines);
    let is_edge = |v: &Value| v["type"] == "relationship";
    type Diff = (BTreeSet<String>, BTreeSet<String>, BTreeSet<String>);
    let changed_of = |base: &BTreeMap<String, (Value, String)>, cur: &BTreeMap<String, (Value, String)>| -> Diff {
        let (mut new, mut changed, mut gone) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
        for (id, (v, _)) in cur {
            match base.get(id) {
                None => {
                    new.insert(id.clone());
                }
                Some((old, _)) if old != v => {
                    changed.insert(id.clone());
                }
                _ => {}
            }
        }
        for id in base.keys() {
            if !cur.contains_key(id) {
                gone.insert(id.clone());
            }
        }
        (new, changed, gone)
    };
    let (links_new, links_changed, links_gone) = changed_of(&base_links, &cur_links);
    let (shared_new, shared_changed, shared_gone) = changed_of(&base_shared, &cur_shared);

    let mut added: BTreeSet<String> = BTreeSet::new();
    let mut changed: BTreeSet<String> = BTreeSet::new();
    let mut removed: BTreeSet<String> = BTreeSet::new();
    for s in &states {
        if !base_units.contains_key(&s.unit) {
            added.insert(s.unit.clone());
        } else if s.analyzed || relinked.contains(&s.unit) {
            changed.insert(s.unit.clone());
        }
    }
    for unit in base_units.keys() {
        if !current.contains_key(unit) {
            removed.insert(unit.clone());
        }
    }
    let mut forced: BTreeSet<String> = BTreeSet::new();
    if whole_callers {
        let cur_pu = program_units(&states.iter().map(|s| (s.unit.clone(), s.programs.clone())).collect::<Vec<_>>());
        let base_pu = program_units(&base_units.iter().map(|(u, e)| (u.clone(), e["programs"].as_array().cloned().unwrap_or_default())).collect::<Vec<_>>());
        let changed_edges: BTreeSet<String> = links_new.union(&links_changed).chain(links_gone.iter()).cloned().collect();
        for id in changed_edges {
            let v = cur_links.get(&id).map(|x| &x.0).or_else(|| base_links.get(&id).map(|x| &x.0));
            let Some(v) = v.filter(|v| is_edge(v)) else { continue };
            for end in ["start", "end"] {
                if let Some(eid) = v[end]["id"].as_str() {
                    for unit in [unit_of_id(eid, &cur_pu), unit_of_id(eid, &base_pu)].into_iter().flatten() {
                        if current.contains_key(&unit) && !added.contains(&unit) && !changed.contains(&unit) {
                            forced.insert(unit);
                        }
                    }
                }
            }
        }
    }
    let changed_all: BTreeSet<String> = changed.union(&forced).cloned().collect();
    let touched_units: BTreeSet<String> = added.union(&changed_all).cloned().collect();

    // For --whole-callers, a reused unit is copied from the base as its whole unit file.
    for unit in &forced {
        let i = current[unit];
        if !states[i].in_out {
            let old = &base_units[unit];
            let src = base_dir.join(old["file"].as_str().unwrap_or_default());
            let dst = out.join(&states[i].file);
            copy_file(&src, &dst).map_err(|e| format!("{}: {e}", src.display()))?;
            states[i].in_out = true;
        }
    }

    // delete.jsonl
    let mut deletes: Vec<Value> = Vec::new();
    let mut unit_deletes: BTreeSet<String> = touched_units.clone();
    unit_deletes.extend(removed.iter().cloned());
    for unit in &unit_deletes {
        deletes.push(json!({"type": "delete", "unit": unit}));
    }
    let mut id_deletes: BTreeMap<String, String> = BTreeMap::new();
    for id in shared_gone.iter().chain(shared_changed.iter()) {
        id_deletes.insert(id.clone(), label_of(&base_shared[id].0));
    }
    for id in links_gone.iter().chain(links_changed.iter()) {
        id_deletes.insert(id.clone(), label_of(&base_links[id].0));
    }
    for (id, label) in &id_deletes {
        deletes.push(json!({"type": "delete", "id": id, "label": label}));
    }

    // upsert.jsonl (or .gz), vertices first, then edges, streamed from the unit files.
    let upsert_file = if gzip { "upsert.jsonl.gz" } else { "upsert.jsonl" };
    let upsert_path = out.join(upsert_file);
    output.writes(upsert_file)?;
    {
        let mut w = writer_big(&upsert_path, gzip, threads).map_err(|e| e.to_string())?;
        let touched_paths: Vec<UnitPart> = touched_units.iter().map(|unit| UnitPart::of(out, &states[current[unit]])).collect();
        ordered_parts(&touched_paths, true, threads, |part| w.write_all(part)).map_err(|e| e.to_string())?;
        let mut write = |line: &str| -> Result<(), String> {
            w.write_all(line.as_bytes()).map_err(|e| e.to_string())?;
            w.write_all(b"\n").map_err(|e| e.to_string())
        };
        for id in shared_new.iter().chain(shared_changed.iter()) {
            if let Some((_, line)) = cur_shared.get(id) {
                write(line)?;
            }
        }
        let mut link_edges_up: BTreeSet<String> = BTreeSet::new();
        let mut link_nodes_up: Vec<String> = Vec::new();
        for id in links_new.iter().chain(links_changed.iter()) {
            if let Some((v, line)) = cur_links.get(id) {
                if is_edge(v) {
                    link_edges_up.insert(id.clone());
                } else {
                    link_nodes_up.push(line.clone());
                }
            }
        }
        for line in &link_nodes_up {
            write(line)?;
        }
        let touched_programs: Vec<(String, String)> = program_units(&touched_units.iter().filter_map(|u| current.get(u).map(|&i| (u.clone(), states[i].programs.clone()))).collect::<Vec<_>>());
        for (id, (v, _)) in &cur_links {
            if !is_edge(v) || link_edges_up.contains(id) {
                continue;
            }
            let touches = ["start", "end"].iter().any(|end| v[end]["id"].as_str().and_then(|eid| unit_of_id(eid, &touched_programs)).is_some());
            if touches {
                link_edges_up.insert(id.clone());
            }
        }
        drop(write);
        let mut edge_n: u64 = 0;
        ordered_parts(&touched_paths, false, threads, |part| {
            for_each_line(part, |line| {
                edge_n += 1;
                let b = with_local_edge_id(line, edge_n);
                w.write_all(&b)?;
                w.write_all(b"\n")
            })
        })
        .map_err(|e| e.to_string())?;
        for id in &link_edges_up {
            if let Some((_, line)) = cur_links.get(id) {
                edge_n += 1;
                let b = with_local_edge_id(line.as_bytes(), edge_n);
                w.write_all(&b).map_err(|e| e.to_string())?;
                w.write_all(b"\n").map_err(|e| e.to_string())?;
            }
        }
        w.finish().map_err(|e| e.to_string())?;
    }

    let list = |units: &BTreeSet<String>, from_current: bool| -> Vec<Value> {
        units
            .iter()
            .map(|u| {
                let programs = if from_current {
                    current.get(u).map(|&i| states[i].programs.clone()).unwrap_or_default()
                } else {
                    base_units.get(u).and_then(|e| e["programs"].as_array().cloned()).unwrap_or_default()
                };
                let mut entry = json!({"unit": u, "programs": programs});
                if from_current && current.get(u).is_some_and(|&i| states[i].is_incomplete) {
                    entry["incomplete"] = json!(true);
                }
                entry
            })
            .collect()
    };
    let changes = json!({
        "added": list(&added, true),
        "changed": list(&changed_all, true),
        "removed": list(&removed, false),
    });

    // manifest.json: the base with the upper layer applied.
    let mut manifest = base.clone();
    manifest["layer"] = json!("upper");
    manifest["level"] = json!(level.name());
    manifest["unit_files"] = units.manifest();
    manifest["upsert"] = json!({"file": upsert_file});
    manifest["base"] = json!(index_cache::hex(&Sha256::digest(&base_bytes)));
    let mut m_units = base_units.clone();
    for u in &removed {
        m_units.remove(u);
    }
    for u in &touched_units {
        let i = current[u];
        if states[i].analyzed {
            m_units.insert(u.clone(), states[i].entry());
        } else if let Some(old) = base_units.get(u) {
            let mut e = old.clone();
            e["file"] = json!(states[i].file);
            e["not_found"] = json!(states[i].not_found);
            e["unknown_parameters"] = json!(states[i].unknown_parameters);
            e["linkage_memory"] = json!(states[i].linkage_memory);
            m_units.insert(u.clone(), e);
        }
    }
    manifest["units"] = Value::Object(m_units.into_iter().collect::<Map<String, Value>>());
    manifest["analyzed"] = json!(states.iter().filter(|s| s.analyzed).map(|s| s.unit.clone()).collect::<Vec<_>>());

    // Write the upper folder. The analyzed units' files are already there; a copied one is too.
    output.writes("changes.json")?;
    std::fs::write(out.join("changes.json"), serde_json::to_string_pretty(&changes).map_err(|e| e.to_string())? + "\n").map_err(|e| e.to_string())?;
    output.writes("delete.jsonl")?;
    std::fs::write(out.join("delete.jsonl"), deletes.iter().map(|d| format!("{d}\n")).collect::<String>()).map_err(|e| e.to_string())?;
    if apply_sql {
        output.writes("apply.sql")?;
        write_apply_sql(&out.join("apply.sql"), &deletes, &upsert_path, threads)?;
    }
    output.writes("manifest.json")?;
    std::fs::write(out.join("manifest.json"), serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())? + "\n").map_err(|e| e.to_string())?;
    output.finish()
}

#[cfg(test)]
mod ordered_parts_test {
    use super::*;

    /// A missing unit file is an error, not a panic in the threads which wait for the reader to stop.
    #[test]
    fn error_stops_the_threads() {
        let dir = std::env::temp_dir().join(format!("cobaltite-ordered-parts-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let ok: Vec<String> = (0..2000).map(|k| format!("{{\"id\":\"{k}\"}}")).collect();
        let good = dir.join("good.jsonl");
        write_lines(&good, &ok).unwrap();
        let paths: Vec<UnitPart> = (0..64)
            .map(|k| UnitPart { path: if k == 40 { dir.join("missing.jsonl") } else { good.clone() }, not_found: HashSet::new(), unknown_parameters: HashSet::new(), linkage_memory: HashSet::new() })
            .collect();
        let mut seen = 0usize;
        let r = ordered_parts(&paths, true, Some(8), |_| {
            seen += 1;
            Ok(())
        });
        assert!(r.is_err(), "the missing file is an error");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A gzip of several members, as graph.ndjson.gz and upsert.jsonl.gz are written, is read as
    /// one stream.
    #[test]
    fn reads_all_gzip_members() {
        let dir = std::env::temp_dir().join(format!("cobaltite-multi-gz-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("a.jsonl.gz");
        let member = |s: &str| {
            let mut w = GzEncoder::new(Vec::new(), Compression::default());
            w.write_all(s.as_bytes()).unwrap();
            w.finish().unwrap()
        };
        let mut bytes = member("{\"a\":1}\n");
        bytes.extend(member("{\"b\":2}\n"));
        std::fs::write(&path, bytes).unwrap();
        let mut r = open_text(&path).unwrap();
        let mut block = Vec::new();
        assert!(read_block(&mut r, &mut block).unwrap());
        assert_eq!(String::from_utf8(block).unwrap(), "{\"a\":1}\n{\"b\":2}\n");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod name_cache_test {
    use super::*;

    /// A file edited after its parse began is not kept in the name cache: its key, computed from
    /// the file as it is now, would stand for the new PROGRAM-ID with the old names, and later
    /// drills would give ids other than those of the full graph (docs/ai/graph-export/units.md, "Drill down
    /// to one program"). The same file left alone is kept.
    #[test]
    fn a_file_edited_during_the_parse_is_not_kept() {
        let root = std::env::temp_dir().join(format!("cobaltite-name-cache-edit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let file = root.join("p.cbl");
        std::fs::write(&file, "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\n").unwrap();
        let entries = vec![("p.cbl".to_string(), IndexJob { file: file.to_string_lossy().into_owned(), settings: Default::default() })];
        // What the parse of the old file found.
        let analyzed = || Analyzed {
            unit: "p.cbl".into(),
            key: None,
            inputs: Vec::new(),
            read: ReadInputs::default(),
            interface: Vec::new(),
            interface_hash: String::new(),
            errors: Vec::new(),
            message: None,
            bad_bytes: Vec::new(),
            warnings: Vec::new(),
            unplaced_copies: Vec::new(),
            is_incomplete: false,
            programs: vec![json!("program:P")],
            file: String::new(),
        };
        let kept = kept_of(&root);
        let tool = Tool { hash: "tool".into(), classes: None };
        std::thread::sleep(index_cache::FILE_TIME_LAG * 3);
        let since = SystemTime::now();
        // The edit, during the parse: later than the lag of file times (index_cache::FILE_TIME_LAG).
        std::thread::sleep(index_cache::FILE_TIME_LAG * 3);
        std::fs::write(&file, "IDENTIFICATION DIVISION.\nPROGRAM-ID. Q.\n").unwrap();
        keep_names(&[analyzed()], &entries, &tool, &kept, since);
        assert!(NameCache::load(&kept).units.is_empty(), "an entry of a file edited during the parse was kept");
        std::fs::write(&file, "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\n").unwrap();
        std::thread::sleep(index_cache::FILE_TIME_LAG * 3);
        let since = SystemTime::now();
        keep_names(&[analyzed()], &entries, &tool, &kept, since);
        let cache = NameCache::load(&kept);
        assert_eq!(cache.units["p.cbl"].names, vec!["P".to_string()]);
        assert!(cache.hit("p.cbl", &entries[0].1, &tool, &kept).is_some());
        let _ = std::fs::remove_dir_all(&root);
    }
}
