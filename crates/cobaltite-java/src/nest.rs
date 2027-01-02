//! A program with what it sees of those around it.
//!
//! In the semantic model, and in the intermediate representation, each program
//! counts its items from 0. Here those of all programs in a source unit are
//! counted together, so that a number is enough to know an item, whichever
//! program uses it.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use cobaltite_core::trees::Tree;
use cobaltite_ir as ir;
use cobaltite_ir::{Advance, Area, Condition, Cut, End, Expression, Given, Operand, Operation, Part, Phrase, Place, Region};
use cobaltite_rules::options::Settings;
use cobaltite_semantics as sem;
use cobaltite_semantics::{DataItem, Definition, Outcome};

use crate::syntax::all_named;

pub(crate) struct Program {
    /// The one which contains it, among all programs which are translated.
    pub parent: Option<usize>,
    pub node: Rc<Tree>,
    /// The nodes of the programs in it.
    pub inner: Vec<Rc<Tree>>,
    /// Those of all programs of the source unit.
    pub items: Rc<Vec<DataItem>>,
    pub conditions: Rc<Vec<sem::Condition>>,
    pub indexes: Rc<Vec<sem::Index>>,
    /// Which of them are its own.
    pub own_items: Range<usize>,
    pub own_conditions: Range<usize>,
    pub own_indexes: Range<usize>,
    /// Those of the intermediate representation, in the same order: also of
    /// programs around it.
    pub files: Vec<File>,
    pub procedures: Vec<Procedure>,
    /// Names in it, and what they stand for.
    pub references: Vec<(Rc<Tree>, Definition)>,
    /// What programs in it use.
    pub used_inside: HashSet<Definition>,
    /// Items which are used without a statement which names them.
    pub implicit: Vec<sem::ItemId>,
    /// The binary items of the source unit whose bytes can hold more than their PICTURE, which all of its programs
    /// see alike: see `filled.rs`.
    pub filled: Rc<RefCell<HashSet<sem::ItemId>>>,
    pub pictures: sem::PictureSettings,
    /// Whether COMP-5 and indexes have the lowest byte first, by the rule `run.byte-order`.
    pub is_little_endian: bool,
    /// By `run.binary`: BINARY keeps only the digits of its picture.
    pub cuts_binaries: bool,
    /// COMP-5 and COMP-X of Micro Focus keep the last bytes of a number with its sign.
    pub wraps_binaries: bool,
    /// INITPTR of Micro Focus: INITIALIZE of a group makes its pointers NULL.
    pub initializes_pointers: bool,
    /// How many bytes an index has: 2 with OLDINDEX of Micro Focus, see `index` in cobaltite-ir.
    pub index_bytes: Option<u64>,
    /// [MF] INIT-BY-TYPE (GUID-FC6FFD2F): the indexes of the tables of the WORKING-STORAGE SECTION start with 1.
    pub init_by_type: bool,
    /// The settings of the program, and those which hold from a directive in it on, see [`Program::settings_at`].
    pub settings: Arc<Settings>,
    pub turned: Rc<HashMap<usize, Arc<Settings>>>,
    /// How the dialect stores its items, for the usages whose storage it names, such as COMP-6.
    pub rules: std::sync::Arc<sem::Rules>,
    /// The parameters, RETURNING items and DECLARE items of blocks, with their items as in `items`.
    /// [MF] OOCTRL(+W): the WORKING-STORAGE of a method is its Local-Storage Section (cyadir).
    pub has_local_working_storage: bool,
    pub locals: Vec<sem::BlockLocal>,
    /// [MF] The parameters of the programs of the source unit which are not in a LINKAGE SECTION, see `ir::CopiedParameter`.
    pub copied: Rc<HashSet<sem::ItemId>>,
    /// By the address of its copy: a part which can be longer than that, and the size of the copy.
    pub held_parts: HashMap<usize, (Place, usize)>,
}

impl Program {
    /// [MF] The settings with which a statement is compiled, as `Program::settings_at` of cobaltite-semantics.
    pub fn settings_at(&self, node: &Tree) -> &Settings {
        sem::settings_around(&self.settings, &self.turned, node)
    }
}

#[derive(Clone)]
pub(crate) struct File {
    pub name_node: Rc<Tree>,
    pub select: Option<Rc<Tree>>,
    pub description: Option<Rc<Tree>>,
    pub records: Vec<sem::ItemId>,
}

pub(crate) struct Procedure {
    pub name: String,
    pub node: Rc<Tree>,
    pub section: Option<usize>,
    pub is_section: bool,
    /// A section of Micro Focus with parameters or RETURNING, which only PERFORM runs.
    pub is_parameterized: bool,
}

impl Program {
    /// Nodes with one of these names, but not those in the programs in it.
    pub fn named(&self, names: &[&str]) -> Vec<Rc<Tree>> {
        let mut out = all_named(&self.node, names);
        if !self.inner.is_empty() {
            let is_inner = |n: &Rc<Tree>| self.inner.iter().any(|i| Rc::ptr_eq(i, n));
            out.retain(|n| !std::iter::successors(Some(n.clone()), |n| n.parent()).any(|n| is_inner(&n)));
        }
        out
    }

    /// Whether this item is its own, and not one of a program around it.
    pub fn has(&self, item: sem::ItemId) -> bool {
        self.own_items.contains(&item)
    }

    /// See `sem::Program::is_unbounded_group`.
    pub fn is_unbounded_group(&self, item: sem::ItemId) -> bool {
        sem::is_unbounded_group(&self.items, item)
    }

    /// See `sem::Program::most_occurrences`.
    pub fn most_occurrences(&self, item: sem::ItemId) -> Option<u64> {
        self.items[item].most_occurrences()
    }

    /// See `sem::Program::index_is_of_each_call`: `is_recursive` is that of the intermediate representation of the program.
    pub fn index_is_of_each_call(&self, index: usize, is_recursive: bool) -> bool {
        sem::index_is_of_each_call(&self.items, &self.indexes, &self.settings, &self.node, is_recursive, index)
    }

    /// Whether a record is one which the callers of its program set: of the LINKAGE SECTION, or a parameter in another one.
    pub fn is_given(&self, record: sem::ItemId) -> bool {
        self.items[record].section == sem::Section::Linkage || self.copied.contains(&record)
    }

    /// Whether this item is a binary one whose bytes can hold more than its PICTURE.
    pub fn is_filled(&self, item: sem::ItemId) -> bool {
        self.filled.borrow().contains(&crate::data::description_of(self, item))
    }
}

/// How many items, conditions and indexes come before those of a program.
#[derive(Clone, Copy, Default)]
struct Before {
    items: usize,
    conditions: usize,
    indexes: usize,
}

impl Before {
    fn shifted(self, d: Definition) -> Definition {
        match d {
            Definition::Item(i) => Definition::Item(i + self.items),
            Definition::Condition(i) => Definition::Condition(i + self.conditions),
            Definition::Index(i) => Definition::Index(i + self.indexes),
            other => other,
        }
    }
}

/// The programs of a source file; `first` is the number of the first one. The
/// items in `lowered` get their new numbers.
pub(crate) fn programs(model: &sem::Model, lowered: &mut [ir::Program], first: usize) -> Vec<Program> {
    let all = &model.programs;
    let outermost = |i: usize| std::iter::successors(Some(i), |&i| all[i].parent).last().expect("at least itself");
    let mut before: Vec<Before> = Vec::new();
    // [MF] Where each program is in `lowered`, which has no prototypes.
    let mut count = 0;
    let mut place_of = |p: &sem::Program| {
        count += usize::from(!p.is_prototype());
        (!p.is_prototype()).then(|| count - 1)
    };
    let places: Vec<Option<usize>> = all.iter().map(&mut place_of).collect();
    let mut out: Vec<Program> = Vec::new();
    for unit in (0..all.len()).filter(|&i| all[i].parent.is_none()) {
        // Those in it follow it.
        let members: Vec<usize> = (unit..all.len()).filter(|&i| outermost(i) == unit).collect();
        let (mut items, mut conditions, mut indexes) = (Vec::new(), Vec::new(), Vec::new());
        for &m in &members {
            let start = Before { items: items.len(), conditions: conditions.len(), indexes: indexes.len() };
            before.push(start);
            let p = &all[m];
            items.extend(p.items.iter().map(|i| with_items_after(i, start.items)));
            conditions.extend(p.conditions.iter().map(|c| sem::Condition { item: c.item + start.items, ..c.clone() }));
            indexes.extend(p.indexes.iter().map(|i| sem::Index { item: i.item + start.items, ..i.clone() }));
        }
        let (items, conditions, indexes) = (Rc::new(items), Rc::new(conditions), Rc::new(indexes));
        let filled: Rc<RefCell<HashSet<sem::ItemId>>> = Rc::default();
        let copied = members.iter().filter_map(|&m| places[m].map(|i| (m, i)));
        let copied: Rc<HashSet<sem::ItemId>> = Rc::new(copied.flat_map(|(m, i)| lowered[i].copied_parameters.iter().map(move |c| (m, c.item))).map(|(m, i)| before[m].items + i).collect());
        for &m in &members {
            let Some(own) = places[m].map(|i| &lowered[i]) else { continue };
            let p = &all[m];
            let start = before[m];
            let own_file = |f: &sem::File, start: Before| File {
                name_node: f.name_node.clone(),
                select: f.select.clone(),
                description: f.description.clone(),
                records: f.records.iter().map(|r| r + start.items).collect(),
            };
            let outer = |up: usize| (0..up).fold(m, |i, _| all[i].parent.expect("there are as many"));
            let files = own.files.iter().enumerate().map(|(i, f)| {
                // [MF] Those of INDD and OUTDD are not in the source.
                if f.by_directive {
                    return File { name_node: p.node.clone(), select: None, description: None, records: Vec::new() };
                }
                let (up, file) = f.outer.unwrap_or((0, i));
                own_file(&all[outer(up)].files[file], before[outer(up)])
            });
            let is_below = |i: usize| i != m && std::iter::successors(Some(i), |&i| all[i].parent).any(|i| i == m);
            let resolved = |of: usize| {
                let seen_from = move |t: sem::Target| match t.definition {
                    Definition::Item(_) | Definition::Condition(_) | Definition::Index(_) => true,
                    _ => t.program == of,
                };
                all[of].references.iter().filter_map(move |r| match r.outcome {
                    Outcome::Resolved(t) if seen_from(t) => Some((r.node.clone(), t)),
                    _ => None,
                })
            };
            let shifted = |t: sem::Target| before[t.program].shifted(t.definition);
            out.push(Program {
                parent: p.parent.and_then(|i| places[i]).map(|i| i + first),
                node: p.node.clone(),
                inner: members.iter().filter(|&&i| is_below(i)).map(|&i| all[i].node.clone()).collect(),
                items: items.clone(),
                conditions: conditions.clone(),
                indexes: indexes.clone(),
                own_items: start.items..start.items + p.items.len(),
                own_conditions: start.conditions..start.conditions + p.conditions.len(),
                own_indexes: start.indexes..start.indexes + p.indexes.len(),
                files: files.collect(),
                procedures: p
                    .procedures
                    .iter()
                    .enumerate()
                    .map(|(i, x)| Procedure {
                        name: x.name.clone(),
                        node: x.node.clone(),
                        section: x.section,
                        is_section: x.is_section,
                        is_parameterized: p.is_parameterized(i),
                    })
                    .collect(),
                references: resolved(m).map(|(node, t)| (node, shifted(t))).collect(),
                used_inside: members
                    .iter()
                    .filter(|&&i| is_below(i))
                    .flat_map(|&i| resolved(i))
                    .filter(|(_, t)| t.program == m)
                    .map(|(_, t)| shifted(t))
                    .collect(),
                implicit: p.uses.iter().filter(|u| u.implicit).map(|u| u.item + start.items).collect(),
                filled: filled.clone(),
                copied: copied.clone(),
                held_parts: HashMap::new(),
                pictures: p.pictures.clone(),
                is_little_endian: own.rules.is_little_endian,
                cuts_binaries: own.rules.cuts_binaries,
                wraps_binaries: own.rules.wraps_binaries,
                initializes_pointers: p.settings.initializes_pointers(),
                index_bytes: p.settings.rules.storage.index,
                init_by_type: p.settings.init_by_type,
                settings: p.settings.clone(),
                turned: p.turned.clone(),
                rules: p.settings.rules.clone(),
                has_local_working_storage: p.settings.working_storage_of_objects() == Some(true),
                locals: p.locals.iter().map(|l| sem::BlockLocal { item: l.item + start.items, ..l.clone() }).collect(),
            });
        }
    }
    let around = |m: usize| std::iter::successors(Some(m), |&i| all[i].parent);
    let externals: Vec<usize> = places.iter().map(|place| place.map_or(0, |i| lowered[i].externals.len())).collect();
    for (m, l) in (0..all.len()).filter(|&m| places[m].is_some()).zip(lowered.iter_mut()) {
        for b in &mut l.based {
            b.records.iter_mut().for_each(|r| *r += before[m].items);
        }
        for c in &mut l.copied_parameters {
            c.item += before[m].items;
        }
        for r in &mut l.numbers_of_records {
            // Each is an item of the program which has the record.
            let up = match r.record.area {
                Area::Outer(up) | Area::OuterParameter(up, _) | Area::OuterBased(up, _) => up,
                Area::External(n) => around(m).skip(1).take_while(|&i| n.own < externals[i]).count(),
                _ => 0,
            };
            let owner = (0..up).fold(m, |i, _| all[i].parent.expect("there are as many"));
            r.named.iter_mut().for_each(|i| *i += before[owner].items);
        }
        for_each_place(l, &mut |p: &mut Place| {
            let up = match p.area {
                Area::Outer(up) | Area::OuterParameter(up, _) | Area::OuterBased(up, _) => up,
                // It can be of a program around this one, or of the class: each has those of the programs around it first.
                Area::External(n) => around(m).skip(1).take_while(|&i| n.own < externals[i]).count(),
                _ => 0,
            };
            let owner = (0..up).fold(m, |i, _| all[i].parent.expect("there are as many"));
            p.item = p.item.map(|i| i + before[owner].items);
            // In Java the file keeps LINAGE-COUNTER, not 8 bytes for any
            // number: as for GnuCOBOL it is an int.
            let is_wide = matches!(&*p.kind, cobaltite_runtime::Kind::Number(n) if matches!(n.repr, cobaltite_runtime::Repr::Integer { .. }) && !n.signed);
            if p.item.is_none() && p.name == "LINAGE-COUNTER" && p.size == 8 && is_wide {
                p.size = 4;
            }
        });
        let program = &mut out[places[m].expect("it has a place")];
        program.held_parts = crate::held::read_originals(l, |l, f| for_each_place(l, f), |e, f| expression(e, f));
    }
    out
}

/// The same item if there are so many others before those of its program.
fn with_items_after(i: &DataItem, before: usize) -> DataItem {
    DataItem {
        parent: i.parent.map(|p| p + before),
        children: i.children.iter().map(|c| c + before).collect(),
        redefines: i.redefines.map(|r| r + before),
        renames: i.renames.map(|(a, b)| (a + before, b + before)),
        ..i.clone()
    }
}

// -- all places of a program --------------------------------------------------

type Change<'c> = &'c mut dyn FnMut(&mut Place);

fn for_each_place(p: &mut ir::Program, f: Change) {
    f(&mut p.return_code);
    p.sort_return.iter_mut().for_each(&mut *f);
    p.numbers_of_records.iter_mut().for_each(|r| place(&mut r.record, f));
    p.by_value.iter_mut().flatten().chain(p.takes.by_value.iter_mut().flatten()).chain(&mut p.returning).for_each(&mut *f);
    for file in &mut p.files {
        operand(&mut file.assigned, f);
        place(&mut file.record, f);
        file.length.iter_mut().chain(&mut file.status).for_each(|p| place(p, f));
        file.keyed.iter_mut().filter_map(|k| k.number.as_mut()).for_each(|p| place(p, f));
        if let Some(l) = &mut file.linage {
            [&mut l.lines, &mut l.top, &mut l.bottom].into_iter().chain(&mut l.footing).for_each(|e| expression(e, f));
            place(&mut l.counter, f);
        }
    }
    for b in &mut p.blocks {
        b.operations.iter_mut().for_each(|(o, _)| operation(o, f));
        match &mut b.end {
            End::Branch { condition: c, .. } => condition(c, f),
            End::Switch { on, .. } => expression(on, f),
            End::Call { program, arguments, returning, .. } => {
                operand(program, f);
                for a in arguments {
                    place(&mut a.place, f);
                    if let ir::Passing::Value(from) = &mut a.passing {
                        operand(from, f);
                    }
                }
                if let Some(ir::Returning::Item(to)) = returning {
                    place(to, f);
                }
            }
            End::Chain { program, arguments, .. } => {
                operand(program, f);
                for a in arguments {
                    place(&mut a.place, f);
                }
            }
            End::Jump(_) | End::Altered { .. } | End::Perform { .. } | End::Return { .. } | End::Declare { .. } | End::StopSort { .. } => {}
            // Refused before.
            End::Activate { arguments, result, .. } => {
                arguments.iter_mut().for_each(|a| place(&mut a.place, f));
                place(result, f);
            }
            End::Invoke(i) => {
                if let ir::Invoked::Object(p) = &mut i.target {
                    place(p, f);
                }
                i.method.iter_mut().for_each(|m| operand(m, f));
                i.arguments.iter_mut().for_each(|a| place(&mut a.place, f));
                for a in i.cobol.iter_mut().flatten() {
                    place(&mut a.place, f);
                    if let ir::Passing::Value(from) = &mut a.passing {
                        operand(from, f);
                    }
                }
                if let ir::Returning::Item(to) = &mut i.returning {
                    place(to, f);
                }
            }
            End::Cics { .. } | End::Dli { .. } | End::XmlEvent(_) => {}
            End::Leave { .. } | End::Stop { .. } | End::Debug { .. } => {}
        }
    }
    let mut shift = |p: &Place| {
        let mut q = p.clone();
        f(&mut q);
        q
    };
    for c in &mut p.cursors {
        *c = c.map(&mut shift);
    }
    p.sql_area = p.sql_area.map(&mut shift);
}

fn operation(o: &mut Operation, f: Change) {
    match o {
        Operation::Count(_) => {}
        Operation::Move { from, to } => {
            operand(from, f);
            to.iter_mut().for_each(|p| place(p, f));
        }
        Operation::Compute { value, stores, .. } => {
            expression(value, f);
            stores.iter_mut().for_each(|s| store(s, f));
        }
        Operation::Divide { dividend, divisor, quotient, remainder, .. } => {
            expression(dividend, f);
            expression(divisor, f);
            store(quotient, f);
            place(remainder, f);
        }
        Operation::Switch { .. } | Operation::Unlock { .. } | Operation::FreeRecordLocks | Operation::ForgetException => {}
        Operation::CheckOccurrences { cut, .. } => counts(cut, f),
        Operation::Pause { text } => operand(text, f),
        Operation::Print { lines, text, .. } => {
            expression(lines, f);
            text.iter_mut().for_each(|t| place(t, f));
        }
        Operation::Shares { pairs, .. } => pairs.iter_mut().for_each(|p| {
            place(&mut p.a, f);
            place(&mut p.b, f);
        }),
        Operation::PrintPage { .. } | Operation::Fail(_) | Operation::SaveFrame(_) | Operation::RestoreFrame(_) => {}
        Operation::Accept { to, .. } | Operation::Fill { to, .. } => place(to, f),
        Operation::Display { items, .. } | Operation::Cancel { programs: items } => {
            items.iter_mut().for_each(|i| operand(i, f));
        }
        Operation::String { items, into, pointer } => {
            for (item, delimiter) in items {
                operand(item, f);
                delimiter.iter_mut().for_each(|d| operand(d, f));
            }
            std::iter::once(into).chain(pointer).for_each(|p| place(p, f));
        }
        Operation::Unstring { from, delimiters, into, pointer, tally } => {
            operand(from, f);
            delimiters.iter_mut().for_each(|d| operand(&mut d.0, f));
            for x in into {
                std::iter::once(&mut x.to).chain(&mut x.delimiter).chain(&mut x.count).for_each(|p| place(p, f));
            }
            pointer.iter_mut().chain(tally).for_each(|p| place(p, f));
        }
        Operation::Tally { item, phrases } => {
            operand(item, f);
            for (p, counter) in phrases {
                phrase(p, f);
                place(counter, f);
            }
        }
        Operation::Replace { item, phrases } => {
            place(item, f);
            for (p, by) in phrases {
                phrase(p, f);
                operand(by, f);
            }
        }
        Operation::Convert { item, from, to, region: r } => {
            place(item, f);
            operand(from, f);
            operand(to, f);
            region(r, f);
        }
        Operation::Write { record, advance, .. } => {
            place(record, f);
            if let Some(Advance::Lines(n)) = advance {
                expression(n, f);
            }
        }
        Operation::Rewrite { record, .. } | Operation::Release { record, .. } => place(record, f),
        Operation::SortTable { table, .. } => place(table, f),
        Operation::Alter { .. } => {}
        Operation::Open { .. } | Operation::Close { .. } | Operation::DeleteFile { .. } | Operation::Read { .. } | Operation::Delete { .. } => {}
        Operation::Start { size, .. } => {
            if let Some(size) = size {
                expression(size, f);
            }
        }
        Operation::SortBegin { .. } | Operation::SortUsing { .. } => {}
        Operation::SortRecords { .. } | Operation::SortGiving { .. } | Operation::SortDeclared { .. } | Operation::SortEnd { .. } => {}
        Operation::Return { .. } => {}
        Operation::Sql(s) => {
            let mapped = s.map(&mut |p| {
                let mut q = p.clone();
                f(&mut q);
                q
            });
            **s = mapped;
        }
        Operation::Point { to, at } => {
            to.iter_mut().for_each(|p| place(p, f));
            address(at, f);
        }
        Operation::PointBy { pointer, by } => {
            place(pointer, f);
            expression(by, f);
        }
        Operation::Allocate { size, first, to, .. } => {
            expression(size, f);
            first.iter_mut().for_each(|o| operand(o, f));
            to.iter_mut().for_each(|p| place(p, f));
        }
        Operation::Free { pointer } => place(pointer, f),
        // Nor does one with these.
        Operation::SetObject { to, from, .. } => std::iter::once(to).chain(from).for_each(|p| place(p, f)),
        Operation::SetClass { to, .. } => place(to, f),
        Operation::Receive { .. } | Operation::Send { .. } | Operation::Purge { .. } => {}
        Operation::SwitchPaths { .. } | Operation::MessageCount { .. } => {}
        Operation::Outside(what) => match what {
            ir::Outside::CountArguments(to) | ir::Outside::NextArgument(to) | ir::Outside::Line(to) | ir::Outside::Value(to) => place(to, f),
            ir::Outside::Variable { name, to } => {
                operand(name, f);
                place(to, f);
            }
            ir::Outside::ChooseArgument(n) => expression(n, f),
            ir::Outside::SetLine(o) | ir::Outside::Name(o) | ir::Outside::SetValue(o) => operand(o, f),
            ir::Outside::SetVariable { name, value } => {
                operand(name, f);
                operand(value, f);
            }
        },
        Operation::DisplayOnScreen(_) | Operation::AcceptOnScreen(_) | Operation::CallForScreen(_) => {}
        Operation::Markup(m) => match &mut **m {
            ir::Markup::Generate(g) => {
                std::iter::once(&mut g.into).chain(&mut g.count).chain([&mut g.code, &mut g.from.place]).for_each(|p| place(p, f));
                element(&mut g.from.element, f);
                g.xml.iter_mut().flat_map(|x| x.namespace.iter_mut().chain(&mut x.prefix)).for_each(|o| operand(o, f));
            }
            ir::Markup::ParseJson(p) => {
                [&mut p.text, &mut p.into.place, &mut p.code, &mut p.status].into_iter().for_each(|p| place(p, f));
                element(&mut p.into.element, f);
            }
            // It is refused (`XML_PARSE`).
            ir::Markup::StartXml(_) => {}
        },
    }
}

/// An item of JSON GENERATE, XML GENERATE or JSON PARSE, with those in it.
fn element(e: &mut ir::Element, f: Change) {
    place(&mut e.place, f);
    e.occurs.iter_mut().for_each(|t| expression(&mut t.count, f));
    e.indicators.iter_mut().for_each(|i| place(&mut i.place, f));
    e.items.iter_mut().flatten().for_each(|i| element(i, f));
}

fn store(s: &mut ir::Store, f: Change) {
    place(&mut s.to, f);
    s.with.iter_mut().for_each(|e| expression(e, f));
}

fn phrase(p: &mut Phrase, f: Change) {
    p.pattern.iter_mut().for_each(|o| operand(o, f));
    region(&mut p.region, f);
}

fn region(r: &mut Region, f: Change) {
    r.before.iter_mut().chain(&mut r.after).for_each(|o| operand(o, f));
}

fn place(p: &mut Place, f: Change) {
    f(p);
    p.subscripts.iter_mut().for_each(|s| expression(&mut s.value, f));
    p.cut.iter_mut().for_each(|c| expression(&mut c.count, f));
    p.part.iter_mut().for_each(|p| part(p, f));
}

/// The items with the numbers of occurrences.
fn counts(c: &mut Cut, f: Change) {
    expression(&mut c.count, f);
    c.within.iter_mut().for_each(|c| counts(c, f));
}

fn part(p: &mut Part, f: Change) {
    expression(&mut p.start, f);
    p.length.iter_mut().for_each(|e| expression(e, f));
}

fn given<T>(g: &mut Given<T>, f: Change, one: fn(&mut T, Change)) {
    match g {
        Given::One(a) => one(a, f),
        Given::Every(e) => {
            place(&mut e.place, f);
            e.tables.iter_mut().for_each(|t| expression(&mut t.count, f));
        }
    }
}

fn address(a: &mut ir::Address, f: Change) {
    match a {
        ir::Address::Of(p) | ir::Address::In(p) => place(p, f),
        ir::Address::Program(o) | ir::Address::Outermost(o) => operand(o, f),
        ir::Address::Null => {}
    }
}

fn operand(o: &mut Operand, f: Change) {
    match o {
        Operand::Item(p) => place(p, f),
        Operand::Function(c) => {
            c.arguments.iter_mut().for_each(|a| given(a, f, operand));
            c.numbers.iter_mut().for_each(|e| expression(e, f));
            c.part.iter_mut().for_each(|p| part(p, f));
        }
        Operand::Text(_) | Operand::National(_) | Operand::Number(..) | Operand::Figurative(_) => {}
    }
}

fn expression(e: &mut Expression, f: Change) {
    match e {
        Expression::Item(p) => place(p, f),
        Expression::Negate(e) => expression(e, f),
        Expression::Binary { left, right, .. } => {
            expression(left, f);
            expression(right, f);
        }
        Expression::Function(c) => {
            c.text.iter_mut().for_each(|t| operand(t, f));
            c.numbers.iter_mut().for_each(|e| given(e, f, expression));
            c.texts.iter_mut().for_each(|t| given(t, f, operand));
        }
        Expression::Number(_) | Expression::Float(_) | Expression::Value(_) => {}
    }
}

fn condition(c: &mut Condition, f: Change) {
    match c {
        Condition::Observed { inner, .. } => condition(inner, f),
        Condition::Not(c) => condition(c, f),
        Condition::And(a, b) | Condition::Or(a, b) => {
            condition(a, f);
            condition(b, f);
        }
        Condition::Numbers(a, _, b) => {
            expression(a, f);
            expression(b, f);
        }
        Condition::Texts(a, _, b) | Condition::MixedTexts(a, _, b, _) => {
            operand(a, f);
            operand(b, f);
        }
        Condition::MayBeBetween { low, high } => {
            for (subject, bound, _) in std::iter::once(low).chain(high) {
                operand(subject, f);
                operand(bound, f);
            }
        }
        Condition::Class(p, _) | Condition::Characters(p, _) => place(p, f),
        Condition::Like(a, b, _) => {
            operand(a, f);
            operand(b, f);
        }
        Condition::Always(_) | Condition::Switch(..) | Condition::Debugging | Condition::Failed | Condition::Succeeded | Condition::AreaKept | Condition::Sql(_) | Condition::Fail(_) => {}
        Condition::Same(a, b) => std::iter::once(a).chain(b).for_each(|p| place(p, f)),
        Condition::InstanceOf { object, .. } => object.iter_mut().for_each(|p| place(p, f)),
        Condition::Omitted(_) | Condition::Called => {}
        Condition::Addresses(a, _, b) => {
            address(a, f);
            address(b, f);
        }
    }
}
