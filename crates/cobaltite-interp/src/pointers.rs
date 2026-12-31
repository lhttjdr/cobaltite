//! Addresses, and the storage of ALLOCATE, with [`cobaltite_runtime::pointer::Addresses`],
//! whose positions are those of [`Machine::memory`].

use std::ops::Range;

use cobaltite_ir::{Address, Area, CallLetters, Expression, Operand, Place, Pointers};
use cobaltite_runtime::pointer as addresses;
use cobaltite_runtime::letters::Wanted;
use cobaltite_runtime::programs::By;
use cobaltite_runtime::{move_to, Decimal, Kind};

use crate::{constant, Machine, Problem, Result1};

/// Instead of the range of a parameter: its storage is gone.
pub(crate) const GONE: Range<usize> = usize::MAX..usize::MAX;

pub(crate) type Addresses = addresses::Addresses<Callable>;

pub(crate) use addresses::Callable;

fn wrong<T>(text: String) -> Result1<T> {
    Err(Problem::Text(text))
}

impl<'a> Machine<'a> {
    // -- between addresses and the memory ------------------------------------

    /// The piece which something in the memory is in.
    fn piece(&self, at: usize) -> Option<Range<usize>> {
        if let Some(block) = self.addresses.borrow().block_with(at) {
            return Some(block);
        }
        // After LINK those before it still have theirs.
        let here = (&self.loaded[..], &self.externals[..]);
        let all = || std::iter::once(here).chain(self.cics.before_link());
        for (p, l) in all().flat_map(|(loaded, _)| self.programs.iter().zip(loaded)) {
            let Some(l) = l.as_ref().filter(|l| (l.base..l.base + p.memory.len()).contains(&at)) else { continue };
            let i = p.records.partition_point(|r| l.base + r.start <= at).checked_sub(1)?;
            return Some(&p.records[i]).map(|r| l.base + r.start..l.base + r.end).filter(|r| r.contains(&at));
        }
        let external = all().flat_map(|(_, all)| all).map(|(e, start)| *start..start + e.size).find(|r| r.contains(&at));
        // What the first program is called with is not in any of these.
        let first = self.callers.first().unwrap_or(&self.current);
        let external = external.or_else(|| self.cics.areas().chain(self.dli.areas()).find(|r| r.contains(&at)));
        let external = external.or_else(|| self.service_areas.iter().find(|r| r.contains(&at)).cloned());
        external.or_else(|| first.parameters.iter().flatten().find(|r| r.contains(&at)).cloned())
    }

    pub(crate) fn address_at(&self, at: usize, name: &str) -> Result1<u64> {
        let Some(piece) = self.piece(at) else { return wrong(addresses::no_address(name)) };
        Ok(self.addresses.borrow_mut().give(piece.clone()) + (at - piece.start) as u64)
    }

    /// The memory from an address to the end of its piece. `name` is for what is there.
    pub(crate) fn memory_at(&self, address: u64, name: &str) -> Result1<Range<usize>> {
        self.addresses.borrow().storage_at(address, name).map_err(Problem::Text)
    }

    /// A place at an address, which has to have so many bytes.
    pub(crate) fn place_at(&self, address: u64, size: usize, kind: Kind, name: &str) -> Result1<Place> {
        let range = self.memory_at(address, name)?;
        if range.len() < size {
            return wrong(addresses::fewer_bytes(name, size, range.len()));
        }

        let kind = std::rc::Rc::new(kind);
        Ok(Place { name: name.into(), area: Area::Address(address), address: 0, size, kind, subscripts: Vec::new(), cut: None, slides: None, part: None, item: None })
    }

    /// Where a [`cobaltite_ir::Based`] record of a program is.
    pub(crate) fn based(&self, program: usize, n: usize) -> Result1<(usize, Option<usize>)> {
        let range = self.memory_at(self.address_of_based(program, n), &self.programs[program].based[n].name)?;
        Ok((range.start, Some(range.end)))
    }

    pub(crate) fn address_of_based(&self, program: usize, n: usize) -> u64 {
        let pointer = &self.programs[program].based[n].pointer;
        let start = self.loaded[program].as_ref().expect("it was called").base + pointer.address;
        address_in(pointer, &self.memory[start..start + pointer.size])
    }

    /// Whether the area is that of a record which has no address.
    pub(crate) fn has_no_address(&self, area: Area) -> bool {
        match area {
            Area::Based(n) => self.address_of_based(self.current.program, n) == 0,
            Area::OuterBased(up, n) => self.address_of_based(self.outer(up), n) == 0,
            _ => false,
        }
    }

    /// The storage there is gone, or is to be used for something else.
    pub(crate) fn forget(&mut self, gone: Range<usize>) {
        self.unknown.knows(gone.clone());
        self.addresses.get_mut().forget(&gone);
        let frames = std::iter::once(&mut self.current).chain(&mut self.callers);
        for p in frames.flat_map(|f| &mut f.parameters).flatten().filter(|p| gone.contains(&p.start)) {
            *p = GONE;
        }
    }

    /// The memory from there on is not needed any more, but what GETMAIN of CICS gave,
    /// which is there until the task ends.
    pub(crate) fn give_up_memory(&mut self, start: usize) {
        let kept = self.addresses.get_mut().give_up_but(start, |at| self.cics.is_task_storage(at));
        let mut from = start;
        for r in kept {
            self.forget(from..r.start);
            from = r.end;
        }
        self.forget(from..usize::MAX);
        self.memory.truncate(from);
    }

    /// The special registers ADDRESS OF of parameters get what the program was called with.
    pub(crate) fn tell_addresses(&mut self) -> Result1<()> {
        self.tell_addresses_at(None, &[])
    }

    /// The same; `entry`: the entry point of an ENTRY statement which was called; `left_out`: the parameters which got no argument
    /// and are not OMITTED, see `cobaltite_ir::Taken`.
    pub(crate) fn tell_addresses_at(&mut self, entry: Option<usize>, left_out: &[usize]) -> Result1<()> {
        let id = self.current.program;
        // Those before the item of RETURNING which the call left out are in the list as well (`place_returning`).
        let given = self.programs[id].returning_storage.map_or(usize::MAX, |_| self.current.given_null.len());
        for (number, based) in self.programs[id].based.iter().enumerate() {
            let is_kept = based.kept || based.kept_at_entry && based.parameter.is_some_and(|n| !self.programs[id].is_taken_at(entry, n));
            let address = match (based.parameter, based.unlinked) {
                (Some(n), _) => match self.current.parameters.get(n).filter(|p| p.is_some() || n < given && !left_out.contains(&n)).cloned() {
                    Some(Some(p)) => {
                        if (based.kept || based.kept_at_entry) && self.current.copies.iter().any(|c| c.contains(&p.start)) {
                            self.kept_copies.insert((id, number));
                        } else {
                            self.kept_copies.remove(&(id, number));
                        }
                        self.address_at(p.start, &based.name)?
                    }
                    // [MF] STICKY-LINKAGE"2": not passed, it keeps the link of the call before, which is NULL in the
                    // initial state, as the program's data is then as at first (HRCDRHCDIR6S). With "1" so do the
                    // parameters which are not after USING of the entry point called. A link to a copy BY
                    // CONTENT is to what was made for that call: what is there after it the page does not tell.
                    None if is_kept && self.kept_copies.contains(&(id, number)) => {
                        return Err(Problem::Text(kept_copy(&based.name, if based.kept { "2" } else { "1" })));
                    }
                    None if is_kept => continue,
                    _ => 0,
                },
                (None, true) => 0,
                (None, false) => continue,
            };
            self.put_address(&based.pointer, address)?;
        }
        Ok(())
    }

    // -- values --------------------------------------------------------------

    pub(crate) fn address(&self, address: &Address) -> Result1<u64> {
        Ok(match address {
            Address::Null => 0,
            Address::In(p) => address_in(p, &self.memory[self.range(p)?]),
            Address::Of(place) => {
                let address = self.address_of_place(place)?;
                self.note_numbers(Some(place))?;
                address
            }
            Address::Program(name) => self.address_of_program(name)?,
            Address::Outermost(name) => self.address_of_outermost(name)?,
        })
    }

    fn address_of_place(&self, place: &Place) -> Result1<u64> {
        let first = match place.area {
            Area::Based(n) => self.address_of_based(self.current.program, n),
            Area::OuterBased(up, n) => self.address_of_based(self.outer(up), n),
            area if self.parameter_is_missing(area) => 0,
            area => {
                let at = self.area_at(area, place.address)?.0 + self.within(place, &[])?.0;
                return self.address_at(at, &place.name);
            }
        };
        let (offset, _) = self.within(place, &[])?;
        match first {
            0 => addresses::without_address(offset, &place.name, self.rules().has_gnucobol_pointers()).map_err(Problem::Text),
            _ => Ok(first + offset as u64),
        }
    }

    /// The address of `place` was taken, or a record got one: the binary items of its storage are kept with that, for an SQLDA which
    /// gets the address (`cobaltite_ir::Program::numbers_of_records`), and those of the records which are where a pointer says now, as
    /// one of them can be there too.
    fn note_numbers(&self, place: Option<&Place>) -> Result1<()> {
        let id = self.current.program;
        let lists = &self.programs[id].numbers_of_records;
        if lists.is_empty() {
            return Ok(());
        }
        let taken = place.and_then(|p| self.programs[id].numbers_with(p));
        for (n, list) in lists.iter().enumerate() {
            let record = match list.record.area {
                Area::Based(b) => self.address_of_based(id, b),
                _ if taken == Some(n) => self.address_of_place(&list.record)?,
                _ => continue,
            };
            self.addresses.borrow_mut().note_numbers(record, (id, n), &list.numbers);
        }
        Ok(())
    }

    pub(crate) fn put_address(&mut self, to: &Place, address: u64) -> Result1<()> {
        let range = self.range(to)?;
        self.put_address_at(to, range, address)
    }

    /// The same where the pointer `to` was found before.
    pub(crate) fn put_address_at(&mut self, to: &Place, range: Range<usize>, address: u64) -> Result1<()> {
        let Kind::Pointer(p) = &*to.kind else { unreachable!("it is a pointer") };
        self.unknown.knows(range.clone());
        match p.put(&mut self.memory[range], address) {
            true => Ok(()),
            false => wrong(addresses::no_more_addresses(&to.name)),
        }
    }

    // -- operations ----------------------------------------------------------

    pub(crate) fn point(&mut self, to: &[Place], at: &Address) -> Result1<()> {
        let address = self.address(at)?;
        to.iter().try_for_each(|p| self.put_address(p, address))?;
        self.note_numbers(None)
    }

    pub(crate) fn point_by(&mut self, pointer: &Place, by: &Expression) -> Result1<()> {
        let by = self.evaluate(by)?;
        let address = address_in(pointer, &self.memory[self.range(pointer)?]);
        let moved = match self.rules().pointers {
            Pointers::MicroFocus => self.addresses.borrow().moved_within(address, by, &pointer.name).map_err(Problem::Text)?,
            _ => addresses::moved_by(address, by),
        };
        self.put_address(pointer, moved)
    }

    pub(crate) fn allocate(&mut self, size: &Expression, first: Option<&Operand>, pieces: &[(usize, Vec<u8>)], to: &[Place]) -> Result1<()> {
        let size = self.evaluate(size)?;
        let first = match first {
            Some(first) => {
                let settled = self.settled(first)?;
                let first = settled.unwrap_or_else(|| first.clone());
                Some(if let Operand::Item(_) = first { Operand::Text(self.characters(&first, 1)?) } else { first })
            }
            None => None,
        };
        let Some((block, address)) = self.new_storage(size) else {
            return to.iter().try_for_each(|p| self.put_address(p, 0));
        };
        if let Some(first) = &first {
            move_to(&Kind::Text, &mut self.memory[block.clone()], constant(first))?;
        }
        for (offset, bytes) in pieces {
            self.memory[block.start + offset..block.start + offset + bytes.len()].copy_from_slice(bytes);
        }
        to.iter().try_for_each(|p| self.put_address(p, address))
    }

    /// Storage of so many bytes for ALLOCATE or GETMAIN, with zeros in it, and its address.
    /// `None` if there is no room for it.
    pub(crate) fn new_storage(&mut self, size: Decimal) -> Option<(Range<usize>, u64)> {
        let room = self.addresses.get_mut().room_for(size)?;
        let (size, kept) = (room.size, room.kept);
        // A program which LINK started only uses memory which goes with it.
        let lowest = self.cics.start();
        let free = self.addresses.get_mut().free.get_mut(&kept);
        let start = match free.and_then(|all| all.iter().position(|s| *s >= lowest).map(|i| all.swap_remove(i))) {
            Some(start) => start,
            None => {
                let start = self.memory.len();
                self.memory.resize(start + kept, 0);
                start
            }
        };
        let block = start..start + size;
        self.memory[block.clone()].fill(0);
        Some((block.clone(), self.addresses.get_mut().allocated(block, room)))
    }

    /// Gives back the storage of ALLOCATE or GETMAIN which is at that address, if there is
    /// such: the storage.
    pub(crate) fn give_back(&mut self, address: u64) -> Option<Range<usize>> {
        let (block, kept) = self.addresses.get_mut().freed(address)?;
        self.cics.not_task_storage(block.start);
        self.forget(block.clone());
        self.addresses.get_mut().free.entry(kept).or_default().push(block.start);
        Some(block)
    }

    pub(crate) fn free(&mut self, pointer: &Place) -> Result1<()> {
        let address = address_in(pointer, &self.memory[self.range(pointer)?]);
        let range = self.range(pointer)?;
        if !self.addresses.borrow().is_for_free(address) || self.give_back(address).is_none() {
            if self.rules().has_gnucobol_pointers() {
                return Ok(());
            }
            return wrong(addresses::not_allocated(&pointer.name));
        }
        // This can be in the storage itself, which is still in the memory.
        let Kind::Pointer(p) = &*pointer.kind else { unreachable!("it is a pointer") };
        p.put(&mut self.memory[range], 0);
        Ok(())
    }

    // -- programs ------------------------------------------------------------

    fn address_of_program(&self, name_operand: &Operand) -> Result1<u64> {
        let mut name = self.name_of_program(name_operand)?;
        self.settles(&Wanted { name: &name, in_capitals: None, by: By::Entry, is_dynamic: self.is_dynamic(name_operand) }, true)?;
        let found = self.find(By::Entry, &name, self.is_dynamic(name_operand))?.map(|id| (id, self.programs[id].parent.is_some()));
        if found.is_none() {
            name = self.number_for_letter(name_operand, &name, "SET ... TO ENTRY")?.unwrap_or(name);
        }
        // [MF] An entry point of an ENTRY statement, as CALL finds it (HRLHLHPDFC03).
        let point = if found.is_none() { self.entry_number(By::Entry, &name, self.is_dynamic(name_operand))? } else { None };
        let point = point.map(|(id, k)| {
            let program = &self.programs[id];
            addresses::entry_point((id, k), &program.entries[k].name, &program.name, self.has_available_entries(id))
        });
        let is_described = found.is_none() && self.is_described(&name);
        if let Some(text) = self.lacks_routine(&name, "SET ... TO ENTRY").filter(|_| found.is_none() && point.is_none()) {
            return Err(Problem::Text(text));
        }
        let callable = addresses::entry(&name, found, point, is_described, crate::description::services::no_call(&name), self.rules().pointers).map_err(Problem::Text)?;
        let Some(callable) = callable else { return Ok(0) };
        if let Callable::Program(id) = callable {
            self.called_as(id, name_operand)?;
        }
        Ok(self.addresses.borrow_mut().of_program(callable))
    }

    /// [MF] ADDRESS OF PROGRAM: the address of the outermost program with the name, or NULL (HRLHLHCLANU045F012; the steps R1 to R7 of
    /// design/mf-program-address.md, as `cbl_outermost_address` of compiled programs).
    fn address_of_outermost(&self, operand: &Operand) -> Result1<u64> {
        const STATEMENT: &str = "ADDRESS OF PROGRAM";
        let written = self.name_of_program(operand)?;
        let is_dynamic = self.is_dynamic(operand);
        self.settles(&Wanted { name: &written, in_capitals: None, by: By::Address, is_dynamic }, true)?;
        if let Some(id) = self.find(By::Address, &written, is_dynamic)? {
            self.called_as(id, operand)?;
            return Ok(self.addresses.borrow_mut().of_program(Callable::Program(id)));
        }
        let name = self.number_for_letter(operand, &written, STATEMENT)?.unwrap_or_else(|| written.clone());
        if self.is_described(&name) {
            return Ok(self.addresses.borrow_mut().of_program(Callable::Described(name)));
        }
        if let Some(text) = self.lacks_routine(&name, STATEMENT).or_else(|| crate::description::services::no_address(&name)) {
            return Err(Problem::Text(text));
        }
        // A literal which nothing finds by any reading was told before the run.
        let item = if let Operand::Item(p) = operand { Some(&*p.name) } else { None };
        if item.is_some() || cobaltite_ir::programs::can_find(self.programs, self.current.program, By::Address, (&written, None), is_dynamic) {
            cobaltite_rules::unspecified::tell(cobaltite_runtime::programs::NOT_GIVEN, cobaltite_runtime::programs::not_given(&name, item));
        }
        Ok(0)
    }

    /// The program which CALL names.
    pub(crate) fn callable(&self, program: &Operand, letters: Option<&CallLetters>) -> Result1<Callable> {
        let Operand::Item(p) = program else { return self.named_callable(program, letters) };
        let Kind::Pointer(_) = &*p.kind else { return self.named_callable(program, letters) };
        let address = address_in(p, &self.memory[self.range(p)?]);
        self.addresses.borrow().called(address, &p.name).cloned().map_err(Problem::Text)
    }

    fn named_callable(&self, operand: &Operand, letters: Option<&CallLetters>) -> Result1<Callable> {
        let name = self.called_by(self.name_of_program(operand)?, letters);
        if let Some(id) = self.find(By::Call, &name, self.is_dynamic(operand))? {
            return Ok(Callable::Program(id));
        }
        Ok(Callable::Described(self.number_for_letter(operand, &name, "CALL")?.unwrap_or(name)))
    }

    /// For GnuCOBOL its address is still good after CANCEL.
    pub(crate) fn forget_program(&mut self, id: usize) {
        let has_gnucobol_pointers = self.rules().has_gnucobol_pointers();
        self.addresses.get_mut().cancelled(id, has_gnucobol_pointers);
    }
}

/// [MF] Why a program with STICKY-LINKAGE"2" called without a parameter which a call before passed BY CONTENT is
/// refused (HRCDRHCDIR6S).
fn kept_copy(name: &str, value: &str) -> String {
    format!(
        "not supported: {name} is not passed, and with STICKY-LINKAGE\"{value}\" of Micro Focus it keeps the link of the call \
         before, which passed it BY CONTENT: that copy was made for the call, and what is there after it its page does \
         not tell (HRCDRHCDIR6S)"
    )
}

fn address_in(pointer: &Place, bytes: &[u8]) -> u64 {
    let Kind::Pointer(p) = &*pointer.kind else { unreachable!("it is a pointer") };
    p.get(bytes)
}
