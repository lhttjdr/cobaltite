//! Where the time of one cycle of the AI edit loop goes, phase by phase, in one process
//! (`docs/ai/ai-loop.md`, "Is reparsing the bottleneck?"; `tools/ai-loop/measure.py` runs it):
//!
//! `loop_phases ROOT [--files N] [--threads T] [--rounds R] [--graph-once] [--no-graph]`
//!
//! ROOT is a project with a `cobaltite.toml`. Its first N programs are each opened (parsed
//! from nothing, keeping what [`cobaltite_parser::KeptParse`] keeps), then changed R times by
//! each kind of edit, as an agent changes a file: one statement added, a whole paragraph
//! replaced, a data item added. After every change it times, for that file:
//!
//! - `lex`: the token pipeline alone, with COPY, REPLACE and EXEC SQL INCLUDE (the stream
//!   which the parser reads), drained;
//! - `parse`: `Session::parse_again` with what was kept, which reads the stream again, parses
//!   what the change can reach and converts the result; `reused`/`units` are of
//!   `cobaltite_core::kept`;
//! - `cold`: the same text parsed with nothing kept, for comparison;
//! - `model`: the semantic model (names, layouts, flow);
//! - `messages`: the diagnostics of the model, as `check` gives them;
//! - `graph`: the unit of the CFG/DFD graph (`cobaltite_graph::unit`), as `analyze` writes it;
//!   with `--graph-once` only when the file is opened (it takes minutes on the largest programs),
//!   with `--no-graph` never.
//!
//! The T threads each take every T-th file, each with a session of its own on the shared
//! grammars, as several agents would. Then one copybook which many of the files copy is
//! changed, and each file which copies it is parsed again with what it kept. Each line of
//! output is one JSON object; the last ones give the start-up cost (the grammars) and the
//! memory (VmRSS and VmHWM of Linux).

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Instant;

use cobaltite_api::{ParserSettings, ProjectFileKind, SqlPrecompiler};
use cobaltite_backend::grammars::{GrammarCache, GrammarSet};
use cobaltite_backend::session::{self, Session};
use cobaltite_cobol::files::CobolFiles;
use cobaltite_cobol::{CobolProject, CopybookPaths, StandardCobolProject};
use cobaltite_parser::KeptParse;

/// See `--graph-once`.
static GRAPH_ONCE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// See `--no-graph`.
static NO_GRAPH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

struct Args {
    root: PathBuf,
    files: usize,
    threads: usize,
    rounds: usize,
}

fn args() -> Args {
    let mut a = Args { root: PathBuf::new(), files: 8, threads: 1, rounds: 5 };
    let mut it = std::env::args().skip(1);
    while let Some(x) = it.next() {
        let mut number = |what: &str| it.next().and_then(|n| n.parse().ok()).unwrap_or_else(|| panic!("{what} needs a number"));
        match x.as_str() {
            "--files" => a.files = number("--files"),
            "--threads" => a.threads = number("--threads").max(1),
            "--rounds" => a.rounds = number("--rounds"),
            "--graph-once" => GRAPH_ONCE.store(true, std::sync::atomic::Ordering::Relaxed),
            "--no-graph" => NO_GRAPH.store(true, std::sync::atomic::Ordering::Relaxed),
            _ => a.root = PathBuf::from(x),
        }
    }
    assert!(!a.root.as_os_str().is_empty(), "usage: loop_phases ROOT [--files N] [--threads T] [--rounds R] [--graph-once] [--no-graph]");
    a
}

/// VmRSS and VmHWM of this process, in KB (0 where there is no `/proc`).
fn memory() -> (u64, u64) {
    let text = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let field = |name: &str| {
        text.lines().find(|l| l.starts_with(name)).and_then(|l| l.split_whitespace().nth(1)).and_then(|n| n.parse().ok()).unwrap_or(0)
    };
    (field("VmRSS:"), field("VmHWM:"))
}

fn ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

/// The token stream of the parser, with the copybooks, drained; the number of tokens.
fn lex(set: &GrammarSet, path: &str, text: &str, settings: &ParserSettings) -> usize {
    let opts = session::options(path, text, settings).expect("options");
    let extensions: Vec<&str> = opts.copybook_extensions.iter().map(|e| e.trim().trim_start_matches('.')).collect();
    CobolFiles::set_thread_copybook_extensions(Some(&extensions));
    // As `CobolParser::with_grammars` sets up its project.
    let mut project = StandardCobolProject::new();
    project.set_default_format(opts.format);
    project.set_default_preprocessing(opts.preprocessing);
    project.set_default_tab_length(opts.tab_length).expect("tab length");
    project.set_default_tab_stops(opts.tab_stops.clone());
    let predefined = opts.dialect.map(|d| d.predefined(opts.target)).unwrap_or_default();
    project.set_defines(predefined);
    project.set_symbols(opts.symbols.clone());
    project.set_working_folder(opts.working_folder.clone());
    project.set_explicit_copybook_extensions(opts.copy_extensions_first.clone());
    for p in opts.copybook_paths.clone() {
        project.add_copybook_path(p).expect("copybook path");
    }
    let project: Rc<dyn CobolProject> = Rc::new(project);
    let mut tokens = cobaltite_parser::tokens::cobol_tokens(Some(Path::new(path)), text, &project, &set.grammars, opts.dialect, false);
    let mut n = 0;
    while tokens.next().is_some() {
        n += 1;
    }
    n
}

/// The edits, as an agent makes them. `n` makes each one differ from the last.
#[derive(Clone, Copy)]
enum Edit {
    Statement,
    Paragraph,
    Data,
}

impl Edit {
    fn name(self) -> &'static str {
        match self {
            Edit::Statement => "statement",
            Edit::Paragraph => "paragraph",
            Edit::Data => "data",
        }
    }

    fn apply(self, text: &str, n: usize) -> String {
        let mut lines: Vec<String> = text.lines().map(String::from).collect();
        let procedure = lines.iter().position(|l| l.to_uppercase().contains("PROCEDURE DIVISION")).unwrap_or(0);
        // Paragraph headers: a name in area A ending with a period.
        let is_header = |l: &str| {
            l.len() > 8 && !l[..7].contains('*') && l.as_bytes()[7] != b' ' && l.trim_end().ends_with('.') && !l[7..].trim().contains(' ')
        };
        match self {
            Edit::Statement => {
                // After a sentence in the last third, a little further on each time; never after
                // the END PROGRAM of the program.
                let end = (procedure..lines.len()).find(|&i| lines[i].to_uppercase().contains("END PROGRAM")).unwrap_or(lines.len());
                let mut from = procedure + (end - procedure) * 2 / 3 + n;
                if from >= end {
                    from = procedure + 1;
                }
                if let Some(i) = (from..end).find(|&i| lines[i].trim_end().ends_with('.')) {
                    lines.insert(i + 1, format!("           DISPLAY 'STEP {n}'."));
                }
            }
            Edit::Paragraph => {
                let headers: Vec<usize> = (procedure + 1..lines.len()).filter(|&i| is_header(&lines[i])).collect();
                if headers.len() >= 2 {
                    // A paragraph in the middle, another one each round.
                    let k = (headers.len() / 2 + n) % (headers.len() - 1);
                    let (start, end) = (headers[k] + 1, headers[k + 1]);
                    let body = (end - start).max(1);
                    let mut new: Vec<String> = (0..body).map(|j| format!("           DISPLAY 'ROUND {n} LINE {j}'")).collect();
                    if let Some(last) = new.last_mut() {
                        last.push('.');
                    }
                    lines.splice(start..end, new);
                }
            }
            Edit::Data => {
                if let Some(i) = lines.iter().position(|l| l.to_uppercase().contains("WORKING-STORAGE SECTION")) {
                    lines.insert(i + 1, format!("       01  WS-ADDED-{n:04}               PIC X(10) VALUE SPACES."));
                }
            }
        }
        let mut s = lines.join("\n");
        s.push('\n');
        s
    }
}

/// What one file keeps between its changes.
struct Open {
    path: String,
    unit: String,
    text: String,
    settings: ParserSettings,
    kept: KeptParse,
}

/// Times all phases for the file's current text, and prints them as a line of JSON.
fn cycle(session: &mut Session, set: &GrammarSet, root: &Path, open: &mut Open, edit: &str, round: usize, thread: usize, cold: bool) {
    let start = Instant::now();
    let tokens = lex(set, &open.path, &open.text, &open.settings);
    let lex_ms = ms(start);
    let start = Instant::now();
    let parsed = session.parse_again(&open.path, open.text.clone(), &open.settings, &mut open.kept).expect("parse");
    let parse_ms = ms(start);
    let (reused, units) = open.kept.counts();
    let cold_ms = if cold {
        let start = Instant::now();
        let mut fresh = KeptParse::default();
        let again = session.parse_again(&open.path, open.text.clone(), &open.settings, &mut fresh).expect("parse");
        drop(again);
        ms(start)
    } else {
        f64::NAN
    };
    let retained = parsed.retained;
    let rules = session::rules(&open.settings).expect("rules");
    let start = Instant::now();
    // As `cobaltite_backend`'s model of a retained parse.
    let options = cobaltite_semantics::Options {
        rules,
        hirdb: retained.sql == SqlPrecompiler::HiRdb,
        db2: retained.sql == SqlPrecompiler::Db2,
        pro_cobol: retained.sql == SqlPrecompiler::Oracle,
        open_esql: retained.sql == SqlPrecompiler::OpenEsql,
        oracle: retained.oracle,
        initialized: false,
        transactions: retained.transactions.clone(),
        directives: retained.directives.clone(),
        byte_order_mark: None,
        source_bytes: Default::default(),
        encoding: Some(retained.encoding.clone()),
    };
    let model = retained.tree.as_ref().map(|t| cobaltite_semantics::analyze(t, options)).unwrap_or_default();
    let model_ms = ms(start);
    // The diagnostics of the model gathered and sorted, errors first, as `check` lists them.
    let start = Instant::now();
    let mut messages: Vec<(bool, String)> = model
        .programs
        .iter()
        .flat_map(|p| &p.issues)
        .map(|i| (!matches!(i.certainty, cobaltite_semantics::Certainty::Sure), i.text.clone()))
        .collect();
    messages.sort();
    let messages_ms = ms(start);
    let start = Instant::now();
    // With --graph-once the graph is made only when the file is opened: on the largest programs
    // it takes minutes (the REACHES of the data flow).
    let skip = NO_GRAPH.load(std::sync::atomic::Ordering::Relaxed) || GRAPH_ONCE.load(std::sync::atomic::Ordering::Relaxed) && edit != "open";
    let lines = match &retained.tree {
        _ if skip => 0,
        Some(tree) => {
            let parse_sql = |sql: &str| session.parse_sql(sql);
            let storage = cobaltite_project::storage_unknown(&open.settings);
            // Nothing here looks at COPIES, so those which are not in the tree are left out.
            let source = cobaltite_graph::Source { unit: &open.unit, root, file: Path::new(&open.path), parse_sql: &parse_sql, shared_names: &[], storage_unknown: storage.as_deref(), is_broken: false, inclusions: &cobaltite_core::trees::Inclusions::default() };
            cobaltite_graph::unit(tree, &model, &source).lines.len()
        }
        None => 0,
    };
    let graph_ms = if skip { "null".to_string() } else { format!("{:.3}", ms(start)) };
    let text_lines = open.text.lines().count();
    println!(
        "{{\"kind\":\"cycle\",\"file\":\"{}\",\"lines\":{text_lines},\"tokens\":{tokens},\"edit\":\"{edit}\",\"round\":{round},\"thread\":{thread},\"valid\":{},\"lex_ms\":{lex_ms:.3},\"parse_ms\":{parse_ms:.3},\"cold_ms\":{},\"reused\":{reused},\"units\":{units},\"model_ms\":{model_ms:.3},\"messages_ms\":{messages_ms:.3},\"messages\":{},\"graph_ms\":{graph_ms},\"graph_lines\":{lines}}}",
        open.unit,
        parsed.result.valid_input,
        if cold_ms.is_nan() { "null".to_string() } else { format!("{cold_ms:.3}") },
        messages.len(),
    );
}

fn main() {
    let a = args();
    let root = std::fs::canonicalize(&a.root).expect("root");
    let project = cobaltite_project::Project::open(&root).expect("cobaltite.toml");
    let mut programs: Vec<PathBuf> = project
        .files()
        .into_iter()
        .filter(|f| matches!(f.kind, ProjectFileKind::Program))
        .map(|f| PathBuf::from(f.path))
        .collect();
    programs.sort();
    programs.truncate(a.files);
    assert!(!programs.is_empty(), "no programs in {}", root.display());
    let settings: Vec<ParserSettings> = programs.iter().map(|p| project.settings_for(p)).collect();

    let (rss0, _) = memory();
    let start = Instant::now();
    let set = GrammarCache::default().get(&settings[0]).expect("grammars");
    let grammars_ms = ms(start);
    let (rss_grammars, _) = memory();
    println!("{{\"kind\":\"startup\",\"grammars_ms\":{grammars_ms:.3},\"rss_kb_before\":{rss0},\"rss_kb_grammars\":{rss_grammars}}}");

    // The copybook which most of the programs copy, to be changed once all are open.
    let mut counts: std::collections::BTreeMap<String, usize> = Default::default();
    for p in &programs {
        for l in std::fs::read_to_string(p).unwrap_or_default().lines() {
            // Fixed format: what is after the sequence numbers and the indicator.
            let up = l.get(7..).unwrap_or("").to_uppercase();
            if let Some(rest) = up.trim_start().strip_prefix("COPY ") {
                let name = rest.split([' ', '.']).next().unwrap_or("").to_string();
                *counts.entry(name).or_default() += 1;
            }
        }
    }
    let folders = project.copybook_folders();
    let in_folders: Vec<PathBuf> = folders.iter().flat_map(|f| std::fs::read_dir(f).into_iter().flatten().flatten()).map(|e| e.path()).collect();
    let mut by_count: Vec<(&String, &usize)> = counts.iter().filter(|(_, n)| **n > 1).collect();
    by_count.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
    // Only a copybook with a data item at level 05, which the edit adds to: those of procedure
    // paragraphs (ERRnn.cpy of the corpus) would be written back unchanged.
    let has_item = |p: &PathBuf| std::fs::read_to_string(p).unwrap_or_default().lines().any(|l| l.get(7..).unwrap_or("").split_whitespace().next() == Some("05"));
    let copybook = by_count.iter().find_map(|(name, _)| {
        in_folders.iter().find(|p| p.file_stem().is_some_and(|s| s.to_string_lossy().eq_ignore_ascii_case(name)) && has_item(p)).cloned()
    });
    let stem = copybook.as_ref().map(|c| c.file_stem().unwrap().to_string_lossy().to_uppercase());
    let before = copybook.as_ref().map(|c| std::fs::read_to_string(c).expect("copybook"));

    let edits = [Edit::Statement, Edit::Paragraph, Edit::Data];
    let barrier = std::sync::Barrier::new(a.threads);
    let wall = Instant::now();
    let copied = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for t in 0..a.threads {
            let (set, programs, settings, root, barrier, copied) = (set.clone(), &programs, &settings, &root, &barrier, &copied);
            let (copybook, stem, before) = (&copybook, &stem, &before);
            std::thread::Builder::new()
                .stack_size(256 << 20)
                .spawn_scoped(scope, move || {
                    let mut session = Session::with_grammars(set.clone(), &settings[0]).expect("session");
                    let mut mine = Vec::new();
                    for i in (t..programs.len()).step_by(a.threads) {
                        let path = programs[i].to_string_lossy().into_owned();
                        let unit = programs[i].strip_prefix(root).unwrap_or(&programs[i]).to_string_lossy().replace('\\', "/");
                        let settings = settings[i].clone();
                        let text = session::read_source(&path, &settings).expect("source");
                        let mut open = Open { path, unit, text, settings, kept: KeptParse::default() };
                        cycle(&mut session, &set, root, &mut open, "open", 0, t, false);
                        for edit in edits {
                            for round in 1..=a.rounds {
                                open.text = edit.apply(&open.text, round);
                                cycle(&mut session, &set, root, &mut open, edit.name(), round, t, round == 1);
                            }
                        }
                        mine.push(open);
                    }
                    // All files are open and changed: what is kept now.
                    if barrier.wait().is_leader() {
                        let (rss_kept, hwm) = memory();
                        let files = programs.len();
                        let cycles = files * (1 + edits.len() * a.rounds);
                        println!(
                            "{{\"kind\":\"edits\",\"threads\":{},\"files\":{files},\"cycles\":{cycles},\"wall_ms\":{:.1},\"rss_kb_kept\":{rss_kept},\"hwm_kb\":{hwm}}}",
                            a.threads,
                            ms(wall)
                        );
                        // A new item after the first 05 of the copybook.
                        if let (Some(copybook), Some(before)) = (copybook, before) {
                            let mut lines: Vec<String> = before.lines().map(String::from).collect();
                            if let Some(i) = lines.iter().position(|l| l.get(7..).unwrap_or("").split_whitespace().next() == Some("05")) {
                                let name = lines[i].get(7..).unwrap_or("").split_whitespace().nth(1).unwrap_or("X").trim_end_matches('.').to_string();
                                lines.insert(i + 1, format!("           05  {name}-ADDED PIC X(4)."));
                            }
                            std::fs::write(copybook, lines.join("\n") + "\n").expect("copybook");
                        }
                    }
                    barrier.wait();
                    if let Some(stem) = stem {
                        for open in mine.iter_mut().filter(|o| o.text.to_uppercase().contains(&format!("COPY {stem}"))) {
                            cycle(&mut session, &set, root, open, "copybook", 1, t, true);
                            copied.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        }
                    }
                    if barrier.wait().is_leader() {
                        if let (Some(copybook), Some(before)) = (copybook, before) {
                            std::fs::write(copybook, before).expect("copybook");
                        }
                    }
                })
                .expect("thread");
        }
    });
    println!(
        "{{\"kind\":\"copybook-changed\",\"copybook\":{},\"files\":{}}}",
        copybook.map_or("null".to_string(), |c| format!("\"{}\"", c.file_name().unwrap().to_string_lossy())),
        copied.into_inner()
    );
}
