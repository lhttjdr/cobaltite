//! Parameterized sections of Micro Focus (GUID-5F718DAC of Visual COBOL 9.0): PERFORM with
//! arguments and RETURNING, and sections used as functions.
//!
//! The section is a method as any other. Its parameters, RETURNING item and DECLARE items are
//! fields, as the interpreter has them at fixed places. A PERFORM keeps what they have in local
//! variables of the method which performs, sets the parameters, calls the method, and gives
//! the fields back what they had, as [`Operation::SaveFrame`] and [`Operation::RestoreFrame`]
//! do; so a section can perform itself. The places which the intermediate representation adds
//! for the arguments and for what comes back are local variables too. A parameter BY REFERENCE
//! is a `Cobol.Area` which shares the storage of the argument, which is one as well, until its
//! frame is given back; one BY CONTENT gets a copy.

use std::collections::HashSet;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_ir::{Address, Area, End, Operand, Operation, Place};
use cobaltite_runtime::Kind;
use cobaltite_semantics::{ItemId, LocalRole};

use crate::data::{is_text, size_of};
use crate::names::camel;
use crate::numbers::{field_type, storage, Type};
use crate::places::{floating_of, number_of};
use crate::stored::Format;
use crate::syntax::{nodes, position, unsupported, Result};
use crate::{key, At, Translator};

/// What a field had before a PERFORM, and where it is kept meanwhile.
struct Saved {
    item: ItemId,
    variable: String,
    how: Kept,
}

/// How what a field had is kept.
enum Kept {
    /// It is a field of its own, which gets the value back as it is.
    Direct,
    /// Its bytes.
    Bytes,
    /// It is an area, which can be the storage of an argument: where it is, and its bytes.
    Area(String),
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
        let performs = can_be && self.performs_section(node);
        if performs && seen.insert(key(&position(node))) {
            out.push(node.clone());
        }
    }

    /// Not the count of a PERFORM with TIMES, which is a variable of its method in Java.
    fn keeps_locals(&self, o: &Operation) -> bool {
        matches!(o, Operation::SaveFrame(n) if !self.ir.count_frames.contains(n))
    }

    /// Whether a PERFORM is one of a parameterized section.
    pub fn performs_section(&self, s: &Rc<Tree>) -> bool {
        self.operations(s).iter().any(|o| self.keeps_locals(o))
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
        let Some(save) = operations.iter().position(|o| self.keeps_locals(o)) else { return unsupported(node) };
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
            self.defined_before_part(o)?;
            self.operation(o, s)?;
        }
        let saved = self.save_locals(section)?;
        // BY REFERENCE: the parameter is the storage of the argument, which is where its pointer
        // says. BY CONTENT gives it a copy, a place without an item, which nothing reads again.
        for &o in &operations[save + 1..at] {
            match o {
                Operation::Point { to, at: Address::Of(argument) } if to.len() == 1 => {
                    let parameter = self.parameter_at(section, &to[0])?;
                    let code = match argument.item {
                        Some(item) => self.shared_with(section, parameter, item, argument)?,
                        None if self.is_section_parameter_addressed(self.record_of(parameter)) => self.copied_with_address(section, parameter, argument)?,
                        None => self.copied(argument, parameter)?,
                    };
                    self.method.line(code + ";");
                }
                Operation::Point { .. } => return unsupported(node),
                _ => self.operation(o, s)?,
            }
        }
        if let Some(call) = self.call_procedure(section) {
            self.method.line(call);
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

    /// [MF] TRUNC"ACU": whether a place is the packed number through which a MOVE to COMP-5 goes (`cut_numbers` of cobaltite-ir), a local variable here.
    fn is_cut_number(&self, p: &Place) -> bool {
        let is_hidden = p.item.is_none() && p.area == Area::Own && !cobaltite_ir::held::is_held_item(p) && p.name != cobaltite_ir::RETURN_CODE_NUMBER;
        self.ir.rules.cuts_comp_5_moves && is_hidden && number_of(p).is_some_and(|n| n.repr == cobaltite_runtime::Repr::Packed)
    }

    /// The local variables for the number which goes to a RETURN-CODE whose size is not told, for the packed numbers of TRUNC"ACU", and for the
    /// results of a function which its receivers get one by one.
    pub(crate) fn declare_number_for_return_code(&mut self, o: &Operation) -> Result<()> {
        let is_it = |p: &Place| p.name == cobaltite_ir::RETURN_CODE_NUMBER || p.name == cobaltite_ir::held::RESULT_HELD || self.is_cut_number(p);
        let is_set = match o {
            Operation::Move { to, .. } => to.iter().any(is_it),
            Operation::Compute { stores, .. } => stores.iter().any(|s| is_it(&s.to)),
            _ => false,
        };
        if is_set { self.declare_temporaries(o, &mut HashSet::new()) } else { Ok(()) }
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
                // The digits alone, where the picture has P.
                Some(n) => match field_type(&storage(n), p.size, false) {
                    Some((Type::Big, _)) => ("BigDecimal".to_string(), "BigDecimal.ZERO".to_string()),
                    Some((kind, _)) => (kind.name().to_string(), "0".to_string()),
                    None => return self.no(format!("the PICTURE of {}", p.name)),
                },
                None if matches!(&*p.kind, Kind::Text | Kind::RightText) => ("String".to_string(), format!("\" \".repeat({})", p.size)),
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
            let area = self.fields.areas.with(item).filter(|a| a.first == item).map(|a| a.name.clone());
            let how = match (area, direct) {
                (Some(area), _) => {
                    self.method.line(format!("Object {variable} = {area}.saved();"));
                    Kept::Area(area)
                }
                (None, Some(java)) => {
                    let path = self.path(&place)?;
                    self.method.line(format!("{java} {variable} = {path};"));
                    Kept::Direct
                }
                (None, None) => {
                    let text = self.bytes_of(&place)?;
                    self.method.line(format!("String {variable} = {};", text.full));
                    Kept::Bytes
                }
            };
            out.push(Saved { item, variable, how });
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
            match &s.how {
                Kept::Area(area) => self.method.line(format!("{area}.restore({});", s.variable)),
                Kept::Direct => {
                    let path = self.path(&place)?;
                    self.method.line(format!("{path} = {};", s.variable));
                }
                Kept::Bytes => {
                    self.note_numbers(&place);
                    let code = self.put_bytes(&place, &s.variable)?;
                    self.method.line(code + ";");
                }
            }
        }
        Ok(())
    }
}

impl Translator<'_> {
    /// The parameters BY REFERENCE of parameterized sections, and the records which are passed
    /// to them, which are areas so that the parameter is the storage of the argument.
    pub(crate) fn shared_by_sections(&self) -> Vec<ItemId> {
        let mut out = Vec::new();
        for (o, _) in self.ir.blocks.iter().flat_map(|b| &b.operations) {
            let Operation::Point { to, at: Address::Of(argument) } = o else { continue };
            let [pointer] = &to[..] else { continue };
            let based = self.ir.based.iter().find(|b| b.pointer.area == pointer.area && b.pointer.address == pointer.address);
            let Some(based) = based.filter(|b| self.is_section_parameter(b.records[0])) else { continue };
            if let Some(item) = argument.item {
                out.push(crate::areas::first_of(self.program, based.records[0]));
                out.push(crate::areas::first_of(self.program, self.record_of(item)));
            } else if self.is_section_parameter_addressed(based.records[0]) {
                // A copy whose address is used: the parameter is the storage of the copy.
                out.push(crate::areas::first_of(self.program, based.records[0]));
            }
        }
        out.sort_unstable();
        out.dedup();
        out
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

    /// The parameter BY REFERENCE becomes the storage of the argument, until the frame which
    /// `save_locals` kept is given back, as the interpreter has the parameter where its pointer
    /// says. So the section sees what it changes by the name of the argument as well, also when
    /// the same record is passed twice, or the argument is longer.
    fn shared_with(&mut self, section: usize, parameter: ItemId, item: ItemId, argument: &Place) -> Result<String> {
        let program = self.program;
        let size = size_of(&program.items[parameter]);
        // [MF] How much there is behind a part which can go beyond its item is looked at when the section is performed.
        let is_beyond = argument.part.as_ref().is_some_and(|part| part.can_leave_item);
        if argument.cut.is_some() {
            return self.no(format!("{} passed to {}, as its length depends on an item", argument.name, program.procedures[section].name));
        }
        if argument.size < size && !is_beyond {
            let name = &program.procedures[section].name;
            return self.no(format!("{} passed to {name}, which is shorter than the parameter", argument.name));
        }
        let Some(area) = self.fields.areas.with(parameter).map(|a| a.name.clone()) else {
            return self.no(format!("the parameter {} of {}, which is not in an area", program.items[parameter].name.as_deref().unwrap_or("FILLER"), program.procedures[section].name));
        };
        let storage = self.area_of(item, argument)?;
        if self.is_section_parameter_addressed(self.record_of(parameter)) {
            let (first, size) = self.piece_code(item)?;
            let share = if is_beyond { "shareFrom" } else { "shareWith" };
            return Ok(format!("Cobol.{share}({area}, {storage}, {first}, {size})"));
        }
        if is_beyond || self.sections_pass_behind() {
            let (first, size) = self.piece_behind(item, argument)?;
            let share = if is_beyond { "shareFrom" } else { "shareWith" };
            return Ok(format!("Cobol.{share}({area}, {storage}, {first}, {size})"));
        }
        Ok(format!("{area}.shareWith({storage})"))
    }

    /// A copy BY CONTENT for a parameter whose address is used. As in the interpreter, the copy
    /// of each argument is a piece of storage of its own, the same each time.
    fn copied_with_address(&mut self, section: usize, parameter: ItemId, argument: &Place) -> Result<String> {
        let program = self.program;
        let size = size_of(&program.items[parameter]);
        let Some(area) = self.fields.areas.with(parameter).filter(|a| a.first == parameter).map(|a| a.name.clone()) else {
            return self.no(format!("the parameter {} of {}, which is not in an area", program.items[parameter].name.as_deref().unwrap_or("FILLER"), program.procedures[section].name));
        };
        if argument.size < size {
            return self.no(format!("{} passed to {}, which is shorter than the parameter", argument.name, program.procedures[section].name));
        }
        let text = self.bytes_of(argument)?;
        let key = format!("{}:{}", self.world.classes[self.id], argument.address);
        Ok(format!("Cobol.shareWith({area}, Cobol.copyAt(\"{key}\", {n}, {}), 0, {n})", text.full, n = argument.size))
    }

    /// The parameter gets what is passed.
    fn copied(&mut self, from: &Place, parameter: ItemId) -> Result<String> {
        let to = self.place_of_item(parameter);
        self.copy(from, &to)
    }

    /// The bytes, or the value of a field of the same type.
    fn copy(&mut self, from: &Place, to: &Place) -> Result<String> {
        let same = match (from.item, to.item) {
            (Some(a), Some(b)) => {
                let (ta, tb) = (self.direct_type(a), self.direct_type(b));
                ta.is_some() && ta == tb && self.format(a).map(Format::kind) == self.format(b).map(Format::kind)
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
