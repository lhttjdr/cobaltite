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

/// The fields of the CD areas.
const CD_FIELDS: &str = include_str!("cd_fields.tsv");

/// The rules of "What is right although the edge is missing" in design/flow-trace.md, as [`Counts::right`] has them.
#[allow(dead_code)] // nist.rs only prints what it needed.
pub const RULES: [&str; 9] = ["index-name", "inside", "external", "report", "control", "xctl", "inside, pairs", "later-call", "fields"];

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

/// The rules of [`RULES`] which no program of a whole run needed: such a one is to go.
#[allow(dead_code)] // Only flow_trace.rs has a program for each.
pub fn unneeded(all: &Counts) -> Vec<String> {
    RULES.iter().filter(|r| !all.right.contains_key(**r)).map(|r| format!("no program needs the rule {r} of design/flow-trace.md")).collect()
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
    /// What is right although the edge is missing, by the rule which says so ([`RULES`]).
    pub right: BTreeMap<&'static str, usize>,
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
        for (rule, n) in &other.right {
            *self.right.entry(rule).or_default() += n;
        }
        for (what, n) in &other.skipped {
            *self.skipped.entry(what.clone()).or_default() += n;
        }
    }
}

struct Statement {
    id: String,
    verb: String,
    /// In upper case.
    words: Vec<String>,
    unknown: Vec<String>,
}

/// Where an item is: the program, its area, and the bytes of all its occurrences.
type Extent = (usize, String, usize, usize);

#[derive(Default)]
struct Graph {
    /// By program, file, line, column and COPY: two sources in different folders can have one name.
    statements: HashMap<String, Statement>,
    names: HashMap<String, String>,
    /// The index-names, by their ids: the program and the name.
    indexes: HashMap<String, (String, String)>,
    /// The items with `external` in `unknown`.
    external: HashSet<String>,
    /// The HANDLE ABEND RESET with `abend-program`.
    resets: Vec<String>,
    /// The GENERATE and TERMINATE with `use-reporting`: the program, and what each names, with the report after OF or IN.
    before_reporting: Vec<(String, Vec<(String, Option<String>)>)>,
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

/// The names in the words of a statement, each with the one after OF or IN: `D1 OF R2`.
fn names_of(words: &[String]) -> Vec<(String, Option<String>)> {
    let words: Vec<&str> = words.iter().map(|w| w.trim_end_matches(['.', ','])).collect();
    let is_of = |w: &str| w == "OF" || w == "IN";
    let mut out: Vec<(String, Option<String>)> = Vec::new();
    for (i, w) in words.iter().enumerate().filter(|(_, w)| !is_of(w)) {
        match (i.checked_sub(1).is_some_and(|before| is_of(words[before])), out.last_mut()) {
            (true, Some(last)) => last.1 = Some(w.to_string()),
            _ => out.push((w.to_string(), None)),
        }
    }
    out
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
                let words: Vec<String> = text(&p["text"]).split_whitespace().map(str::to_uppercase).collect();
                if unknown.iter().any(|u| u == "abend-program") && words.get(2..5).is_some_and(|w| w == ["HANDLE", "ABEND", "RESET"]) {
                    g.resets.push(id.clone());
                }
                if unknown.iter().any(|u| u == "use-reporting") {
                    g.before_reporting.push((program_of(&id).to_string(), names_of(&words[1..])));
                }
                let at = format!("{} {}", program_of(&id), place(p, copies));
                g.statements.insert(at, Statement { id, verb: text(&p["verb"]), words, unknown });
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
                if list(&p["unknown"]).iter().any(|u| u == "external") {
                    g.external.insert(id.clone());
                }
                if p["usage"] == "index-name" {
                    let of = id.trim_start_matches("data:").rsplit_once('/').map_or("", |(program, _)| program).to_string();
                    g.indexes.insert(id.clone(), (of, text(&p["name"])));
                }
                g.names.insert(id.clone(), text(&p["name"]));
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

/// A statement below a CALL, on the way to the one which used the bytes.
struct Step {
    by: usize,
    program: usize,
    item: Option<String>,
    name: String,
    area: String,
}

/// Those of `path`. One which does not name the bytes has no name.
fn steps(path: &Value) -> Vec<Step> {
    let number = |v: &Value| v.as_u64().map_or(usize::MAX, |n| n as usize);
    path.as_array().into_iter().flatten().map(|b| Step { by: number(&b["by"]), program: number(&b["program"]), item: b["item"].as_str().map(String::from), name: text(&b["name"]), area: text(&b["area"]) }).collect()
}

/// One of the fields of a CD, by `cd_fields.tsv`.
type Field = (&'static str, Bytes);

/// Why a use which the graph does not have at a statement is right.
enum Excuse<'a> {
    /// The other statement has it.
    By(&'static str, &'a Statement),
    /// Nothing is there to look up.
    Always(&'static str),
}

/// What the graph has of a use.
struct Has {
    is_there: bool,
    /// The accesses which are there; for a CD each field which lacks its own.
    instead: Vec<(Option<&'static str>, String)>,
    /// The fields of a CD were asked for in place of its area: how many.
    fields: Option<usize>,
}

/// A use which the run shows.
struct Shown<'a> {
    site: usize,
    by: usize,
    of: &'a Bytes,
    writes: bool,
    /// The statement below the CALL which counts for the item: see [`Compared::counts`].
    named_by: Option<usize>,
    /// Such a one names it by its own EXTERNAL description.
    is_external_below: bool,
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
    /// By the statement, what a CALL and the like passes.
    passes: HashMap<usize, Vec<Bytes>>,
}

impl Compared<'_> {
    /// Whether an item of the graph has some of the bytes.
    fn covers(&self, item: &str, b: &Bytes) -> bool {
        if b.item.as_deref() == Some(item) {
            return true;
        }
        match (self.extents.get(item), &b.item) {
            (Some((program, area, from, to)), _) => *program == b.program && *area == b.area && *from < b.to && b.from < *to,
            // The run has the register and the index-name by their names only.
            (None, None) => self.is_register(item, b) || self.is_index(item, b),
            // The run tells no fixed place for it: a level 66 item, or one after an OCCURS DEPENDING ON.
            (None, Some(own)) => record(own) == record(item),
        }
    }

    fn is_register(&self, item: &str, b: &Bytes) -> bool {
        b.item.is_none() && self.g.registers.get(item) == Some(&b.name)
    }

    /// Rule `index-name`: the graph has an item for an index-name.
    fn is_index(&self, item: &str, b: &Bytes) -> bool {
        let is_it = |(program, name): &(String, String)| *name == b.name && self.run["programs"][b.program]["id"] == program.as_str();
        self.g.indexes.get(item).is_some_and(is_it)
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
                || self.is_index(item, b)
                || self.extents.get(item).is_some_and(|(program, area, from, to)| *program == b.program && *area == b.area && *from <= b.from && b.to <= *to)
        };
        self.g.uses.get(statement).into_iter().flatten().any(|(item, access)| matches!(access.as_str(), "write" | "update") && is_all(item))
    }

    /// The accesses which a statement of the graph has to an item with the bytes.
    fn accesses(&self, statement: &str, b: &Bytes) -> BTreeSet<&str> {
        self.g.uses.get(statement).into_iter().flatten().filter(|(item, _)| self.covers(item, b)).map(|(_, access)| access.as_str()).collect()
    }

    /// For a statement which uses the area of a CD: the fields which it reads and those which it sets, as far as the bytes have them and
    /// they have a name, or a record after the CD describes the area again. The error key and the name of each destination.
    fn fields_of_cd(&self, s: &Statement, b: &Bytes) -> Option<[Vec<Field>; 2]> {
        // Not a record behind the CD, which can be as long: `SEND O FROM BREC` uses that as any item.
        let id = b.item.as_deref().filter(|id| list(&self.run["programs"][b.program]["cds"]).iter().any(|cd| cd == id))?;
        let (program, area, from, to) = self.extents.get(id)?;
        let kind = match to - from {
            87 => "input",
            33 => "i-o",
            size if size > 10 && (size - 10) % 13 == 0 => "output",
            _ => return None,
        };
        let has = |word: &str| s.words.iter().any(|w| w == word);
        let lines = || CD_FIELDS.lines().filter(|l| !l.starts_with('#')).map(|l| l.split('\t').collect::<Vec<&'static str>>());
        let terminal = if has("TERMINAL") { "yes" } else { "no" };
        let row = lines().find(|l| l[0] == "statement" && l[1] == kind && l[2] == s.verb && (l[3] == "-" || l[3] == terminal))?;
        let others = || self.extents.iter().filter(|(i, (p, a, f, t))| *i != id && p == program && a == area && f < to && from < t);
        let is_described = others().any(|(i, _)| record(i) != record(id));
        let field = |name: &'static str| -> Vec<Field> {
            let l = lines().find(|l| l[0] == "bytes" && l[1] == kind && l[2] == name).unwrap_or_else(|| panic!("tests/flow/cd_fields.tsv: no bytes of {name}"));
            let start = from + l[3].parse::<usize>().unwrap();
            let end_of_field = l[4].parse::<usize>().unwrap();
            let end = start + end_of_field;
            let is_named = || others().any(|(i, (_, _, f, t))| *f == start && *t >= end && self.g.names.get(i).is_some_and(|n| n != "FILLER"));
            if !is_described && !is_named() {
                return Vec::new();
            }
            // Those of a table go up to the end of the area.
            let ends = if matches!(name, "ERROR" | "DESTINATION") { *to } else { end };
            let at = (start..ends).step_by(13).map(|start| (start, start + end_of_field)).filter(|&(start, end)| start < b.to && b.from < end);
            at.map(|(from, to)| (name, Bytes { program: *program, item: None, name: name.into(), area: area.clone(), from, to })).collect()
        };
        let of = |list: &'static str| list.split(' ').flat_map(field).collect();
        Some([of(row[4]), of(row[5])])
    }

    /// What the graph has of a use by a statement. `either`: in whatever way.
    fn has(&self, s: &Statement, b: &Bytes, writes: bool, either: bool) -> Has {
        let look = |b: &Bytes| {
            let all = self.accesses(&s.id, b);
            let is_there = either && !all.is_empty() || all.iter().any(|a| *a == "update" || *a == if writes { "write" } else { "read" });
            (is_there, all.into_iter().collect::<Vec<_>>().join("+"))
        };
        match self.fields_of_cd(s, b).filter(|_| !either) {
            Some(fields) => {
                let lost = fields[usize::from(writes)].iter().map(|(name, b)| (*name, look(b))).filter(|(_, (is_there, _))| !is_there);
                let instead: Vec<_> = lost.map(|(name, (_, has))| (Some(name), has)).collect();
                Has { is_there: instead.is_empty(), instead, fields: Some(fields[usize::from(writes)].len()) }
            }
            None => {
                let (is_there, has) = look(b);
                Has { is_there, instead: vec![(None, has)], fields: None }
            }
        }
    }

    /// Whether what a statement below names is the item itself, not a parameter or another item which has its bytes. The id of an item has its
    /// program. An index-name and the record area of a file, which the run names by the file, have no item: they are the same by their
    /// names. A special register is neither.
    fn is_same_item(&self, b: &Bytes, item: Option<&str>, name: &str) -> bool {
        let is_register = || !self.index_names[b.program].contains(name) && REGISTERS.iter().any(|r| name.starts_with(r));
        b.item.as_deref() == item && (item.is_some() || b.name == name && !is_register())
    }

    /// Whether the statement passes some of the bytes itself, by reference or as its item of RETURNING.
    fn is_passed(&self, site: usize, b: &Bytes) -> bool {
        self.passes.get(&site).into_iter().flatten().any(|p| p.program == b.program && p.area == b.area && p.from < b.to && b.from < p.to)
    }

    /// The statement of a way below a CALL which has the `USES` of the item: of those which name the item itself, by the name of each, the
    /// innermost which passes it on, or which is the last and so uses it. Another one names it only to find something, as a subscript.
    fn counts<'p>(&self, b: &Bytes, way: impl DoubleEndedIterator<Item = (usize, bool)> + ExactSizeIterator + 'p) -> Option<usize> {
        way.rev().enumerate().find(|&(i, (by, is_named))| is_named && (i == 0 || self.is_passed(by, b))).map(|(_, (by, _))| by)
    }

    /// The rules `inside`, `external`, `report`, `control` and `xctl`, for a use which the statement of the graph lacks.
    fn excuse<'s>(&self, sites: &[(Option<&'s Statement>, String)], u: &Shown) -> Option<Excuse<'s>> {
        let (s, b) = (sites[u.site].0, u.of);
        let has_it = |site: usize| sites[site].0.filter(|s| self.has(s, b, u.writes, false).is_there);
        if !self.is_passed(u.site, b) {
            if let Some(below) = u.named_by.and_then(has_it) {
                return Some(Excuse::By("inside", below));
            }
            if u.is_external_below && b.item.as_ref().is_some_and(|i| self.g.external.contains(i)) {
                return Some(Excuse::Always("external"));
            }
        }
        // A statement is by itself, and that one lacks the use.
        if let Some(by) = has_it(u.by) {
            return Some(Excuse::By("report", by));
        }
        if self.is_control(sites, u) {
            return Some(Excuse::Always("control"));
        }
        let is_xctl = |s: &Statement| s.words.get(..3).is_some_and(|w| w == ["EXEC", "CICS", "XCTL"]) && self.has(s, b, false, false).is_there;
        let is_working = || b.item.as_ref().and_then(|i| self.g.sections.get(i)).is_some_and(|x| x == "working-storage");
        // It has the read, so what it lacks is a write.
        (s.is_some_and(is_xctl) && is_working()).then_some(Excuse::Always("xctl"))
    }

    /// The run puts the prior value of a control there for a footing, and takes the value back, at the first group entry of the report. At
    /// TERMINATE the footings get what the last GENERATE has saved.
    fn is_control(&self, sites: &[(Option<&Statement>, String)], u: &Shown) -> bool {
        let site = &self.run["sites"][u.site];
        let Some(item) = &u.of.item else { return false };
        // A site has its program.
        let reports = self.run["programs"].as_array().unwrap().iter().flat_map(|p| p["reports"].as_array().into_iter().flatten());
        reports.filter(|r| list(&r["controls"]).contains(item)).any(|r| {
            let is_first = r["first"] == *site;
            let is_footing = r["footings"].as_array().unwrap().contains(site);
            let ends = sites[u.by].0.is_some_and(|s| s.verb == "TERMINATE");
            u.writes && is_first || !u.writes && ends && (is_first || is_footing)
        })
    }

    /// Rule `later-call`: the program which called has a pair of the same two statements, through its CALLs.
    fn is_pair_of_caller(&self, r: &Value) -> bool {
        let of = |r: &Value, side: &str| -> Vec<usize> {
            let own = r[format!("by_{side}").as_str()].as_u64();
            let path = r[format!("{side}_path").as_str()].as_array().into_iter().flatten();
            own.into_iter().chain(path.filter_map(|b| b.as_u64().or_else(|| b["by"].as_u64()))).map(|n| n as usize).collect()
        };
        let (writer, reader) = (of(r, "writer"), of(r, "reader"));
        self.run["reaches"].as_array().unwrap().iter().any(|x| of(x, "writer").get(1..) == Some(&writer[..]) && of(x, "reader").get(1..) == Some(&reader[..]))
    }

    /// Whether `use-global` tells that a pair has no edge: a side goes from a statement with that word to one of a program around its own, so
    /// that this is in the USE GLOBAL procedure which it performs. For a later call that can be the statement which entered the activation; the
    /// record has it only for such a pair.
    fn is_through_use_global(&self, sites: &[(Option<&Statement>, String)], r: &Value) -> bool {
        let program = |site: usize| self.run["sites"][site]["program"].as_str().unwrap();
        let performs = |from: usize, to: usize| {
            let is_told = sites[from].0.is_some_and(|s| s.unknown.iter().any(|u| u == "use-global"));
            is_told && program(from).strip_prefix(program(to)).is_some_and(|rest| rest.starts_with('/'))
        };
        ["writer", "reader"].iter().any(|side| {
            let entered = r[format!("entered_{side}").as_str()].as_u64();
            let path = r[format!("{side}_path").as_str()].as_array().into_iter().flatten().filter_map(|b| b.as_u64().or_else(|| b["by"].as_u64()));
            let way: Vec<usize> = entered.into_iter().chain(r[*side].as_u64()).chain(path).map(|n| n as usize).collect();
            way.windows(2).any(|w| performs(w[0], w[1]))
        })
    }

    /// Whether `use-reporting` tells it: a side is in a USE BEFORE REPORTING section, which a statement for that report performs.
    fn is_before_reporting(&self, r: &Value) -> bool {
        let sides = [&r["writer"], &r["reader"]].map(|n| &self.run["sites"][n.as_u64().unwrap() as usize]);
        let is_performed = |x: &Value| x["procedures"].as_array().unwrap().iter().any(|p| sides.contains(&p));
        // The report itself, by its name, or that of a group of it.
        let is_named = |x: &Value, (name, of): &(String, Option<String>)| list(&x["names"]).contains(name) && of.as_ref().is_none_or(|of| x["names"][0] == of.as_str());
        // A report is of the program itself: `run` takes no GLOBAL one.
        self.g.before_reporting.iter().any(|(program, names)| {
            let own = self.run["programs"].as_array().unwrap().iter().filter(|p| p["id"] == program.as_str());
            let mut reports = own.flat_map(|p| p["reports"].as_array().into_iter().flatten()).filter(|x| is_performed(x));
            reports.any(|x| names.iter().any(|name| is_named(x, name)))
        })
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
    let mut passes: HashMap<usize, Vec<Bytes>> = HashMap::new();
    for p in run["passes"].as_array().into_iter().flatten() {
        passes.entry(p["site"].as_u64().unwrap() as usize).or_default().push(bytes(&p["of"]));
    }
    let c = Compared { g: graph(&lines), extents, index_names, words, run: &run, passes };
    // What a method gives back is written while the one which called it goes on, and that has no name for it.
    let is_foreign = |site: &Value, b: &Bytes| {
        let of = |program: usize| run["programs"][program]["id"].as_str().unwrap();
        let site = run["sites"][site.as_u64().unwrap() as usize]["program"].as_str().unwrap();
        b.item.is_some() && !site.starts_with(of(b.program))
    };
    let mut counts = Counts { more: c.g.pairs, ..Default::default() };
    let mut found: BTreeSet<Finding> = BTreeSet::new();
    let sites: Vec<(Option<&Statement>, String)> =
        c.run["sites"].as_array().unwrap().iter().map(|s| (c.g.statements.get(&format!("{} {}", s["program"].as_str().unwrap(), place(s, list(&s["copy"])))), format!("{}:{}", s["line"], s["column"]))).collect();
    let site = |v: &Value| v.as_u64().unwrap() as usize;
    // Of a record without it, as that of the lowered program, the statement itself.
    let number = |v: &Value, own: usize| v.as_u64().map_or(own, |n| n as usize);
    // Each statement once for each reason.
    let mut skipped: BTreeSet<(&str, bool, usize)> = BTreeSet::new();
    for w in c.run["without_place"].as_array().unwrap() {
        skipped.insert(("no place", w["writes"] == true, site(&w["site"])));
    }
    let is_told = |s: &Statement, b: &Bytes| {
        s.unknown.iter().any(|u| matches!(u.as_str(), "sql-text" | "mq-arguments" | "subscript"))
            || c.g.not_analysed.contains(program_of(&s.id))
            || b.item.as_ref().is_some_and(|i| c.g.without_layout.contains(i))
            || c.g.without_layout.iter().any(|i| c.is_register(i, b))
            || b.item.is_none() && b.name == "RETURN-CODE" && s.unknown.iter().any(|u| u == "return-code")
            // What lies at the addresses of an SQLDA.
            || b.item.is_none() && b.name.starts_with("SQLVAR(") && s.unknown.iter().any(|u| u == "address")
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
        let path = steps(&u["path"]);
        let named_by = |path: &[Step], b: &Bytes| c.counts(b, path.iter().map(|p| (p.by, c.is_same_item(b, p.item.as_deref(), &p.name))));
        let shown = Shown { site: site(&u["site"]), by: number(&u["by"], site(&u["site"])), of: &b, writes, named_by: named_by(&path, &b), is_external_below: path.iter().any(|p| p.program != b.program && p.area.starts_with("External")) };
        let excuse = || c.excuse(&sites, &shown).map(|e| match e {
            Excuse::By(rule, _) | Excuse::Always(rule) => rule,
        });
        let Some(s) = s else {
            if c.g.not_analysed.contains(run["sites"][site(&u["site"])]["program"].as_str().unwrap()) {
                counts.told += 1;
            } else if let Some(rule) = excuse() {
                *counts.right.entry(rule).or_default() += 1;
            } else {
                found.insert(Finding { edge, has: "no-statement".into(), verb: "-".into(), writer: "-".into(), kind, example });
            }
            continue;
        };
        let has = c.has(s, &b, writes, either);
        if has.is_there {
            let rule = if has.fields.is_some() { Some("fields") } else { kind.ends_with("index").then_some("index-name") };
            rule.into_iter().for_each(|rule| *counts.right.entry(rule).or_default() += 1);
            continue;
        }
        if is_told(s, &b) {
            counts.told += 1;
            continue;
        }
        if let Some(rule) = excuse() {
            *counts.right.entry(rule).or_default() += 1;
            continue;
        }
        for (field, instead) in has.instead {
            let has = if instead.is_empty() { "-".into() } else { instead };
            let example = field.map_or_else(|| example.clone(), |f| format!("{f} of {example}"));
            found.insert(Finding { edge, has, verb: s.verb.clone(), writer: "-".into(), kind: kind.clone(), example });
        }
    }
    // Also if there are some, but none could be compared.
    if counts.uses == 0 {
        return Err(Unusable::Empty);
    }
    // Where each statement wrote, as far as it is known.
    let mut written: HashMap<usize, Vec<Bytes>> = HashMap::new();
    let mut written_by: HashMap<usize, Vec<Bytes>> = HashMap::new();
    for u in c.run["uses"].as_array().unwrap().iter().filter(|u| u["writes"] == true) {
        written.entry(site(&u["site"])).or_default().push(bytes(&u["of"]));
        written_by.entry(number(&u["by"], site(&u["site"]))).or_default().push(bytes(&u["of"]));
    }
    let mut shown: HashSet<(String, String, String)> = HashSet::new();
    for r in c.run["reaches"].as_array().unwrap() {
        let (reader_site, writer_site) = (site(&r["reader"]), site(&r["writer"]));
        let b = bytes(&r["of"]);
        // What is no item is counted with the USES.
        let Some(kind) = c.kind(&b, false, false, false) else { continue };
        // The statement of the graph which the pair is to have there: its own, or where a rule looked for its USES.
        let side = |at: usize, by: &Value, writes: bool, named_by: Option<usize>| -> Option<(&Statement, Option<&'static str>)> {
            if let Some(s) = sites[at].0.filter(|s| c.has(s, &b, writes, false).is_there) {
                return Some((s, None));
            }
            match c.excuse(&sites, &Shown { site: at, by: number(by, at), of: &b, writes, named_by, is_external_below: false })? {
                Excuse::By(rule, s) => Some((s, Some(rule))),
                Excuse::Always(_) => None,
            }
        };
        // The run has the whole area of a CD. Where the bytes of a pair have no field which the statement uses, as the text length for
        // ENABLE, it uses none of them, so there is no edge.
        let has_no_field = |at: usize, writes: bool| sites[at].0.is_some_and(|s| c.has(s, &b, writes, false).fields == Some(0));
        if has_no_field(reader_site, false) || has_no_field(writer_site, true) {
            *counts.right.entry("fields").or_default() += 1;
            continue;
        }
        let read_below = c.counts(&b, steps(&r["reader_path"]).iter().map(|p| (p.by, c.is_same_item(&b, p.item.as_deref(), &p.name))));
        let is_it = |w: &Bytes| c.is_same_item(&b, w.item.as_deref(), &w.name);
        let path: Vec<usize> = r["writer_path"].as_array().into_iter().flatten().filter_map(|n| n.as_u64()).map(|n| n as usize).collect();
        let written_below = c.counts(&b, path.into_iter().map(|by| (by, written_by.get(&by).is_some_and(|all| all.iter().any(is_it)))));
        let (reads, writes) = (side(reader_site, &r["by_reader"], false, read_below), side(writer_site, &r["by_writer"], true, written_below));
        let (at, from) = (&sites[reader_site].1, &sites[writer_site].1);
        if sites[reader_site].0.is_none() && reads.is_none() || sites[writer_site].0.is_none() && writes.is_none() {
            // Without a statement its USES is a finding already, or right.
            continue;
        }
        counts.reaches += 1;
        // Without the USES there can be no REACHES: that is one defect, not two.
        let (Some((reader, read_rule)), Some((writer, write_rule))) = (reads, writes) else {
            // A CALL for what the called program wrote by a name of its own (EXTERNAL): no USES was looked for.
            let is_same = |w: &Bytes| w.program == b.program && w.area == b.area && w.from < b.to && b.from < w.to;
            if !written.get(&writer_site).is_some_and(|all| all.iter().any(is_same)) {
                skipped.insert(("no use for what reaches a read", true, writer_site));
            }
            continue;
        };
        let mut right = |rule: &'static str| *counts.right.entry(rule).or_default() += 1;
        let edges: Vec<&(String, String)> = c.g.reaches.get(&reader.id).into_iter().flatten().filter(|(item, w)| *w == writer.id && c.covers(item, &b)).collect();
        if !edges.is_empty() {
            shown.extend(edges.iter().map(|(i, w)| (i.clone(), w.clone(), reader.id.clone())));
            match (read_rule, write_rule) {
                (Some("inside"), _) | (_, Some("inside")) => right("inside, pairs"),
                (Some(rule), _) | (_, Some(rule)) => right(rule),
                (None, None) if kind == "index" => right("index-name"),
                (None, None) => {}
            }
            continue;
        }
        if is_told(reader, &b) || is_told(writer, &b) || c.g.altered.contains(program_of(&reader.id)) || r["later"] == true && c.g.tells_next_call(&reader.id) {
            counts.told += 1;
            continue;
        }
        // What the control flow of the graph has between them.
        let way = match () {
            _ if !c.g.has_path(&writer.id, &reader.id, |_| false) => "no-path",
            _ if !c.g.has_path(&writer.id, &reader.id, |s| c.writes_all(s, &b)) => "ended",
            _ => "-",
        };
        if way != "-" && c.is_through_use_global(&sites, r) || way == "no-path" && c.is_before_reporting(r) {
            counts.told += 1;
            continue;
        }
        let is_linkage = b.item.as_ref().and_then(|i| c.g.sections.get(i)).is_some_and(|x| x == "linkage");
        if r["later"] == true && b.area.starts_with("Parameter") && c.is_pair_of_caller(r) {
            right("later-call");
            continue;
        }
        if let (Some([_, sets]), Some([uses, _])) = (c.fields_of_cd(writer, &b), c.fields_of_cd(reader, &b)) {
            if !sets.iter().any(|(name, _)| uses.iter().any(|(other, _)| name == other)) {
                right("fields");
                continue;
            }
        }
        let has = if r["later"] == true { "later-call" } else { way }.to_string();
        // The exit program is entered again after its HANDLE ABEND RESET, with the COMMAREA as it left it.
        let is_reset = |reset: &&String| {
            // A way is always within a program.
            c.g.has_path(&writer.id, reset, |_| false) || c.g.has_path(reset, &writer.id, |_| false)
        };
        if has == "no-path" && is_linkage && c.g.resets.iter().any(|r| is_reset(&r)) {
            counts.told += 1;
            continue;
        }
        let verb = |site: usize, s: &Statement| sites[site].0.unwrap_or(s).verb.clone();
        let example = format!("{} from {from} to {at}", b.name);
        found.insert(Finding { edge: "reaches", has, verb: verb(reader_site, reader), writer: verb(writer_site, writer), kind, example });
    }
    counts.more -= shown.len();
    for (why, writes, site) in skipped {
        let verb = sites[site].0.map_or("-", |s| s.verb.as_str());
        *counts.skipped.entry(format!("{why}: {verb} {}", if writes { "writes" } else { "reads" })).or_default() += 1;
    }
    Ok((found.into_iter().collect(), counts))
}
