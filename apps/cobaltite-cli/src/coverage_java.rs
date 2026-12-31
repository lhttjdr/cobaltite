//! `cobaltite coverage jacoco <report.xml> <classes> [options] <sources>`: the report of JaCoCo for the
//! Java translation, mapped back to the COBOL, as the same file of coverage as `run --coverage` writes.
//!
//! JaCoCo does not read the SMAP of JSR-45 in the classes, so its report names the lines of the Java
//! files. Each class of `cobaltite java --classes` has in its SMAP, in the vendor section `cobaltite`,
//! the place `file:line:column` of the statement which each line of Java was written for. A place is
//! executed if JaCoCo covered an instruction on one of its lines. The head of a loop, a WHEN and a file of SORT have the place of
//! that phrase, as the messages of errors tell it: such a place tells of its statement too ([`Phrases`]).
//!
//! The probes of coverage are then found as the IR has them: those in a block are executed together,
//! and so are those of a block which goes on to one which only it goes to. Such a group is executed
//! if one of its places is, which is in no other group; it is not if none of them is and one of them
//! has Java code. Of a group without such a place nothing is known, and its probes are left out of
//! the file. JaCoCo tells whether, not how often: a count is 1 or 0. Conditions (C2) and MC/DC are not
//! in its report and are left out too.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::process::ExitCode;

use cobaltite_ir::{BlockId, End, Operation, Position, Probe, Program};
use serde_json::Value;

/// The places of the COBOL of the lines which JaCoCo found covered, and of those with code at all.
#[derive(Default, Debug)]
pub struct Covered {
    pub covered: HashSet<String>,
    pub seen: HashSet<String>,
}

/// The lines of a JaCoCo XML report: for each source file, its lines with `ci` (covered
/// instructions) and `mi` (missed ones).
pub fn jacoco_lines(xml: &str) -> HashMap<String, Vec<(u32, u64, u64)>> {
    let mut out: HashMap<String, Vec<(u32, u64, u64)>> = HashMap::new();
    let mut file: Option<String> = None;
    for tag in xml.split('<').skip(1) {
        let tag = tag.split('>').next().unwrap_or_default();
        if tag.starts_with("sourcefile ") {
            file = attribute(tag, "name");
        } else if tag.starts_with("/sourcefile") {
            file = None;
        } else if let (true, Some(f)) = (tag.starts_with("line "), &file) {
            let number = |name: &str| attribute(tag, name).and_then(|v| v.parse::<u64>().ok());
            if let (Some(nr), Some(mi), Some(ci)) = (number("nr"), number("mi"), number("ci")) {
                out.entry(f.clone()).or_default().push((nr as u32, mi, ci));
            }
        }
    }
    out
}

/// The value of an attribute of a tag of XML.
fn attribute(tag: &str, name: &str) -> Option<String> {
    let start = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    let end = tag[start..].find('"')? + start;
    Some(tag[start..end].replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").replace("&apos;", "'").replace("&amp;", "&"))
}

/// The places of the lines of Java which JaCoCo found, through the SMAPs of the classes in `folder`.
pub fn covered(lines: &HashMap<String, Vec<(u32, u64, u64)>>, folder: &Path) -> std::io::Result<Covered> {
    let mut out = Covered::default();
    let mut tables: HashMap<String, Vec<(u32, String)>> = HashMap::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for e in std::fs::read_dir(&dir)? {
            let path = e?.path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|x| x == "class") {
                let bytes = std::fs::read(&path)?;
                if let Some((java, mut places)) = cobaltite_java::smap::read(&bytes).as_deref().and_then(cobaltite_java::smap::places) {
                    places.sort_by_key(|p| p.0);
                    tables.insert(java, places);
                }
            }
        }
    }
    for (java, lines) in lines {
        let Some(table) = tables.get(java) else { continue };
        for &(nr, mi, ci) in lines {
            // The last entry at or before the line.
            let at = table.partition_point(|e| e.0 <= nr);
            let Some((_, place)) = at.checked_sub(1).map(|i| &table[i]).filter(|e| e.1 != "-") else { continue };
            if mi + ci > 0 {
                out.seen.insert(place.clone());
            }
            if ci > 0 {
                out.covered.insert(place.clone());
            }
        }
    }
    Ok(out)
}

/// Where a block goes on to, as far as the groups need it: `None` for an end whose targets are not
/// all here, after which no block is put into a group with another.
fn successors(end: &End) -> Option<Vec<BlockId>> {
    Some(match end {
        End::Jump(b) => vec![*b],
        End::Branch { yes, no, .. } => vec![*yes, *no],
        End::Switch { targets, otherwise, .. } => targets.iter().copied().chain([*otherwise]).collect(),
        End::Perform { first, then, .. } => vec![*first, *then],
        End::Return { next, .. } => vec![*next],
        End::Declare { then, otherwise, .. } => vec![*then, *otherwise],
        End::StopSort { next, .. } => vec![*next],
        End::Call { then, otherwise, .. } => std::iter::once(*then).chain(*otherwise).collect(),
        End::Chain { otherwise, .. } => otherwise.iter().copied().collect(),
        End::Cics { then, .. } | End::Dli { then, .. } | End::Activate { then, .. } => vec![*then],
        End::Leave { or, .. } => or.iter().copied().collect(),
        End::Stop { .. } => Vec::new(),
        End::Altered { .. } | End::Debug { .. } | End::XmlEvent(_) | End::Invoke(_) => return None,
    })
}

/// What the places of phrases in the Java code tell of the statements which have them. A place names no copy of a copybook: what is executed
/// at one which several statements or programs share tells nothing of a single one.
struct Phrases<'a> {
    covered: &'a Covered,
    of: HashMap<usize, Phrased<'a>>,
}

struct Phrased<'a> {
    places: Vec<&'a String>,
    /// The places of the statements in this one, also of those which a COPY in it brought, and whether each is of nothing elsewhere.
    inner: Vec<(String, bool)>,
    /// Whether control comes to a phrase first, before the statements in it: not so with TEST AFTER.
    begins: bool,
}

impl<'a> Phrases<'a> {
    /// `place`: of a position, as the Java translation names it.
    fn of(p: &Program, covered: &'a Covered, shared: &HashSet<String>, place: &dyn Fn(&Position) -> String) -> Phrases<'a> {
        let parsed = |at: &str| -> Option<(String, (u32, u32))> {
            let mut parts = at.rsplitn(3, ':');
            let (column, line) = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
            Some((parts.next()?.to_string(), (line, column)))
        };
        let own: Vec<String> = p.statements.iter().map(|s| place(&s.position)).collect();
        let is_own: HashSet<&String> = own.iter().collect();
        // A statement of a copybook which is copied several times is there once, as the first copy has it, and is counted in each.
        let mut counted: HashMap<usize, usize> = HashMap::new();
        for (o, _) in p.blocks.iter().flat_map(|b| &b.operations) {
            if let Operation::Count(k) = o {
                if let Probe::Statement(s) = p.probes[*k] {
                    *counted.entry(s).or_default() += 1;
                }
            }
        }
        let is_once = |s: usize| counted.get(&s).is_none_or(|n| *n < 2) && !shared.contains(&own[s]);
        // Where each statement begins and ends, if that is in one file.
        let extent = |s: &cobaltite_ir::Statement| {
            let ((file, from), (file_of_end, to)) = (parsed(&place(&s.position))?, parsed(&place(&s.end))?);
            (file == file_of_end).then_some((file, from, to))
        };
        let extents: Vec<_> = p.statements.iter().map(extent).collect();
        let is_in = |s: usize, at: &str| {
            let (Some((file, from, to)), Some((of, here))) = (&extents[s], parsed(at)) else { return false };
            *file == of && *from < here && here < *to
        };
        // Whether statement `i` is in `s`: it, or the COPY which brought it, is in the same copy of the same text.
        let is_inner = |s: usize, i: usize| {
            let mut at = Some(&p.statements[i].position);
            while let Some(here) = at {
                if here.copied_at == p.statements[s].position.copied_at && is_in(s, &place(here)) {
                    return true;
                }
                at = here.copied_at.as_deref();
            }
            false
        };
        let mut places: HashMap<usize, Vec<&String>> = HashMap::new();
        for at in covered.seen.iter().filter(|at| !is_own.contains(at) && !shared.contains(*at)) {
            // The innermost one: that which begins last.
            let around = (0..own.len()).filter(|&s| is_in(s, at)).max_by_key(|&s| extents[s].as_ref().map(|e| e.1));
            if let Some(s) = around {
                places.entry(s).or_default().push(at);
            }
        }
        let of = places.into_iter().map(|(s, places)| {
            let begins = Self::begins(p, s, &places, place);
            let inner = (0..own.len()).filter(|&i| i != s && is_inner(s, i)).map(|i| (own[i].clone(), is_once(i))).collect();
            (s, Phrased { places, inner, begins })
        });
        Phrases { covered, of: of.collect() }
    }

    /// Whether control comes from where statement `s` is counted to one of these places, before another statement is counted.
    fn begins(p: &Program, s: usize, places: &[&String], place: &dyn Fn(&Position) -> String) -> bool {
        let counted = |b: BlockId| {
            p.blocks[b].operations.iter().filter_map(|(o, _)| if let Operation::Count(k) = o { Some(&p.probes[*k]) } else { None }).filter_map(|probe| if let Probe::Statement(s) = probe { Some(*s) } else { None })
        };
        let from: Vec<BlockId> = (0..p.blocks.len()).filter(|&b| counted(b).any(|c| c == s)).collect();
        let comes_to_one = |&start: &BlockId| {
            let (mut b, mut seen) = (start, HashSet::new());
            while seen.insert(b) {
                let block = &p.blocks[b];
                let operations = block.operations.iter().filter(|(o, _)| !matches!(o, Operation::Count(_))).map(|(_, at)| at);
                let end = (!matches!(block.end, End::Jump(_))).then_some(&block.end_position);
                if operations.chain(end).any(|at| places.contains(&&place(at))) {
                    return true;
                }
                match block.end {
                    End::Jump(next) if counted(next).all(|c| c == s) => b = next,
                    _ => return false,
                }
            }
            false
        };
        !from.is_empty() && from.iter().all(comes_to_one)
    }

    /// Whether a statement was executed, as far as its phrases tell: it was if one of them was, or a statement in it. That none was tells that
    /// it was not only if control comes to a phrase first.
    fn executed(&self, s: usize) -> Option<u64> {
        let of = self.of.get(&s)?;
        let covered = |at: &String| self.covered.covered.contains(at);
        if of.places.iter().any(|at| covered(at)) || of.inner.iter().any(|(at, is_only_here)| *is_only_here && covered(at)) {
            return Some(1);
        }
        (of.begins && !of.inner.iter().any(|(at, _)| covered(at))).then_some(0)
    }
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

/// What the probes of a program counted, as far as `covered` tells: 1 or 0, `None` if not known.
/// `file` is the source of the program, as the Java translation names it. `shared`: the places which another program has too.
pub fn probes(p: &Program, file: &str, covered: &Covered, shared: &HashSet<String>) -> Vec<Option<u64>> {
    let n = p.blocks.len();
    // The group of each block.
    let mut group: Vec<usize> = (0..n).collect();
    let ends: Option<Vec<Vec<BlockId>>> = p.blocks.iter().map(|b| successors(&b.end)).collect();
    if let Some(ends) = &ends {
        let mut coming = vec![0usize; n];
        ends.iter().flatten().for_each(|&t| coming[t] += 1);
        // Where control comes from elsewhere: the start, the procedures and the ENTRY points.
        for b in [p.entry].into_iter().chain(p.procedure_starts.iter().copied()).chain(p.entries.iter().map(|e| e.start)) {
            coming[b] += 2;
        }
        let find = |group: &mut Vec<usize>, mut b: usize| {
            while group[b] != b {
                group[b] = group[group[b]];
                b = group[b];
            }
            b
        };
        for (b, block) in p.blocks.iter().enumerate() {
            if let End::Jump(t) = block.end {
                if coming[t] == 1 && t != b {
                    let (x, y) = (find(&mut group, b), find(&mut group, t));
                    group[y] = x;
                }
            }
        }
        for b in 0..n {
            group[b] = find(&mut group, b);
        }
    }
    // The places of each group: of its operations and of the ends which execute something, not of
    // the counting itself.
    let place = |at: &Position| place_in(file, at);
    let mut places: HashMap<String, HashSet<usize>> = HashMap::new();
    for (b, block) in p.blocks.iter().enumerate() {
        let operations = block.operations.iter().filter(|(o, _)| !matches!(o, Operation::Count(_))).map(|(_, at)| at);
        let end = (!matches!(block.end, End::Jump(_))).then_some(&block.end_position);
        for at in operations.chain(end) {
            places.entry(place(at)).or_default().insert(group[b]);
        }
    }
    // Whether a place was executed: 1 if JaCoCo covered an instruction on one of its lines, 0 if
    // it has lines with instructions and none was covered, and `None` if it has no line of Java.
    let observed = |at: &str| {
        if covered.covered.contains(at) {
            Some(1)
        } else if covered.seen.contains(at) {
            Some(0)
        } else {
            None
        }
    };
    let join = |a: Option<u64>, b: Option<u64>| match (a, b) {
        (Some(1), _) | (_, Some(1)) => Some(1),
        (Some(0), _) | (_, Some(0)) => Some(0),
        _ => None,
    };
    // Whether each group was executed, if that is known: by the places which are only in it.
    let mut state: HashMap<usize, Option<u64>> = HashMap::new();
    for (at, groups) in &places {
        let [g] = groups.iter().copied().collect::<Vec<_>>()[..] else { continue };
        let this = observed(at);
        let s = state.entry(g).or_insert(None);
        *s = join(*s, this);
    }
    // A statement whose own place has Java code: executed if an instruction of it was. Its
    // counting, in each block which has it, was executed as the block was: the group of the block
    // was not if it was not, and was if it was the only group which counts it.
    let phrases = Phrases::of(p, covered, shared, &place);
    let own: Vec<Option<u64>> = p
        .probes
        .iter()
        .map(|probe| match probe {
            Probe::Statement(s) => join(observed(&place(&p.statements[*s].position)), phrases.executed(*s)),
            _ => None,
        })
        .collect();
    let mut counted_in: HashMap<usize, HashSet<usize>> = HashMap::new();
    for (b, block) in p.blocks.iter().enumerate() {
        for (o, _) in &block.operations {
            if let Operation::Count(k) = o {
                counted_in.entry(*k).or_default().insert(group[b]);
            }
        }
    }
    for (k, groups) in &counted_in {
        let this = match own.get(*k).copied().flatten() {
            Some(0) => Some(0),
            Some(1) if groups.len() == 1 => Some(1),
            _ => None,
        };
        if let Some(this) = this {
            for &g in groups {
                let s = state.entry(g).or_insert(None);
                *s = join(*s, Some(this));
            }
        }
    }
    // A group which control only comes to from others, none of which was executed, was not either.
    let is_followed = !p.blocks.iter().any(|b| matches!(b.end, End::StopSort { .. } | End::Declare { .. }));
    if let (Some(ends), true) = (&ends, is_followed) {
        let mut from: HashMap<usize, HashSet<usize>> = HashMap::new();
        for (b, targets) in ends.iter().enumerate() {
            for &t in targets.iter().filter(|&&t| group[t] != group[b]) {
                from.entry(group[t]).or_default().insert(group[b]);
            }
        }
        let elsewhere: HashSet<usize> =
            [p.entry].into_iter().chain(p.procedure_starts.iter().copied()).chain(p.entries.iter().map(|e| e.start)).map(|b| group[b]).collect();
        let mut changed = true;
        while changed {
            changed = false;
            for (g, sources) in &from {
                let is_unknown = state.get(g).copied().flatten().is_none();
                if is_unknown && !elsewhere.contains(g) && sources.iter().all(|s| state.get(s).copied().flatten() == Some(0)) {
                    state.insert(*g, Some(0));
                    changed = true;
                }
            }
        }
    }
    let mut out: Vec<Option<Option<u64>>> = vec![None; p.probes.len()];
    for (b, block) in p.blocks.iter().enumerate() {
        let this = state.get(&group[b]).copied().flatten();
        for (o, _) in &block.operations {
            let Operation::Count(k) = o else { continue };
            // A probe counted in several groups: executed if one of them was, not if none was.
            out[*k] = Some(match (out[*k], this) {
                (None, t) => t,
                (Some(Some(1)), _) | (_, Some(1)) => Some(1),
                (Some(Some(0)), Some(0)) => Some(0),
                _ => None,
            });
        }
    }
    // A statement's place can be in several groups, as that of an EVALUATE in each of its tests:
    // the statement was executed if an instruction of it was, wherever it was counted.
    for (k, probe) in p.probes.iter().enumerate() {
        if matches!(probe, Probe::Statement(_)) {
            out[k] = Some(join(out[k].flatten(), own[k]));
        }
    }
    // A procedure whose group has no place of its own, as one which begins with PERFORM VARYING,
    // whose first block only sets its variable: it was entered if a statement of it was executed.
    for (k, probe) in p.probes.iter().enumerate() {
        let Probe::Procedure(i) = probe else { continue };
        if out[k].flatten().is_some() {
            continue;
        }
        let executed = p.statements.iter().enumerate().any(|(s, statement)| {
            statement.procedure == Some(*i) && p.probes.iter().position(|q| *q == Probe::Statement(s)).and_then(|q| own[q]) == Some(1)
        });
        if executed {
            out[k] = Some(Some(1));
        }
    }
    out.into_iter().map(Option::flatten).collect()
}

/// The file of coverage for these programs, from what JaCoCo covered: as [`crate::coverage::counted`]
/// writes it, without the probes of which nothing is known, and without decisions.
pub fn mapped(programs: &[Program], files: &[std::path::PathBuf], texts: &[String], program_ids: &[String], covered: &Covered) -> Value {
    let names: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
    let shared = shared(programs, &names);
    let known: Vec<Vec<Option<u64>>> = programs.iter().zip(&names).map(|(p, file)| probes(p, file, covered, &shared)).collect();
    let coverage = cobaltite_interp::Coverage { counts: known.iter().map(|k| k.iter().map(|c| c.unwrap_or(0)).collect()).collect(), vectors: Vec::new() };
    let mut all = crate::coverage::counted(programs, files, texts, program_ids, &coverage, None);
    for (i, program) in all["programs"].as_array_mut().into_iter().flatten().enumerate() {
        let (p, known) = (&programs[i], &known[i]);
        let is_known = |probe: &Probe| p.probes.iter().position(|q| q == probe).is_some_and(|k| known[k].is_some());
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
    all
}

/// `cobaltite coverage jacoco <report.xml> <classes> [-o <file>] [options] <sources>`
pub fn cmd_jacoco(args: &[String]) -> ExitCode {
    let usage = "usage: cobaltite coverage jacoco <report.xml> <classes> [-o <file>] [options] <sources>";
    let [xml, folder, rest @ ..] = args else {
        eprintln!("{usage}");
        return ExitCode::from(2);
    };
    let mut o = match crate::parse_args(rest) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e}\n{usage}");
            return ExitCode::from(2);
        }
    };
    let output = o.output.take().unwrap_or_else(|| std::path::PathBuf::from(crate::coverage::COVERAGE_FILE));
    let text = match std::fs::read_to_string(xml) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{xml}: {e}");
            return ExitCode::from(2);
        }
    };
    let covered = match covered(&jacoco_lines(&text), Path::new(folder)) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{folder}: {e}");
            return ExitCode::from(2);
        }
    };
    let all = match crate::run::lowered_with(&o, true, &mut crate::json::Sink::Text) {
        Ok(all) => all,
        Err(code) => return code,
    };
    let counted = mapped(&all.programs, &all.sources, &all.texts, &all.ids, &covered);
    match crate::coverage::write(&output, counted, true) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{}: {e}", output.display());
            ExitCode::from(1)
        }
    }
}
