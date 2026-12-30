//! `cobaltite detect`: for which compiler sources were written.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

use cobaltite_cli::files;
use cobaltite_cobol::sources::Tabs;
use cobaltite_core::grammar::Grammars;
use cobaltite_parser::detect::{Detector, Evidence, Report, Verdict, LITTLE_KNOWN};
use cobaltite_parser::{CobolParser, Dialect, ParseResults, ParserConfig, SourceFormat, DIALECTS};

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
                let results = read(&parsers, file, &text);
                match crate::reading::is_part(o, file, &results) {
                    true => detector.add_part(name, &results),
                    false => detector.add(name, &results),
                }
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

/// The distance between tab stops with which the sources are read: that of --tab-length, 8 if it
/// is not given. For Micro Focus (--dialect MF) it is that of SOURCETABSTOP in the directives from
/// outside the sources (cobol.dir, cobopt and COBOPT, --directives), or else its default, "8" on the
/// command line (HRCDRHCDIRCE), as check and run read a tab; NO-SOURCETABSTOP keeps a tab in one
/// column. A --tab-length which differs from it, and --tab-stops, are refused for every command
/// (crate::micro_focus_tabs_problem). No other distance is tried: the IDE of Micro Focus has
/// SOURCETABSTOP"4" (HRCDRHCDIRCE), but builds on the command line (cob) have "8", and a reading
/// with 4 which they do not give would be told as theirs.
fn tab_length(syntax: Dialect, config: &ParserConfig) -> i32 {
    if syntax.name != "MF" {
        return config.tab_length;
    }
    match syntax.characters().tabs {
        Tabs::AsTheProject | Tabs::PaddedAsTheProject => config.tab_length,
        Tabs::Stops(n) => i32::try_from(n).unwrap_or(i32::MAX),
        Tabs::OneColumn => 1,
    }
}

/// One for the format which was asked for, or for each of them.
fn parsers(o: &Options) -> Result<Vec<CobolParser>, String> {
    let formats = match o.has_format {
        true => vec![o.config.format],
        false => vec![SourceFormat::FIXED, SourceFormat::FREE, SourceFormat::VARIABLE, SourceFormat::TANDEM],
    };
    let tab_length = tab_length(o.syntax, &o.config);
    let mut grammars: Option<Arc<Grammars>> = None;
    let mut parsers = Vec::new();
    for format in formats {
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
    let [fixed, free, variable, tandem] = parsers else { return parse(&parsers[0]) };
    let is_fixed = cobaltite_project::looks_fixed(text);
    let order = if is_fixed { [fixed, variable, free, tandem] } else { [free, variable, tandem, fixed] };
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
        Verdict::Unknown if r.files == r.parts.len() => "nothing tells which compiler".into(),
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
        None if r.files > r.failed.len() + r.parts.len() => {
            let latest = Dialect::from_name("ISO").map_or(String::new(), |d| d.full_name());
            let why = r.excluding.iter().find(|e| !e.dialects.contains(&latest));
            line("Standard", why.map_or("none".into(), |e| format!("none: {}, {}", e.what, place(e))));
        }
        None => {}
    }
    for (name, files, text) in [("Others", &r.misfits, "do not fit"), ("Failed", &r.failed, "could not be parsed"), ("Parts", &r.parts, "are copybooks which cannot be read alone")] {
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
    let (Some(first), Some(last)) = (versions.first(), versions.last()) else { return "none".into() };
    match (Some(first) == d.versions.first(), Some(last) == d.versions.last()) {
        (false, true) => format!("from {first} on"),
        (true, false) => format!("up to {last}"),
        _ if first == last => first.to_string(),
        _ => format!("{first} to {last}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cobaltite_parser::Directives;

    /// Micro Focus with these directives from outside the sources, given as such, so that no
    /// cobol.dir, COBDIR or COBOPT of the environment counts.
    fn micro_focus(outside: &[&str]) -> Dialect {
        let directives = Directives { outside: outside.iter().map(|d| d.to_string()).collect(), ..Default::default() };
        Dialect::from_name("MF").expect("MF").with_outside(&directives).expect("directives")
    }

    /// The sources are read with one tab length, 8 by default, and never with 4 unless that is
    /// given: Micro Focus has SOURCETABSTOP"8" on the command line, "4" only in its IDE
    /// (HRCDRHCDIRCE, Visual COBOL 11.0 and 8.0).
    #[test]
    fn tab_length_is_only_the_given_one_hrcdrhcdirce() {
        let ibm = Dialect::from_name("IBM").expect("IBM");
        assert_eq!(tab_length(ibm, &ParserConfig::default()), 8);
        assert_eq!(tab_length(ibm, &ParserConfig { tab_length: 4, ..ParserConfig::default() }), 4);
        for (outside, expected) in [
            (&[][..], 8),
            (&["SOURCETABSTOP\"4\""][..], 4),
            (&["SOURCETABSTOP(4)"][..], 4),
            (&["SOURCETABSTOP\"4\"", "SOURCETABSTOP\"8\""][..], 8),
            (&["NOSOURCETABSTOP"][..], 1),
        ] {
            assert_eq!(tab_length(micro_focus(outside), &ParserConfig::default()), expected, "{outside:?}");
        }
    }

    /// The versions which are left, as the report names them: the products and levels of Micro Focus by their names.
    #[test]
    fn versions_are_named() {
        let of = |dialect: &str, first: &str, last: &str| {
            let d = Dialect::from_name(dialect).expect(dialect);
            let at = |name: &str| d.versions.iter().position(|v| Some(*v) == Dialect::from_name(name).expect(name).version).expect(name);
            range(&d, &d.versions[at(first)..=at(last)])
        };
        assert_eq!(of("MF", "MF:LEVEL-13", "MF"), "from LEVEL-13 on");
        assert_eq!(of("MF", "MF:LEVEL-1", "MF:NE-5.1"), "up to NE-5.1");
        assert_eq!(of("MF", "MF:VC-2.1", "MF:VC-5.0"), "VC-2.1 to VC-5.0");
        assert_eq!(of("MF", "MF:LEVEL-15", "MF:LEVEL-15"), "LEVEL-15");
        assert_eq!(of("IBM", "IBM:6.2", "IBM"), "from 6.2 on");
        assert_eq!(range(&Dialect::from_name("MF").expect("MF"), &[]), "none");
    }

    /// Micro Focus has no tab length of the project, only SOURCETABSTOP (HRCDRHCDIRCE): a given
    /// --tab-length is taken only where it is the same, 8 included, and --tab-stops never.
    #[test]
    fn micro_focus_refuses_another_tab_length_hrcdrhcdirce() {
        let problem = |outside: &[&str], tab_length: Option<i32>, tab_stops: bool| {
            crate::micro_focus_tabs_problem(micro_focus(outside), tab_length, tab_stops)
        };
        assert_eq!(problem(&[], None, false), None);
        assert_eq!(problem(&[], Some(8), false), None);
        assert_eq!(problem(&["SOURCETABSTOP\"4\""], Some(4), false), None);
        assert_eq!(problem(&["NOSOURCETABSTOP"], Some(1), false), None);
        for (outside, tab_length, tab_stops, given) in [
            (&[][..], Some(4), false, "--tab-length 4:"),
            (&["SOURCETABSTOP\"4\""][..], Some(8), false, "--tab-length 8:"),
            (&[][..], None, true, "--tab-stops:"),
            (&[][..], Some(8), true, "--tab-stops:"),
            (&["SOURCETABSTOP\"4\""][..], Some(8), true, "--tab-length 8 and --tab-stops:"),
        ] {
            let refused = problem(outside, tab_length, tab_stops).expect("refused");
            assert!(refused.starts_with(given) && refused.contains("SOURCETABSTOP (HRCDRHCDIRCE)"), "{refused}");
        }
        // Other dialects take both.
        assert_eq!(crate::micro_focus_tabs_problem(Dialect::from_name("IBM").expect("IBM"), Some(4), true), None);
    }

    /// Without a format, one parser for each of the four, and none more with other tab stops.
    #[test]
    fn one_parser_for_each_format_hrcdrhcdirce() {
        let options = |args: &[&str]| {
            let args: Vec<String> = args.iter().map(|a| a.to_string()).chain(["a.cbl".to_string()]).collect();
            crate::parse_args(&args).expect("options")
        };
        assert_eq!(parsers(&options(&[])).expect("parsers").len(), 4);
        assert_eq!(parsers(&options(&["--format", "FIXED"])).expect("parsers").len(), 1);
    }
}
