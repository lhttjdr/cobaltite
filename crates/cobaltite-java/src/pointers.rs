//! Pointers to data: USAGE POINTER, ADDRESS OF and SET ADDRESS OF.
//!
//! Java has no addresses, so `Cobol.Addresses` gives them as the interpreter does: a pointer is
//! a `long`, and a record gets an address when one is first asked for, so that the numbers are
//! those of the interpreter. The record of which a program takes an address is in a
//! `Cobol.Area`, and so is one which is where a pointer says: that is `Cobol.Area.unset` until
//! SET ADDRESS OF gives it storage, which is found by its address.

use std::collections::HashSet;

use cobaltite_ir::{Address, Area, Expression, Operand, Place, Pointers, Relation};
use cobaltite_runtime::Kind;
use cobaltite_semantics::{ItemId, LocalRole, Section};

use crate::calls::Call;
use crate::data::size_of;
use crate::syntax::Result;
use crate::Translator;

impl<'a> Translator<'a> {
    /// Whether it is not a program: a method, whose records of LINKAGE with an address Java has in its own ways.
    pub(crate) fn is_method(&self) -> bool {
        !matches!(self.ir.unit, cobaltite_ir::Unit::Program)
    }

    /// The records which are where a pointer says, except the parameters BY REFERENCE of
    /// parameterized sections, which are copies (see `sections.rs`).
    pub fn based_records(&self) -> HashSet<ItemId> {
        self.ir.based.iter().flat_map(|b| b.records.iter().copied()).filter(|&r| !self.is_section_parameter(r)).collect()
    }

    /// Whether a record is where a pointer of a program around this one says, which has the area for it.
    pub(crate) fn is_based_outside(&self, record: ItemId) -> bool {
        let mut around = std::iter::successors(self.world.parents[self.id], |&i| self.world.parents[i]);
        around.any(|i| self.world.all[i].1.based_with(record).is_some())
    }

    pub(crate) fn is_section_parameter(&self, record: ItemId) -> bool {
        is_parameter_of_section(self.program, record)
    }

    /// Refuses the address of a parameter which Java has as a copy of the argument, or shares
    /// with it only for one call. One whose address the program uses itself is where the
    /// argument is (see `calls.rs`), but not when it is only passed on.
    pub(crate) fn check_not_parameter(&mut self, record: ItemId) -> Result<()> {
        if self.shared_parameter_area(record).is_some() {
            return Ok(());
        }
        let name = self.program.items[record].name.clone().unwrap_or_default();
        if self.is_section_parameter(record) {
            return self.no(format!("the address of {name}, a parameter of a parameterized section, which Java shares with the argument only for the PERFORM, or has as a copy"));
        }
        if !self.based_records().contains(&record) && self.is_parameter(record) {
            return self.no(format!("the address of {name}, a parameter of the program, which Java has as a copy, or shares only for a call"));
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

    /// The area of a parameter whose address is used, which is the storage of its argument:
    /// one of the program (see `Sharing::addressed`), or of a parameterized section.
    pub(crate) fn shared_parameter_area(&self, record: ItemId) -> Option<String> {
        let of = self.fields.areas.with(record)?;
        let area = of.name.clone();
        if self.is_section_parameter(record) {
            return (of.first == record && self.is_section_parameter_addressed(record)).then_some(area);
        }
        // The item which the parameter redefines can be the first of the area.
        let is_it = |p: ItemId| p == record || self.fields.areas.with(p).is_some_and(|a| std::ptr::eq(a, of));
        let n = (0..=self.ir.parameters.len()).find(|&n| crate::sharing::parameter_of(self.program, self.ir, n).is_some_and(is_it))?;
        let sharing = &self.world.sharing;
        (sharing.addressed[self.id].contains(&n) && sharing.shared[self.id].contains(&n)).then_some(area)
    }

    /// Whether the address of a parameter of a parameterized section, or of something in it,
    /// is used: also by a program to which it is passed.
    pub(crate) fn is_section_parameter_addressed(&self, record: ItemId) -> bool {
        let based: Vec<usize> = (self.ir.based.iter().enumerate()).filter(|(_, b)| b.has(record)).map(|(n, _)| n).collect();
        let mut found = false;
        for (o, _) in self.ir.blocks.iter().flat_map(|b| &b.operations) {
            if let cobaltite_ir::Operation::Point { at: Address::Of(p), .. } = o {
                found |= matches!(p.area, cobaltite_ir::Area::Based(n) if based.contains(&n));
            }
        }
        for b in &self.ir.blocks {
            let cobaltite_ir::End::Call { program: name, arguments, .. } = &b.end else { continue };
            for id in self.world.programs_called(self.id, name) {
                for (n, a) in arguments.iter().enumerate() {
                    let is_addressed = self.world.sharing.addressed[id].contains(&n) || self.world.sharing.based[id].contains(&n);
                    found |= is_addressed && matches!(a.place.area, cobaltite_ir::Area::Based(m) if based.contains(&m));
                }
            }
        }
        found
    }

    /// Where the piece of storage which an item is in starts in the storage of its area, and its
    /// size: what a parameter which is that storage needs for its address.
    pub(crate) fn piece_code(&mut self, item: ItemId) -> Result<(String, String)> {
        let record = self.record_of(item);
        if let Some(area) = self.shared_parameter_area(record) {
            return Ok((format!("Cobol.pieceFirst({area})"), format!("Cobol.pieceSize({area})")));
        }
        // The piece which the address of the record is in.
        if self.based_records().contains(&record) {
            let area = self.area_name(record)?;
            return Ok((format!("Cobol.pieceFirst({area})"), format!("Cobol.pieceSize({area})")));
        }
        let name = self.program.items[item].name.clone().unwrap_or_default();
        if self.is_based_outside(record) {
            return self.no(passed_from_outside(&name));
        }
        let first = self.fields.areas.with(record).map(|a| a.first).filter(|_| !self.is_parameter(record));
        let Some((first, (before, size))) = first.and_then(|f| Some((f, self.piece_of(f)?))) else {
            return self.no(format!("passing {name} to a parameter whose address is used, as it is not known which storage it is in"));
        };
        let area = self.area_name(first)?;
        Ok((format!("Cobol.offsetOf({area}) - {before}"), size.to_string()))
    }

    /// The same for a parameter of which a part can go beyond its end (`Sharing::behind`): where the piece ends counts there. That of a
    /// parameter, or of a record where a pointer says, is known when the program runs: -1 then leaves it to `Cobol.behind`, which looks
    /// at what the argument is in. Other records are pieces of the program which has them, which can be one around this one.
    pub(crate) fn piece_behind(&mut self, item: ItemId, argument: &Place) -> Result<(String, String)> {
        let record = self.record_of(item);
        let area = self.fields.areas.with(record).map(|a| a.name.clone());
        let piece = match argument.area {
            Area::Own | Area::Outer(_) => {
                let owner = self.world.owner(self.id, argument.area);
                let base = argument.address.checked_sub(self.program.items[item].layout.map_or(0, |l| l.offset as usize));
                base.and_then(|base| self.world.all[owner].1.records.iter().find(|r| r.contains(&base)).map(|r| (base - r.start, r.len())))
            }
            Area::External(n) => self.ir.externals.get(n.own).map(|e| (0, e.size)),
            _ => None,
        };
        match (area, piece) {
            (Some(area), Some((before, size))) => Ok((format!("Cobol.offsetOf({area}) - {before}"), size.to_string())),
            (Some(area), None) if self.is_given_place(argument) => Ok((format!("Cobol.pieceFirst({area})"), format!("Cobol.pieceSize({area})"))),
            _ => self.no(format!("internal error: it is not known in which storage {} is, which is passed to a program that can go beyond it", argument.name)),
        }
    }

    /// Whether a place is in a parameter, or where a pointer says.
    fn is_given_place(&self, p: &Place) -> bool {
        matches!(p.area, Area::Parameter(_) | Area::OuterParameter(..) | Area::Based(_) | Area::OuterBased(..))
    }

    /// Whether a parameter of a parameterized section is passed to a program of which a part can go beyond it.
    pub(crate) fn sections_pass_behind(&self) -> bool {
        self.ir.blocks.iter().any(|b| {
            let cobaltite_ir::End::Call { program: name, arguments, .. } = &b.end else { return false };
            let called = self.world.programs_called(self.id, name);
            let is_it = |p: &Place| p.item.is_some_and(|i| self.is_section_parameter(self.record_of(i)));
            arguments.iter().enumerate().any(|(n, a)| is_it(&a.place) && called.iter().any(|&id| self.world.sharing.behind[id].contains(&n)))
        })
    }

    pub(crate) fn record_of(&self, mut item: ItemId) -> ItemId {
        while let Some(p) = self.program.items[item].parent {
            item = p;
        }
        item
    }

    /// The record whose address this pointer of the intermediate representation has.
    pub(crate) fn based_at(&self, p: &Place) -> Option<ItemId> {
        if p.item.is_some() || !matches!(&*p.kind, Kind::Pointer(_)) {
            return None;
        }
        let based = self.ir.based.iter().find(|b| b.pointer.area == p.area && b.pointer.address == p.address)?;
        // All its records which the program uses are in one area.
        Some(based.records.iter().copied().find(|&r| self.fields.areas.with(r).is_some()).unwrap_or(based.records[0]))
    }

    /// [MF] Pointer Dereferencing: the record of a TYPEDEF is one `Cobol.Area`, which the IR points
    /// to the address in a pointer before each statement which dereferences it, so one statement
    /// can only have one pointer to it there.
    pub(crate) fn one_pointer_per_record(&mut self, s: &std::rc::Rc<cobaltite_core::trees::Tree>) -> Result<()> {
        let mut records = Vec::new();
        for o in self.operations(s) {
            let cobaltite_ir::Operation::Point { to, .. } = o else { continue };
            for record in to.iter().filter_map(|t| self.based_at(t)) {
                if records.contains(&record) {
                    let name = self.program.items[record].name.clone().unwrap_or_default();
                    return self.no(format!("{name} at the addresses in two pointers in one statement, as Java has one area for it"));
                }
                records.push(record);
            }
        }
        Ok(())
    }

    /// The field of the `Cobol.Area` of a record.
    pub(crate) fn area_name(&mut self, record: ItemId) -> Result<String> {
        match self.fields.areas.with(record) {
            Some(a) => Ok(a.name.clone()),
            None => {
                let name = self.program.items[record].name.clone().unwrap_or_default();
                self.no(format!("the address of {name}, whose record is not in an area"))
            }
        }
    }

    /// The arguments of a CALL are found before the program is entered, whether it uses them or not: one in a record where a
    /// pointer says, or a copy of it, ends the run there if the record has no storage. With the rules of GnuCOBOL what has no
    /// address is passed as nothing.
    pub(crate) fn check_have_storage(&mut self, call: &Call) -> Result<()> {
        if self.ir.rules.has_gnucobol_pointers() {
            return Ok(());
        }
        let mut checked = HashSet::new();
        for a in call.arguments {
            let place = match call.copy_of(&a.place) {
                Some(Operand::Item(from)) => from,
                Some(_) => continue,
                None if call.address_of(&a.place).is_some() => continue,
                None => &a.place,
            };
            let Some(record) = place.item.map(|i| self.record_of(i)).filter(|r| self.based_records().contains(r)) else { continue };
            // Not a parameter of this program: one which it was called without can be passed on.
            let Some(based) = self.ir.based_with(record).filter(|b| b.parameter.is_none()) else { continue };
            let name = &based.name;
            if checked.insert(based.records[0]) {
                let area = self.area_name(record)?;
                self.method.line(crate::looks::has_storage(&area, name));
            }
        }
        Ok(())
    }

    /// The same for one place which a routine of the run-time system gets: also in a parameter of this program, as a routine cannot get
    /// it as omitted.
    pub(crate) fn check_storage_of(&mut self, p: &Place) -> Result<()> {
        if self.ir.rules.has_gnucobol_pointers() {
            return Ok(());
        }
        let Some(record) = p.item.map(|i| self.record_of(i)).filter(|r| self.based_records().contains(r)) else { return Ok(()) };
        let Some(based) = self.ir.based_with(record) else { return Ok(()) };
        let area = self.area_name(record)?;
        self.method.line(crate::looks::has_storage(&area, &based.name));
        Ok(())
    }

    /// [MF] The item after RETURNING of a CALL or INVOKE, which is the storage of the item in the header of the program or method
    /// (HRLHLHDPF602): where a pointer says, all of it has to be in the storage there before that runs, as it can write files, or end the
    /// run before it stores anything in the item.
    pub(crate) fn check_returned_is_there(&mut self, a: &Place) -> Result<()> {
        if !matches!(a.area, Area::Based(_) | Area::OuterBased(..)) {
            return Ok(());
        }
        // This names the record, as the interpreter does.
        self.check_storage_of(a)?;
        let Some(size) = a.known_size() else {
            // No program comes here: `settled_part` and `held_for_invoke` have made the length of a part a number.
            return self.no(format!("internal error: RETURNING with a part of {} whose length is not known", a.name));
        };
        let number = |n: usize| Expression::Number(cobaltite_runtime::Decimal::new(n as i128, 0));
        let all = cobaltite_ir::Part { start: number(1), length: None, width: 1, may_be_empty: false, can_leave_item: true };
        let part = a.part.as_deref().cloned().unwrap_or(all);
        let code = match a.item.filter(|&i| self.program.items[i].renames.is_some()) {
            // One which RENAMES others has no area of its own: from the start of its record, where its address counts from.
            Some(item) => {
                let record = self.record_of(item);
                let all = self.area_of(record, &Place { item: Some(record), part: None, cut: None, slides: None, subscripts: Vec::new(), ..a.clone() })?;
                let start = match crate::places::literal(&part.start) {
                    Some(n) => (a.address as i128 + (n - 1) * part.width as i128 + 1).to_string(),
                    None => format!("{} + ({} - 1L) * {} + 1", a.address, self.position(&part.start)?, part.width),
                };
                Some(format!("Cobol.behind({all}, {all}, {start}, {size}, 1, {}, true)", crate::encoded::quoted_text(&a.name)))
            }
            None => {
                let part = cobaltite_ir::Part { length: Some(number(size / part.width)), can_leave_item: true, ..part };
                self.based_part(&Place { part: Some(Box::new(part)), ..a.clone() })?
            }
        };
        if let Some(code) = code {
            self.method.line(format!("{code};"));
        }
        Ok(())
    }

    fn is_pointer_item(&self, p: &Place) -> bool {
        p.item.is_some_and(|i| self.program.items[i].usage.is_pointer()) && matches!(&*p.kind, Kind::Pointer(_))
    }

    /// The piece of storage which the interpreter gives an address for, of the storage of an
    /// area: how many bytes it starts before the area, and its size.
    fn piece_of(&self, area: ItemId) -> Option<(usize, usize)> {
        let Some(base) = self.fields.base_of(area) else {
            // An EXTERNAL record is a piece of its own.
            let i = &self.program.items[area];
            // With OCCURS all its occurrences are in it.
            return i.external.then(|| (0, i.layout.map_or(0, |l| l.total() as usize)));
        };
        let r = self.ir.records.iter().find(|r| r.contains(&base))?;
        Some((base - r.start, r.len()))
    }

    /// The address which an address is, as a `long`.
    pub fn pointer_value(&mut self, a: &Address) -> Result<String> {
        match a {
            Address::Null => Ok("0L".into()),
            Address::Of(p) => {
                let address = self.address_of_place(p)?;
                self.with_numbers(address, Some(p))
            }
            Address::In(p) => match self.based_at(p) {
                Some(record) => {
                    self.check_not_parameter(record)?;
                    Ok(format!("{}.address()", self.area_name(record)?))
                }
                None if self.is_pointer_item(p) => self.path(p),
                None => self.no(format!("the pointer {}", p.name)),
            },
            Address::Program(name) => self.program_address(name),
            Address::Outermost(name) => self.outermost_address(name, false),
        }
    }

    /// The address `address`, as code which also keeps the binary items of the storage of `place` with it, and those of the records which
    /// are where a pointer says, as the interpreter's `note_numbers`.
    fn with_numbers(&mut self, address: String, place: Option<&Place>) -> Result<String> {
        let ir = self.ir;
        let taken = place.and_then(|p| ir.numbers_with(p));
        let mut code = address;
        for (n, list) in ir.numbers_of_records.iter().enumerate() {
            let record = match list.record.area {
                Area::Based(_) => match list.record.item.and_then(|r| self.based_area(r)) {
                    Some(area) => format!("{area}.address()"),
                    // The program does not use the record.
                    None => continue,
                },
                _ if taken == Some(n) => self.address_of_place(&list.record)?,
                _ => continue,
            };
            code = format!("Cobol.Addresses.withNumbers({code}, {record}, {})", self.numbers_code(n, &list.numbers));
        }
        Ok(code)
    }

    /// The area of the records which are where the pointer of this one says, if the program has one for them.
    fn based_area(&self, record: ItemId) -> Option<String> {
        let records = &self.ir.based_with(record)?.records;
        let used = self.based_records();
        records.iter().filter(|r| used.contains(r)).find_map(|&r| self.fields.areas.with(r)).map(|a| a.name.clone())
    }

    /// What `Cobol.Addresses.withNumbers` reads: a line for the program and the list, and one for each item, with tabs between its parts.
    fn numbers_code(&self, n: usize, numbers: &[cobaltite_runtime::pointer::RecordNumber]) -> String {
        let mut text = format!("{} {n}", self.id);
        for i in numbers {
            text.push_str(&format!("\n{}\t{}\t{}\t{}\t{}", i.name, i.usage, i.offset, i.size, u8::from(i.is_little)));
            i.occurs.iter().for_each(|(stride, count)| text.push_str(&format!("\t{stride}\t{count}")));
        }
        crate::encoded::quoted_text(&text)
    }

    /// The address of a place, as a `long`.
    fn address_of_place(&mut self, p: &Place) -> Result<String> {
        let Some(item) = p.item else { return self.no(format!("the address of {}", p.name)) };
        let record = self.record_of(item);
        // It would get an address of its own, not that in the pointer.
        if self.is_based_outside(record) {
            return self.no(format!("the address of {}, a record of the LINKAGE SECTION of a program around this one", p.name));
        }
        // Where it starts does not depend on the number of occurrences in it.
        let view = self.area_of(item, &Place { cut: None, ..p.clone() })?;
        let name = crate::encoded::quoted_text(&p.name);
        if self.based_records().contains(&record) {
            let area = self.area_name(record)?;
            let gnucobol = self.ir.rules.has_gnucobol_pointers();
            return Ok(format!("Cobol.addressIn({view}, {area}, {name}, {gnucobol})"));
        }
        // A parameter which is the storage of its argument has the address of that.
        if let Some(area) = self.shared_parameter_area(record) {
            return Ok(format!("Cobol.addressShared({view}, {area}, {name})"));
        }
        self.check_not_parameter(record)?;
        let first = self.fields.areas.with(record).map(|a| a.first);
        let piece = first.and_then(|f| Some((f, self.piece_of(f)?)));
        let Some((first, (before, size))) = piece else { return self.no(format!("the address of {}", p.name)) };
        let area = self.area_name(first)?;
        Ok(format!("Cobol.address({view}, {area}, {before}, {size})"))
    }

    /// A pointer item gets an address. One of four bytes only has room for some.
    fn put_pointer(&mut self, to: &Place, value: &str) -> Result<()> {
        let path = self.path(to)?;
        let value = match to.size < 8 {
            true => format!("Cobol.fitted({value}, {}, {})", to.size, crate::encoded::quoted_text(&to.name)),
            false => value.to_string(),
        };
        self.method.line(format!("{};", crate::areas::assigned(&path, &value)));
        Ok(())
    }

    /// SET pointers, or SET ADDRESS OF.
    pub fn point(&mut self, to: &[Place], at: &Address) -> Result<()> {
        let address = self.pointer_value(at)?;
        self.point_to(to, address)
    }

    /// Pointers, or records where pointers say, get an address.
    pub(crate) fn point_to(&mut self, to: &[Place], address: String) -> Result<()> {
        // The address is found once.
        let value = match to.len() > 1 && !address.ends_with('L') {
            true => {
                let name = self.method.names.add("address");
                self.method.line(format!("long {name} = {address};"));
                name
            }
            false => address,
        };
        for (n, t) in to.iter().enumerate() {
            self.shares_late(n)?;
            if let Some(record) = self.based_at(t) {
                self.check_not_parameter(record)?;
                let area = self.area_name(record)?;
                self.method.line(format!("{area}.pointTo({value});"));
            } else if self.is_pointer_item(t) {
                // Before it, where the item is: the address can change its own subscript.
                if self.tracks_undefined() {
                    self.defines(t, crate::looks::Form::There)?;
                }
                self.put_pointer(t, &value)?;
            } else {
                return self.no(format!("SET of {}", t.name));
            }
        }
        // A record got an address: another one can be there already.
        if to.iter().any(|t| self.based_at(t).is_some()) {
            let code = self.with_numbers("0L".into(), None)?;
            if code != "0L" {
                self.method.line(format!("{code};"));
            }
        }
        Ok(())
    }

    /// ALLOCATE: new storage, with zeros, or what INITIALIZED puts there, and its address, or
    /// NULL if there is no room for it.
    pub fn allocate(&mut self, size: &Expression, first: Option<&Operand>, pieces: &[(usize, Vec<u8>)], to: &[Place]) -> Result<()> {
        let size = self.number(size)?;
        let address = self.method.names.add("address");
        self.method.line(format!("long {address} = Cobol.Addresses.allocate({});", size.argument()));
        if first.is_some() || !pieces.is_empty() {
            self.method.open(&format!("if ({address} != 0)"));
            let block = self.method.names.add("block");
            self.method.line(format!("Cobol.Area {block} = Cobol.Addresses.block({address});"));
            match first {
                Some(Operand::Figurative(f)) => {
                    let unit = match f {
                        cobaltite_runtime::Figurative::All(t) => crate::texts::quoted(t),
                        _ => crate::texts::quoted(&cobaltite_runtime::figurative_bytes(f, 1)),
                    };
                    self.method.line(format!("{block}.set(Cobol.filled({unit}, {block}.text().length()));"));
                }
                Some(o) => {
                    let text = self.text(o, 1)?;
                    self.method.line(format!("{block}.set({});", text.code));
                }
                None => {}
            }
            for (offset, bytes) in pieces {
                self.method.line(format!("{block}.put({}, {}, {});", offset + 1, bytes.len(), crate::texts::quoted(bytes)));
            }
            self.method.close("");
        }
        self.point_to(to, address)
    }

    /// FREE: the storage of ALLOCATE is gone, and the pointer is NULL. With the rules of
    /// GnuCOBOL nothing happens to another address.
    pub fn free(&mut self, pointer: &Place) -> Result<()> {
        let value = match self.based_at(pointer) {
            Some(record) => format!("{}.address()", self.area_name(record)?),
            None if self.is_pointer_item(pointer) => self.path(pointer)?,
            None => return self.no(format!("FREE of {}", pointer.name)),
        };
        let name = crate::encoded::quoted_text(&pointer.name);
        let gnucobol = self.ir.rules.has_gnucobol_pointers();
        self.method.open(&format!("if (Cobol.Addresses.free({value}, {name}, {gnucobol}))"));
        self.point_to(std::slice::from_ref(pointer), "0L".into())?;
        self.method.close("");
        Ok(())
    }

    /// SET UP BY or DOWN BY. Micro Focus keeps a pointer in the record which it points into.
    pub fn point_by(&mut self, pointer: &Place, by: &Expression) -> Result<()> {
        if !self.is_pointer_item(pointer) {
            return self.no(format!("SET UP BY of {}", pointer.name));
        }
        self.shares_late(0)?;
        let n = self.number(by)?;
        if n.scale != 0 {
            return self.no(format!("SET {} UP BY a number with decimals", pointer.name));
        }
        let by = match n.kind {
            crate::numbers::Type::Big => format!("{}.longValueExact()", n.primary()),
            _ => n.code,
        };
        let path = self.path(pointer)?;
        let name = crate::encoded::quoted_text(&pointer.name);
        let moved = match self.ir.rules.pointers == Pointers::MicroFocus {
            true => format!("Cobol.Addresses.within({path}, {by}, {name})"),
            false => format!("{path} + {by}"),
        };
        self.put_pointer(pointer, &moved)
    }

    /// A comparison of addresses, as numbers without a sign.
    pub fn addresses_test(&mut self, a: &Address, relation: Relation, b: &Address) -> Result<String> {
        let operator = match relation {
            Relation::Less => "<",
            Relation::LessOrEqual => "<=",
            Relation::Equal => "==",
            Relation::NotEqual => "!=",
            Relation::GreaterOrEqual => ">=",
            Relation::Greater => ">",
        };
        // What the lines before the statement would do is not done where the condition is not reached.
        let mut value = |a: &Address| match a {
            Address::Outermost(name) => self.outermost_address(name, true),
            _ => self.pointer_value(a),
        };
        let (a, b) = (value(a)?, value(b)?);
        Ok(match relation {
            Relation::Equal | Relation::NotEqual => format!("{a} {operator} {b}"),
            _ => format!("Long.compareUnsigned({a}, {b}) {operator} 0"),
        })
    }

    /// The bytes of a pointer item.
    pub fn pointer_bytes(&mut self, p: &Place) -> Result<crate::texts::Text> {
        let little = self.ir.rules.has_little_pointers();
        let (path, name) = (self.path(p)?, crate::encoded::quoted_text(&p.name));
        Ok(crate::texts::Text::known(format!("Cobol.pointerBytes({path}, {}, {little}, {name})", p.size), p.size))
    }

    /// DISPLAY of a pointer item.
    pub fn shown_pointer(&mut self, p: &Place) -> Result<String> {
        let little = self.ir.rules.has_little_pointers();
        Ok(format!("Cobol.shownPointer({}, {little})", self.path(p)?))
    }

    /// The area of the part of an item which is where a pointer says, as only that part has to be
    /// in the storage there.
    pub fn based_part(&mut self, p: &Place) -> Result<Option<String>> {
        let Some(item) = p.item.filter(|_| p.part.is_some() && p.slides.is_none()) else { return Ok(None) };
        let is_number = crate::data::number_of_item(self.program, item).is_some() || crate::places::number_of(p).is_some();
        // An SQLCA, or a copy of it, can have characters which are not known outside of the part (`unknown.rs`).
        let is_sqlca = || self.is_viewed(item) && self.can_carry(p) && self.program.items[item].layout.is_some() && self.world.has_sqlca(self.id, p);
        // [MF] One which can go beyond an item of LINKAGE has the bytes there, of a number too. Where Java has the item as a copy
        // of the argument, which is where no program of the translation calls it, nothing is behind it: `Cobol.part` stops there.
        let i = &self.program.items[item];
        if p.part.as_ref().is_some_and(|part| part.can_leave_item) && self.is_viewed(item) && i.layout.is_some() && i.renames.is_none() {
            return self.area_of(item, p).map(Some);
        }
        if p.cut.is_some() {
            return Ok(None);
        }
        let record = self.record_of(item);
        if is_number || !(self.based_records().contains(&record) || self.is_based_outside(record) || is_sqlca()) {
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
            0 => "0".into(),
            n => format!("{}L", n as i64),
        }
    }

    /// The first value of each occurrence of a pointer item, from the memory of the program.
    pub fn first_pointers(&self, item: ItemId) -> Vec<String> {
        let size = size_of(&self.program.items[item]);
        let base = self.fields.base_of(self.record_of(item));
        let places = self.places_of(item, base);
        let first = |at: Option<usize>| match at.and_then(|a| self.ir.memory.get(a..a + size)) {
            Some(bytes) => self.first_pointer(bytes),
            None => "0".into(),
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

/// Whether a record is a parameter of a parameterized section.
pub(crate) fn is_parameter_of_section(program: &crate::nest::Program, record: ItemId) -> bool {
    program.locals.iter().any(|l| l.item == record && matches!(l.role, LocalRole::Parameter { .. }))
}

/// The records of which a program takes the address.
fn addressed_records(program: &crate::nest::Program, ir: &cobaltite_ir::Program) -> Vec<ItemId> {
    let root = |item: ItemId| std::iter::successors(Some(item), |&i| program.items[i].parent).last().expect("at least itself");
    let mut out: Vec<ItemId> = addressed_places(program, ir).into_iter().filter_map(|p| p.item).map(root).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// The places of which a program takes the address. BY REFERENCE of a parameterized section is a
/// SET ADDRESS OF in the IR, but a copy in Java (see `sections.rs`).
pub(crate) fn addressed_places(program: &crate::nest::Program, ir: &cobaltite_ir::Program) -> Vec<Place> {
    let of_parameter =
        |t: &Place| t.item.is_none() && ir.based.iter().any(|b| b.pointer.area == t.area && b.pointer.address == t.address && is_parameter_of_section(program, b.records[0]));
    let mut places = Vec::new();
    let mut add = |a: &Address| {
        if let Address::Of(p) = a {
            places.push(p.clone());
        }
    };
    for b in &ir.blocks {
        for (o, _) in &b.operations {
            match o {
                cobaltite_ir::Operation::Sql(s) => crate::sql::held_places(s, ir).into_iter().for_each(|p| add(&Address::Of(p.clone()))),
                cobaltite_ir::Operation::Point { to, .. } if !to.is_empty() && to.iter().all(of_parameter) => {}
                cobaltite_ir::Operation::Point { at, .. } => add(at),
                _ => {}
            }
        }
        if let cobaltite_ir::End::Branch { condition, .. } = &b.end {
            addresses_in(condition, &mut add);
        }
        // CALL "SQLADR" of Pro*COBOL stores the address of its first argument (`sql.rs`).
        if let cobaltite_ir::End::Call { program: cobaltite_ir::Operand::Text(name), arguments, .. } = &b.end {
            if crate::sql::sqllib_routine(ir, name).as_deref() == Some("SQLADR") {
                arguments.first().into_iter().for_each(|a| add(&Address::Of(a.place.clone())));
            }
        }
    }
    places
}

/// The records of its own WORKING-STORAGE and LOCAL-STORAGE of which a program takes the
/// address, and whether they are of LOCAL-STORAGE. Their addresses are not good any more after
/// a CANCEL, or for LOCAL-STORAGE after the call, as in the interpreter.
///
/// Also those which it passes to a program which takes the address of the parameter.
pub(crate) fn addressed_storage(world: &crate::calls::World, id: usize) -> Vec<(ItemId, bool)> {
    let (program, ir) = world.all[id];
    let mut records = addressed_records(program, ir);
    for b in &ir.blocks {
        let cobaltite_ir::End::Call { program: name, arguments, .. } = &b.end else { continue };
        for called in world.programs_called(id, name) {
            let is_addressed = |n: usize| world.sharing.addressed[called].contains(&n) || world.sharing.based[called].contains(&n);
            let items = arguments.iter().enumerate().filter(|(n, _)| is_addressed(*n)).filter_map(|(_, a)| a.place.item);
            records.extend(items.filter_map(|i| std::iter::successors(Some(i), |&i| program.items[i].parent).last()));
        }
    }
    let mut out: Vec<(ItemId, bool)> = Vec::new();
    for item in records {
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
    /// Whether a program of the run keeps the address of a host variable, into which a statement of any other can put a value.
    pub fn holds_host_variables(&self) -> bool {
        self.all.iter().any(|(_, ir)| ir.holds_host_variables)
    }

    /// Whether a program has storage whose addresses are not good after a call, and whether
    /// it, or one in it, has storage whose addresses CANCEL makes bad.
    pub fn forgets(&self, id: usize) -> (bool, bool) {
        let own = addressed_storage(self, id);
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
        let own = addressed_storage(self.world, self.id);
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

/// The refusal of a GLOBAL record of LINKAGE, or of a part of it, as an argument whose address the program called uses.
pub(crate) fn passed_from_outside(name: &str) -> String {
    format!("passing {name} to a parameter whose address is used, as it is a record of the LINKAGE SECTION of a program around this one")
}
