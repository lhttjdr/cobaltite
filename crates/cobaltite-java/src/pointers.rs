//! Pointers to data: USAGE POINTER, ADDRESS OF and SET ADDRESS OF.
//!
//! Java has no addresses. A pointer is a `Cobol.Pointer`, which has the `Cobol.Area` of a
//! record and a place in it, so the record of which a program takes an address is in a
//! `Cobol.Area`, and so is one which is where a pointer says: that is `Cobol.Area.unset` until
//! SET ADDRESS OF gives it storage. What Java cannot do is to show an address as a number, or
//! put it into bytes: DISPLAY of a pointer, a MOVE of it, a group with one used as a whole, or
//! comparing which address is lower. The rules of Micro Focus allow none of these.

use std::collections::HashSet;

use cobaltite_ir::{Address, Expression, Place, Pointers, Relation};
use cobaltite_runtime::Kind;
use cobaltite_semantics::{ItemId, LocalRole, Section, Usage};

use crate::data::size_of;
use crate::syntax::Result;
use crate::Translator;

impl<'a> Translator<'a> {
    /// The records which are where a pointer says, except the parameters BY REFERENCE of
    /// parameterized sections, which are copies (see `sections.rs`).
    pub fn based_records(&self) -> HashSet<ItemId> {
        self.ir.based.iter().map(|b| b.record).filter(|&r| !self.is_section_parameter(r)).collect()
    }

    fn is_section_parameter(&self, record: ItemId) -> bool {
        self.program.locals.iter().any(|l| l.item == record && matches!(l.role, LocalRole::Parameter { .. }))
    }

    /// Refuses the address of a parameter, which Java has as a copy of the argument, or shares
    /// with it only for one call.
    fn check_not_parameter(&mut self, record: ItemId) -> Result<()> {
        let name = self.program.items[record].name.clone().unwrap_or_default();
        if self.is_section_parameter(record) {
            return self.no(format!("the address of {name}, a parameter of a parameterized section, which Java has as a copy"));
        }
        if self.ir.based.iter().any(|b| b.record == record && b.parameter.is_some()) {
            return self.no(format!("the address of {name}, a parameter of the program, which Java has as a copy or shares only for a call"));
        }
        Ok(())
    }

    /// The records of which the program takes an address, and those which are where a pointer
    /// says: they are in a `Cobol.Area`.
    pub fn pointed_records(&self) -> HashSet<ItemId> {
        let mut out = self.based_records();
        out.extend(addressed_records(self.program, self.ir));
        out
    }

    pub(crate) fn record_of(&self, mut item: ItemId) -> ItemId {
        while let Some(p) = self.program.items[item].parent {
            item = p;
        }
        item
    }

    /// The record whose address this pointer of the intermediate representation has.
    fn based_at(&self, p: &Place) -> Option<ItemId> {
        if p.item.is_some() || !matches!(&*p.kind, Kind::Pointer(_)) {
            return None;
        }
        self.ir.based.iter().find(|b| b.pointer.area == p.area && b.pointer.address == p.address).map(|b| b.record)
    }

    /// The field of the `Cobol.Area` of a record.
    fn area_name(&mut self, record: ItemId) -> Result<String> {
        match self.fields.areas.with(record) {
            Some(a) => Ok(a.name.clone()),
            None => {
                let name = self.program.items[record].name.clone().unwrap_or_default();
                self.no(format!("the address of {name}, whose record is not in an area"))
            }
        }
    }

    fn is_pointer_item(&self, p: &Place) -> bool {
        p.item.is_some_and(|i| self.program.items[i].usage == Usage::Pointer) && matches!(&*p.kind, Kind::Pointer(_))
    }

    /// The `Cobol.Pointer` which an address is.
    pub fn pointer_value(&mut self, a: &Address) -> Result<String> {
        match a {
            Address::Null => Ok("Cobol.Pointer.NULL".into()),
            Address::Of(p) => {
                let Some(item) = p.item else { return self.no(format!("the address of {}", p.name)) };
                self.check_not_parameter(self.record_of(item))?;
                let area = self.area_of(item, p)?;
                Ok(format!("Cobol.Pointer.of({area})"))
            }
            Address::In(p) => match self.based_at(p) {
                Some(record) => {
                    self.check_not_parameter(record)?;
                    Ok(format!("Cobol.Pointer.of({})", self.area_name(record)?))
                }
                None if self.is_pointer_item(p) => self.path(p),
                None => self.no(format!("the pointer {}", p.name)),
            },
            Address::Program(_) => self.no("pointers to programs"),
        }
    }

    /// SET pointers, or SET ADDRESS OF.
    pub fn point(&mut self, to: &[Place], at: &Address) -> Result<()> {
        let value = self.pointer_value(at)?;
        for t in to {
            if let Some(record) = self.based_at(t) {
                self.check_not_parameter(record)?;
                let area = self.area_name(record)?;
                self.method.line(format!("{area}.pointTo({value});"));
            } else if self.is_pointer_item(t) {
                let path = self.path(t)?;
                self.method.line(format!("{path} = {value};"));
            } else {
                return self.no(format!("SET of {}", t.name));
            }
        }
        Ok(())
    }

    /// SET UP BY or DOWN BY. Micro Focus keeps a pointer in the record which it points into.
    pub fn point_by(&mut self, pointer: &Place, by: &Expression) -> Result<()> {
        if !self.is_pointer_item(pointer) {
            return self.no(format!("SET UP BY of {}", pointer.name));
        }
        let n = self.number(by)?;
        if n.scale != 0 {
            return self.no(format!("SET {} UP BY a number with decimals", pointer.name));
        }
        let by = match n.kind {
            crate::numbers::Type::Big => format!("{}.longValueExact()", n.primary()),
            _ => n.code,
        };
        let within = self.ir.rules.pointers == Pointers::MicroFocus;
        let path = self.path(pointer)?;
        let name = crate::texts::quoted(pointer.name.as_bytes());
        self.method.line(format!("{path} = {path}.up({by}, {name}, {within});"));
        Ok(())
    }

    /// A comparison of addresses: Java can only tell whether they are the same.
    /// The test whether they are the same, and whether the relation is NOT EQUAL.
    pub fn addresses_test(&mut self, a: &Address, relation: Relation, b: &Address) -> Result<(String, bool)> {
        let negated = match relation {
            Relation::Equal => false,
            Relation::NotEqual => true,
            _ => return self.no("comparing which address is lower"),
        };
        let (a, b) = (self.pointer_value(a)?, self.pointer_value(b)?);
        Ok((format!("Cobol.Pointer.same({a}, {b})"), negated))
    }

    /// The area of the part of an item which is where a pointer says, as only that part has to be
    /// in the storage there.
    pub fn based_part(&mut self, p: &Place) -> Result<Option<String>> {
        let Some(item) = p.item.filter(|_| p.part.is_some() && p.cut.is_none() && p.slides.is_none()) else { return Ok(None) };
        let is_number = crate::data::number_of_item(self.program, item).is_some() || crate::places::number_of(p).is_some();
        if is_number || !self.based_records().contains(&self.record_of(item)) {
            return Ok(None);
        }
        self.area_of(item, p).map(Some)
    }

    /// Whether INITIALIZE of a group makes its pointers NULL: not for IBM, and for Micro Focus
    /// only with INITPTR, as in the IR.
    pub fn initializes_pointers(&self) -> bool {
        match self.ir.rules.pointers {
            Pointers::Ibm => false,
            Pointers::MicroFocus => self.program.initializes_pointers,
            _ => true,
        }
    }

    /// The first value of a pointer, from its bytes.
    pub fn first_pointer(&self, bytes: &[u8]) -> String {
        let little = self.ir.rules.has_little_pointers();
        let number = if little {
            bytes.iter().rev().fold(0u64, |n, &b| n << 8 | b as u64)
        } else {
            bytes.iter().fold(0u64, |n, &b| n << 8 | b as u64)
        };
        match number {
            0 => "Cobol.Pointer.NULL".into(),
            n => format!("Cobol.Pointer.number({}L)", n as i64),
        }
    }

    /// The first value of each occurrence of a pointer item, from the memory of the program.
    pub fn first_pointers(&self, item: ItemId) -> Vec<String> {
        let size = size_of(&self.program.items[item]);
        let base = self.fields.base_of(self.record_of(item));
        let places = self.places_of(item, base);
        let first = |at: Option<usize>| match at.and_then(|a| self.ir.memory.get(a..a + size)) {
            Some(bytes) => self.first_pointer(bytes),
            None => "Cobol.Pointer.NULL".into(),
        };
        places.into_iter().map(|(at, _)| first(at)).collect()
    }
}

fn addresses_in(c: &cobaltite_ir::Condition, add: &mut dyn FnMut(&Address)) {
    use cobaltite_ir::Condition;
    match c {
        Condition::Not(c) => addresses_in(c, add),
        Condition::And(a, b) | Condition::Or(a, b) => {
            addresses_in(a, add);
            addresses_in(b, add);
        }
        Condition::Addresses(a, _, b) => {
            add(a);
            add(b);
        }
        _ => {}
    }
}

/// The records of which a program takes the address. BY REFERENCE of a parameterized section is a
/// SET ADDRESS OF in the IR, but a copy in Java (see `sections.rs`).
fn addressed_records(program: &crate::nest::Program, ir: &cobaltite_ir::Program) -> Vec<ItemId> {
    let is_parameter = |r: ItemId| program.locals.iter().any(|l| l.item == r && matches!(l.role, LocalRole::Parameter { .. }));
    let of_parameter =
        |t: &Place| t.item.is_none() && ir.based.iter().any(|b| b.pointer.area == t.area && b.pointer.address == t.address && is_parameter(b.record));
    let mut items = Vec::new();
    let mut add = |a: &Address| {
        if let Address::Of(p) = a {
            items.extend(p.item);
        }
    };
    for b in &ir.blocks {
        for (o, _) in &b.operations {
            match o {
                cobaltite_ir::Operation::Point { to, .. } if !to.is_empty() && to.iter().all(of_parameter) => {}
                cobaltite_ir::Operation::Point { at, .. } => add(at),
                _ => {}
            }
        }
        if let cobaltite_ir::End::Branch { condition, .. } = &b.end {
            addresses_in(condition, &mut add);
        }
    }
    let root = |mut item: ItemId| {
        while let Some(p) = program.items[item].parent {
            item = p;
        }
        item
    };
    let mut out: Vec<ItemId> = items.into_iter().map(root).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// The records of its own WORKING-STORAGE and LOCAL-STORAGE of which a program takes the
/// address, and whether they are of LOCAL-STORAGE. Their addresses are not good any more after
/// a CANCEL, or for LOCAL-STORAGE after the call, as in the interpreter.
pub(crate) fn addressed_storage(program: &crate::nest::Program, ir: &cobaltite_ir::Program) -> Vec<(ItemId, bool)> {
    let mut out: Vec<(ItemId, bool)> = Vec::new();
    for item in addressed_records(program, ir) {
        let section = program.items[item].section;
        let is_own = program.own_items.contains(&item) && matches!(section, Section::WorkingStorage | Section::LocalStorage);
        if is_own && !out.iter().any(|o| o.0 == item) {
            out.push((item, section == Section::LocalStorage));
        }
    }
    out.sort_unstable();
    out
}

impl crate::calls::World<'_> {
    /// Whether a program has storage whose addresses are not good after a call, and whether
    /// it, or one in it, has storage whose addresses CANCEL makes bad.
    pub fn forgets(&self, id: usize) -> (bool, bool) {
        let (program, ir) = self.all[id];
        let own = addressed_storage(program, ir);
        let inner = (0..self.all.len()).any(|i| self.parents[i] == Some(id) && self.forgets(i).1);
        (own.iter().any(|o| o.1), !own.is_empty() || inner)
    }
}

impl Translator<'_> {
    /// The methods which make the addresses of its storage bad.
    pub fn forgetting(&mut self, out: &mut Vec<String>) {
        let (local, any) = self.world.forgets(self.id);
        if !any {
            return;
        }
        let own = addressed_storage(self.program, self.ir);
        let area = |t: &Self, r: ItemId| t.fields.areas.with(r).map(|a| format!("        {}.forget();", a.name));
        let all: Vec<String> = own.iter().filter_map(|o| area(self, o.0)).collect();
        let locals: Vec<String> = own.iter().filter(|o| o.1).filter_map(|o| area(self, o.0)).collect();
        out.push("\n    /** CANCEL: the addresses of its storage are not good any more. */".into());
        out.push("    void forgetStorage() {".into());
        out.extend(all);
        let inner: Vec<usize> = (0..self.world.all.len()).filter(|&i| self.world.parents[i] == Some(self.id) && self.world.forgets(i).1).collect();
        out.extend(inner.iter().map(|i| format!("        {}.forgetStorage();", self.fields.programs[i])));
        out.push("    }".into());
        if local {
            out.push("\n    /** After a call: the addresses of its LOCAL-STORAGE are not good any more. */".into());
            out.push("    void forgetLocalStorage() {".into());
            out.extend(locals);
            out.push("    }".into());
        }
    }
}
