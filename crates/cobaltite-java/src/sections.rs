//! Parameterized sections of Micro Focus (GUID-5F718DAC of Visual COBOL 9.0): PERFORM with
//! arguments and RETURNING, and sections used as functions.
//!
//! The section is a method as any other. Its parameters, RETURNING item and DECLARE items are
//! fields, as the interpreter has them at fixed places. A PERFORM keeps what they have in local
//! variables of the method which performs, sets the parameters, calls the method, and gives
//! the fields back what they had, as [`Operation::SaveFrame`] and [`Operation::RestoreFrame`]
//! do; so a section can perform itself. The places which the intermediate representation adds
//! for the arguments and for what comes back are local variables too.

use std::collections::{BTreeSet, HashSet};
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::{Address, Area, End, Operand, Operation, Place};
use cobaltite_runtime::Kind;
use cobaltite_semantics::{Definition, ItemId, LocalRole};

use crate::data::{is_text, size_of};
use crate::names::camel;
use crate::numbers::{field_type, Type};
use crate::places::{floating_of, number_of};
use crate::syntax::{nodes, position, unsupported, Result};
use crate::{key, At, Translator};

/// What a field had before a PERFORM, and where it is kept meanwhile.
struct Saved {
    item: ItemId,
    variable: String,
    /// It is a field of its own, which gets the value back as it is; otherwise its bytes.
    is_direct: bool,
}

impl<'a> Translator<'a> {
    /// The sections which a statement uses as functions, innermost first, as the intermediate
    /// representation performs them before the statement. Not those of the statements in it.
    pub fn section_functions(&mut self, s: &Rc<Tree>) -> Result<()> {
        let mut found = Vec::new();
        let mut seen: HashSet<At> = HashSet::from([key(&position(s))]);
        self.invocations_in(s, true, &mut found, &mut seen);
        for node in found {
            self.invoke_section(&node, s)?;
        }
        Ok(())
    }

    fn invocations_in(&self, node: &Rc<Tree>, is_top: bool, out: &mut Vec<Rc<Tree>>, seen: &mut HashSet<At>) {
        if !is_top && matches!(node.name(), Some("statement" | "nestedStatements")) {
            return;
        }
        // As the intermediate representation finds them: the name itself is looked at with its
        // subscripts, which are the arguments.
        let is_name = node.is_node_named("qualifiedDataName") || node.is_node_named("dataName");
        for c in nodes(node) {
            if !(is_name && c.is_node_named("dataName")) {
                self.invocations_in(&c, false, out, seen);
            }
        }
        let can_be = is_name || node.is_node_named("functionWithoutKeyword");
        let performs = can_be && self.operations(node).iter().any(|o| matches!(o, Operation::SaveFrame(_)));
        if performs && seen.insert(key(&position(node))) {
            out.push(node.clone());
        }
    }

    /// Whether a PERFORM is one of a parameterized section.
    pub fn performs_section(&self, s: &Rc<Tree>) -> bool {
        self.operations(s).iter().any(|o| matches!(o, Operation::SaveFrame(_)))
    }

    /// The operations which the intermediate representation has for a PERFORM of a
    /// parameterized section, at `node`: the arguments, SaveFrame, the parameters, then
    /// after the section what comes back, RestoreFrame and where the value goes.
    pub fn invoke_section(&mut self, node: &Rc<Tree>, s: &Rc<Tree>) -> Result<()> {
        let operations = self.operations(node);
        let ends = self.ends.get(&key(&position(node))).cloned().unwrap_or_default();
        let Some(section) = ends.iter().find_map(|e| match e {
            End::Perform { last, .. } => Some(*last),
            _ => None,
        }) else {
            return unsupported(node);
        };
        let Some(save) = operations.iter().position(|o| matches!(o, Operation::SaveFrame(_))) else { return unsupported(node) };
        let mut at = save + 1;
        while let Some(&o) = operations.get(at) {
            let is_parameter = match o {
                Operation::Move { to, .. } => to.len() == 1 && to[0].item.is_some(),
                Operation::Point { .. } => true,
                _ => false,
            };
            if !is_parameter {
                break;
            }
            at += 1;
        }
        // The arguments are computed first, each into a place of its own. Those operations are
        // at the arguments, or at the default value in the header of the section.
        let mut declared = HashSet::new();
        let mut arguments: Vec<&'a Operation> = operations[..save].to_vec();
        for &o in &operations[save + 1..at] {
            let from = match o {
                Operation::Move { from: Operand::Item(p), .. } => p,
                Operation::Point { at: Address::Of(p), .. } => p,
                _ => continue,
            };
            if from.item.is_none() {
                arguments.extend(self.temporary_writes.get(&from.address).into_iter().flatten().copied());
            }
        }
        for o in arguments {
            self.declare_temporaries(o, &mut declared)?;
            self.operation(o, s)?;
        }
        let saved = self.save_locals(section)?;
        // BY REFERENCE and BY CONTENT: the parameter is where its pointer says. Java gives it a
        // copy, and BY REFERENCE copies it back after the section.
        let mut shared: Vec<(ItemId, &'a Place)> = Vec::new();
        for &o in &operations[save + 1..at] {
            match o {
                Operation::Point { to, at: Address::Of(argument) } if to.len() == 1 => {
                    let parameter = self.parameter_at(section, &to[0])?;
                    self.check_shared(section, parameter, argument, &shared)?;
                    let code = self.copied(argument, parameter)?;
                    self.method.line(code + ";");
                    shared.push((parameter, argument));
                }
                Operation::Point { .. } => return unsupported(node),
                _ => self.operation(o, s)?,
            }
        }
        if let Some(call) = self.call(self.span(section)) {
            self.method.line(call);
        }
        // A copy BY CONTENT is a place without an item, which nothing reads again.
        for &(parameter, argument) in shared.iter().filter(|(_, a)| a.item.is_some()) {
            let code = self.copied_back(parameter, argument)?;
            self.method.line(code + ";");
        }
        for &o in &operations[at..] {
            match o {
                Operation::RestoreFrame(_) => self.restore_locals(&saved)?,
                _ => {
                    self.declare_temporaries(o, &mut declared)?;
                    self.operation(o, s)?;
                }
            }
        }
        Ok(())
    }

    /// A local variable for each place without an item which `o` sets, unless this PERFORM
    /// already has one.
    fn declare_temporaries(&mut self, o: &Operation, declared: &mut HashSet<usize>) -> Result<()> {
        let targets: Vec<&Place> = match o {
            Operation::Move { to, .. } => to.iter().collect(),
            Operation::Compute { stores, .. } => stores.iter().map(|s| &s.to).collect(),
            _ => return Ok(()),
        };
        for p in targets.into_iter().filter(|p| p.item.is_none() && p.area == Area::Own) {
            if !declared.insert(p.address) {
                continue;
            }
            let (java, first) = match number_of(p) {
                _ if floating_of(p).is_some() => return self.no(format!("a parameter in floating point, as {}", p.name)),
                Some(n) => match field_type(&n, p.size) {
                    Some((Type::Big, _)) => ("BigDecimal".to_string(), "BigDecimal.ZERO".to_string()),
                    Some((kind, _)) => (kind.name().to_string(), "0".to_string()),
                    None => return self.no(format!("the PICTURE of {}", p.name)),
                },
                None if matches!(&*p.kind, Kind::Text) => ("String".to_string(), format!("\" \".repeat({})", p.size)),
                None => return self.no(format!("an argument of this kind for {}", p.name)),
            };
            let name = self.method.names.add(&java_name(&p.name));
            self.method.line(format!("{java} {name} = {first};"));
            self.temporaries.insert(p.address, name);
        }
        Ok(())
    }

    /// The fields of the parameters, RETURNING item and DECLARE items of a section and of its
    /// paragraphs, kept in local variables.
    fn save_locals(&mut self, section: usize) -> Result<Vec<Saved>> {
        let program = self.program;
        let procedures = &program.procedures;
        let in_section = |b: usize| b == section || procedures[b].section == Some(section);
        let items: Vec<ItemId> = program.locals.iter().filter(|l| l.block.is_some_and(in_section)).map(|l| l.item).collect();
        let mut out = Vec::new();
        for item in items {
            // Only those which Java has.
            if !self.fields.names.contains_key(&item) && !self.fields.areas.is_member(item) {
                continue;
            }
            let i = &program.items[item];
            let place = self.place_of_item(item);
            let direct = self.direct_type(item);
            let variable = self.method.names.add(&camel(&format!("SAVED-{}", i.name.as_deref().unwrap_or("FILLER"))));
            let is_direct = direct.is_some();
            match direct {
                Some(java) => {
                    let path = self.path(&place)?;
                    self.method.line(format!("{java} {variable} = {path};"));
                }
                None => {
                    let text = self.bytes_of(&place)?;
                    self.method.line(format!("String {variable} = {};", text.full));
                }
            }
            out.push(Saved { item, variable, is_direct });
        }
        Ok(out)
    }

    /// The type of the field of an item, if it is a field of its own which has the value as it is.
    fn direct_type(&self, item: ItemId) -> Option<String> {
        let i = &self.program.items[item];
        if i.is_group() || i.occurs.is_some() || self.fields.areas.is_member(item) || self.is_accessor(item) {
            return None;
        }
        match self.format(item).and_then(|n| n.java(size_of(i))) {
            Some(java) => Some(java.to_string()),
            None if is_text(i) => Some("String".to_string()),
            None => None,
        }
    }

    fn restore_locals(&mut self, saved: &[Saved]) -> Result<()> {
        for s in saved {
            let place = self.place_of_item(s.item);
            if s.is_direct {
                let path = self.path(&place)?;
                self.method.line(format!("{path} = {};", s.variable));
            } else {
                self.note_numbers(&place);
                let code = self.put_bytes(&place, &s.variable)?;
                self.method.line(code + ";");
            }
        }
        Ok(())
    }
}

/// A name for a local variable from one such as "(argument)".
fn java_name(name: &str) -> String {
    let plain: String = name.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    if plain.is_empty() { "value".into() } else { plain }
}

impl<'a> Translator<'a> {
    /// The parameter BY REFERENCE of a section whose pointer this is.
    fn parameter_at(&self, section: usize, pointer: &Place) -> Result<ItemId> {
        let based = self.ir.based.iter().find(|b| b.pointer.area == pointer.area && b.pointer.address == pointer.address);
        let Some(based) = based else { return self.no("a pointer which is not that of a parameter") };
        let program = self.program;
        let found = program.locals.iter().find(|l| {
            l.block == Some(section)
                && matches!(l.role, LocalRole::Parameter { .. })
                && program.items[l.item].name.as_deref() == Some(based.name.as_str())
        });
        match found {
            Some(l) => Ok(l.item),
            None => self.no(format!("the parameter {} of {}", based.name, program.procedures[section].name)),
        }
    }

    /// Java gives the section a copy of what is passed BY REFERENCE, which is the same only if
    /// nothing else in what the section executes uses it by its own name, and it is passed once.
    fn check_shared(&mut self, section: usize, parameter: ItemId, argument: &Place, shared: &[(ItemId, &Place)]) -> Result<()> {
        let program = self.program;
        let name = &program.procedures[section].name;
        let size = size_of(&program.items[parameter]);
        if argument.size != size || argument.part.is_some() || argument.cut.is_some() {
            let text = format!("{} passed to {name} with another length than the parameter has", argument.name);
            return self.no(text);
        }
        let Some(item) = argument.item else { return Ok(()) };
        let record = self.record_of(item);
        if shared.iter().any(|(_, a)| a.item.is_some_and(|i| self.record_of(i) == record)) {
            return self.no(format!("{} passed BY REFERENCE twice to {name}", argument.name));
        }
        for u in self.units_of_section(section) {
            let unit = self.units[u].node.clone();
            for (n, d) in &program.references {
                let used = match *d {
                    Definition::Item(i) => i,
                    Definition::Condition(c) => program.conditions[c].item,
                    _ => continue,
                };
                if self.record_of(used) == record && is_inside(n, &unit) {
                    let text = format!(
                        "{} passed BY REFERENCE to {name}, which also uses it by its name: in Java the section has a copy of it",
                        argument.name
                    );
                    return self.no(text);
                }
            }
        }
        Ok(())
    }

    fn record_of(&self, mut item: ItemId) -> ItemId {
        while let Some(p) = self.program.items[item].parent {
            item = p;
        }
        item
    }

    /// The units which a PERFORM of a section can execute: its own, those which they perform,
    /// also as functions, and so on.
    fn units_of_section(&self, section: usize) -> BTreeSet<usize> {
        let (first, last) = self.span(section);
        let mut out: BTreeSet<usize> = (first..=last).collect();
        let mut todo: Vec<usize> = out.iter().copied().collect();
        while let Some(u) = todo.pop() {
            let node = self.units[u].node.clone();
            let mut found: Vec<usize> = self.reached_from(&node, u).into_iter().collect();
            for (n, d) in &self.program.references {
                if let Definition::Procedure(p) = *d {
                    if is_inside(n, &node) {
                        let (a, b) = self.span(p);
                        found.extend(a..=b);
                    }
                }
            }
            for f in found {
                if out.insert(f) {
                    todo.push(f);
                }
            }
        }
        out
    }

    /// The parameter gets what is passed.
    fn copied(&mut self, from: &Place, parameter: ItemId) -> Result<String> {
        let to = self.place_of_item(parameter);
        self.copy(from, &to)
    }

    /// What is passed BY REFERENCE gets what the parameter has.
    fn copied_back(&mut self, parameter: ItemId, to: &Place) -> Result<String> {
        let from = self.place_of_item(parameter);
        self.copy(&from, to)
    }

    /// The bytes, or the value of a field of the same type.
    fn copy(&mut self, from: &Place, to: &Place) -> Result<String> {
        let same = match (from.item, to.item) {
            (Some(a), Some(b)) => {
                let (ta, tb) = (self.direct_type(a), self.direct_type(b));
                ta.is_some() && ta == tb && format!("{:?}", self.format(a)) == format!("{:?}", self.format(b))
            }
            _ => false,
        };
        if same {
            return Ok(format!("{} = {}", self.path(to)?, self.path(from)?));
        }
        let text = self.bytes_of(from)?;
        self.note_numbers(to);
        self.put_bytes(to, &text.full)
    }
}

/// Whether `node` is `around` or in it.
fn is_inside(node: &Rc<Tree>, around: &Rc<Tree>) -> bool {
    std::iter::successors(Some(node.clone()), |n| n.parent()).any(|n| Rc::ptr_eq(&n, around))
}
