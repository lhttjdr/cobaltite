//! `cobaltite detect`: for which compiler sources were written.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

use cobaltite_cli::files;
use cobaltite_core::grammar::Grammars;
use cobaltite_parser::detect::{Detector, Evidence, Report, Verdict, LITTLE_KNOWN};
use cobaltite_parser::{CobolParser, Dialect, ParseResults, SourceFormat, DIALECTS};

use crate::Options;

/// How many of each kind to show without --all.
const SHOWN: usize = 4;

/// Other formats are tried if less than this of the text is understood, in percent.
const GOOD: f32 = 95.0;

pub fn cmd_detect(o: &Options) -> ExitCode {
    match detect(o) {
        Ok(any_failed) => ExitCode::from(any_failed as u8),
        Err((text, code)) => {
            eprintln!("{text}");
            ExitCode::from(code)
        }
    }
}

/// Whether some files could not be parsed.
fn detect(o: &Options) -> Result<bool, (String, u8)> {
    if o.args.is_empty() {
        return Err(("No source files given.".into(), 2));
    }
    let mut given = Vec::new();
    let mut sources = Vec::new();
    for (i, path) in o.args.iter().map(PathBuf::from).enumerate() {
        if !path.exists() {
            return Err((format!("No such file or folder: {}", path.display()), 3));
        }
        for file in files::expand(std::slice::from_ref(&path), o.recursive).map_err(|e| (e.to_string(), 3))? {
            let inside = file.strip_prefix(&path).ok().filter(|p| !p.as_os_str().is_empty());
            let name = inside.unwrap_or(&file).display().to_string();
            sources.push(Source { of: i, name, file });
        }
        given.push(path);
    }
    let mut found = find(o, &sources)?.into_iter().zip(&sources).peekable();
    let mut out = std::io::stdout().lock();
    let mut any_failed = false;
    for (i, given) in given.iter().enumerate() {
        // In the order of the files, so that the report does not depend on the threads.
        let mut detector = Detector::default();
        while let Some((of_file, _)) = found.next_if(|(_, s)| s.of == i) {
            detector.merge(of_file);
        }
        if given.is_dir() {
            let others = files::telling_files_in(given, o.recursive).map_err(|e| (e.to_string(), 3))?;
            for file in &others {
                let text = std::fs::read(file).map_err(|e| (format!("{}: {e}", file.display()), 3))?;
                let inside = file.strip_prefix(given).unwrap_or(file);
                detector.add_other(&inside.display().to_string(), &String::from_utf8_lossy(&text));
            }
        }
        let report = detector.report();
        any_failed |= !report.failed.is_empty();
        let gap = if i > 0 { "\n" } else { "" };
        if write!(out, "{gap}{}", show(given, &report, o.all)).is_err() {
            return Err(("The output could not be written.".into(), 3));
        }
    }
    Ok(any_failed)
}

/// A file to read.
struct Source {
    /// Which argument it is from.
    of: usize,
    /// How to name it in the report.
    name: String,
    file: PathBuf,
}

/// What each of the files tells. They are read by as many threads as the processor has,
/// each with its own parsers.
fn find(o: &Options, sources: &[Source]) -> Result<Vec<Detector>, (String, u8)> {
    // The largest first, so that at the end no thread is alone with one.
    let mut order: Vec<usize> = (0..sources.len()).collect();
    order.sort_by_cached_key(|&i| std::cmp::Reverse(std::fs::metadata(&sources[i].file).map_or(0, |m| m.len())));
    let next = AtomicUsize::new(0);
    let found: Vec<OnceLock<Result<Detector, String>>> = sources.iter().map(|_| OnceLock::new()).collect();
    let work = || -> Result<(), String> {
        let parsers = parsers(o)?;
        while let Some(&i) = order.get(next.fetch_add(1, Ordering::Relaxed)) {
            let Source { name, file, .. } = &sources[i];
            let text = cobaltite_core::util::read_source_file(file).map_err(|e| format!("{}: {e}", file.display()));
            let _ = found[i].set(text.map(|text| {
                let mut detector = Detector::default();
                detector.add(name, &read(&parsers, file, &text));
                detector
            }));
        }
        Ok(())
    };
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(sources.len());
    std::thread::scope(|scope| {
        let start = |_| std::thread::Builder::new().stack_size(crate::STACK_SIZE).spawn_scoped(scope, work);
        let started: std::io::Result<Vec<_>> = (0..threads).map(start).collect();
        for thread in started.map_err(|e| (format!("The threads could not start: {e}"), 3))? {
            let done = thread.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic));
            done.map_err(|e| (e, 2))?;
        }
        Ok(())
    })?;
    let read = |f: OnceLock<Result<Detector, String>>| f.into_inner().expect("every file was read").map_err(|e| (e, 3));
    found.into_iter().map(read).collect()
}

/// Editors of Micro Focus have tab stops every 4 columns, its command line every 8, as
/// the directive SOURCETABSTOP tells. This matters where columns do.
const OTHER_TABS: i32 = 4;

/// One for the format which was asked for, or for each of them, and then those in which
/// columns matter with other tab stops.
fn parsers(o: &Options) -> Result<Vec<CobolParser>, String> {
    let formats = match o.has_format {
        true => vec![o.config.format],
        false => vec![SourceFormat::FIXED, SourceFormat::FREE, SourceFormat::VARIABLE, SourceFormat::TANDEM],
    };
    let own_tabs = o.config.tab_length;
    let mut kinds: Vec<(SourceFormat, i32)> = formats.into_iter().map(|f| (f, own_tabs)).collect();
    if !o.has_format {
        kinds.extend([(SourceFormat::FIXED, OTHER_TABS), (SourceFormat::VARIABLE, OTHER_TABS)]);
    }
    let mut grammars: Option<Arc<Grammars>> = None;
    let mut parsers = Vec::new();
    for (format, tab_length) in kinds {
        let mut config = o.config.clone();
        config.format = format;
        config.tab_length = tab_length;
        config.keep_tokens = true;
        if config.preprocessing {
            config.copybook_paths.extend(cobaltite_copybooks::folders(o.sql, o.dialog_system));
        }
        let parser = match &grammars {
            None => crate::parser_with(o, config)?,
            Some(g) => CobolParser::with_grammars(config, g.clone()).map_err(|e| e.to_string())?,
        };
        grammars.get_or_insert_with(|| parser.grammars().clone());
        parsers.push(parser);
    }
    Ok(parsers)
}

/// With the format in which the most is understood.
fn read(parsers: &[CobolParser], file: &Path, text: &str) -> ParseResults {
    let parse = |p: &CobolParser| p.parse_text(Some(file), text);
    let [fixed, free, variable, tandem, other_tabs @ ..] = parsers else { return parse(&parsers[0]) };
    let is_fixed = cobaltite_project::looks_fixed(text);
    let order = if is_fixed { [fixed, variable, free, tandem] } else { [free, variable, tandem, fixed] };
    let mut order = order.to_vec();
    if text.contains('\t') {
        order.extend(other_tabs);
    }
    let mut best = parse(order[0]);
    for p in &order[1..] {
        if best.valid && best.coverage() >= GOOD {
            break;
        }
        let other = parse(p);
        // A few words more do not tell of another format.
        if other.valid && (!best.valid || other.coverage() > best.coverage() + 1.0) {
            best = other;
        }
    }
    best
}

fn show(given: &Path, r: &Report, all: bool) -> String {
    let title = |name: &str| DIALECTS.iter().find(|d| d.name == name).map_or("", |d| d.title);
    let left: Vec<&str> = r.candidates.iter().map(|(d, _)| d.name).collect();
    let verdict = match r.verdict {
        Verdict::Certain(d) => format!("{} ({d})", title(d)),
        Verdict::Probable(d) => format!("probably {} ({d})", title(d)),
        Verdict::Open => format!("not clear, one of {}", left.join(", ")),
        Verdict::Common => "common COBOL, nothing tells which compiler".into(),
        Verdict::Unknown if r.files == 0 => "there are no COBOL files, by their extensions".into(),
        Verdict::Unknown => "nothing could be parsed".into(),
    };
    let mut out = format!("{}: {verdict}\n", given.display());
    let mut line = |name: &str, text: String| out += &format!("  {name:<11}{text}\n");

    let chosen = match r.verdict {
        Verdict::Certain(d) | Verdict::Probable(d) => Some(d),
        _ => None,
    };
    if let Some((d, versions)) = r.candidates.iter().find(|(d, v)| Some(d.name) == chosen && v.len() < d.versions.len()) {
        line("Versions", range(d, versions));
    }
    evidence(&mut line, "Only there", &r.exclusive, all, |_| String::new());
    evidence(&mut line, "Hints", &r.hints, all, |e| {
        let names: Vec<&str> = DIALECTS.iter().map(|d| d.name).filter(|n| has(e, n)).collect();
        format!(" (usual with {})", names.join(" and "))
    });

    if chosen.is_some() || all {
        let mut name = "Excluded";
        for d in DIALECTS.iter().filter(|d| d.name != "ISO" && !left.contains(&d.name)) {
            // The most frequent one.
            let why = r.excluding.iter().find(|e| !has(e, d.name));
            let why = why.map_or("no version has all of it".into(), |e| format!("{}, {}", e.what, place(e)));
            line(name, format!("{}: {why}", d.name));
            name = "";
        }
    }
    let rest: Vec<&str> = left.iter().copied().filter(|n| Some(*n) != chosen).collect();
    if chosen.is_some() && !rest.is_empty() {
        line("Possible", format!("also {}", rest.join(", ")));
    }
    let barely: Vec<&str> = LITTLE_KNOWN.iter().copied().filter(|n| rest.contains(n)).collect();
    if !barely.is_empty() && !matches!(r.verdict, Verdict::Common | Verdict::Unknown) {
        line("", format!("(we know little of what {} cannot do)", barely.join(" and ")));
    }
    match r.standard {
        Some(d) => line("Standard", format!("has everything from {} on", d.version.unwrap_or_default())),
        None if r.files > r.failed.len() => {
            let latest = Dialect::from_name("ISO").map_or(String::new(), |d| d.full_name());
            let why = r.excluding.iter().find(|e| !e.dialects.contains(&latest));
            line("Standard", why.map_or("none".into(), |e| format!("none: {}, {}", e.what, place(e))));
        }
        None => {}
    }
    for (name, files, text) in [("Others", &r.misfits, "do not fit"), ("Failed", &r.failed, "could not be parsed")] {
        if !files.is_empty() {
            let shown = if all { files.len() } else { SHOWN.min(files.len()) };
            let more = if shown < files.len() { ", ..." } else { "" };
            line(name, format!("{} of {} files {text}: {}{more}", files.len(), r.files, files[..shown].join(", ")));
        }
    }
    if all {
        evidence(&mut line, "Syntax", &r.excluding, true, |e| {
            let lacking: Vec<&str> = DIALECTS.iter().map(|d| d.name).filter(|n| !has(e, n)).collect();
            if lacking.is_empty() { " (not in all versions)".into() } else { format!(" (not in {})", lacking.join(", ")) }
        });
    }
    out
}

/// Whether some version can have it.
fn has(e: &Evidence, name: &str) -> bool {
    e.dialects.iter().any(|d| d.split(':').next() == Some(name))
}

fn place(e: &Evidence) -> String {
    let more = if e.count > 1 { format!(" and {} more", e.count - 1) } else { String::new() };
    format!("{}:{}{more}", e.file, e.line)
}

fn evidence(line: &mut impl FnMut(&str, String), name: &str, list: &[Evidence], all: bool, about: impl Fn(&Evidence) -> String) {
    for (i, e) in list.iter().enumerate().take(if all { usize::MAX } else { SHOWN }) {
        line(if i == 0 { name } else { "" }, format!("{}{}, {}", e.what, about(e), place(e)));
    }
}

fn range(d: &Dialect, versions: &[&str]) -> String {
    let level = if d.name == "MF" { "MFLEVEL " } else { "" };
    let (Some(first), Some(last)) = (versions.first(), versions.last()) else { return "none".into() };
    match (Some(first) == d.versions.first(), Some(last) == d.versions.last()) {
        (false, true) => format!("from {level}{first} on"),
        (true, false) => format!("up to {level}{last}"),
        _ if first == last => format!("{level}{first}"),
        _ => format!("{level}{first} to {last}"),
    }
}
