//! Pointers: items with the address of data, or of a program.
//!
//! An address is a number which the program can keep, move and calculate with, but it does not
//! tell where something is. A piece of storage, such as a record, gets one when it is first
//! asked for. There is always something free after it, and no address is given twice. So one
//! which goes beyond its piece, or is of something which is gone, is found out when it is used.
//! [`Addresses`] keeps them for the interpreter, where storage is at positions of its memory,
//! and for compiled programs, where it is at addresses of the machine.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ops::Range;

use crate::Decimal;

/// All which ALLOCATE can give at the same time, in bytes.
pub const MAX_ALLOCATED: usize = 1 << 30;

/// So that small numbers are no addresses.
pub const FIRST: u64 = 0x1_0000;

/// Where the numbers of [`Addresses::hold`] start, far from those which a pointer gets.
const FIRST_HELD: u64 = 0xC0BA_17E0_0000_0000;

/// The storage which [`Addresses::hold`] was asked for, by its number.
#[derive(Default)]
struct Held {
    by_number: BTreeMap<u64, Range<usize>>,
    next: u64,
}

/// The addresses which were given, and the storage of ALLOCATE. Storage is at positions, which
/// [`Addresses::give`] and the like take; `P` is what a program which has an address is.
pub struct Addresses<P> {
    next: u64,
    /// The pieces which have one, by where they start.
    given: BTreeMap<usize, u64>,
    /// Where they are, by their addresses.
    pieces: BTreeMap<u64, Range<usize>>,
    /// What ALLOCATE gave and is not free, by where it starts, and the storage which is kept for
    /// each.
    blocks: BTreeMap<usize, (Range<usize>, usize)>,
    allocated: usize,
    /// Storage which was given back, by its size, for the interpreter to use again.
    pub free: BTreeMap<usize, Vec<usize>>,
    pub programs: BTreeMap<u64, P>,
    held: RefCell<Held>,
}

impl<P> Default for Addresses<P> {
    fn default() -> Addresses<P> {
        Addresses { next: FIRST, given: BTreeMap::new(), pieces: BTreeMap::new(), blocks: BTreeMap::new(), allocated: 0, free: BTreeMap::new(), programs: BTreeMap::new(), held: RefCell::default() }
    }
}

impl<P: PartialEq> Addresses<P> {
    /// A new address, with `size` bytes after it.
    pub fn take(&mut self, size: usize) -> u64 {
        let address = self.next;
        // At least 16 bytes after it are not used.
        self.next = (address + size as u64).next_multiple_of(16) + 16;
        address
    }

    /// The address of a piece of storage.
    pub fn give(&mut self, piece: Range<usize>) -> u64 {
        if let Some(&address) = self.given.get(&piece.start) {
            return address;
        }
        let address = self.take(piece.len());
        self.given.insert(piece.start, address);
        self.pieces.insert(address, piece);
        address
    }

    /// A number by which [`Addresses::storage_at`] finds this storage until it is gone: where a host variable was when a
    /// statement took its address, which is no pointer of the program (REF of SET DESCRIPTOR, Pro*COBOL Programmer's Guide
    /// 10.2, 10-6). It does not change the addresses which [`Addresses::give`] gives. The storage need not be a piece.
    pub fn hold(&self, storage: Range<usize>) -> u64 {
        let mut held = self.held.borrow_mut();
        if let Some((&number, _)) = held.by_number.iter().find(|(_, r)| **r == storage) {
            return number;
        }
        let number = FIRST_HELD + held.next;
        held.next += (storage.len() as u64).next_multiple_of(16) + 16;
        held.by_number.insert(number, storage);
        number
    }

    /// Whether [`Addresses::storage_at`] finds something there.
    pub fn is_there(&self, address: u64) -> bool {
        self.storage_at(address, "").is_ok()
    }

    /// The storage of ALLOCATE which `at` is in.
    pub fn block_with(&self, at: usize) -> Option<Range<usize>> {
        let (_, (block, _)) = self.blocks.range(..=at).next_back()?;
        block.contains(&at).then(|| block.clone())
    }

    /// The storage from an address to the end of its piece. `name` is for what is there.
    pub fn storage_at(&self, address: u64, name: &str) -> Result<Range<usize>, String> {
        if address == 0 {
            return Err(format!("{name} is used, but it has no address"));
        }
        let held = self.held.borrow();
        let all = if address >= FIRST_HELD { &held.by_number } else { &self.pieces };
        let found = all.range(..=address).next_back();
        match found.map(|(first, piece)| (piece, address - first)).filter(|(piece, offset)| *offset <= piece.len() as u64) {
            Some((piece, offset)) => Ok(piece.start + offset as usize..piece.end),
            None => Err(format!("{name} is used, but its address is not that of any storage, or of storage which is gone")),
        }
    }

    /// The storage there is gone, or is to be used for something else: its addresses are not
    /// good any more.
    pub fn forget(&mut self, gone: &Range<usize>) {
        let all: Vec<usize> = self.given.range(gone.clone()).map(|g| *g.0).collect();
        for start in all {
            if let Some(address) = self.given.remove(&start) {
                self.pieces.remove(&address);
            }
        }
        self.held.get_mut().by_number.retain(|_, r| !gone.contains(&r.start));
    }

    /// How much storage ALLOCATE keeps for `size` bytes, if there is room for them.
    pub fn room_for(&self, size: Decimal) -> Option<(usize, usize)> {
        let size = allocated_size(size);
        // As if there was no room for more.
        let kept = usize::try_from(size).ok().filter(|&n| n > 0 && n <= MAX_ALLOCATED).map(|n| n.next_power_of_two())?;
        (self.allocated + kept <= MAX_ALLOCATED).then_some((size as usize, kept))
    }

    /// ALLOCATE gave this storage, and keeps `kept` bytes for it: its address.
    pub fn allocated(&mut self, block: Range<usize>, kept: usize) -> u64 {
        self.allocated += kept;
        self.blocks.insert(block.start, (block.clone(), kept));
        self.give(block)
    }

    /// FREE of the storage of ALLOCATE at this address, if it is that: the storage, and how
    /// much was kept for it. Its addresses are not good any more.
    pub fn freed(&mut self, address: u64) -> Option<(Range<usize>, usize)> {
        let start = self.pieces.get(&address).map(|p| p.start)?;
        let (block, kept) = self.blocks.remove(&start)?;
        self.allocated -= kept;
        self.forget(&block);
        Some((block, kept))
    }

    /// Whether an address was given of storage which starts in `range`.
    pub fn has_given(&self, range: Range<usize>) -> bool {
        self.given.range(range).next().is_some()
    }

    /// Where the storage of ALLOCATE starts which is not free.
    pub fn block_starts(&self) -> impl Iterator<Item = usize> + '_ {
        self.blocks.keys().copied()
    }

    /// The storage of ALLOCATE which starts at `start` is free, as after FREE: the storage, and
    /// how much was kept for it.
    pub fn release(&mut self, start: usize) -> Option<(Range<usize>, usize)> {
        let (block, kept) = self.blocks.remove(&start)?;
        self.allocated -= kept;
        self.forget(&block);
        Some((block, kept))
    }

    /// The storage from `start` on is not there any more.
    pub fn give_up(&mut self, start: usize) {
        self.give_up_but(start, |_| false);
    }

    /// The same, but the blocks which start where `keeps` says stay, as well as all storage
    /// before the end of the last one. Gives what is kept for each of them, in their order.
    pub fn give_up_but(&mut self, start: usize, keeps: impl Fn(usize) -> bool) -> Vec<Range<usize>> {
        let mut out: Vec<Range<usize>> = Vec::new();
        for (at, (block, kept)) in self.blocks.split_off(&start) {
            if keeps(at) {
                out.push(at..at + kept);
                self.blocks.insert(at, (block, kept));
            } else {
                self.allocated -= kept;
            }
        }
        let mut from = start;
        for r in &out {
            self.forget(&(from..r.start));
            from = r.end;
        }
        self.forget(&(from..usize::MAX));
        for (size, all) in self.free.iter_mut() {
            all.retain(|s| *s < start || s + size <= from);
        }
        out
    }

    /// The address of a program.
    pub fn of_program(&mut self, program: P) -> u64 {
        if let Some((&address, _)) = self.programs.iter().find(|p| *p.1 == program) {
            return address;
        }
        let address = self.take(1);
        self.programs.insert(address, program);
        address
    }
}

/// What a pointer to a program has the address of.
#[derive(Clone, Debug, PartialEq)]
pub enum Callable {
    /// Which of the programs it is.
    Program(usize),
    /// One which is only described, by the description of the input.
    Described(String),
    /// [MF] An entry point of an ENTRY statement: of which program, and which of its entry points.
    Entry(usize, usize),
    /// [MF] The error procedure of the COBOL system, which the address is of where the entry point was not available at the
    /// SET, or there was no program of the name (HRLHLHPDFC03): why a CALL ends the run.
    Unavailable(String),
}

/// [MF] What SET ... TO ENTRY has the address of for entry point `k`, called `entry`, of program `id`, called `program`:
/// "If the referenced procedure is not available at the time of execution of the SET statement, then the sending value
/// represents the address of a COBOL system error procedure" (HRLHLHPDFC03). `is_available`: the program itself was called
/// and not cancelled since, which an entry point can only be used after (HRPGRHPROG03 of Visual COBOL 11.0).
pub fn entry_point((id, k): (usize, usize), entry: &str, program: &str, is_available: bool) -> Callable {
    if is_available { Callable::Entry(id, k) } else { Callable::Unavailable(unavailable(entry, program)) }
}

/// What follows the name of the pointer in the message of a CALL of [`Callable::Unavailable`].
pub fn unavailable(entry: &str, program: &str) -> String {
    format!(
        " is called, but it does not have the address of the entry point {entry}, which was not available at SET ... TO ENTRY (HRLHLHPDFC03): \
         {program} itself has to be called before (HRPGRHPROG03)"
    )
}

/// The same where SET ... TO ENTRY found no program and no entry point of this name.
pub fn missing(program: &str) -> String {
    format!(" is called, but there was no program {program:?} when SET gave it the address (HRLHLHPDFC03)")
}

/// SET … TO ENTRY of the program `name`: what it has the address of, or `None` for NULL.
/// `found` is the program which the name stands for, if there is one, with whether it is in
/// another one; `is_described`: whether the description of the input tells of a program by that
/// name; `point`: [MF] the entry point which has the name, by [`entry_point`], if no program has it.
pub fn entry(name: &str, found: Option<(usize, bool)>, point: Option<Callable>, is_described: bool, pointers: cobaltite_rules::Pointers) -> Result<Option<Callable>, String> {
    match found {
        Some((_, true)) => Err(format!("not supported: the address of {name}, which is in another program")),
        Some((id, false)) => Ok(Some(Callable::Program(id))),
        None if point.is_some() => Ok(point),
        None if is_described => Ok(Some(Callable::Described(name.to_string()))),
        None if pointers == cobaltite_rules::Pointers::GnuCobol => Ok(None),
        None if pointers == cobaltite_rules::Pointers::MicroFocus => Ok(Some(Callable::Unavailable(missing(name)))),
        None => Err(format!("there is no program {name:?}")),
    }
}

impl Addresses<Callable> {
    /// The program which a CALL through the pointer `name`, which has `address`, calls.
    pub fn called(&self, address: u64, name: &str) -> Result<&Callable, String> {
        match self.programs.get(&address) {
            Some(Callable::Unavailable(why)) => Err(format!("{name}{why}")),
            Some(c) => Ok(c),
            None if address == 0 => Err(format!("the program in {name} is called, but it is NULL")),
            None => Err(format!("{name} is called, but it does not have the address of a program, or of one which was cancelled")),
        }
    }

    /// CANCEL of program `id`: its addresses are not good any more, but for GnuCOBOL they are.
    pub fn cancelled(&mut self, id: usize, has_gnucobol_pointers: bool) {
        if !has_gnucobol_pointers {
            self.programs.retain(|_, c| !matches!(c, Callable::Program(i) | Callable::Entry(i, _) if *i == id));
        }
    }
}

/// The bytes which ALLOCATE gives for a number of them: what is after the point counts as one
/// more.
fn allocated_size(size: Decimal) -> i128 {
    if size.scale > 0 {
        let one = 10i128.pow(size.scale as u32);
        size.value.div_euclid(one) + (size.value.rem_euclid(one) > 0) as i128
    } else {
        size.to_integer().unwrap_or(i128::MAX)
    }
}

/// SET … UP BY and DOWN BY: what is after the point is cut off.
pub fn moved_by(address: u64, by: Decimal) -> u64 {
    let by = if by.scale > 0 { by.value / 10i128.pow(by.scale as u32) } else { by.to_integer().unwrap_or(0) };
    address.wrapping_add(by as u64)
}

impl<P> Addresses<P> {
    /// SET … UP BY and DOWN BY for Micro Focus: what is outside the record which the pointer
    /// points into cannot be foretold (HRLHLHPDFC03), so it has to stay in it.
    pub fn moved_within(&self, address: u64, by: Decimal, name: &str) -> Result<u64, String> {
        let moved = moved_by(address, by);
        let record = self.pieces.range(..=address).next_back().filter(|(&first, piece)| address - first <= piece.len() as u64);
        match record.is_some_and(|(&first, piece)| first <= moved && moved - first <= piece.len() as u64) {
            true => Ok(moved),
            false => Err(format!("{name} would point outside the record which it points into")),
        }
    }
}

/// Why a pointer cannot have an address.
pub fn no_more_addresses(name: &str) -> String {
    format!("there are no more addresses for {name}, as each is only used once")
}

/// Why something has no address.
pub fn no_address(name: &str) -> String {
    format!("not supported: the address of {name}")
}

/// Why something in a record without an address has none, unless the rules of GnuCOBOL give
/// it one all the same: then it is its offset in the record.
pub fn without_address(offset: usize, name: &str, has_gnucobol_pointers: bool) -> Result<u64, String> {
    match offset > 0 && !has_gnucobol_pointers {
        true => Err(format!("there is no address of {name}, as the record which it is in has none")),
        false => Ok(offset as u64),
    }
}

/// Why FREE cannot give back what a pointer has.
pub fn not_allocated(name: &str) -> String {
    format!("FREE for {name}, which does not have the address of storage from ALLOCATE")
}

/// Why a parameter cannot be used.
pub fn storage_gone(name: &str) -> String {
    format!("{name} is used, but its storage is gone")
}

/// Why an item in storage at an address does not fit.
pub fn beyond_address(name: &str, last: usize, all: usize) -> String {
    format!("{name} goes up to byte {last}, but there are only {all} bytes from the address of its record on")
}

/// Why something which is to have `size` bytes at an address does not fit there.
pub fn fewer_bytes(name: &str, size: usize, there: usize) -> String {
    format!("{name} has {size} bytes, but there are only {there} from its address on")
}

/// How one is kept. Its length is that of the item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Pointer {
    /// The first byte is the last one of the address.
    pub is_little: bool,
    /// It is the address of a program: PROCEDURE-POINTER and the like.
    pub of_program: bool,
}

impl Pointer {
    pub fn get(&self, bytes: &[u8]) -> u64 {
        let add = |n: u64, b: &u8| n << 8 | *b as u64;
        if self.is_little { bytes.iter().rev().fold(0, add) } else { bytes.iter().fold(0, add) }
    }

    /// Gives whether it fits.
    pub fn put(&self, bytes: &mut [u8], address: u64) -> bool {
        let all = address.to_be_bytes();
        let Some(start) = all.len().checked_sub(bytes.len()) else {
            let more = bytes.len() - all.len();
            let (zeros, rest) = if self.is_little { bytes.split_at_mut(all.len()) } else { bytes.split_at_mut(more) };
            let (zeros, rest) = if self.is_little { (rest, zeros) } else { (zeros, rest) };
            zeros.fill(0);
            return self.put(rest, address);
        };
        if all[..start].iter().any(|b| *b != 0) {
            return false;
        }
        bytes.copy_from_slice(&all[start..]);
        if self.is_little {
            bytes.reverse();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes() {
        let (big, little) = (Pointer { is_little: false, of_program: false }, Pointer { is_little: true, of_program: false });
        let mut four = [9; 4];
        assert!(big.put(&mut four, 0x1020));
        assert_eq!(four, [0, 0, 0x10, 0x20]);
        assert!(!big.put(&mut four, 1 << 32));
        assert_eq!(big.get(&four), 0x1020);
        let mut eight = [9; 8];
        assert!(little.put(&mut eight, 0x1020));
        assert_eq!(eight, [0x20, 0x10, 0, 0, 0, 0, 0, 0]);
        assert_eq!(little.get(&eight), 0x1020);
    }

    /// Storage which is held is found by its number until it is gone, and takes no address from the pointers.
    #[test]
    fn held_storage() {
        let mut all: Addresses<usize> = Addresses::default();
        let (a, b) = (all.hold(100..110), all.hold(200..205));
        assert_eq!((all.hold(100..110), all.give(100..140)), (a, FIRST));
        assert_eq!((all.storage_at(a + 2, "X"), all.storage_at(b, "Y")), (Ok(102..110), Ok(200..205)));
        assert!(all.storage_at(a + 11, "X").is_err());
        all.forget(&(90..150));
        assert_eq!((all.is_there(a), all.is_there(b), all.is_there(FIRST)), (false, true, false));
        assert_ne!(all.hold(100..110), a);
    }
}
