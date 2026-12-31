//! What a run read and wrote, next to the graph of its programs, for the tests which compare the two
//! (design/flow-trace.md): `cobaltite run` writes it to the file which `COBALTITE_FLOW_TRACE` names.
//!
//! The lines of the graph come first, as `analyze` has them for each source, and then one object with the record.

use std::collections::{BTreeSet, HashMap};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

use cobaltite_interp::{Below, Flow, Named};
use cobaltite_ir::{undefined, unknown, Address, Area, CicsValue, Condition, Cut, Datum, End, Expression, Invoked, Operand, Operation, Passing, Place, Position, Program};
use cobaltite_runtime::dli::Value as DliValue;
use cobaltite_semantics::{Access, Model};
use serde_json::{json, Value};

use crate::run::Lowered;

pub fn file() -> Option<PathBuf> {
    std::env::var_os("COBALTITE_FLOW_TRACE").filter(|f| !f.is_empty()).map(PathBuf::from)
}

/// The file for what the statements of the programs use as they are lowered (design/reads.md): with it `cobaltite run` writes that
/// and executes nothing.
pub fn reads_file() -> Option<PathBuf> {
    std::env::var_os("COBALTITE_READS").filter(|f| !f.is_empty()).map(PathBuf::from)
}

pub fn write(file: &Path, all: &Lowered, flow: &Flow) -> io::Result<()> {
    let mut out = BufWriter::new(std::fs::File::create(file)?);
    let models = models_of_graphs(all);
    let names = graphs(&models, &mut out)?;
    let ids = &names.ids;
    let sites: Vec<Value> = flow.sites.iter().map(|(program, p)| site(all, *program, p)).collect();
    let reports = reports(all, &models, ids);
    let path = |steps: &[Below]| -> Vec<Value> {
        let of = |b: &Below| match &b.of {
            Some(i) => json!({ "by": b.by, "program": i.program, "item": i.item.map(|n| &ids[i.program][n]), "name": i.name, "area": area_name(&all.programs, i.program, i.area) }),
            None => json!({ "by": b.by }),
        };
        steps.iter().map(of).collect()
    };
    let uses: Vec<Value> = flow
        .uses
        .iter()
        .map(|u| json!({ "site": u.site, "of": named(&u.named, ids, &all.programs), "writes": u.writes, "count": u.is_count, "below": u.is_below, "global": u.is_global, "by": u.by, "path": path(&u.path) }))
        .collect();
    let of_pair = |r: &cobaltite_interp::Reached| {
        json!({ "writer": r.writer, "reader": r.reader, "of": named(&r.named, ids, &all.programs), "later": r.is_later_call, "entered_writer": r.entered_writer, "entered_reader": r.entered_reader,
                "by_writer": r.by_writer, "by_reader": r.by_reader, "writer_path": r.writer_path, "reader_path": path(&r.reader_path) })
    };
    let reaches: Vec<Value> = flow.reaches.iter().map(of_pair).collect();
    let passes = passes(all, &sites, ids);
    let without_place: Vec<Value> = flow.without_place.iter().map(|(site, writes)| json!({ "site": site, "writes": writes })).collect();
    let unlisted: Vec<Value> = flow.unlisted.iter().map(|u| json!({ "site": u.site, "of": u.of, "check": u.check, "role": u.role, "name": u.name })).collect();
    writeln!(out, "{}", json!({ "type": "run", "programs": programs(all, &names, &reports), "sites": sites, "uses": uses, "reaches": reaches, "passes": passes, "without_place": without_place, "unlisted": unlisted, "cut": flow.is_cut }))?;
    out.flush()
}

/// What each CALL, INVOKE, LINK and XCTL which was executed passes by reference, and its item of RETURNING or GIVING. A copy, for BY
/// CONTENT and BY VALUE, is no item.
fn passes(all: &Lowered, sites: &[Value], ids: &[Vec<String>]) -> Vec<Value> {
    let at: HashMap<String, usize> = sites.iter().enumerate().map(|(i, s)| (s.to_string(), i)).collect();
    let mut out = Vec::new();
    for (i, p) in all.programs.iter().enumerate() {
        for b in &p.blocks {
            let Some(called) = undefined::called(&b.end) else { continue };
            let Some(&site) = at.get(&site(all, i, &cobaltite_interp::statement_of(p, &b.end_position)).to_string()) else { continue };
            // A copy which was made for the call has no item.
            let places = called.arguments.iter().filter(|(_, is_reference)| *is_reference).map(|(place, _)| *place).chain(called.returning).filter(|p| p.item.is_some());
            out.extend(places.map(|place| json!({ "site": site, "of": named(&cobaltite_interp::named(&all.programs, i, place), ids, &all.programs) })));
        }
    }
    out
}

type Node = std::rc::Rc<cobaltite_core::trees::Tree>;

/// For each report of the programs of the run: where that program is, its facts, where each program of its model is, and the place of a node.
fn each_report(models: &[(PathBuf, Model)], mut each: impl FnMut(usize, cobaltite_semantics::ReportFacts, &dyn Fn(usize) -> Option<usize>, &dyn Fn(&Node) -> Position)) {
    let mut before = 0;
    for (_, model) in models {
        let order = cobaltite_ir::activations::lowered_order(model);
        let index = |id: usize| order.iter().position(|&i| i == id).map(|at| before + at);
        let reports = cobaltite_semantics::report_facts(model);
        if let (Some(first), false) = (model.programs.first(), reports.is_empty()) {
            let copies = cobaltite_ir::copies(&first.node.root());
            for r in reports {
                let Some(program) = index(r.program) else { continue };
                each(program, r, &index, &|node| cobaltite_ir::source_place(node, &copies));
            }
        }
        before += order.len();
    }
}

/// What the recorder has to know of the reports of each program: a line is printed at its LINE clause, which is in the entry.
pub fn report_places(all: &Lowered) -> Vec<cobaltite_interp::ReportPlaces> {
    let mut out = vec![cobaltite_interp::ReportPlaces::default(); all.programs.len()];
    each_report(&all.models, |program, r, index, place| {
        let mut nodes = r.entries;
        nodes.push(r.entry);
        while let Some(node) = nodes.pop() {
            out[program].entries.push(place(&node));
            nodes.extend(node.children().into_iter().filter(|c| c.is_node()));
        }
        for (owner, statement) in &r.procedures {
            if let Some(owner) = index(*owner) {
                out[owner].procedures.push(place(statement));
            }
        }
    });
    out
}

/// Of each program of the run its reports.
fn reports(all: &Lowered, models: &[(PathBuf, Model)], ids: &[Vec<String>]) -> Vec<Vec<Value>> {
    let mut out = vec![Vec::new(); all.programs.len()];
    each_report(models, |program, r, index, place| {
        let at = |node: &Node| site(all, program, &place(node));
        let controls: Vec<&String> = r.controls.iter().filter_map(|&(owner, item)| index(owner).map(|owner| &ids[owner][item])).collect();
        let footings: Vec<Value> = r.footings.iter().map(at).collect();
        let procedures: Vec<Value> = r.procedures.iter().filter_map(|(owner, s)| Some(site(all, index(*owner)?, &place(s)))).collect();
        out[program].push(json!({ "controls": controls, "first": r.entries.first().map(at), "footings": footings, "names": r.names, "procedures": procedures }));
    });
    out
}

/// The same lines without a run: what each operation and each end of a block of the lowered programs uses, whether it is
/// executed or not, and under `any` where the graph has no table for a statement.
pub fn write_reads(file: &Path, all: &Lowered) -> io::Result<()> {
    let mut out = BufWriter::new(std::fs::File::create(file)?);
    let models = models_of_graphs(all);
    let names = graphs(&models, &mut out)?;
    let (mut sites, mut uses) = (Vec::new(), Vec::new());
    for (i, p) in all.programs.iter().enumerate() {
        // The records which READ and RETURN filled, with their statements: INTO moves them, in a block after that.
        let mut records: Vec<(Value, &Place)> = Vec::new();
        let mut add = |at: Value, used: Vec<Used>| {
            if used.is_empty() {
                return;
            }
            sites.push(at);
            for u in used {
                let of = named(&cobaltite_interp::named(&all.programs, i, &u.place), &names.ids, &all.programs);
                uses.push(json!({ "site": sites.len() - 1, "of": of, "writes": u.how == How::Written, "either": u.how == How::Either, "count": u.is_count, "below": false, "global": false }));
            }
        };
        let statement = |position: &Position| site(all, i, &cobaltite_interp::statement_of(p, position));
        for b in &p.blocks {
            // What a statement reads of what it wrote itself, as RELEASE the record which its FROM filled, is no read of the program.
            let mut own: Vec<(Value, Place)> = Vec::new();
            let without_own = |at: &Value, used: Vec<Used>, own: &[(Value, Place)], records: &[(Value, &Place)]| -> Vec<Used> {
                let is_own = |u: &Used| u.how == How::Read && own.iter().map(|(s, w)| (s, w)).chain(records.iter().map(|(s, w)| (s, *w))).any(|(s, w)| s == at && has_all(w, &u.place));
                used.into_iter().filter(|u| !is_own(u)).collect()
            };
            for (o, position) in &b.operations {
                let at = statement(position);
                let used = without_own(&at, of_operation(p, o), &own, &records);
                own.extend(used.iter().filter(|u| u.how == How::Written && !is_kept(o, &u.place)).map(|u| (at.clone(), u.place.clone())));
                if let Operation::Read { file, .. } | Operation::Return { file } = o {
                    records.extend(p.files.get(*file).map(|f| (at.clone(), &f.record)));
                }
                add(at, used);
            }
            let at = statement(&b.end_position);
            let used = without_own(&at, of_end(p, &b.end), &own, &records);
            add(at, used);
        }
    }
    let mut any: BTreeSet<(String, String)> = BTreeSet::new();
    for p in models.iter().flat_map(|(_, m)| &m.programs) {
        any.extend(p.uses.iter().chain(&p.index_uses).filter(|u| u.access == Access::Any && u.step.is_some()).filter_map(|u| cobaltite_semantics::undecided(&u.node)));
    }
    writeln!(out, "{}", json!({ "type": "run", "programs": programs(all, &names, &[]), "sites": sites, "uses": uses, "reaches": [], "without_place": [], "unlisted": [], "cut": false, "any": any }))?;
    out.flush()
}

/// What the lowered program does with a place.
#[derive(Clone, Copy, PartialEq)]
enum How {
    Read,
    Written,
    /// cobaltite-ir tells that the statement uses it, and not in which way.
    Either,
}

struct Used {
    place: Place,
    how: How,
    /// It is read for the number of occurrences of a table.
    is_count: bool,
}

/// The places with what each of them depends on, which is read.
fn with_what_they_depend_on<'a>(places: impl IntoIterator<Item = (&'a Place, How)>) -> Vec<Used> {
    let mut found: Vec<(&Place, How)> = Vec::new();
    for (place, how) in places {
        for p in unknown::place_uses(place) {
            let how = if std::ptr::eq(p, place) { how } else { How::Read };
            if !found.iter().any(|(f, _)| std::ptr::eq(*f, p)) {
                found.push((p, how));
            }
        }
    }
    let mut counts = Vec::new();
    found.iter().for_each(|(p, _)| numbers_of(p, &mut counts));
    let is_count = |p: &Place| counts.iter().any(|c| std::ptr::eq(*c, p));
    found.iter().map(|&(p, how)| Used { place: p.clone(), how, is_count: is_count(p) }).collect()
}

/// The places which have the numbers of occurrences of the tables in or before a place.
fn numbers_of<'a>(p: &'a Place, out: &mut Vec<&'a Place>) {
    let slides = p.slides.iter().flat_map(|s| s.before.iter().chain(s.strides.iter().flatten()).chain(&s.size));
    let mut cuts: Vec<&Cut> = slides.chain(p.cut.as_deref()).collect();
    while let Some(c) = cuts.pop() {
        out.extend(unknown::expression_uses(&c.count));
        cuts.extend(&c.within);
    }
}

/// Whether a place has all bytes of another one, both where they are known here.
fn has_all(whole: &Place, p: &Place) -> bool {
    let is_fixed = |p: &Place| p.subscripts.is_empty() && p.part.is_none() && p.cut.is_none() && p.slides.is_none();
    let (w, e) = (whole.extent(), p.extent());
    is_fixed(whole) && is_fixed(p) && whole.area == p.area && w.start <= e.start && e.end <= w.end
}

/// Whether a statement can leave some characters of what it fills as they were: STRING changes only some characters of its item (p. 461 of
/// the Language Reference of Enterprise COBOL 6.4), and UNSTRING need not come to each of its items. The checks of cobaltite-ir look
/// at them, as what is there stays; the statement does not read it, and the graph has that the write may keep it.
fn is_kept(o: &Operation, p: &Place) -> bool {
    match o {
        Operation::String { into, .. } => is_same(into, p),
        Operation::Unstring { into, .. } => into.iter().flat_map(|f| std::iter::once(&f.to).chain(&f.delimiter).chain(&f.count)).any(|x| is_same(x, p)),
        _ => false,
    }
}

fn is_same(a: &Place, b: &Place) -> bool {
    a.area == b.area && a.extent() == b.extent() && a.name == b.name
}

#[allow(clippy::wildcard_enum_match_arm)] // `places` names each operation: what is not told here is compared as `Either`.
fn of_operation(p: &Program, o: &Operation) -> Vec<Used> {
    let mut reads = undefined::uses(p, o);
    match o {
        Operation::String { into, .. } => reads.retain(|r| !std::ptr::eq(*r, into)),
        Operation::Unstring { into, .. } => {
            let filled = |r: &Place| into.iter().flat_map(|f| std::iter::once(&f.to).chain(&f.delimiter).chain(&f.count)).any(|x| std::ptr::eq(x, r));
            reads.retain(|r| !filled(r));
        }
        _ => {}
    }
    // The checks look at more than a file statement uses: at the name of the file, which only OPEN takes from its item, and at the record of DELETE and START.
    let unused = |x: &Place| match o {
        Operation::Open { .. } => false,
        Operation::Delete { file, .. } | Operation::Start { file, .. } if p.files.get(*file).is_some_and(|f| std::ptr::eq(&f.record, x)) => true,
        _ => p.files.iter().any(|f| matches!(&f.assigned, Operand::Item(name) if std::ptr::eq(name, x))),
    };
    reads.retain(|r| !unused(r));
    let changes = undefined::stored_into(p, o).unwrap_or_default();
    let is_in = |all: &[&Place], one: &Place| all.iter().any(|a| std::ptr::eq(*a, one));
    // Those of `places` which are neither: for a file the areas and keys, which the statement gives to the file or gets.
    let all = unknown::places(o, Some(p)).unwrap_or_default();
    let others = all.into_iter().filter(|x| !is_in(&reads, x) && !is_in(&changes, x) && !unused(x)).map(|x| (x, How::Either));
    let written: Vec<&Place> = match o {
        Operation::Move { to, .. } => to.iter().collect(),
        Operation::Compute { stores, .. } => stores.iter().map(|s| &s.to).collect(),
        Operation::Divide { quotient, remainder, .. } => vec![&quotient.to, remainder],
        Operation::Fill { to, .. } | Operation::Receive { into: to, .. } => vec![to],
        // `stored_into` has the others which it knows.
        _ => changes.clone(),
    };
    let reads = reads.iter().map(|r| (*r, How::Read));
    with_what_they_depend_on(reads.chain(written.into_iter().map(|w| (w, How::Written))).chain(others))
}

fn of_end(p: &Program, end: &End) -> Vec<Used> {
    let called = undefined::called(end);
    // What a CALL, INVOKE, LINK or XCTL passes is no read of its own: the program called says what it does with it. The checks look at it
    // before, and at the records of GLOBAL files too.
    let mut reads: Vec<&Place> = if called.is_some() { Vec::new() } else { undefined::end_uses(p, end) };
    let mut others: Vec<(&Place, How)> = Vec::new();
    match end {
        End::Branch { condition, .. } => of_condition(condition, &mut reads),
        End::Cics { command, .. } => {
            // The storage which it gives or gets.
            others.extend(command.options.iter().filter_map(|(_, v)| match v {
                CicsValue::Area(a) => Some((&a.place, How::Either)),
                CicsValue::Target(t) => Some((t, How::Written)),
                // `end_places` has them.
                CicsValue::None | CicsValue::Name(..) | CicsValue::Number(_) | CicsValue::Label(_) => None,
            }));
            others.extend(command.resp.iter().chain(&command.resp2).map(|t| (t, How::Written)));
            // A number in an item, as LENGTH: some commands take it, some give it back and some do both. `end_places` has it.
            let is_number = |r: &Place| command.options.iter().any(|(_, v)| matches!(v, CicsValue::Number(Expression::Item(n)) if std::ptr::eq(n, r)));
            reads.retain(|r| !is_number(r));
        }
        End::Dli { command, .. } => {
            let areas = command.segments.iter().flat_map(|s| s.area.iter().chain(s.keys.iter().map(|(a, _)| a)));
            others.extend(areas.map(|a| (&a.place, How::Either)));
            others.extend(command.options.iter().filter_map(|(_, v)| match v {
                DliValue::Area(a) => Some((&a.place, How::Either)),
                DliValue::None | DliValue::Text(_) | DliValue::Number(_) => None,
            }));
        }
        // DEBUG-ITEM, before the declarative.
        End::Debug { subscripts, .. } => {
            for (to, n) in subscripts {
                others.push((to, How::Written));
                reads.extend(unknown::expression_uses(n));
            }
        }
        // `end_uses`, `called` and `end_places` have what these use.
        End::Invoke(i) => {
            if let Invoked::Object(object) = &i.target {
                reads.push(object);
            }
        }
        End::Switch { .. } | End::Leave { .. } | End::Stop { .. } | End::Call { .. } | End::Chain { .. } | End::Activate { .. } | End::StopSort { .. } => {}
        End::Jump(_) | End::Altered { .. } | End::Perform { .. } | End::Return { .. } | End::Declare { .. } | End::XmlEvent(_) => {}
    }
    if let Some(called) = called {
        reads.extend(called.name.into_iter().flat_map(unknown::operand_uses));
        others.extend(called.arguments.iter().map(|&(a, _)| (a, How::Either)));
        others.extend(called.returning.map(|r| (r, How::Written)));
    }
    if let End::Call { arguments, .. } = end {
        for a in arguments {
            if let Passing::Value(o) = &a.passing {
                reads.extend(unknown::operand_uses(o));
            }
        }
    }
    others.extend(unknown::end_places(end, p).into_iter().map(|x| (x, How::Either)));
    with_what_they_depend_on(reads.into_iter().map(|r| (r, How::Read)).chain(others))
}

/// The places of a condition and of those in it, whether they are evaluated or not.
fn of_condition<'a>(c: &'a Condition, out: &mut Vec<&'a Place>) {
    match c {
        Condition::Not(c) => of_condition(c, out),
        Condition::And(a, b) | Condition::Or(a, b) => {
            of_condition(a, out);
            of_condition(b, out);
        }
        Condition::Same(a, b) => out.extend(std::iter::once(a).chain(b)),
        Condition::InstanceOf { object, .. } => out.extend(object),
        Condition::Addresses(a, _, b) => {
            for address in [a, b] {
                if let Address::In(p) = address {
                    out.push(p);
                }
            }
        }
        Condition::Observed { inner, .. } => of_condition(inner, out),
        Condition::Numbers(..) | Condition::Texts(..) | Condition::MixedTexts(..) | Condition::MayBeBetween { .. } | Condition::Class(..) | Condition::Characters(..) | Condition::Like(..) => {
            out.extend(undefined::condition_uses(c));
        }
        // They look at no item.
        Condition::Always(_) | Condition::Switch(..) | Condition::Debugging | Condition::Failed | Condition::Succeeded | Condition::AreaKept => {}
        Condition::Sql(_) | Condition::Fail(_) | Condition::Omitted(_) | Condition::Called => {}
    }
}

/// Of each program of the run, the names of its items and index-names.
struct Names<'a> {
    /// The ids of the items in the graph.
    ids: Vec<Vec<String>>,
    /// The ids of those which are the area of a CD, not a record behind one.
    cds: Vec<Vec<String>>,
    index_names: Vec<Vec<&'a str>>,
    /// The words of the source of the program, with those around it and in it: which special registers they name. The graph has an
    /// item for no other one.
    words: Vec<BTreeSet<String>>,
}

/// The models with what only a graph has of them, as `CobaltiteBackend::graph_shared` adds it: the special registers, the areas
/// which statements use without naming them, and what a call of a section does with its parameters.
fn models_of_graphs(all: &Lowered) -> Vec<(PathBuf, Model)> {
    let mut models = all.models.clone();
    for (_, model) in &mut models {
        cobaltite_semantics::return_code::add_return_code(model);
        cobaltite_semantics::registers::add_registers(model);
        cobaltite_semantics::areas::add_areas(model);
    }
    models
}

/// The words of the source in upper case. A word with letters and digits, as `SQLWARN4`, is several tokens, which stand
/// right behind each other.
fn words_of(node: &cobaltite_core::trees::Tree) -> BTreeSet<String> {
    let (mut words, mut word) = (BTreeSet::new(), String::new());
    for token in node.tokens() {
        let text = token.text();
        if !text.is_empty() && text.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_')) {
            word.push_str(&text.to_uppercase());
        } else {
            words.insert(std::mem::take(&mut word));
        }
    }
    words.insert(word);
    words.retain(|w| is_name(w));
    words
}

/// Writes the lines of the graph of each source.
fn graphs<'a>(models: &'a [(PathBuf, Model)], out: &mut impl Write) -> io::Result<Names<'a>> {
    let mut names = Names { ids: Vec::new(), cds: Vec::new(), index_names: Vec::new(), words: Vec::new() };
    for (source, model) in models {
        let Some(first) = model.programs.first() else { continue };
        let root = source.parent().unwrap_or(Path::new(""));
        let unit = source.file_name().unwrap_or_default().to_string_lossy();
        let of = cobaltite_graph::Source { unit: &unit, root, file: source, parse_sql: &|_| None, shared_names: &[], storage_unknown: None, is_broken: false };
        let lines = cobaltite_graph::unit(&first.node.root(), model, &of).lines;
        // The graph has the items of each program in their order; the index-names behind them are none for the run.
        let mut items = lines.iter().filter(|l| l.contains("\"labels\":[\"DataItem\"]") && !l.contains("\"usage\":\"index-name\"")).map(|l| {
            let line: Value = serde_json::from_str(l).expect("the graph is JSON");
            line["id"].as_str().expect("a vertex has an id").to_string()
        });
        // The run has the functions of the user of Micro Focus behind the programs, and nothing for its prototypes.
        let order = cobaltite_ir::activations::lowered_order(model);
        let before = names.ids.len();
        names.ids.resize_with(before + order.len(), Vec::new);
        names.cds.resize_with(before + order.len(), Vec::new);
        names.index_names.resize_with(before + order.len(), Vec::new);
        names.words.resize_with(before + order.len(), BTreeSet::new);
        for (id, p) in model.programs.iter().enumerate() {
            let own: Vec<String> = items.by_ref().take(p.items.len()).collect();
            assert_eq!(own.len(), p.items.len(), "the graph has each item");
            if let Some(at) = order.iter().position(|&i| i == id).map(|at| before + at) {
                names.cds[at] = (0..p.others.len()).filter_map(|o| p.communication_area(o)).map(|i| own[i].clone()).collect();
                names.ids[at] = own;
                names.index_names[at] = p.indexes.iter().map(|i| i.name.as_str()).collect();
                let outermost = std::iter::successors(Some(id), |&q| model.programs[q].parent).last().unwrap_or(id);
                names.words[at] = words_of(&model.programs[outermost].node);
            }
        }
        for line in &lines {
            writeln!(out, "{line}")?;
        }
    }
    Ok(names)
}

fn is_name(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_alphabetic()) && word.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// `reports`: of each program, for a run.
fn programs(all: &Lowered, names: &Names, reports: &[Vec<Value>]) -> Vec<Value> {
    let of = |(i, p): (usize, &Program)| {
        json!({ "id": all.ids[i], "items": items(&p.data, &names.ids[i], &all.programs, i), "cds": names.cds[i], "index_names": names.index_names[i], "words": names.words[i], "reports": reports.get(i) })
    };
    all.programs.iter().enumerate().map(of).collect()
}

/// Where each item is, all of its occurrences.
fn items(data: &[Datum], ids: &[String], programs: &[Program], program: usize) -> Vec<Value> {
    let place = |d: &Datum| {
        let more: usize = d.tables.iter().map(|&(stride, most)| stride * (most.max(1) as usize - 1)).sum();
        json!({ "id": ids[d.item], "area": area_name(programs, program, d.area), "from": d.address, "to": d.address + d.size + more })
    };
    data.iter().map(place).collect()
}

/// The area as the record names it. A based record which is a parameter of the program is the area of that parameter: the call gives
/// it its address (design/flow-trace.md, rule `later-call`).
fn area_name(programs: &[Program], program: usize, area: Area) -> String {
    match area {
        Area::Based(n) => match programs.get(program).and_then(|p| p.based.get(n)).and_then(|b| b.parameter) {
            Some(k) => format!("Parameter({k})"),
            None => format!("{area:?}"),
        },
        _ => format!("{area:?}"),
    }
}

fn named(n: &Named, ids: &[Vec<String>], programs: &[Program]) -> Value {
    json!({ "program": n.program, "item": n.item.map(|i| &ids[n.program][i]), "name": n.name, "area": area_name(programs, n.program, n.area), "from": n.at.start, "to": n.at.end })
}

/// As the positions of the graph are written.
fn site(all: &Lowered, program: usize, p: &Position) -> Value {
    let name = |p: &Position| Path::new(p.file.as_deref().unwrap_or_default()).file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
    let copies: Vec<String> = std::iter::successors(p.copied_at.as_deref(), |c| c.copied_at.as_deref()).map(|c| format!("{}:{}:{}", name(c), c.line, c.column)).collect();
    json!({ "program": all.ids[program], "file": name(p), "line": p.line, "column": p.column, "copy": copies })
}
