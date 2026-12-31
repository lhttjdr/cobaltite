//! What a report of JaCoCo tells of each line of the Java translation, together with the record of what exceptions left
//! (`Cobol.Left` of the Java runtime; design/coverage.md, "The record" and "From the lines to the statements").
//!
//! A line which JaCoCo covered was executed. One which it did not cover may have been executed too, if an exception left it or a line after it:
//! it was not executed only if its method has no line which an exception left, and the class was measured in every run. All else is not known.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use cobaltite_ir::{Position, Probe, Program, Statement};
use sha2::{Digest, Sha256};

/// The first line of a record.
const HEADER: &str = "cobaltite record 1";

/// Why something is not known.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Why {
    /// No record was given.
    NoRecord,
    /// The session of the report with this id, and what is wrong with its run.
    Session(String, String),
    /// This class was not measured by, or had another text in, a run; the text has all of it.
    Class(String),
    /// The text of this class is not in the folder, or is of another translation.
    NoText(String),
    /// An exception left the method.
    Left,
    /// The place is in a copybook which is copied several times.
    Copies,
    /// This class is not in the report.
    NoReport(String),
    /// No place of the program is in a class of the folder.
    NoClass,
    /// Java has no code for it.
    NoCode,
    /// No line tells whether the edge was taken.
    Edge,
    /// No line tells whether control came to the start of the section or paragraph.
    Start,
}

impl Why {
    /// What the command says of it, with what to do.
    pub fn text(&self) -> String {
        match self {
            Why::NoRecord => "The report does not tell what an exception left. Run it with -Dcobaltite.record=<file> beside the agent of JaCoCo, and give --record <file>.".into(),
            Why::Session(id, what) => format!("Run {id} of the report {what}."),
            Why::Class(text) => text.clone(),
            Why::NoText(class) => format!("{class}.java, as cobaltite java --classes writes it, is not beside {class}.class."),
            Why::Left => "An exception left their paragraph.".into(),
            Why::Copies => "They are in a copybook which is copied several times.".into(),
            Why::NoReport(class) => format!("{class} is not in the report of JaCoCo: make it with --classfiles <classes>."),
            Why::NoClass => "Their class is not in <classes>, or they have no Java code.".into(),
            Why::NoCode => "They have no Java code.".into(),
            Why::Edge => "No line of Java tells whether these edges were taken.".into(),
            Why::Start => "No line of Java tells whether control came to the start of these sections and paragraphs.".into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Executed,
    Not,
    Unknown(Why),
}

impl State {
    /// Of what has several lines or places: executed if one is, not if none is, else not known.
    pub fn of_all<'a>(all: impl IntoIterator<Item = &'a State>) -> State {
        let mut out = None;
        for s in all {
            match (s, &out) {
                (State::Executed, _) => return State::Executed,
                (State::Unknown(_), Some(State::Unknown(_))) => {}
                (State::Unknown(_), _) | (State::Not, None) => out = Some(s.clone()),
                (State::Not, _) => {}
            }
        }
        out.unwrap_or(State::Unknown(Why::NoCode))
    }
}

/// One JVM which ran with the property `cobaltite.record`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    /// The session of JaCoCo in which it counted, `-` without the agent.
    pub session: String,
    /// `whole`, or why it is not.
    pub how: String,
    pub start: u64,
    pub end: u64,
    /// The classes which were loaded, by their binary names: the hash of the class file, and whether JaCoCo measured it.
    pub loaded: HashMap<String, (String, bool)>,
    /// The lines on the stack when an exception was made: the class and the line of Java.
    pub at: HashSet<(String, u32)>,
}

/// The runs of a record; what is wrong with it if it is none.
pub fn record(text: &str) -> Result<Vec<Run>, String> {
    let mut lines = text.lines().enumerate();
    if lines.next().is_none_or(|(_, l)| l != HEADER) {
        return Err("not a record of cobaltite, which a run with -Dcobaltite.record=<file> writes".into());
    }
    let mut out: Vec<Run> = Vec::new();
    for (n, line) in lines {
        let words: Vec<&str> = line.split(' ').collect();
        let wrong = || format!("line {} is not one of a record: {line}", n + 1);
        match (&words[..], out.last_mut()) {
            (["run", session, how, start, end], _) => {
                let number = |t: &str| t.parse::<u64>().map_err(|_| wrong());
                out.push(Run { session: session.to_string(), how: how.to_string(), start: number(start)?, end: number(end)?, ..Default::default() });
            }
            (["loaded", class, hash, measured @ ("measured" | "left-out")], Some(run)) => {
                run.loaded.insert(class.to_string(), (hash.to_string(), *measured == "measured"));
            }
            (["at", class, at], Some(run)) => {
                run.at.insert((class.to_string(), at.parse().map_err(|_| wrong())?));
            }
            _ => return Err(wrong()),
        }
    }
    Ok(out)
}

/// A session of the report: a JVM whose counts are in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    pub id: String,
    pub start: u64,
    pub dump: u64,
}

/// How far apart, in milliseconds, JaCoCo and the runtime can end the same run: both do it as the JVM ends.
const APART: u64 = 10_000;

/// The run of each session of a report, or the first session without a whole one.
pub fn runs_of<'r>(sessions: &[Session], record: Option<&'r [Run]>) -> Result<Vec<&'r Run>, Why> {
    let Some(record) = record else { return Err(Why::NoRecord) };
    if sessions.is_empty() {
        return Err(Why::Session("-".into(), "is not named: the report has no sessioninfo".into()));
    }
    let mut out = Vec::new();
    for s in sessions {
        let wrong = |what: &str| Err(Why::Session(s.id.clone(), what.into()));
        // The runtime writes an id without spaces.
        let id: String = s.id.chars().map(|c| if c.is_whitespace() { '_' } else { c }).collect();
        let runs: Vec<&Run> = record.iter().filter(|r| r.session == id).collect();
        if sessions.iter().filter(|o| o.id == s.id).count() > 1 || runs.len() > 1 {
            return wrong("has the id of another run: give each its own sessionid, or none");
        }
        let Some(&run) = runs.first() else {
            return wrong("has no record: run it with -Dcobaltite.record=<file>, translated again if its classes are of an older cobaltite, and make jacoco.exec and the record anew");
        };
        if !(s.start..=s.dump).contains(&run.start) || run.end.abs_diff(s.dump) > APART {
            return wrong("has no record, as that with its id is of another time: make jacoco.exec and the record anew");
        }
        match run.how.as_str() {
            "whole" => out.push(run),
            "other-main" => return wrong("was started by another main than that of a translated program: start it by its own class"),
            "running" => return wrong("was still running when it was ended: let it come to its end"),
            "cut" => return wrong("has a stack longer than its trace: add -XX:MaxJavaStackTraceDepth=1000000"),
            "no-trace" => return wrong("has an error without a trace: add -XX:-OmitStackTraceInFastThrow, and leave out -XX:-StackTraceInThrowable"),
            "full" => return wrong("filled the stack or the memory of the JVM, and Java does not tell where: count it with cobaltite run --coverage"),
            "dumped" => return wrong("was not written by JaCoCo once at its end: run it with -javaagent and output=file, without jmx=true, and not with classes which were instrumented before"),
            other => return wrong(&format!("has a record of another version of cobaltite ({other})")),
        }
    }
    Ok(out)
}

/// The text of a class as `cobaltite java` writes it, by its lines.
struct Text {
    /// For each line, from 1: the class, by its binary name, and the line on which its method begins, if it is in one.
    at: Vec<Option<(usize, Option<u32>)>>,
    classes: Vec<String>,
    /// Whether the class tells the runtime when it is loaded.
    is_noted: bool,
    /// `COBOL_LINES`: each line of Java which begins an entry, and its place.
    places: Vec<(u32, String)>,
}

impl Text {
    /// By the indentation, which the translation writes: a member of a class is 4 columns further in than its class.
    fn of(text: &str) -> Text {
        let mut out = Text { at: vec![None], classes: Vec::new(), is_noted: text.contains("static void main(") || text.contains("Cobol.loaded("), places: Vec::new() };
        // The classes around a line: where each is indented, and which it is.
        let mut around: Vec<(usize, usize)> = Vec::new();
        let mut method: Option<(usize, u32)> = None;
        for (n, line) in text.lines().enumerate() {
            let indent = line.len() - line.trim_start_matches(' ').len();
            if method.is_none() {
                if let Some(name) = class_of(line) {
                    let name = around.last().map_or_else(|| name.to_string(), |(_, c)| format!("{}${name}", out.classes[*c]));
                    out.classes.push(name);
                    around.push((indent, out.classes.len() - 1));
                } else if around.last().is_some_and(|(at, _)| indent == at + 4) && line.ends_with('{') && line.contains('(') {
                    method = Some((indent, n as u32 + 1));
                }
            }
            out.at.push(around.last().map(|(_, c)| (*c, method.map(|m| m.1))));
            let is_end = |indent: usize| line.len() == indent + 1 && line.ends_with('}');
            if method.is_some_and(|m| is_end(m.0)) {
                method = None;
            } else if method.is_none() && around.last().is_some_and(|(at, _)| is_end(*at)) {
                around.pop();
            }
        }
        out.places = cobol_lines(text);
        out
    }

    /// Whether it is the text of the class with this SMAP, which has one entry more: for the lines behind the last one.
    fn is_of(&self, table: &[(u32, String)]) -> bool {
        table.split_last().is_some_and(|((_, last), rest)| last == "-" && *rest == self.places[..])
    }
}

/// The name of the class which this line begins.
fn class_of(line: &str) -> Option<&str> {
    let mut words = line.split_whitespace();
    let word = words.find(|w| !["public", "private", "protected", "static", "final", "abstract"].contains(w))?;
    (word == "class" && line.ends_with('{')).then(|| words.next()).flatten()
}

/// The entries of `COBOL_LINES` in the text of a class.
fn cobol_lines(text: &str) -> Vec<(u32, String)> {
    let all = text.lines().skip_while(|l| l.trim() != "static final String[] COBOL_LINES = {").skip(1).take_while(|l| l.trim() != "};");
    let entry = |l: &str| {
        let l = unescaped(l.trim().trim_end_matches(',').trim_end_matches(" +").strip_prefix('"')?.strip_suffix('"')?)?;
        let (at, place) = l.strip_suffix('\n')?.split_once(' ')?;
        Some((at.parse().ok()?, place.to_string()))
    };
    all.filter_map(entry).collect()
}

/// What a string constant of Java has, as the translation writes it.
fn unescaped(text: &str) -> Option<String> {
    let mut units: Vec<u16> = Vec::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        let unit = match c {
            '\\' => match chars.next()? {
                'n' => '\n' as u16,
                'u' => u16::from_str_radix(&chars.by_ref().take(4).collect::<String>(), 16).ok()?,
                c @ ('"' | '\\') => c as u16,
                _ => return None,
            },
            c => u16::try_from(u32::from(c)).ok()?,
        };
        units.push(unit);
    }
    String::from_utf16(&units).ok()
}

/// The lines of a file of Java in the report: the line, its missed and its covered instructions.
pub type Lines = Vec<(u32, u64, u64)>;

/// The state of each place, as the SMAP names it, of the classes in `folder`: by the file of Java too, as several can have one.
pub struct Places {
    pub states: HashMap<String, Vec<State>>,
    /// The classes whose `.java` is not beside them or is the text of another translation, by class name.
    pub without_text: Vec<String>,
}

/// The state of each place, as the SMAP names it, of the classes in `folder`; and the classes without their text.
pub fn places(lines: &HashMap<String, Lines>, folder: &Path, runs: &Result<Vec<&Run>, Why>) -> std::io::Result<Places> {
    let mut out: HashMap<String, Vec<State>> = HashMap::new();
    let mut without_text: Vec<String> = Vec::new();
    let mut files: Vec<(String, std::path::PathBuf)> = Vec::new();
    let mut pending = vec![folder.to_path_buf()];
    let mut hashes: HashMap<String, String> = HashMap::new();
    let mut tables: HashMap<String, Vec<(u32, String)>> = HashMap::new();
    while let Some(dir) = pending.pop() {
        for e in std::fs::read_dir(&dir)? {
            let path = e?.path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            let Some(name) = path.file_stem().and_then(|n| n.to_str()).map(String::from) else { continue };
            match path.extension().and_then(|x| x.to_str()) {
                Some("class") => {
                    let bytes = std::fs::read(&path)?;
                    if let Some((java, mut table)) = cobaltite_java::smap::read(&bytes).as_deref().and_then(cobaltite_java::smap::places) {
                        table.sort_by_key(|p| p.0);
                        tables.insert(java, table);
                    }
                    hashes.insert(name, format!("{:x}", Sha256::digest(&bytes)));
                }
                Some("java") => files.push((format!("{name}.java"), path)),
                _ => {}
            }
        }
    }
    let texts: HashMap<String, Text> = files.into_iter().filter(|(java, _)| tables.contains_key(java)).map(|(java, path)| Ok((java, Text::of(&std::fs::read_to_string(path)?)))).collect::<std::io::Result<_>>()?;
    for (java, table) in &tables {
        let text = texts.get(java).filter(|t| t.is_of(table));
        if text.is_none() {
            without_text.push(java.trim_end_matches(".java").to_string());
        }
        let Some(lines) = lines.get(java) else {
            let why = State::Unknown(Why::NoReport(java.trim_end_matches(".java").to_string()));
            table.iter().filter(|e| e.1 != "-").for_each(|(_, place)| out.entry(place.clone()).or_default().push(why.clone()));
            continue;
        };
        for (line, state) in states(java, lines, text, &hashes, runs) {
            // The last entry at or before the line.
            let at = table.partition_point(|e| e.0 <= line);
            if let Some((_, place)) = at.checked_sub(1).map(|i| &table[i]).filter(|e| e.1 != "-") {
                out.entry(place.clone()).or_default().push(state);
            }
        }
    }
    Ok(Places { states: out, without_text })
}

/// The state of each line of a file of Java which has instructions.
fn states(java: &str, lines: &Lines, text: Option<&Text>, hashes: &HashMap<String, String>, runs: &Result<Vec<&Run>, Why>) -> Vec<(u32, State)> {
    let unknown = |why: &Why| lines.iter().map(|&(nr, _, ci)| (nr, if ci > 0 { State::Executed } else { State::Unknown(why.clone()) })).collect();
    let runs = match runs {
        Ok(runs) => runs,
        Err(why) => return unknown(why),
    };
    let Some(text) = text else { return unknown(&Why::NoText(java.trim_end_matches(".java").to_string())) };
    let known: Vec<Result<(), Why>> = text.classes.iter().map(|c| is_known(c, text.is_noted, hashes, runs)).collect();
    let at = |line: u32| text.at.get(line as usize).copied().flatten();
    // The lines on the stack which are of this file: a class in another one has its name before `$`. Of a run with another text of the class
    // the lines are others.
    let of_file = |class: &str| class.split('$').next() == java.strip_suffix(".java");
    let is_same = |r: &Run, class: &str| r.loaded.get(class).is_some_and(|l| hashes.get(class) == Some(&l.0));
    let recorded: HashSet<u32> = runs.iter().flat_map(|r| r.at.iter().filter(|(c, _)| of_file(c) && is_same(r, c))).map(|(_, line)| *line).collect();
    let left: HashSet<u32> = recorded.iter().filter_map(|line| at(*line)?.1).collect();
    let state = |line: u32, covered: u64| {
        let Some((c, method)) = at(line) else { return if covered > 0 { State::Executed } else { State::Unknown(Why::Left) } };
        if covered > 0 || recorded.contains(&line) {
            return State::Executed;
        }
        match (&known[c], method) {
            (Err(why), _) => State::Unknown(why.clone()),
            (Ok(()), Some(m)) if !left.contains(&m) => State::Not,
            // Also a line outside of the methods, of which nothing is told.
            _ => State::Unknown(Why::Left),
        }
    };
    lines.iter().map(|&(nr, _, ci)| (nr, state(nr, ci))).collect()
}

/// Whether what is not covered of this class was not executed in any run.
fn is_known(class: &str, is_noted: bool, hashes: &HashMap<String, String>, runs: &[&Run]) -> Result<(), Why> {
    if !is_noted {
        return Err(Why::Class(format!("It is not known whether {class} was loaded.")));
    }
    for r in runs {
        match r.loaded.get(class) {
            None => {}
            Some((hash, _)) if hashes.get(class) != Some(hash) => return Err(Why::Class(format!("Run {} ran another text of {class}.", r.session))),
            Some((_, false)) => return Err(Why::Class(format!("Run {} did not measure {class}, which the options of the agent leave out.", r.session))),
            Some((_, true)) => {}
        }
    }
    Ok(())
}

/// The state of each statement of a program (design/coverage.md, "Statements, edges and procedures"). `name`: of a position, as the Java
/// translation has it. `places`: the state of each place in the classes. `shared`: the places which another program has too. `is_copied`:
/// whether a statement is of a copybook which the program copies several times.
pub fn statements(all: &[Statement], name: &dyn Fn(&Position) -> String, places: &HashMap<String, Vec<State>>, shared: &HashSet<String>, is_copied: &dyn Fn(usize) -> bool) -> Vec<State> {
    let own: Vec<String> = all.iter().map(|s| name(&s.position)).collect();
    let is_own: HashSet<&String> = own.iter().collect();
    let extents: Vec<Option<Extent>> = all.iter().map(|s| Extent::of(&name(&s.position), &name(&s.end))).collect();
    // The phrases with a place of their own, as UNTIL and WHEN, by the innermost statement around them.
    let mut phrases: HashMap<usize, Vec<&State>> = HashMap::new();
    for (at, states) in places.iter().filter(|(at, _)| !is_own.contains(at) && !shared.contains(*at)) {
        let Some(here) = parsed(at) else { continue };
        let around = (0..own.len()).filter(|&s| extents[s].as_ref().is_some_and(|e| e.has(&here)));
        if let Some(s) = around.max_by_key(|&s| extents[s].as_ref().map(|e| e.from)) {
            phrases.entry(s).or_default().extend(states);
        }
    }
    let alone: Vec<State> = (0..own.len())
        .map(|s| {
            let of_places = State::of_all(places.get(&own[s]).into_iter().flatten());
            let is_known = match &of_places {
                _ if shared.contains(&own[s]) => false,
                State::Executed => true,
                _ => !is_copied(s),
            };
            if is_known || of_places == State::Unknown(Why::NoCode) { of_places } else { State::Unknown(Why::Copies) }
        })
        .collect();
    // Where a statement starts and each COPY which brought it, with the copy which that text is in.
    let starts: Vec<Vec<(Option<(String, (u32, u32))>, Option<&Position>)>> = all
        .iter()
        .map(|s| std::iter::successors(Some(&s.position), |at| at.copied_at.as_deref()).map(|at| (parsed(&name(at)), at.copied_at.as_deref())).collect())
        .collect();
    (0..own.len())
        .map(|s| {
            let copy = all[s].position.copied_at.as_deref();
            // One which is copied several times is there once, for the first copy: it does not tell that the copy here was executed.
            let is_inner = |i: usize| {
                if i == s {
                    return false;
                }
                // A statement nested in a phrase of this one: the parent which its `behind` names, followed up. The text of a statement can
                // reach over the next statement of a phrase (an ON EXCEPTION of a JSON GENERATE), which is no statement in it.
                let mut at = i;
                while let Some((parent, _)) = &all[at].behind {
                    if *parent == s {
                        return true;
                    }
                    if *parent == at {
                        break;
                    }
                    at = *parent;
                }
                // A phrase which has no edge counted (WHEN of SEARCH) leaves no `behind` to follow: by its text then.
                all[i].behind.is_none() && extents[s].as_ref().is_some_and(|e| starts[i].iter().any(|(at, of)| *of == copy && at.as_ref().is_some_and(|at| e.has(at))))
            };
            let inner: Vec<(&State, bool)> = (0..own.len()).filter(|&i| is_inner(i)).map(|i| (&alone[i], is_copied(i))).collect();
            let of_phrases = State::of_all(phrases.get(&s).into_iter().flatten().copied());
            if of_phrases == State::Executed || inner.contains(&(&State::Executed, false)) {
                return State::Executed;
            }
            match &alone[s] {
                // It has no line of its own: its phrases tell of it, unless something in it comes before them.
                State::Unknown(Why::NoCode) if of_phrases == State::Not && !all[s].tests_after && inner.iter().all(|(i, _)| **i == State::Not) => State::Not,
                State::Unknown(Why::NoCode) if of_phrases != State::Not => of_phrases,
                state => state.clone(),
            }
        })
        .collect()
}

/// The state of each edge which is counted, by the states of the statements. `of_copies`: whether a statement is of a copybook which is copied
/// several times, so that its state is not that of one copy.
pub fn edges(p: &Program, states: &[State], of_copies: &dyn Fn(usize) -> bool) -> HashMap<usize, State> {
    let mut of: HashMap<usize, Vec<(usize, &str)>> = HashMap::new();
    for (k, probe) in p.probes.iter().enumerate() {
        if let Probe::Branch { statement, case, .. } = probe {
            of.entry(*statement).or_default().push((k, case));
        }
    }
    let mut out = HashMap::new();
    for (s, edges) in of {
        // These always leave by one of their edges; a READ, for example, does by none if its file is not open.
        let has_no_other_way = matches!(p.statements[s].kind.as_str(), "ifStatement" | "evaluateStatement");
        let state = |case: &str| {
            if of_copies(s) {
                return State::Unknown(Why::Copies);
            }
            if states[s] == State::Not {
                return State::Not;
            }
            let behind: Vec<usize> = (0..p.statements.len()).filter(|&i| p.statements[i].behind.as_ref().is_some_and(|(of, c)| *of == s && c == case)).collect();
            if behind.iter().any(|&i| of_copies(i)) {
                return State::Unknown(Why::Copies);
            }
            // The body of a loop WITH TEST AFTER is executed before its condition is looked at.
            if !p.statements[s].tests_after && behind.iter().any(|&i| states[i] == State::Executed) {
                return State::Executed;
            }
            match behind.iter().min_by_key(|&&i| p.statements[i].number).map(|&i| &states[i]) {
                Some(State::Not) if has_no_other_way => State::Not,
                Some(State::Unknown(why)) if *why != Why::NoCode => State::Unknown(why.clone()),
                _ => State::Unknown(Why::Edge),
            }
        };
        let mut all: Vec<(usize, State)> = edges.iter().map(|&(k, case)| (k, state(case))).collect();
        let is_unknown = |s: &State| matches!(s, State::Unknown(_));
        if has_no_other_way && states[s] == State::Executed && all.len() > 1 && all.iter().filter(|(_, s)| is_unknown(s)).count() == 1 && all.iter().all(|(_, s)| is_unknown(s) || *s == State::Not) {
            all.iter_mut().filter(|(_, s)| is_unknown(s)).for_each(|(_, s)| *s = State::Executed);
        }
        out.extend(all);
    }
    out
}

/// The state of each section and paragraph: `run` counts it when control comes to its start.
pub fn procedures(p: &Program, states: &[State], of_copies: &dyn Fn(usize) -> bool) -> Vec<State> {
    let is_section = |i: usize| p.procedure_sections.get(i).is_some_and(|s| s.0);
    let is_parameterized = |i: usize| p.parameterized_sections.get(i).copied().unwrap_or(false);
    let own = |i: usize| (0..p.statements.len()).filter(move |&s| p.statements[s].procedure == Some(i));
    // A CALL of an entry point begins in its middle.
    let has_entry = |i: usize| {
        (0..p.statements.len()).any(|s| {
            p.statements[s].kind == "entryStatement"
                && (p.statements[s].procedure == Some(i) || is_section(i) && p.statements[s].procedure.is_some_and(|q| p.procedure_sections.get(q).is_some_and(|x| x.1 == Some(i))))
        })
    };
    let is = |s: usize, state: &State| !of_copies(s) && states[s] == *state;
    let not_known = |i: usize| match own(i).find_map(|s| match &states[s] {
        State::Unknown(why @ (Why::NoRecord | Why::Session(..) | Why::Class(_) | Why::NoText(_) | Why::NoReport(_) | Why::Left)) => Some(why.clone()),
        _ => None,
    }) {
        _ if own(i).any(of_copies) => State::Unknown(Why::Copies),
        Some(why) => State::Unknown(why),
        None => State::Unknown(Why::Start),
    };
    let mut out: Vec<State> = (0..p.procedures.len())
        .map(|i| match () {
            _ if has_entry(i) => State::Unknown(Why::Start),
            _ if own(i).any(|s| is(s, &State::Executed)) => State::Executed,
            _ if !is_section(i) && own(i).any(|s| p.statements[s].number == Some(1) && is(s, &State::Not)) => State::Not,
            _ => not_known(i),
        })
        .collect();
    for i in 0..out.len() {
        if !is_section(i) || has_entry(i) || out[i] == State::Executed {
            continue;
        }
        let paragraphs: Vec<usize> = (0..out.len()).filter(|&k| p.procedure_sections.get(k).is_some_and(|s| !s.0 && s.1 == Some(i))).collect();
        if is_parameterized(i) {
            // A paragraph of a parameterized section cannot be performed alone: its start was reached when one of its statements ran. Its `enters`
            // is not used, as a statement can call several sections and one can end the run before another is called.
            if paragraphs.iter().any(|&k| out[k] == State::Executed) {
                out[i] = State::Executed;
                continue;
            }
        } else if (0..p.statements.len()).any(|s| p.statements[s].enters.contains(&i) && is(s, &State::Executed)) {
            // A PERFORM of a paragraph in it does not come to its start, also not that of the first one.
            out[i] = State::Executed;
            continue;
        }
        // An empty one tells nothing: control may have fallen through it.
        let within: Vec<bool> = paragraphs.iter().map(|&k| out[k] == State::Not).chain(own(i).map(|s| is(s, &State::Not))).collect();
        if !within.is_empty() && within.iter().all(|is_not| *is_not) {
            out[i] = State::Not;
        }
    }
    out
}

/// `file:line:column`.
fn parsed(at: &str) -> Option<(String, (u32, u32))> {
    let mut parts = at.rsplitn(3, ':');
    let (column, line) = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
    Some((parts.next()?.to_string(), (line, column)))
}

/// Where a statement begins and ends, if that is in one file.
struct Extent {
    file: String,
    from: (u32, u32),
    to: (u32, u32),
}

impl Extent {
    fn of(start: &str, end: &str) -> Option<Extent> {
        let ((file, from), (file_of_end, to)) = (parsed(start)?, parsed(end)?);
        (file == file_of_end).then_some(Extent { file, from, to })
    }

    /// Whether something in it begins here.
    fn has(&self, at: &(String, (u32, u32))) -> bool {
        self.file == at.0 && self.from < at.1 && at.1 < self.to
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "/** Made. */\npublic class A {\n    private In1 in1 = new In1();\n\n    void run() {\n        main2();\n    }\n\n    private void main2() {\n        n = 1;\n        p();\n        n = 2;\n    }\n\n    private void p() {\n        n = 3;\n    }\n\n    private class In1 {\n        void run() {\n            m = 1;\n        }\n    }\n\n    public static void main(String[] args) {\n    }\n\n    static final String[] COBOL_LINES = {\n        \"10 a\\u00e4.cbl:5:5\\n\" +\n        \"13 -\\n\",\n    };\n}\n";

    fn run(at: &[(&str, u32)], loaded: &[(&str, &str, bool)]) -> Run {
        Run { session: "s".into(), how: "whole".into(), start: 10, end: 20, loaded: loaded.iter().map(|(c, h, m)| (c.to_string(), (h.to_string(), *m))).collect(), at: at.iter().map(|(c, l)| (c.to_string(), *l)).collect() }
    }

    fn of(lines: &[(u32, u64)], runs: &[&Run]) -> Vec<State> {
        let hashes = [("A", "h"), ("A$In1", "i")].map(|(c, h)| (c.to_string(), h.to_string())).into();
        let lines = lines.iter().map(|&(nr, ci)| (nr, 1, ci)).collect();
        states("A.java", &lines, Some(&Text::of(TEXT)), &hashes, &Ok(runs.to_vec())).into_iter().map(|s| s.1).collect()
    }

    /// COV-030, COV-033, COV-034, COV-042: a line on the stack is executed, and the others of its method are not known.
    #[test]
    fn a_recorded_line_tells_of_itself_only() {
        let whole = [("A", "h", true), ("A$In1", "i", true)];
        let left = || State::Unknown(Why::Left);
        assert_eq!(of(&[(10, 0), (11, 0), (12, 0), (16, 0), (21, 0)], &[&run(&[("A", 11)], &whole)]), [left(), State::Executed, left(), State::Not, State::Not]);
        assert_eq!(of(&[(10, 2), (12, 0), (16, 1)], &[&run(&[], &whole)]), [State::Executed, State::Not, State::Executed]);
        // A line of another class with the same number is no line of this one.
        assert_eq!(of(&[(10, 0)], &[&run(&[("B", 11)], &whole)]), [State::Not]);
    }

    /// COV-102, COV-121, COV-123, COV-108, COV-041: what each run says of a class.
    #[test]
    fn a_class_is_known_if_every_run_measured_it() {
        let whole = run(&[], &[("A", "h", true), ("A$In1", "i", true)]);
        let of_inner = |r: &[&Run]| of(&[(16, 0), (21, 0)], r).iter().map(|s| *s == State::Not).collect::<Vec<_>>();
        assert_eq!(of_inner(&[&whole]), [true, true]);
        assert_eq!(of_inner(&[&run(&[], &[])]), [true, true], "not loaded");
        assert_eq!(of_inner(&[&whole, &run(&[], &[("A", "h", true), ("A$In1", "i", false)])]), [true, false]);
        assert_eq!(of_inner(&[&run(&[], &[("A", "h", false), ("A$In1", "i", true)]), &whole]), [false, true]);
        let changed = run(&[("A", 11)], &[("A", "older", true), ("A$In1", "i", true)]);
        let told = of(&[(11, 0), (16, 0)], &[&changed, &whole]);
        assert!(told.iter().all(|s| matches!(s, State::Unknown(Why::Class(w)) if w == "Run s ran another text of A.")), "{told:?}");
    }

    /// COV-101, COV-103, COV-106, COV-107, COV-124, COV-125 and the reasons of a record which is not whole.
    #[test]
    fn a_session_needs_one_whole_run() {
        let session = |id: &str| Session { id: id.into(), start: 5, dump: 21 };
        let good = run(&[], &[]);
        assert_eq!(runs_of(&[session("s")], None), Err(Why::NoRecord));
        assert_eq!(runs_of(&[session("s")], Some(&[Run { session: "other".into(), ..good.clone() }, good.clone()])), Ok(vec![&good]));
        let wrong = |sessions: &[Session], runs: &[Run]| match runs_of(sessions, Some(runs)) {
            Err(Why::Session(id, what)) => format!("{id} {what}"),
            other => panic!("{other:?}"),
        };
        assert!(wrong(&[session("s"), session("t")], std::slice::from_ref(&good)).starts_with("t has no record: run it with -Dcobaltite.record=<file>"));
        assert!(wrong(&[session("s"), session("s")], std::slice::from_ref(&good)).contains("give each its own sessionid"));
        assert!(wrong(&[session("s")], &[good.clone(), good.clone()]).contains("give each its own sessionid"));
        assert!(wrong(&[session("s")], &[Run { start: 4, ..good.clone() }]).contains("another time"));
        assert!(wrong(&[session("s")], &[Run { end: 21 + APART + 1, ..good.clone() }]).contains("another time"));
        for (how, what) in [("other-main", "another main"), ("running", "still running"), ("cut", "MaxJavaStackTraceDepth"), ("no-trace", "OmitStackTraceInFastThrow"), ("full", "run --coverage"), ("dumped", "output=file"), ("x", "another version")] {
            assert!(wrong(&[session("s")], &[Run { how: how.into(), ..good.clone() }]).contains(what), "{how}");
        }
    }

    #[test]
    fn a_record_is_read_as_the_runtime_writes_it() {
        let text = "cobaltite record 1\nrun dev-1 whole 10 20\nloaded A h measured\nloaded A$In1 i left-out\nat A 11\nrun - cut 30 40\n";
        let runs = record(text).unwrap();
        assert_eq!(runs[0], Run { session: "dev-1".into(), ..run(&[("A", 11)], &[("A", "h", true), ("A$In1", "i", false)]) });
        assert_eq!((runs.len(), runs[1].how.as_str(), runs[1].at.len()), (2, "cut", 0));
        assert!(record("{}").is_err() && record("").is_err());
        assert_eq!(record("cobaltite record 1\nat A 1\n"), Err("line 2 is not one of a record: at A 1".into()));
    }

    /// COV-136: the places of the text are those which the SMAP has to have.
    #[test]
    fn the_text_has_its_places() {
        let text = Text::of(TEXT);
        assert_eq!(text.places, [(10, "aä.cbl:5:5".to_string()), (13, "-".to_string())]);
        assert_eq!(text.classes, ["A", "A$In1"]);
        let table = |first: u32| [(first, "aä.cbl:5:5"), (13, "-"), (32, "-")].map(|(n, p)| (n, p.to_string()));
        assert!(text.is_of(&table(10)) && !text.is_of(&table(9)) && !text.is_of(&[]));
        assert_eq!((text.at[11], text.at[16], text.at[21], text.at[3]), (Some((0, Some(9))), Some((0, Some(15))), Some((1, Some(20))), Some((0, None))));
        assert!(text.is_noted);
    }

    /// Statements at these places, each with its end.
    fn program(all: &[((i32, i32), (i32, i32), bool)]) -> Vec<Statement> {
        let at = |(line, column): (i32, i32)| Position { line, column, ..Default::default() };
        all.iter().map(|&(from, to, tests_after)| Statement { position: at(from), end: at(to), tests_after, ..Default::default() }).collect()
    }

    /// COV-062, COV-100, COV-130 and the statements which only their phrases or what is in them tell of.
    #[test]
    fn statements_by_their_phrases_and_what_is_in_them() {
        // An EVALUATE without a place, with a WHEN and two statements; a DISPLAY behind it.
        let all = [((1, 1), (4, 20), false), ((2, 12), (2, 20), false), ((3, 12), (3, 20), false), ((5, 1), (5, 9), false)];
        let told = |p: &[Statement], places: &[(&str, State)], shared: &[&str], copied: &[usize]| {
            let places = places.iter().map(|(at, s)| (format!("a:{at}"), vec![s.clone()])).collect();
            let shared = shared.iter().map(|at| format!("a:{at}")).collect();
            statements(p, &|at| format!("a:{}:{}", at.line, at.column), &places, &shared, &|s| copied.contains(&s))
        };
        let (yes, no, left, none) = (State::Executed, State::Not, State::Unknown(Why::Left), State::Unknown(Why::NoCode));
        let p = program(&all);
        let of = |places: &[(&str, State)]| told(&p, places, &[], &[]);
        assert_eq!(of(&[("2:1", yes.clone()), ("2:12", no.clone()), ("3:12", no.clone()), ("5:1", yes.clone())]), [yes.clone(), no.clone(), no.clone(), yes.clone()]);
        assert_eq!(of(&[("2:1", left.clone()), ("2:12", no.clone()), ("3:12", yes.clone())]), [yes.clone(), no.clone(), yes.clone(), none.clone()]);
        assert_eq!(of(&[("2:1", no.clone()), ("2:12", no.clone()), ("3:12", no.clone())])[0], no);
        // One in it is not known.
        assert_eq!(of(&[("2:1", no.clone()), ("2:12", no.clone())])[0], none);
        assert_eq!(of(&[("2:1", left.clone()), ("2:12", no.clone()), ("3:12", no.clone())])[0], left);
        // WITH TEST AFTER.
        let after = program(&[((1, 1), (4, 20), true), ((2, 12), (2, 20), false)]);
        assert_eq!(told(&after, &[("1:9", no.clone()), ("2:12", no.clone())], &[], &[])[0], none);
        // Of several programs, and copied twice in one.
        let copies = State::Unknown(Why::Copies);
        assert_eq!(told(&p, &[("5:1", yes.clone())], &["5:1"], &[])[3], copies);
        assert_eq!(told(&p, &[("5:1", yes.clone())], &[], &[3])[3], yes);
        assert_eq!(told(&p, &[("5:1", no.clone())], &[], &[3])[3], copies);
    }

    #[test]
    fn states_of_several_lines() {
        let unknown = State::Unknown(Why::Left);
        assert_eq!(State::of_all(&[State::Not, unknown.clone(), State::Executed]), State::Executed);
        assert_eq!(State::of_all(&[State::Not, unknown.clone()]), unknown);
        assert_eq!(State::of_all(&[State::Not, State::Not]), State::Not);
        assert_eq!(State::of_all(&[]), State::Unknown(Why::NoCode));
    }
}
