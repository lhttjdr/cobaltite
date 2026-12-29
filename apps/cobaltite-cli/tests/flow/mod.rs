//! Compares what a run read and wrote with the graph of its programs (design/flow-trace.md): each edge
//! which the run shows and the graph lacks is a [`Finding`], unless `unknown` of the graph tells it.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

use serde_json::Value;

/// How the names of special registers start, which are no items.
const REGISTERS: &[&str] = &["RETURN-CODE", "SORT-", "XML-", "JSON-", "DEBUG-", "EIB", "DFHEIBLK", "DIB", "SQL", "TALLY", "LINAGE-COUNTER", "LINE-COUNTER", "PAGE-COUNTER", "WHEN-COMPILED"];

/// The defects of the graph which are known, by cause. `shown by` is a program which each line needs: when that no
/// longer shows it, the line goes.
const KNOWN: &str = include_str!("known.tsv");

/// A line of `known.tsv`. Each field has alternatives, separated by `|`; `*` is any.
struct Known {
    /// Only the lowered program shows it, not a run ([`By::Reads`]).
    is_of_reads: bool,
    line: &'static str,
    fields: Vec<Vec<&'static str>>,
    shown_by: &'static str,
}

fn known() -> Vec<Known> {
    let read = |line: &'static str| {
        let all: Vec<&str> = line.split('\t').collect();
        assert!(all.len() == 8 || all.len() == 9 && all[8] == "reads", "tests/flow/known.tsv: {line}");
        Known { is_of_reads: all.len() == 9, line, fields: all[1..7].iter().map(|f| f.split('|').collect()).collect(), shown_by: all[7] }
    };
    KNOWN.lines().skip(1).map(read).collect()
}

impl Known {
    fn covers(&self, program: &str, f: &Finding) -> bool {
        // A statement which only has to have the item, in whatever way, lacks a read or a write.
        let edge = if f.edge == "use" && !self.fields[0].contains(&"use") { self.fields[0].iter().find(|e| ["read", "write"].contains(e)).unwrap_or(&f.edge) } else { f.edge };
        let of = [edge, &f.has, &f.verb, &f.writer, &f.kind, program];
        self.fields.iter().zip(of).all(|(all, one)| all.iter().any(|a| *a == "*" || *a == one))
    }
}

/// The findings by program.
pub type Found = BTreeMap<String, Vec<Finding>>;

/// What shows a finding.
#[derive(Clone, Copy, PartialEq)]
#[allow(dead_code)] // Each test has only one of them.
pub enum By {
    /// A run (design/flow-trace.md).
    Run,
    /// The lowered program (design/reads.md).
    Reads,
}

/// [`differences_by`] a run.
#[allow(dead_code)] // reads.rs has the other ones.
pub fn differences(found: &Found) -> Vec<String> {
    differences_by(found, By::Run)
}

/// What is wrong with them: a finding which no line of `known.tsv` covers, and a line which its program, if it is one
/// of these, does not show. A line for a run covers what the lowered program shows too, but need not be shown by it: a run
/// has more, as the statements below a CALL.
pub fn differences_by(found: &Found, by: By) -> Vec<String> {
    let known: Vec<Known> = known().into_iter().filter(|k| by == By::Reads || !k.is_of_reads).collect();
    let mut out = Vec::new();
    for (program, findings) in found {
        for f in findings.iter().filter(|f| !known.iter().any(|k| k.covers(program, f))) {
            out.push(format!("not in the graph: {program}: {}\t{}\t{}\t{}\t{}\t{}", f.edge, f.has, f.verb, f.writer, f.kind, f.example));
        }
    }
    for k in known.iter().filter(|k| k.is_of_reads == (by == By::Reads)) {
        if found.get(k.shown_by).is_some_and(|findings| !findings.iter().any(|f| k.covers(k.shown_by, f))) {
            out.push(format!("no longer so, take it out of tests/flow/known.tsv: {}", k.line));
        }
    }
    out
}

/// The programs which the lines of `known.tsv` need.
#[allow(dead_code)] // nist.rs has only some of them.
pub fn needed(by: By) -> BTreeSet<&'static str> {
    known().iter().filter(|k| k.is_of_reads == (by == By::Reads)).map(|k| k.shown_by).collect()
}

/// What a run may read without a check in the lists of `cobaltite_ir::undefined` and `cobaltite_ir::unknown`: the check (`both` for the two), the
/// operation, end or condition, the role in which the run reads it (`after`, `returning`, `storage`: `Recorder::during` of the interpreter; `-` for
/// none, `*` where the operation has no list at all), the place (`*` for any, `(*)` for any which is no item, as the record area of a file), and
/// why (design/checks-of-operations.md). No line names an item: a check which is taken out of the list is a read without a role, and is found.
const UNLISTED: &str = include_str!("unlisted.tsv");

/// What the runs read without such a check: the check, the variant, the role and the name of the place, with an example of each.
pub type Unlisted = BTreeMap<(String, String, String, String), String>;

/// Of the record of one run.
#[allow(dead_code)] // nist.rs looks at the graph only.
pub fn unlisted(file: &Path) -> Unlisted {
    let all = std::fs::read_to_string(file).unwrap_or_default();
    let Some(run) = all.lines().last().and_then(|l| serde_json::from_str::<Value>(l).ok()) else { return Unlisted::new() };
    let of = |u: &Value| {
        let site = &run["sites"][u["site"].as_u64().unwrap() as usize];
        ((text(&u["check"]), text(&u["of"]), text(&u["role"]), text(&u["name"])), format!("{}:{}:{}", text(&site["file"]), site["line"], site["column"]))
    };
    run["unlisted"].as_array().into_iter().flatten().map(of).collect()
}

/// What is not on the list `unlisted.tsv`, and, if these are all programs, the lines of the list which no run needs.
#[allow(dead_code)]
pub fn unlisted_differences(found: &Unlisted, is_whole: bool) -> Vec<String> {
    let known: Vec<Vec<&str>> = UNLISTED.lines().skip(1).map(|l| l.split('\t').collect()).collect();
    assert!(known.iter().all(|k| k.len() == 5 && !k[4].is_empty()), "tests/flow/unlisted.tsv: a line without a reason");
    // `-` for no role, `*` for an operation which has no list. An item of the program without a role is never covered by its name.
    let covers = |k: &[&str], (check, of, role, name): &(String, String, String, String)| {
        (k[0] == "both" || k[0] == check) && k[1] == of && (k[2] == "*" || k[2] == role || k[2] == "-" && role.is_empty()) && (k[3] == "*" || k[3] == "(*)" && name.starts_with('('))
    };
    assert!(known.iter().all(|k| k[3] == "(*)" || k[3] == "*" && k[2] != "-"), "tests/flow/unlisted.tsv: a line which covers items without a role");
    let more = found.iter().filter(|(f, _)| !known.iter().any(|k| covers(k, f)));
    let more = more.map(|((check, of, role, name), place)| format!("read without a check in cobaltite_ir::checks: {check}\t{of}\t{}\t{name}\tat {place}", if role.is_empty() { "-" } else { role }));
    let less = known.iter().filter(|k| is_whole && !found.keys().any(|f| covers(k, f)));
    more.chain(less.map(|k| format!("no longer so, take it out of tests/flow/unlisted.tsv: {}", k.join("\t")))).collect()
}

/// An edge which the run shows and the graph lacks.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    /// `read` or `write`: the statement has no such USES. `use`: it has none at all, and the lowered program does not tell
    /// which it should be. `reaches`: it has no REACHES from the other statement.
    pub edge: &'static str,
    /// The access which the graph has instead, such as `any`; `-` for none. For `reaches`: `later-call` if a
    /// later call of the program reads it, `no-path` if the control flow of the graph has no way there, `ended` if each way
    /// goes through a statement which the graph has as writing it. `no-statement` if the graph has no statement there.
    pub has: String,
    /// The verb of the statement (`-` if the graph has none there), and of the one which wrote what it read (`-` for USES).
    pub verb: String,
    pub writer: String,
    /// What it is: the section of the item, `count` if it was read only for the number of occurrences of a table, or `index`, `address` or `register` for
    /// what is no item. With `below:` before it if a program which the statement called used it, and for an item
    /// `global:` if that one used it by its GLOBAL name, so that the statement does not pass it.
    pub kind: String,
    /// The item and the places, to look at.
    pub example: String,
}

/// What was compared.
#[derive(Clone, Debug, Default)]
pub struct Counts {
    pub uses: usize,
    pub reaches: usize,
    /// What the run shows and `unknown` of the graph tells that it is not there.
    pub told: usize,
    /// Edges of the graph which the run did not show.
    pub more: usize,
    /// What the run did and nothing was compared with, by why, access and verb: each statement once.
    pub skipped: BTreeMap<String, usize>,
}

/// Why there is nothing to compare.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unusable {
    /// The run left no record.
    Missing,
    /// No statement of it read or wrote anything which can be compared.
    Empty,
    /// It was too long to be recorded to its end.
    Cut,
}

pub type Outcome = Result<(Vec<Finding>, Counts), Unusable>;

impl Counts {
    pub fn add(&mut self, other: &Counts) {
        self.uses += other.uses;
        self.reaches += other.reaches;
        self.told += other.told;
        self.more += other.more;
        for (what, n) in &other.skipped {
            *self.skipped.entry(what.clone()).or_default() += n;
        }
    }
}

struct Statement {
    id: String,
    verb: String,
    unknown: Vec<String>,
}

/// Where an item is: the program, its area, and the bytes of all its occurrences.
type Extent = (usize, String, usize, usize);

#[derive(Default)]
struct Graph {
    /// By file, line, column and COPY.
    statements: HashMap<String, Statement>,
    sections: HashMap<String, String>,
    without_layout: HashSet<String>,
    /// The names of the special registers which are items of the graph, by their ids.
    registers: HashMap<String, String>,
    /// By statement: the items with the access.
    uses: HashMap<String, Vec<(String, String)>>,
    /// By the statement which reads: the item and the statement which writes.
    reaches: HashMap<String, Vec<(String, String)>>,
    pairs: usize,
    /// The statements of each block, and the blocks which it goes to.
    blocks: HashMap<String, Vec<String>>,
    next: HashMap<String, Vec<String>>,
    block_of: HashMap<String, String>,
    not_analysed: HashSet<String>,
    /// Programs with an ALTER which the graph does not know.
    altered: HashSet<String>,
    /// Programs of which the graph does not know whether they are called again (`next-call`).
    next_call: HashSet<String>,
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn list(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().map(text).collect()
}

/// `file:line:column`, with the last part of each path, and the COPY statements, the innermost first.
fn place(p: &Value, copies: Vec<String>) -> String {
    let last = |f: &str| f.rsplit('/').next().unwrap_or_default().to_string();
    let copies: Vec<String> = copies.iter().map(|c| last(c)).collect();
    format!("{}:{}:{} {}", last(p["file"].as_str().unwrap_or_default()), p["line"], p["column"], copies.join(" "))
}

/// `PROG` of `statement:PROG//PARA#3`: what is before the section and the paragraph.
fn program_of(statement: &str) -> &str {
    let name = statement.split_once(':').map_or(statement, |(_, n)| n);
    name.rsplitn(3, '/').nth(2).unwrap_or(name)
}

fn graph(lines: &[Value]) -> Graph {
    let mut g = Graph::default();
    let mut into: HashMap<String, Vec<String>> = HashMap::new();
    let mut out: Vec<(String, String)> = Vec::new();
    let mut items: HashMap<String, String> = HashMap::new();
    for l in lines {
        let (id, p) = (text(&l["id"]), &l["properties"]);
        let (from, to) = (text(&l["start"]["id"]), text(&l["end"]["id"]));
        match l["labels"][0].as_str().or(l["label"].as_str()).unwrap_or_default() {
            "Statement" => {
                let mut copies = list(&p["copy"]);
                copies.reverse();
                let unknown = list(&p["unknown"]);
                if unknown.iter().any(|u| u == "alter") {
                    g.altered.insert(program_of(&id).to_string());
                }
                g.statements.insert(place(p, copies), Statement { id, verb: text(&p["verb"]), unknown });
            }
            "Program" => {
                let name = id.trim_start_matches("program:").to_string();
                if list(&p["unknown"]).iter().any(|u| u == "next-call") {
                    g.next_call.insert(name.clone());
                }
                if p["analysed"] == false {
                    g.not_analysed.insert(name);
                }
            }
            "DataItem" => {
                // `external` tells of other files, not of its place.
                if list(&p["unknown"]).iter().any(|u| u != "external") {
                    g.without_layout.insert(id.clone());
                }
                if p["special_register"] == true {
                    g.registers.insert(id.clone(), text(&p["name"]));
                }
                g.sections.insert(id, text(&p["section"]));
            }
            "Definitions" => {
                items.insert(id, text(&p["item"]));
            }
            "BasicBlock" => {
                let statements = list(&p["statements"]);
                g.block_of.extend(statements.iter().map(|s| (s.clone(), id.clone())));
                g.blocks.insert(id, statements);
            }
            "FLOWS_TO" => g.next.entry(from).or_default().push(to),
            "USES" => g.uses.entry(from).or_default().push((to, text(&p["access"]))),
            "DEFINES_INTO" => into.entry(to).or_default().push(from),
            "REACHES" => out.push((from, to)),
            _ => {}
        }
    }
    for (definitions, reader) in out {
        for writer in into.get(&definitions).into_iter().flatten() {
            g.pairs += 1;
            g.reaches.entry(reader.clone()).or_default().push((items[&definitions].clone(), writer.clone()));
        }
    }
    g
}

impl Graph {
    /// Whether the graph tells that what a call of the program of a statement leaves for the next one is not known: of the
    /// program itself, or of one that it is in.
    fn tells_next_call(&self, statement: &str) -> bool {
        let of = program_of(statement);
        self.next_call.iter().any(|p| of.strip_prefix(p.as_str()).is_some_and(|rest| rest.is_empty() || rest.starts_with('/')))
    }

    /// Whether the control flow of the graph has a way from one statement to another, through no statement which `ends`.
    fn has_path(&self, from: &str, to: &str, ends: impl Fn(&str) -> bool) -> bool {
        let Some(first) = self.block_of.get(from) else { return false };
        let start = self.blocks[first].iter().position(|s| s == from).unwrap() + 1;
        let (mut seen, mut todo) = (HashSet::new(), vec![(first, start)]);
        while let Some((block, start)) = todo.pop() {
            let mut is_ended = false;
            for statement in &self.blocks[block][start..] {
                if statement == to {
                    return true;
                }
                if ends(statement) {
                    is_ended = true;
                    break;
                }
            }
            if !is_ended {
                todo.extend(self.next.get(block).into_iter().flatten().filter(|n| seen.insert(*n)).map(|n| (n, 0)));
            }
        }
        false
    }
}

/// The bytes which a statement of the run used.
struct Bytes {
    program: usize,
    item: Option<String>,
    name: String,
    area: String,
    from: usize,
    to: usize,
}

fn bytes(v: &Value) -> Bytes {
    let number = |k: &str| v[k].as_u64().unwrap() as usize;
    Bytes { program: number("program"), item: v["item"].as_str().map(String::from), name: text(&v["name"]), area: text(&v["area"]), from: number("from"), to: number("to") }
}

/// The level 01 or 77 item of an id.
fn record(id: &str) -> &str {
    id.split('.').next().unwrap_or(id)
}

struct Compared<'a> {
    g: Graph,
    extents: HashMap<String, Extent>,
    /// Of each program.
    index_names: Vec<HashSet<String>>,
    /// Of each program, the words of its source.
    words: Vec<HashSet<String>>,
    run: &'a Value,
}

impl Compared<'_> {
    /// Whether an item of the graph has some of the bytes.
    fn covers(&self, item: &str, b: &Bytes) -> bool {
        if b.item.as_deref() == Some(item) {
            return true;
        }
        match (self.extents.get(item), &b.item) {
            (Some((program, area, from, to)), _) => *program == b.program && *area == b.area && *from < b.to && b.from < *to,
            // The run has the register by its name only.
            (None, None) => self.is_register(item, b),
            // The run tells no fixed place for it: a level 66 item, or one after an OCCURS DEPENDING ON.
            (None, Some(own)) => record(own) == record(item),
        }
    }

    fn is_register(&self, item: &str, b: &Bytes) -> bool {
        b.item.is_none() && self.g.registers.get(item) == Some(&b.name)
    }

    /// Whether a program describes an item of this name.
    fn has_item(&self, program: usize, name: &str) -> bool {
        self.extents.iter().any(|(id, (p, ..))| *p == program && id.rsplit(['/', '.']).next() == Some(name) && !self.g.registers.contains_key(id))
    }

    /// Why the graph has no item for a special register which a statement of `site` uses, if that is meant
    /// (docs/ai/graph-export/README.md, "Data flow"): it has one where the source names the register, by the text and not by what the
    /// analysis made of it, so that a register which it lost is found. A CALL has that of its own program, not that of the one it calls.
    fn without_register(&self, site: &str, b: &Bytes, is_below: bool) -> Option<&'static str> {
        let outermost = |id: &str| id.split('/').next().unwrap_or_default().to_string();
        let words = &self.words[b.program];
        let name = b.name.split('(').next().unwrap_or_default();
        // PROGRAM-STATUS of NetCOBOL is the same one (Language Reference V11.1, 2.3.12).
        let is_named = words.contains(name) || name == "RETURN-CODE" && words.contains("PROGRAM-STATUS");
        match () {
            _ if is_below && outermost(self.run["programs"][b.program]["id"].as_str().unwrap()) != outermost(site) => Some("register of the program called"),
            // What the source names is an item of its own then, as SQLCODE beside that of the SQLCA of GEN-SQLCA.
            _ if !b.area.starts_with("Address") && self.has_item(b.program, name) => Some("register which no program names"),
            _ if !is_named => Some("register which no program names"),
            _ => None,
        }
    }

    /// Whether the graph has a write of all the bytes by the statement.
    fn writes_all(&self, statement: &str, b: &Bytes) -> bool {
        let is_all = |item: &str| {
            b.item.as_deref() == Some(item)
                || self.is_register(item, b)
                || self.extents.get(item).is_some_and(|(program, area, from, to)| *program == b.program && *area == b.area && *from <= b.from && b.to <= *to)
        };
        self.g.uses.get(statement).into_iter().flatten().any(|(item, access)| matches!(access.as_str(), "write" | "update") && is_all(item))
    }

    /// The accesses which a statement of the graph has to an item with the bytes.
    fn accesses(&self, statement: &str, b: &Bytes) -> BTreeSet<&str> {
        self.g.uses.get(statement).into_iter().flatten().filter(|(item, _)| self.covers(item, b)).map(|(_, access)| access.as_str()).collect()
    }

    /// `is_count`: it was read only for the number of occurrences of a table. `below` and `global`: see [`Finding::kind`].
    fn kind(&self, b: &Bytes, is_count: bool, below: bool, global: bool) -> Option<String> {
        let item = b.item.clone().or_else(|| self.extents.keys().filter(|i| self.covers(i, b)).min().cloned());
        let kind = match item {
            _ if is_count => "count".to_string(),
            Some(item) => {
                let section = self.g.sections.get(&item).cloned().unwrap_or_default();
                return Some(if global { format!("global:{section}") } else if below { format!("below:{section}") } else { section });
            }
            None if b.name.starts_with("ADDRESS OF ") => "address".to_string(),
            None if self.index_names[b.program].contains(&b.name) => "index".to_string(),
            // The EIB is storage of its own; what has the name of a field elsewhere is a copy of it, for BY CONTENT.
            None if b.name.starts_with("EIB") && b.area == "Own" => return None,
            None if REGISTERS.iter().any(|r| b.name.starts_with(r)) => "register".to_string(),
            // What the run has for itself, as the copy of an argument BY CONTENT.
            None => return None,
        };
        Some(if below { format!("below:{kind}") } else { kind })
    }
}

/// Compares a file which `COBALTITE_FLOW_TRACE` or `COBALTITE_READS` of `cobaltite run` made.
pub fn compare(file: &Path) -> Outcome {
    let all = std::fs::read_to_string(file).map_err(|_| Unusable::Missing)?;
    let mut lines: Vec<Value> = all.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let run = lines.pop().ok_or(Unusable::Missing)?;
    assert_eq!(run["type"], "run", "{}: it does not end with the record of the run", file.display());
    if run["cut"] != false {
        return Err(Unusable::Cut);
    }
    let (mut extents, mut index_names, mut words) = (HashMap::new(), Vec::new(), Vec::new());
    for (i, p) in run["programs"].as_array().unwrap().iter().enumerate() {
        for item in p["items"].as_array().unwrap() {
            let at = |k: &str| item[k].as_u64().unwrap() as usize;
            extents.insert(text(&item["id"]), (i, text(&item["area"]), at("from"), at("to")));
        }
        index_names.push(list(&p["index_names"]).into_iter().collect());
        words.push(list(&p["words"]).into_iter().collect());
    }
    let c = Compared { g: graph(&lines), extents, index_names, words, run: &run };
    // What a method gives back is written while the one which called it goes on, and that has no name for it.
    let is_foreign = |site: &Value, b: &Bytes| {
        let of = |program: usize| run["programs"][program]["id"].as_str().unwrap();
        let site = run["sites"][site.as_u64().unwrap() as usize]["program"].as_str().unwrap();
        b.item.is_some() && !site.starts_with(of(b.program))
    };
    let mut counts = Counts { more: c.g.pairs, ..Default::default() };
    let mut found: BTreeSet<Finding> = BTreeSet::new();
    let sites: Vec<(Option<&Statement>, String)> =
        c.run["sites"].as_array().unwrap().iter().map(|s| (c.g.statements.get(&place(s, list(&s["copy"]))), format!("{}:{}", s["line"], s["column"]))).collect();
    let site = |v: &Value| v.as_u64().unwrap() as usize;
    // Each statement once for each reason.
    let mut skipped: BTreeSet<(&str, bool, usize)> = BTreeSet::new();
    for w in c.run["without_place"].as_array().unwrap() {
        skipped.insert(("no place", w["writes"] == true, site(&w["site"])));
    }
    let has = |s: &Statement, b: &Bytes, writes: bool, either: bool| {
        let all = c.accesses(&s.id, b);
        let is_there = either && !all.is_empty() || all.iter().any(|a| *a == "update" || *a == if writes { "write" } else { "read" });
        (is_there, all.into_iter().collect::<Vec<_>>().join("+"))
    };
    let is_told = |s: &Statement, b: &Bytes| {
        s.unknown.iter().any(|u| matches!(u.as_str(), "sql-text" | "mq-arguments" | "subscript"))
            || c.g.not_analysed.contains(program_of(&s.id))
            || b.item.as_ref().is_some_and(|i| c.g.without_layout.contains(i))
            || c.g.without_layout.iter().any(|i| c.is_register(i, b))
            || b.item.is_none() && b.name == "RETURN-CODE" && s.unknown.iter().any(|u| u == "return-code")
    };
    for u in c.run["uses"].as_array().unwrap() {
        let (s, at) = &sites[site(&u["site"])];
        let (b, writes) = (bytes(&u["of"]), u["writes"] == true);
        if is_foreign(&u["site"], &b) {
            skipped.insert(("of the caller", writes, site(&u["site"])));
            continue;
        }
        let Some(kind) = c.kind(&b, u["count"] == true, u["below"] == true, u["global"] == true) else {
            skipped.insert(("no item", writes, site(&u["site"])));
            continue;
        };
        if kind.ends_with("register") {
            let of = run["sites"][site(&u["site"])]["program"].as_str().unwrap();
            if let Some(why) = c.without_register(of, &b, u["below"] == true) {
                skipped.insert((why, writes, site(&u["site"])));
                continue;
            }
        }
        counts.uses += 1;
        let either = u["either"] == true;
        let edge = if either { "use" } else if writes { "write" } else { "read" };
        let example = format!("{} at {at}", b.name);
        let Some(s) = s else {
            match c.g.not_analysed.contains(run["sites"][site(&u["site"])]["program"].as_str().unwrap()) {
                true => counts.told += 1,
                false => {
                    found.insert(Finding { edge, has: "no-statement".into(), verb: "-".into(), writer: "-".into(), kind, example });
                }
            }
            continue;
        };
        let (is_there, instead) = has(s, &b, writes, either);
        if is_there {
            continue;
        }
        if is_told(s, &b) {
            counts.told += 1;
            continue;
        }
        let has = if instead.is_empty() { "-".into() } else { instead };
        found.insert(Finding { edge, has, verb: s.verb.clone(), writer: "-".into(), kind, example });
    }
    // Also if there are some, but none could be compared.
    if counts.uses == 0 {
        return Err(Unusable::Empty);
    }
    // Where each statement wrote, as far as it is known.
    let mut written: HashMap<usize, Vec<Bytes>> = HashMap::new();
    for u in c.run["uses"].as_array().unwrap().iter().filter(|u| u["writes"] == true) {
        written.entry(site(&u["site"])).or_default().push(bytes(&u["of"]));
    }
    let mut shown: HashSet<(String, String, String)> = HashSet::new();
    for r in c.run["reaches"].as_array().unwrap() {
        let of = |k: &str| &sites[site(&r[k])];
        // Without a statement its USES is a finding already.
        let ((Some(reader), at), (Some(writer), from)) = (of("reader"), of("writer")) else { continue };
        let b = bytes(&r["of"]);
        // What is no item is counted with the USES.
        let Some(kind) = c.kind(&b, false, false, false) else { continue };
        counts.reaches += 1;
        let edges: Vec<&(String, String)> = c.g.reaches.get(&reader.id).into_iter().flatten().filter(|(item, w)| *w == writer.id && c.covers(item, &b)).collect();
        if !edges.is_empty() {
            shown.extend(edges.iter().map(|(i, w)| (i.clone(), w.clone(), reader.id.clone())));
            continue;
        }
        // Without the USES there can be no REACHES: that is one defect, not two.
        if !has(reader, &b, false, false).0 || !has(writer, &b, true, false).0 {
            // A CALL for what the called program wrote by a name of its own (EXTERNAL): no USES was looked for.
            let is_same = |w: &Bytes| w.program == b.program && w.area == b.area && w.from < b.to && b.from < w.to;
            if !written.get(&site(&r["writer"])).is_some_and(|all| all.iter().any(is_same)) {
                skipped.insert(("no use for what reaches a read", true, site(&r["writer"])));
            }
            continue;
        }
        if is_told(reader, &b) || is_told(writer, &b) || c.g.altered.contains(program_of(&reader.id)) || r["later"] == true && c.g.tells_next_call(&reader.id) {
            counts.told += 1;
            continue;
        }
        let has = match () {
            _ if r["later"] == true => "later-call",
            _ if !c.g.has_path(&writer.id, &reader.id, |_| false) => "no-path",
            _ if !c.g.has_path(&writer.id, &reader.id, |s| c.writes_all(s, &b)) => "ended",
            _ => "-",
        }
        .to_string();
        found.insert(Finding { edge: "reaches", has, verb: reader.verb.clone(), writer: writer.verb.clone(), kind, example: format!("{} from {from} to {at}", b.name) });
    }
    counts.more -= shown.len();
    for (why, writes, site) in skipped {
        let verb = sites[site].0.map_or("-", |s| s.verb.as_str());
        *counts.skipped.entry(format!("{why}: {verb} {}", if writes { "writes" } else { "reads" })).or_default() += 1;
    }
    Ok((found.into_iter().collect(), counts))
}
