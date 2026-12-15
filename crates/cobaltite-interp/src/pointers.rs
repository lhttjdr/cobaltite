//! Addresses, and the storage of ALLOCATE.
//!
//! An address is a number which the program can keep, move and calculate with, but it does
//! not tell where something is in [`Machine::memory`]. A piece of storage, such as a record,
//! gets one when it is first asked for. There is always something free after it, and no
//! address is given twice. So one which goes beyond its piece, or is of something which is
//! gone, is found out when it is used.

use std::collections::BTreeMap;
use std::ops::Range;

use cobaltite_ir::{Address, Area, Expression, Operand, Place, Pointers};
use cobaltite_runtime::{move_to, Kind};

use crate::{constant, Machine, Problem, Result1};

/// All which ALLOCATE can give at the same time, in bytes.
const MAX_ALLOCATED: usize = 1 << 30;

/// So that small numbers are no addresses.
const FIRST: u64 = 0x1_0000;

/// Instead of the range of a parameter: its storage is gone.
pub(crate) const GONE: Range<usize> = usize::MAX..usize::MAX;

pub(crate) struct Addresses {
    next: u64,
    /// The pieces which have one, by where they start in the memory.
    given: BTreeMap<usize, u64>,
    /// Where they are, by their addresses.
    pieces: BTreeMap<u64, Range<usize>>,
    /// What ALLOCATE gave and is not free, and the memory which is kept for each.
    blocks: BTreeMap<usize, (Range<usize>, usize)>,
    allocated: usize,
    /// Memory which was given back, by its size.
    free: BTreeMap<usize, Vec<usize>>,
    programs: BTreeMap<u64, Callable>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Callable {
    /// Which of the programs it is.
    Program(usize),
    /// One which is only described.
    Described(String),
}

impl Default for Addresses {
    fn default() -> Addresses {
        Addresses {
            next: FIRST,
            given: BTreeMap::new(),
            pieces: BTreeMap::new(),
            blocks: BTreeMap::new(),
            allocated: 0,
            free: BTreeMap::new(),
            programs: BTreeMap::new(),
        }
    }
}

impl Addresses {
    fn take(&mut self, size: usize) -> u64 {
        let address = self.next;
        // At least 16 bytes after it are not used.
        self.next = (address + size as u64).next_multiple_of(16) + 16;
        address
    }

    fn give(&mut self, piece: Range<usize>) -> u64 {
        if let Some(&address) = self.given.get(&piece.start) {
            return address;
        }
        let address = self.take(piece.len());
        self.given.insert(piece.start, address);
        self.pieces.insert(address, piece);
        address
    }
}

fn wrong<T>(text: String) -> Result1<T> {
    Err(Problem::Text(text))
}

impl<'a> Machine<'a> {
    // -- between addresses and the memory ------------------------------------

    /// The piece which something in the memory is in.
    fn piece(&self, at: usize) -> Option<Range<usize>> {
        if let Some((_, (block, _))) = self.addresses.borrow().blocks.range(..=at).next_back().filter(|(_, (b, _))| b.contains(&at)) {
            return Some(block.clone());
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
        external.or_else(|| first.parameters.iter().flatten().find(|r| r.contains(&at)).cloned())
    }

    pub(crate) fn address_at(&self, at: usize, name: &str) -> Result1<u64> {
        let Some(piece) = self.piece(at) else { return wrong(format!("not supported: the address of {name}")) };
        Ok(self.addresses.borrow_mut().give(piece.clone()) + (at - piece.start) as u64)
    }

    /// The memory from an address to the end of its piece. `name` is for what is there.
    pub(crate) fn memory_at(&self, address: u64, name: &str) -> Result1<Range<usize>> {
        if address == 0 {
            return wrong(format!("{name} is used, but it has no address"));
        }
        let addresses = self.addresses.borrow();
        let found = addresses.pieces.range(..=address).next_back();
        match found.map(|(first, piece)| (piece, address - first)).filter(|(piece, offset)| *offset <= piece.len() as u64) {
            Some((piece, offset)) => Ok(piece.start + offset as usize..piece.end),
            None => wrong(format!("{name} is used, but its address is not that of any storage, or of storage which is gone")),
        }
    }

    /// A place at an address, which has to have so many bytes.
    pub(crate) fn place_at(&self, address: u64, size: usize, kind: Kind, name: &str) -> Result1<Place> {
        let range = self.memory_at(address, name)?;
        if range.len() < size {
            return wrong(format!("{name} has {size} bytes, but there are only {} from its address on", range.len()));
        }
        let kind = std::rc::Rc::new(kind);
        Ok(Place { name: name.into(), area: Area::Address(address), address: 0, size, kind, subscripts: Vec::new(), cut: None, slides: None, part: None, item: None })
    }

    /// Where a [`cobaltite_ir::Based`] record of a program is.
    pub(crate) fn based(&self, program: usize, n: usize) -> Result1<(usize, Option<usize>)> {
        let range = self.memory_at(self.address_of_based(program, n), &self.programs[program].based[n].name)?;
        Ok((range.start, Some(range.end)))
    }

    fn address_of_based(&self, program: usize, n: usize) -> u64 {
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
        let addresses = self.addresses.get_mut();
        let all: Vec<usize> = addresses.given.range(gone.clone()).map(|g| *g.0).collect();
        for start in all {
            if let Some(address) = addresses.given.remove(&start) {
                addresses.pieces.remove(&address);
            }
        }
        let frames = std::iter::once(&mut self.current).chain(&mut self.callers);
        for p in frames.flat_map(|f| &mut f.parameters).flatten().filter(|p| gone.contains(&p.start)) {
            *p = GONE;
        }
    }

    /// The memory from there on is not needed any more.
    pub(crate) fn give_up_memory(&mut self, start: usize) {
        self.forget(start..usize::MAX);
        let addresses = self.addresses.get_mut();
        for (_, kept) in addresses.blocks.split_off(&start).into_values() {
            addresses.allocated -= kept;
        }
        addresses.free.values_mut().for_each(|all| all.retain(|s| *s < start));
        self.memory.truncate(start);
    }

    /// The special registers ADDRESS OF of parameters get what the program was called with.
    pub(crate) fn tell_addresses(&mut self) -> Result1<()> {
        let id = self.current.program;
        for based in &self.programs[id].based {
            let Some(n) = based.parameter else { continue };
            let address = match self.current.parameters.get(n).cloned().flatten() {
                Some(p) => self.address_at(p.start, &based.name)?,
                None => 0,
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
                let first = match place.area {
                    Area::Based(n) => self.address_of_based(self.current.program, n),
                    Area::OuterBased(up, n) => self.address_of_based(self.outer(up), n),
                    area if self.parameter_is_missing(area) => 0,
                    area => {
                        let at = self.area_of(area)?.0 + self.within(place, &[])?.0;
                        return self.address_at(at, &place.name);
                    }
                };
                let (offset, _) = self.within(place, &[])?;
                if first == 0 { self.without_address(offset, &place.name)? } else { first + offset as u64 }
            }
            Address::Program(name) => self.address_of_program(name)?,
        })
    }

    /// For GnuCOBOL something in a record without an address has one all the same.
    fn without_address(&self, offset: usize, name: &str) -> Result1<u64> {
        match offset > 0 && !self.rules().has_gnucobol_pointers() {
            true => wrong(format!("there is no address of {name}, as the record which it is in has none")),
            false => Ok(offset as u64),
        }
    }

    fn put_address(&mut self, to: &Place, address: u64) -> Result1<()> {
        let range = self.range(to)?;
        let Kind::Pointer(p) = &*to.kind else { unreachable!("it is a pointer") };
        match p.put(&mut self.memory[range], address) {
            true => Ok(()),
            false => wrong(format!("there are no more addresses for {}, as each is only used once", to.name)),
        }
    }

    // -- operations ----------------------------------------------------------

    pub(crate) fn point(&mut self, to: &[Place], at: &Address) -> Result1<()> {
        let address = self.address(at)?;
        to.iter().try_for_each(|p| self.put_address(p, address))
    }

    pub(crate) fn point_by(&mut self, pointer: &Place, by: &Expression) -> Result1<()> {
        let by = self.evaluate(by)?;
        let by = if by.scale > 0 { by.value / 10i128.pow(by.scale as u32) } else { by.to_integer().unwrap_or(0) };
        let address = address_in(pointer, &self.memory[self.range(pointer)?]);
        let new = address.wrapping_add(by as u64);
        // For Micro Focus what is outside the record cannot be foretold (HRLHLHPDFC03).
        if self.rules().pointers == Pointers::MicroFocus {
            let addresses = self.addresses.borrow();
            let record = addresses.pieces.range(..=address).next_back().filter(|(&first, piece)| address - first <= piece.len() as u64);
            if !record.is_some_and(|(&first, piece)| first <= new && new - first <= piece.len() as u64) {
                return wrong(format!("{} would point outside the record which it points into", pointer.name));
            }
        }
        self.put_address(pointer, new)
    }

    pub(crate) fn allocate(&mut self, size: &Expression, first: Option<&Operand>, pieces: &[(usize, Vec<u8>)], to: &[Place]) -> Result1<()> {
        let size = self.evaluate(size)?;
        let size = if size.scale > 0 {
            let one = 10i128.pow(size.scale as u32);
            size.value.div_euclid(one) + (size.value.rem_euclid(one) > 0) as i128
        } else {
            size.to_integer().unwrap_or(i128::MAX)
        };
        // As if there was no room for more.
        let kept = usize::try_from(size).ok().filter(|&n| n > 0 && n <= MAX_ALLOCATED).map(|n| n.next_power_of_two());
        let Some(kept) = kept.filter(|k| self.addresses.get_mut().allocated + k <= MAX_ALLOCATED) else {
            return to.iter().try_for_each(|p| self.put_address(p, 0));
        };
        let first = match first {
            Some(first) => {
                let settled = self.settled(first)?;
                let first = settled.unwrap_or_else(|| first.clone());
                Some(if let Operand::Item(_) = first { Operand::Text(self.characters(&first, 1)?) } else { first })
            }
            None => None,
        };
        // A program which LINK started only uses memory which goes with it.
        let lowest = self.cics.start();
        let free = self.addresses.get_mut().free.get_mut(&kept);
        let start = match free.and_then(|all| all.iter().position(|s| *s >= lowest).map(|i| all.swap_remove(i))) {
            Some(start) => start,
            None => {
                self.memory.resize(self.memory.len() + kept, 0);
                self.memory.len() - kept
            }
        };
        let block = start..start + size as usize;
        self.memory[block.clone()].fill(0);
        if let Some(first) = &first {
            move_to(&Kind::Text, &mut self.memory[block.clone()], constant(first))?;
        }
        for (offset, bytes) in pieces {
            self.memory[start + offset..start + offset + bytes.len()].copy_from_slice(bytes);
        }
        let addresses = self.addresses.get_mut();
        addresses.allocated += kept;
        addresses.blocks.insert(start, (block.clone(), kept));
        let address = addresses.give(block);
        to.iter().try_for_each(|p| self.put_address(p, address))
    }

    pub(crate) fn free(&mut self, pointer: &Place) -> Result1<()> {
        let address = address_in(pointer, &self.memory[self.range(pointer)?]);
        let addresses = self.addresses.get_mut();
        let start = addresses.pieces.get(&address).map(|p| p.start);
        let Some((start, (block, kept))) = start.and_then(|s| addresses.blocks.remove(&s).map(|b| (s, b))) else {
            if self.rules().has_gnucobol_pointers() {
                return Ok(());
            }
            return wrong(format!("FREE for {}, which does not have the address of storage from ALLOCATE", pointer.name));
        };
        // This can be in the storage itself.
        self.put_address(pointer, 0)?;
        self.forget(block);
        let addresses = self.addresses.get_mut();
        addresses.allocated -= kept;
        addresses.free.entry(kept).or_default().push(start);
        Ok(())
    }

    // -- programs ------------------------------------------------------------

    fn address_of_program(&self, name_operand: &Operand) -> Result1<u64> {
        let name = self.name_of_program(name_operand)?;
        let callable = match self.find(&name, self.is_dynamic(name_operand))? {
            Some(id) if self.programs[id].parent.is_some() => return wrong(format!("not supported: the address of {name}, which is in another program")),
            Some(id) => {
                self.called_as(id, name_operand)?;
                Callable::Program(id)
            }
            None if self.is_described(&name) => Callable::Described(name),
            None if self.rules().has_gnucobol_pointers() => return Ok(0),
            None => return wrong(format!("there is no program {name:?}")),
        };
        let mut addresses = self.addresses.borrow_mut();
        if let Some((&address, _)) = addresses.programs.iter().find(|p| *p.1 == callable) {
            return Ok(address);
        }
        let address = addresses.take(1);
        addresses.programs.insert(address, callable);
        Ok(address)
    }

    /// The program which CALL names.
    pub(crate) fn callable(&self, program: &Operand) -> Result1<Callable> {
        let Operand::Item(p) = program else { return self.named_callable(program) };
        let Kind::Pointer(_) = &*p.kind else { return self.named_callable(program) };
        let address = address_in(p, &self.memory[self.range(p)?]);
        match self.addresses.borrow().programs.get(&address) {
            Some(c) => Ok(c.clone()),
            None if address == 0 => wrong(format!("the program in {} is called, but it is NULL", p.name)),
            None => wrong(format!("{} is called, but it does not have the address of a program, or of one which was cancelled", p.name)),
        }
    }

    fn named_callable(&self, operand: &Operand) -> Result1<Callable> {
        let name = self.name_of_program(operand)?;
        Ok(self.find(&name, self.is_dynamic(operand))?.map_or(Callable::Described(name), Callable::Program))
    }

    /// For GnuCOBOL its address is still good after CANCEL.
    pub(crate) fn forget_program(&mut self, id: usize) {
        if !self.rules().has_gnucobol_pointers() {
            self.addresses.get_mut().programs.retain(|_, c| *c != Callable::Program(id));
        }
    }
}

fn address_in(pointer: &Place, bytes: &[u8]) -> u64 {
    let Kind::Pointer(p) = &*pointer.kind else { unreachable!("it is a pointer") };
    p.get(bytes)
}
