//! Pointers: items with the address of data, or of a program.
//!
//! An address is a number which the program can keep, move and calculate with, but it does not
//! tell where something is. A piece of storage, such as a record, gets one when it is first
//! asked for. There is always something free after it, and an address of storage which is gone is given again only when
//! no unused one is left ([`Addresses::limit`]), the one gone longest ago first until pieces side by side had to be
//! put together, and from then on by address. So one
//! which goes beyond its piece, or is of something which is gone, is found out when it is used.
//! [`Addresses`] keeps them for the interpreter, where storage is at positions of its memory,
//! and for compiled programs, where it is at addresses of the machine.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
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

/// The addresses which pointers of `size` bytes can have, from 0 to before this.
pub fn addresses_of(size: usize) -> u64 {
    match size {
        0..=7 => 1 << (8 * size),
        _ => FIRST_HELD,
    }
}

/// A binary item of 2, 4 or 8 bytes of a record of which a program takes an address, for the warning where an SQLDA describes
/// an item of the other order of bytes (design/openesql-sqlda.md, "The items at an address").
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RecordNumber {
    pub name: String,
    /// USAGE as the program writes it: COMP, BINARY, COMP-5 and so on.
    pub usage: String,
    /// From the start of the record, of the first occurrence.
    pub offset: usize,
    pub size: usize,
    /// The first byte is the lowest one.
    pub is_little: bool,
    /// Of each OCCURS around it, the outermost first: the bytes from one occurrence to the next, and how many there are.
    pub occurs: Vec<(usize, u64)>,
}

impl RecordNumber {
    /// Whether one of its occurrences begins `distance` bytes after the start of the record.
    fn is_at(&self, distance: u64) -> bool {
        let Some(mut rest) = distance.checked_sub(self.offset as u64) else { return false };
        for &(stride, count) in &self.occurs {
            let n = rest.checked_div(stride as u64).unwrap_or(0).min(count.saturating_sub(1));
            rest -= n * stride as u64;
        }
        rest == 0
    }
}

/// Which list of items it is: of which program, and which of its lists.
type ListOf = (usize, usize);

/// Who gave storage, which tells what can give it back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Origin {
    /// ALLOCATE, GETMAIN of CICS and the like.
    #[default]
    Statement,
    /// [MF] `malloc` of the class library, which FREE takes too, and CBL_FREE_MEM, as `dealloc` calls that (base.cbl of
    /// Personal COBOL 1.1).
    ClassLibrary,
    /// [MF] CBL_ALLOC_MEM: FREE does not take it (GUID-FBF60E44 of Enterprise Developer 11.0).
    Routine,
}

/// Storage which is there until it is given back.
#[derive(Clone, Debug)]
struct Block {
    range: Range<usize>,
    /// What is kept for it.
    kept: usize,
    origin: Origin,
    /// [MF] The program whose CANCEL gives it back (HRCLRHCALL1B).
    owner: Option<usize>,
    is_shared: bool,
    /// [MF] The refusal of its next use, as its INITIAL program has ended (UCA077).
    in_doubt: Option<String>,
}

/// Room for new storage, see [`Addresses::room_for`].
#[derive(Clone, Copy, Debug)]
pub struct Room {
    pub size: usize,
    /// What is kept for it.
    pub kept: usize,
    address: u64,
}

/// The addresses which were given, and the storage of ALLOCATE. Storage is at positions, which
/// [`Addresses::give`] and the like take; `P` is what a program which has an address is.
pub struct Addresses<P> {
    next: u64,
    /// The addresses which the pointers of the run can have, from 0 to before this: with 4 bytes they come to an end.
    limit: u64,
    /// The next one from there on, which no pointer of that size can have.
    beyond: u64,
    /// Those of storage which is gone, with the free ones after them, in the order in which it went. Only where they come to an end.
    gone: VecDeque<Range<u64>>,
    /// The pieces which have one, by where they start.
    given: BTreeMap<usize, u64>,
    /// Where they are, by their addresses.
    pieces: BTreeMap<u64, Range<usize>>,
    /// What ALLOCATE gave and is not free, by where it starts.
    blocks: BTreeMap<usize, Block>,
    /// The bytes which were asked for, of all of them. What is kept for them can be more.
    allocated: usize,
    /// Storage which was given back, by its size, for the interpreter to use again.
    pub free: BTreeMap<usize, Vec<usize>>,
    pub programs: BTreeMap<u64, P>,
    held: RefCell<Held>,
    /// The binary items of the records of which programs took an address, by the address where each record starts. They go with
    /// the storage.
    numbers: BTreeMap<u64, Vec<(ListOf, Vec<RecordNumber>)>>,
}

impl<P> Default for Addresses<P> {
    fn default() -> Addresses<P> {
        Addresses { next: FIRST, limit: FIRST_HELD, beyond: 0, gone: VecDeque::new(), given: BTreeMap::new(), pieces: BTreeMap::new(), blocks: BTreeMap::new(), allocated: 0, free: BTreeMap::new(), programs: BTreeMap::new(), held: RefCell::default(), numbers: BTreeMap::new() }
    }
}

impl<P: PartialEq> Addresses<P> {
    /// How many bytes the smallest pointer of the run has, which tells how many addresses there are.
    pub fn set_pointer_size(&mut self, size: usize) {
        self.limit = addresses_of(size.max(4));
    }

    /// A new address, with `size` bytes after it. Without room for it, one which does not fit in the pointers of the run.
    pub fn take(&mut self, size: usize) -> u64 {
        self.free_address(size).unwrap_or_else(|| {
            let address = self.beyond.max(self.limit);
            self.beyond = address + with_gap(size);
            address
        })
    }

    /// The same, if there is one. At least 16 bytes after it are not used.
    fn free_address(&mut self, size: usize) -> Option<u64> {
        let needed = with_gap(size);
        if self.limit - self.next >= needed {
            let address = self.next;
            self.next += needed;
            return Some(address);
        }
        let mut found = self.gone.iter().position(|r| r.end - r.start >= needed);
        if found.is_none() {
            self.join_gone();
            found = self.gone.iter().position(|r| r.end - r.start >= needed);
        }
        let i = found?;
        let address = self.gone[i].start;
        self.gone[i].start += needed;
        if self.gone[i].is_empty() {
            self.gone.remove(i);
        }
        Some(address)
    }

    /// Puts free addresses together which are side by side, with those which were never used. They are in the order of the
    /// addresses then, and what goes later comes after them.
    fn join_gone(&mut self) {
        let mut all: Vec<Range<u64>> = std::mem::take(&mut self.gone).into();
        all.push(self.next..self.limit);
        all.sort_by_key(|r| r.start);
        self.next = self.limit;
        for r in all {
            match self.gone.back_mut().filter(|last| last.end == r.start) {
                Some(last) => last.end = r.end,
                None => self.gone.push_back(r),
            }
        }
        self.gone.retain(|r| !r.is_empty());
    }

    /// The address of `size` bytes is free. With pointers of 8 bytes the unused ones do not come to an end, so it is not kept.
    fn is_gone(&mut self, address: u64, size: usize) {
        if self.limit == FIRST_HELD || address >= self.limit {
            return;
        }
        let r = address..address + with_gap(size);
        match self.gone.back_mut().filter(|last| last.end == r.start) {
            Some(last) => last.end = r.end,
            None => self.gone.push_back(r),
        }
    }

    /// The address of a piece of storage.
    pub fn give(&mut self, piece: Range<usize>) -> u64 {
        if let Some(&address) = self.given.get(&piece.start) {
            return address;
        }
        let address = self.take(piece.len());
        self.has_address(piece, address)
    }

    fn has_address(&mut self, piece: Range<usize>, address: u64) -> u64 {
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
        let (_, block) = self.blocks.range(..=at).next_back()?;
        block.range.contains(&at).then(|| block.range.clone())
    }

    /// The storage from an address to the end of its piece. `name` is for what is there.
    pub fn storage_at(&self, address: u64, name: &str) -> Result<Range<usize>, String> {
        if address == 0 {
            return Err(crate::end_of_run::error(format!("{name} is used, but it has no address")));
        }
        let held = self.held.borrow();
        let all = if address >= FIRST_HELD { &held.by_number } else { &self.pieces };
        let found = all.range(..=address).next_back();
        match found.map(|(first, piece)| (piece, address - first)).filter(|(piece, offset)| *offset <= piece.len() as u64) {
            Some((piece, offset)) => match self.blocks.get(&piece.start).and_then(|b| b.in_doubt.as_ref()) {
                Some(refusal) => Err(refusal.clone()),
                None => Ok(piece.start + offset as usize..piece.end),
            },
            None => Err(no_storage(name)),
        }
    }

    /// A program took an address in the record which starts at the address `record`: its binary items are kept, once for each
    /// list. A record without storage has none.
    pub fn note_numbers(&mut self, record: u64, of: ListOf, numbers: &[RecordNumber]) {
        if self.piece_with(record).is_none() {
            return;
        }
        let all = self.numbers.entry(record).or_default();
        if !all.iter().any(|(list, _)| *list == of) {
            all.push((of, numbers.to_vec()));
        }
    }

    /// The binary items of `size` bytes which begin at an address, of all records which were noted in its storage.
    pub fn numbers_at(&self, address: u64, size: usize) -> Vec<RecordNumber> {
        let Some(first) = self.piece_with(address) else { return Vec::new() };
        let lists = self.numbers.range(first..=address).flat_map(|(record, lists)| lists.iter().map(move |(_, all)| (address - record, all)));
        lists.flat_map(|(distance, all)| all.iter().filter(move |n| n.size == size && n.is_at(distance))).cloned().collect()
    }

    /// Where the piece of storage begins which has this address.
    fn piece_with(&self, address: u64) -> Option<u64> {
        let (&first, piece) = self.pieces.range(..=address).next_back()?;
        (address - first < piece.len() as u64).then_some(first)
    }

    /// The storage there is gone, or is to be used for something else: its addresses are not
    /// good any more.
    pub fn forget(&mut self, gone: &Range<usize>) {
        let all: Vec<usize> = self.given.range(gone.clone()).map(|g| *g.0).collect();
        for start in all {
            if let Some(address) = self.given.remove(&start) {
                if let Some(piece) = self.pieces.remove(&address) {
                    self.is_gone(address, piece.len());
                    let last = address + piece.len() as u64;
                    self.numbers.retain(|at, _| !(address..=last).contains(at));
                }
            }
        }
        self.held.get_mut().by_number.retain(|_, r| !gone.contains(&r.start));
    }

    /// The room for `size` bytes, with their address, if there is some. It has to be used by [`Addresses::allocated`].
    pub fn room_for(&mut self, size: Decimal) -> Option<Room> {
        let size = allocated_size(size);
        // As if there was no room for more.
        let size = usize::try_from(size).ok().filter(|&n| n > 0 && n <= MAX_ALLOCATED - self.allocated)?;
        Some(Room { size, kept: size.next_power_of_two(), address: self.free_address(size)? })
    }

    /// ALLOCATE gave this storage, for which there was `room`: its address.
    pub fn allocated(&mut self, block: Range<usize>, room: Room) -> u64 {
        self.allocated += room.size;
        self.blocks.insert(block.start, Block { range: block.clone(), kept: room.kept, origin: Origin::Statement, owner: None, is_shared: false, in_doubt: None });
        self.has_address(block, room.address)
    }

    /// The storage at this address is of `origin`. With `owner` it goes with that program ([`Addresses::owned_by`]).
    pub fn is_of(&mut self, address: u64, origin: Origin, owner: Option<usize>, is_shared: bool) {
        let block = self.pieces.get(&address).and_then(|p| self.blocks.get_mut(&p.start)).expect("it was allocated");
        (block.origin, block.owner, block.is_shared) = (origin, owner, is_shared);
    }

    /// [MF] The bytes of all shared memory.
    pub fn shared(&self) -> usize {
        self.blocks.values().filter(|b| b.is_shared).map(|b| b.range.len()).sum()
    }

    /// [MF] Whether CBL_FREE_MEM can give back what starts at this address; the refusal if its program has ended (UCA077).
    pub fn is_of_routine(&self, address: u64) -> Result<bool, String> {
        match self.pieces.get(&address).and_then(|p| self.blocks.get(&p.start)) {
            Some(Block { in_doubt: Some(refusal), .. }) => Err(refusal.clone()),
            Some(b) => Ok(b.origin != Origin::Statement),
            None => Ok(false),
        }
    }

    /// [MF] The addresses of what goes with this program.
    pub fn owned_by(&self, program: usize) -> Vec<u64> {
        self.blocks.values().filter(|b| b.owner == Some(program)).filter_map(|b| self.given.get(&b.range.start).copied()).collect()
    }

    /// [MF] The INITIAL program `program` has ended: what went with it stays to the end of the run, and its use is refused with
    /// `refusal` if there is one.
    pub fn outlive(&mut self, program: usize, refusal: Option<&str>) {
        for b in self.blocks.values_mut().filter(|b| b.owner == Some(program)) {
            (b.owner, b.in_doubt) = (None, refusal.map(str::to_string));
        }
    }

    /// Whether FREE takes what starts at this address, if it is a block: not that of CBL_ALLOC_MEM.
    pub fn is_for_free(&self, address: u64) -> bool {
        self.pieces.get(&address).and_then(|p| self.blocks.get(&p.start)).is_none_or(|b| b.origin != Origin::Routine)
    }

    /// FREE of the storage of ALLOCATE at this address, if it is that: the storage, and how
    /// much was kept for it. Its addresses are not good any more.
    pub fn freed(&mut self, address: u64) -> Option<(Range<usize>, usize)> {
        let start = self.pieces.get(&address).map(|p| p.start)?;
        self.release(start)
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
        let block = self.blocks.remove(&start)?;
        self.allocated -= block.range.len();
        self.forget(&block.range);
        Some((block.range, block.kept))
    }

    /// The storage from `start` on is not there any more.
    pub fn give_up(&mut self, start: usize) {
        self.give_up_but(start, |_| false);
    }

    /// The same, but the blocks which start where `keeps` says stay, as well as all storage
    /// before the end of the last one. Gives what is kept for each of them, in their order.
    pub fn give_up_but(&mut self, start: usize, keeps: impl Fn(usize) -> bool) -> Vec<Range<usize>> {
        let mut out: Vec<Range<usize>> = Vec::new();
        for (at, block) in self.blocks.split_off(&start) {
            if keeps(at) {
                out.push(at..at + block.kept);
                self.blocks.insert(at, block);
            } else {
                self.allocated -= block.range.len();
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
    /// SET, or there was no program of the name (HRLHLHPDFC03), or it is that of a routine of the run-time system, which no pointer can
    /// call: why a CALL ends the run.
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
/// name; `point`: [MF] the entry point which has the name, by [`entry_point`], if no program has it; `routine`: [MF] what a CALL says if the
/// name is that of a routine of the run-time system, by `no_call` of `cobaltite_description::services`.
pub fn entry(name: &str, found: Option<(usize, bool)>, point: Option<Callable>, is_described: bool, routine: Option<String>, pointers: cobaltite_rules::Pointers) -> Result<Option<Callable>, String> {
    match found {
        Some((_, true)) => Err(format!("not supported: the address of {name}, which is in another program")),
        Some((id, false)) => Ok(Some(Callable::Program(id))),
        None if point.is_some() => Ok(point),
        None if is_described => Ok(Some(Callable::Described(name.to_string()))),
        None if pointers == cobaltite_rules::Pointers::GnuCobol => Ok(None),
        None if pointers == cobaltite_rules::Pointers::MicroFocus => Ok(Some(Callable::Unavailable(routine.unwrap_or_else(|| missing(name))))),
        None => Err(crate::end_of_run::error(format!("there is no program {name:?}"))),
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

/// The addresses which `size` bytes take, with at least 16 after them which are not used.
fn with_gap(size: usize) -> u64 {
    (size as u64).next_multiple_of(16) + 16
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
    format!("there are no more addresses for {name}")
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

/// Why what is at an address cannot be used.
pub fn no_storage(name: &str) -> String {
    format!("{name} is used, but its address is not that of any storage, or of storage which is gone")
}

/// Why a parameter cannot be used.
pub fn storage_gone(name: &str) -> String {
    format!("{name} is used, but its storage is gone")
}

/// Why an item in storage at an address does not fit.
pub fn beyond_address(name: &str, last: usize, all: usize) -> String {
    crate::end_of_run::error(format!("{name} goes up to byte {last}, but there are only {all} bytes from the address of its record on"))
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

    fn four_bytes() -> Addresses<usize> {
        let mut all = Addresses::default();
        all.set_pointer_size(4);
        all
    }

    /// Storage of `size` bytes at the position `at`.
    fn allocate(all: &mut Addresses<usize>, at: usize, size: usize) -> Option<u64> {
        let room = all.room_for(Decimal::new(size as i128, 0))?;
        Some(all.allocated(at..at + size, room))
    }

    /// MLM-034, MLM-095: with a small space of addresses in the place of 4 GiB. The address gone longest ago comes first, and only when
    /// no unused one is left.
    #[test]
    fn addresses_are_given_again() {
        let mut all = four_bytes();
        all.limit = FIRST + 3 * 48;
        let given: Vec<u64> = (0..3).map(|i| allocate(&mut all, 100 * i, 32).unwrap()).collect();
        assert_eq!(given, [FIRST, FIRST + 48, FIRST + 96]);
        assert_eq!(allocate(&mut all, 900, 32), None);
        for i in [1, 0] {
            all.freed(given[i]).unwrap();
            assert!(!all.is_there(given[i]));
        }
        assert_eq!(allocate(&mut all, 300, 32), Some(given[1]));
        assert_eq!(allocate(&mut all, 400, 32), Some(given[0]));
        for i in 0..5000 {
            let address = allocate(&mut all, 1000, 32);
            assert_eq!(address.is_some(), i > 0);
            all.freed(address.unwrap_or(given[2])).unwrap();
        }
        // With 8 bytes there are always unused ones, and nothing is kept.
        let mut all: Addresses<usize> = Addresses::default();
        for i in 0..5000 {
            let address = allocate(&mut all, 0, 1 << 20).unwrap();
            assert_eq!(address, FIRST + i * ((1 << 20) + 16));
            all.freed(address).unwrap();
        }
        assert!(all.gone.is_empty());
    }

    /// MLM-096: smaller free addresses side by side are put together, whatever the order in which they were free.
    #[test]
    fn free_addresses_are_joined() {
        let mut all = four_bytes();
        all.limit = FIRST + 3 * 48;
        let given: Vec<u64> = (0..3).map(|i| allocate(&mut all, 100 * i, 32).unwrap()).collect();
        for i in [2, 0, 1] {
            all.freed(given[i]).unwrap();
        }
        assert_eq!(allocate(&mut all, 0, 128), Some(FIRST));
        assert_eq!(allocate(&mut all, 200, 1), None);
        // A record which gets an address then has one which does not fit in its pointer.
        assert_eq!(all.give(500..510), all.limit);
    }

    /// MLM-031: the bytes which were asked for count, not those which are kept.
    #[test]
    fn bytes_asked_for_count() {
        let mut all: Addresses<usize> = Addresses::default();
        let size = 300_000_000;
        let given: Vec<u64> = (0..3).map(|i| allocate(&mut all, i * size, size).unwrap()).collect();
        assert_eq!(allocate(&mut all, 3 * size, size), None);
        all.freed(given[0]).unwrap();
        assert!(allocate(&mut all, 0, MAX_ALLOCATED - 2 * size).is_some());
    }

    fn number(name: &str, offset: usize, size: usize, occurs: &[(usize, u64)]) -> RecordNumber {
        RecordNumber { name: name.into(), usage: "COMP".into(), offset, size, is_little: false, occurs: occurs.to_vec() }
    }

    /// OSD-011, OSD-030, OSD-031: the items at an address, in tables too, of each list once, until their storage is gone.
    #[test]
    fn numbers_of_records() {
        let mut all: Addresses<usize> = Addresses::default();
        let list = [number("A", 0, 4, &[]), number("B", 4, 2, &[(20, 3), (6, 2)]), number("C", 6, 4, &[(20, 3), (6, 2)])];
        let names = |all: &Addresses<usize>, at: u64, size: usize| all.numbers_at(at, size).into_iter().map(|n| n.name).collect::<Vec<_>>();
        let record = all.give(100..164);
        for _ in 0..2 {
            all.note_numbers(record, (0, 0), &list);
        }
        assert_eq!(names(&all, record, 4), ["A"]);
        // The first occurrence, the second of the inner table, and the last one of all; not the third of the inner one.
        for (distance, is_there) in [(4, true), (10, true), (4 + 40 + 6, true), (16, false), (64 - 2, false), (5, false)] {
            assert_eq!(names(&all, record + distance, 2) == ["B"], is_there, "{distance}");
        }
        assert_eq!(names(&all, record + 4, 4), [""; 0]);
        // A record which begins within the storage, as a parameter does, and a list of another program.
        all.note_numbers(record + 4, (1, 0), &[number("L", 0, 2, &[])]);
        assert_eq!(names(&all, record + 4, 2), ["B", "L"]);
        // No storage there.
        all.note_numbers(5, (1, 0), &list);
        assert_eq!(names(&all, 5, 4), [""; 0]);
        all.forget(&(100..164));
        let again = all.give(100..164);
        assert_eq!((names(&all, record, 4), names(&all, again, 4)), (vec![], vec![]));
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
