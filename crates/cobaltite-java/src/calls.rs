//! CALL, and the programs which are called.
//!
//! A program which is called is a class with one object, which keeps its data
//! from one call to the next. Its parameters are fields: who calls it sets
//! them, and takes back those which the program can change. This is the same
//! as sharing the storage as long as no two parameters are the same storage,
//! and no program is called again before it came back; both are refused.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir as ir;
use cobaltite_ir::{Area, End, Operand, Operation, Place};
use cobaltite_runtime::Kind;
use cobaltite_semantics as sem;
use cobaltite_semantics::{ItemId, Section};

use crate::areas::assigned;
use crate::data::{number_of_item, size_of};
use crate::places::number_of;
use crate::statements::{overlaps, Reach};
use crate::stored::{decoded, encoded};
use crate::syntax::{all_named, body, error, position, unsupported, Result};
use crate::texts::Text;
use crate::{key, names, Error, Translator};

/// What the programs have to know of each other.
#[derive(Default)]
pub(crate) struct World {
    /// By the name in upper case.
    programs: HashMap<String, usize>,
    pub classes: Vec<String>,
    called: HashSet<usize>,
    /// All which each calls, also through others.
    reached: Vec<BTreeSet<usize>>,
    /// Some program uses the special register.
    uses_return_code: bool,
}

/// A parameter of a program.
#[derive(Clone)]
struct Parameter {
    item: ItemId,
    /// The field for it, or what gets it, if the program uses it.
    name: Option<String>,
    /// It is a `Cobol.Area`.
    is_area: bool,
    size: usize,
    /// The program can change it.
    changes: bool,
}

/// How to call a program.
pub(crate) struct Interface<'a> {
    program: &'a sem::Program,
    ir: &'a ir::Program,
    parameters: Vec<Parameter>,
}

impl World {
    pub fn of(all: &[(&sem::Program, &ir::Program)]) -> std::result::Result<World, Vec<Error>> {
        let mut out = World::default();
        let mut errors = Vec::new();
        let mut classes = names::Scope::with(&["Cobol", "CobolFile", "KeyedFile", "CobolSort", "String", "Math", "System", "Object", "Arrays"]);
        for (i, (p, lowered)) in all.iter().enumerate() {
            if out.programs.insert(lowered.name.to_uppercase(), i).is_some() {
                errors.extend(error::<()>(&p.node, format!("there are several programs {}", lowered.name)).err());
            }
            out.classes.push(classes.add(&names::class_name(&lowered.name)));
            let is_code = |p: &&Place| p.item.is_none() && p.name == "RETURN-CODE";
            out.uses_return_code |= crate::data::places(lowered).iter().any(is_code);
        }
        let calls = |p: &ir::Program| -> BTreeSet<usize> {
            let called = p.blocks.iter().filter_map(|b| match &b.end {
                End::Call { program: Operand::Text(name), .. } => out.find(name),
                _ => None,
            });
            called.collect()
        };
        let direct: Vec<BTreeSet<usize>> = all.iter().map(|(_, p)| calls(p)).collect();
        out.called = direct.iter().flatten().copied().collect();
        for (i, (p, lowered)) in all.iter().enumerate() {
            let (mut reached, mut stack) = (BTreeSet::new(), vec![i]);
            while let Some(j) = stack.pop() {
                stack.extend(direct[j].iter().filter(|&&k| reached.insert(k)));
            }
            if reached.contains(&i) {
                let text = format!("not supported in Java: {} can be called again before it came back", lowered.name);
                errors.extend(error::<()>(&p.node, text).err());
            }
            out.reached.push(reached);
        }
        if errors.is_empty() { Ok(out) } else { Err(errors) }
    }

    fn find(&self, name: &[u8]) -> Option<usize> {
        let name = String::from_utf8_lossy(name);
        self.programs.get(&name.trim().to_uppercase()).copied()
    }
}

impl<'a> Translator<'a> {
    /// Whether it is for other programs to call, and not one to start with.
    pub fn is_called(&self) -> bool {
        self.world.called.contains(&self.id) || !self.ir.parameters.is_empty()
    }

    pub fn calls_others(&self) -> bool {
        !self.world.reached[self.id].is_empty()
    }

    /// Whether it uses files, or a program does which it calls.
    pub fn has_files(&self) -> bool {
        let all = self.world.reached[self.id].iter().chain([&self.id]);
        all.into_iter().any(|&i| !self.interfaces[i].ir.files.is_empty())
    }

    pub fn interface(&self) -> Interface<'a> {
        let p = self.program;
        let mut changed: HashSet<usize> = HashSet::new();
        for place in changed_places(self.ir) {
            if let Area::Parameter(n) = place.area {
                changed.insert(n);
            }
        }
        let parameter = |(n, name): (usize, &String)| {
            let is_it = |i: &sem::DataItem| {
                i.section == Section::Linkage
                    && i.parent.is_none()
                    && i.name.as_ref().is_some_and(|x| x.eq_ignore_ascii_case(name))
            };
            let item = p.items.iter().position(is_it).expect("was found for the header");
            let area = self.fields.areas.at(item).map(|a| self.fields.areas.area(a));
            Parameter {
                item,
                name: area.map(|a| &a.name).or(self.fields.names.get(&item)).cloned(),
                is_area: area.is_some(),
                size: area.map_or(size_of(&p.items[item]), |a| a.size),
                changes: changed.contains(&n),
            }
        };
        Interface { program: p, ir: self.ir, parameters: self.ir.parameters.iter().enumerate().map(parameter).collect() }
    }

    pub fn call_program(&mut self, s: &Rc<Tree>) -> Result<Reach> {
        let ends = self.ends.get(&key(&position(s)));
        let found = ends.into_iter().flatten().find_map(|e| match e {
            End::Call { program, arguments, otherwise, .. } => Some((program, arguments, otherwise)),
            _ => None,
        });
        let Some((program, arguments, otherwise)) = found else { return unsupported(s) };
        let Operand::Text(called) = program else {
            return self.no("CALL of a program whose name is in an item");
        };
        let name = String::from_utf8_lossy(called).trim().to_string();
        let Some(id) = self.world.find(called) else {
            return self.no(format!("CALL of {name}, which is not among the given programs"));
        };
        let interfaces = self.interfaces.clone();
        let to = &interfaces[id];
        if !to.ir.local.is_empty() {
            return self.no(format!("CALL of {name}, which has a LOCAL-STORAGE SECTION"));
        }
        if to.ir.is_initial && !to.ir.files.is_empty() {
            return self.no(format!("CALL of {name}, which is INITIAL and has files"));
        }
        if otherwise.is_some() {
            let phrase = s.child_named("onException").or_else(|| s.child_named("onOverflow"));
            if phrase.is_some_and(|p| !all_named(&p, &["notOnException"]).is_empty()) {
                return self.no("NOT ON EXCEPTION after a DISPLAY");
            }
            self.note(format!("what to do if {name} cannot be called is left out, as it is always there"));
        }
        let needed = to.parameters.iter().rposition(|p| p.name.is_some()).map_or(0, |n| n + 1);
        if arguments.len() < needed {
            return self.no(format!("CALL of {name} with {} of the {needed} items which it uses", arguments.len()));
        }

        // What BY CONTENT copies.
        let copies: Vec<(&Place, &Operand)> = self
            .operations(s)
            .into_iter()
            .filter_map(|o| match o {
                Operation::Move { from, to } => Some((&to[0], from)),
                _ => None,
            })
            .collect();
        let copy_of = |p: &Place| copies.iter().find(|c| p.item.is_none() && c.0.address == p.address).map(|c| c.1);
        let passed: Vec<(&Place, &Parameter)> =
            arguments.iter().zip(&to.parameters).map(|(a, p)| (&a.place, p)).filter(|(_, p)| p.name.is_some()).collect();
        for (i, (a, x)) in passed.iter().enumerate() {
            for (b, y) in &passed[i + 1..] {
                let are_shared = copy_of(a).is_none() && copy_of(b).is_none() && self.can_overlap(a, b);
                if are_shared && (x.changes || y.changes) {
                    return self.no(format!("CALL with {} and {}, which can be the same storage", a.name, b.name));
                }
            }
        }

        let class = self.world.classes[id].clone();
        let mut object = format!("{class}.program");
        if !passed.is_empty() || self.world.uses_return_code {
            object = self.method.names.add(&names::camel(&name));
            self.method.line(format!("{class} {object} = {class}.program;"));
        }
        for (a, p) in &passed {
            let code = match copy_of(a) {
                Some(Operand::Item(from)) => self.pass(id, p, from, &object)?,
                Some(from) => {
                    let text = self.text(from, 1)?;
                    self.give(id, p, a, text, &object)?
                }
                None => self.pass(id, p, a, &object)?,
            };
            self.method.line(code + ";");
        }
        self.method.line(format!("{object}.run();"));
        if self.world.uses_return_code {
            self.uses_return_code = true;
            self.method.line(format!("returnCode = {object}.returnCode;"));
        }
        for (a, p) in &passed {
            if p.changes && copy_of(a).is_none() {
                let code = self.take_back(id, p, a, &object)?;
                self.method.line(code + ";");
            }
        }
        if to.ir.is_initial {
            self.method.line(format!("{class}.program = new {class}();"));
        }
        Ok(self.phrase(body(s, "notOnException").as_ref()))
    }

    /// Whether two places can be the same storage, whatever their subscripts
    /// are.
    pub fn can_overlap(&self, a: &Place, b: &Place) -> bool {
        overlaps(&self.extent(a), &self.extent(b))
    }

    /// All which it can be, whatever its subscripts are: the whole table.
    fn extent(&self, p: &Place) -> Place {
        let mut out = Place { subscripts: Vec::new(), ..p.clone() };
        let Some(item) = p.item.filter(|_| !p.subscripts.is_empty()) else { return out };
        let items = &self.program.items;
        let table = self.fields.chain(self.program, item).into_iter().find(|&i| items[i].occurs.is_some());
        if let (Some(table), Some(inner)) = (table.and_then(|t| items[t].layout), items[item].layout) {
            out.address = p.address + table.offset as usize - inner.offset as usize;
            out.size = (table.size * table.occurrences) as usize;
        }
        out
    }

    /// Gives the parameter what is in an item.
    fn pass(&mut self, id: usize, p: &Parameter, a: &Place, object: &str) -> Result<String> {
        // BY CONTENT has a number as its characters.
        let number = a.item.and_then(|i| number_of_item(self.program, i)).filter(|_| a.part.is_none());
        let a = &match number {
            Some(n) => Place { kind: Rc::new(Kind::Number(n)), ..a.clone() },
            None => a.clone(),
        };
        if is_same_number(&self.interfaces[id], p, a) {
            let name = p.name.as_ref().expect("a parameter which is used");
            return Ok(assigned(&format!("{object}.{name}"), &self.path(a)?));
        }
        let text = self.bytes_of(a)?;
        self.give(id, p, a, text, object)
    }

    /// Gives the parameter these characters.
    fn give(&mut self, id: usize, p: &Parameter, a: &Place, text: Text, object: &str) -> Result<String> {
        let interfaces = self.interfaces.clone();
        let there = interfaces[id].program;
        let i = &there.items[p.item];
        let size = p.size;
        let cobol = i.name.as_deref().unwrap_or_default();
        if size > text.size {
            return self.no(format!("CALL with {}, which is shorter than {cobol}", a.name));
        }
        let code = if size < text.size { format!("Cobol.part({}, {}, 1, {size})", text.code, text.size) } else { text.code };
        let target = format!("{object}.{}", p.name.as_ref().expect("a parameter which is used"));
        if p.is_area {
            return Ok(format!("{target}.set({code})"));
        }
        if i.is_group() {
            self.demands.push((id, p.item, true));
            return Ok(format!("{target}.set({code})"));
        }
        let code = match number_of_item(there, p.item) {
            None => Some(code),
            Some(n) => decoded(&n, size, &code),
        };
        code.map_or_else(|| self.no(format!("{cobol} as a parameter")), |code| Ok(assigned(&target, &code)))
    }

    /// Gives an item what the program left in the parameter.
    fn take_back(&mut self, id: usize, p: &Parameter, a: &Place, object: &str) -> Result<String> {
        let interfaces = self.interfaces.clone();
        let there = interfaces[id].program;
        let i = &there.items[p.item];
        let size = p.size;
        let source = format!("{object}.{}", p.name.as_ref().expect("a parameter which is used"));
        if is_same_number(&interfaces[id], p, a) {
            return Ok(assigned(&self.path(a)?, &source));
        }
        if a.part.is_some() {
            return self.no(format!("CALL with a part of {}, which the program changes", a.name));
        }
        // As for other texts, the spaces at the end are only for groups.
        let is_group = a.item.is_some_and(|i| self.program.items[i].is_group());
        let keeps_all = size < a.size || is_group || number_of(a).is_some();
        let code = if i.is_group() || p.is_area {
            if !p.is_area {
                self.demands.push((id, p.item, false));
            }
            let full = format!("{source}.text()");
            if keeps_all { full } else { format!("Cobol.strip({full})") }
        } else {
            match number_of_item(there, p.item) {
                None => source,
                Some(n) => match encoded(&n, &source) {
                    Some(code) => code,
                    None => return self.no(format!("{} as a parameter", i.name.as_deref().unwrap_or_default())),
                },
            }
        };
        if size < a.size {
            let old = self.bytes_of(a)?.code;
            let all = format!("Cobol.replace({old}, {}, 1, {size}, {code})", a.size);
            return self.put_bytes(a, &all);
        }
        self.put_bytes(a, &code)
    }

    pub fn cancel(&mut self, s: &Rc<Tree>) -> Result<()> {
        let interfaces = self.interfaces.clone();
        for o in self.operations(s) {
            let Operation::Cancel { programs } = o else { return unsupported(s) };
            for p in programs {
                let id = match p {
                    Operand::Text(name) => self.world.find(name),
                    _ => None,
                };
                let Some(id) = id else { return unsupported(s) };
                let name = &interfaces[id].ir.name;
                if id == self.id || self.world.reached[id].contains(&self.id) {
                    return self.no(format!("CANCEL of {name}, which can be active here"));
                }
                if !interfaces[id].ir.files.is_empty() {
                    return self.no(format!("CANCEL of {name}, which has files"));
                }
                let class = &self.world.classes[id];
                let line = format!("{class}.program = new {class}();");
                self.method.line(line);
            }
        }
        Ok(())
    }
}

/// Whether both are stored in the same way, so that the value is enough.
fn is_same_number(to: &Interface, p: &Parameter, a: &Place) -> bool {
    let there = number_of_item(to.program, p.item);
    a.part.is_none() && !p.is_area && there.is_some() && there == number_of(a) && p.size == a.size
}

/// What the program sets, or what others can set for it.
pub(crate) fn changed_places(p: &ir::Program) -> Vec<&Place> {
    let mut out: Vec<&Place> = p.files.iter().flat_map(crate::data::places_of_file).collect();
    for b in &p.blocks {
        for (o, _) in &b.operations {
            out.extend(changed_by(o));
        }
        if let End::Call { arguments, .. } = &b.end {
            out.extend(arguments.iter().map(|a| &a.place));
        }
    }
    out
}

/// Without what files change. Nothing else is translated if it changes
/// something.
pub(crate) fn changed_by(o: &Operation) -> Vec<&Place> {
    match o {
        Operation::Move { to, .. } => to.iter().collect(),
        Operation::Compute { stores, .. } => stores.iter().map(|s| &s.to).collect(),
        Operation::Divide { quotient, remainder, .. } => vec![&quotient.to, remainder],
        Operation::Fill { to, .. } | Operation::Accept { to, .. } => vec![to],
        Operation::String { into, pointer, .. } => std::iter::once(into).chain(pointer).collect(),
        Operation::Unstring { into, pointer, tally, .. } => {
            let fields = into.iter().flat_map(|f| std::iter::once(&f.to).chain(&f.delimiter).chain(&f.count));
            fields.chain(pointer).chain(tally).collect()
        }
        Operation::Tally { phrases, .. } => phrases.iter().map(|p| &p.1).collect(),
        Operation::Replace { item, .. } | Operation::Convert { item, .. } => vec![item],
        _ => Vec::new(),
    }
}
