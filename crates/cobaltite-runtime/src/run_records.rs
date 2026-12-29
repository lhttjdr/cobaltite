//! [MF] What separate runs which have one file open together tell each other: who has it open and how, and which records are locked.
//!
//! It is one file beside the data, `<name>.cobaltite-records`, and nearly all of it is locks of the operating system on single bytes far behind its
//! end, which the system frees when a run ends, however it ends. [`crate::run_lock`] tells why these are not on the data. The runtime of Java
//! (`RunRecords` in `CobolFile.java`) has the same bytes:
//!
//! - **The gate**, one byte. Who changes one of the other bytes or the data has it alone, who looks shares it. It is waited for: each has it only for one
//!   operation. A run which has it already does not wait for itself.
//! - **Who is there**: an area for each [`Area`], in which a run has one byte, the first which is free. So whether another run is there is one question
//!   for the whole area.
//! - **Records**: [`SPAN`] bytes for each. The first one is a certain lock (status 9/068), and there are [`SLOTS`] for each set of doubts
//!   (`Doubt` in [`crate::record_locks`]), as several runs can have the same doubt on one record.
//!
//! A byte which is held is always locked for one run alone, and who only asks shares it for a moment: so two who ask do not find each other. The bytes
//! which this run has itself are left out of the question. Those of one run are of the run and not of each of its files: which file it is
//! is told by the table of the run.
//!
//! In the file itself are [`MAGIC`] and a number which grows when a run comes which can replace records: who reads finds by it that its buffer
//! can be old. The last run which leaves removes the file, and writes `x` into it, by which one who had opened it before starts again.
//!
//! A relative or indexed file which runs change together keeps its changes in the file from [`HEADER`] on, which is version 2 of the same side
//! file: the description of its records, the state of the data file when the changes began, and then one [`Entry`] for each WRITE, REWRITE or
//! DELETE. While only [`MAGIC`] is there the file has no entries. The data file is not touched while any run has it open; the last run which can
//! write puts the changes there at CLOSE and removes the file. A run which was killed leaves its changes; a half entry at the end is cut off.
//!
//! What begins with [`FAMILY`] in another way is of a later version, which can keep changes there that are not in the data yet. It is never removed or
//! written over here, also if it became so while this run has it open, and the data beside it is not opened: [`is_of_later_version`].

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use crate::run_lock::{opened, PAUSE};

/// Whether this system has locks for single bytes which those of Java see.
pub const IS_POSSIBLE: bool = cfg!(any(target_os = "linux", target_os = "android", target_vendor = "apple", windows));

/// How often a file which its last user has just removed is given up for a new one.
const TRIES: usize = 100;
/// What the file begins with, as soon as there is something in it.
pub(crate) const MAGIC: &[u8; 8] = b"cobrec1\n";
/// What it begins with when it has entries of a relative or indexed file (version 2 of this format): [`Description`], two states of the data file,
/// and the [`Entry`]s from [`entries_at`] on.
pub(crate) const HEADER: &[u8; 8] = b"cobrec2\n";
/// How all versions of it begin.
const FAMILY: &[u8] = b"cobrec";
/// The kinds of an entry.
pub(crate) const WRITE: u8 = 1;
pub(crate) const REWRITE: u8 = 2;
pub(crate) const DELETE: u8 = 3;

/// Where the locks begin. No data comes near it.
const BASE: u64 = 1 << 60;
const GATE: u64 = BASE;
/// How many bytes each [`Area`] has.
const AREA: u64 = 1 << 20;
/// Where the areas for the layouts begin, and how many bytes each has.
const LAYOUTS: u64 = BASE + (1 << 56);
const LAYOUT: u64 = 1 << 16;
const LAYOUTS_END: u64 = LAYOUTS + (LAYOUT << 34);
const RECORDS: u64 = BASE + (1 << 59);
/// The bytes of a record, and those of a set of doubts in it.
const SPAN: u64 = 1024;
const SLOTS: u64 = 128;
/// The records have to stay below 2^63.
const LAST_RECORD: u64 = (1 << 49) - 1;

/// What a run tells of a file which it has open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u64)]
pub enum Area {
    /// It has it open at all.
    Open = 1,
    /// Open I-O: records can be replaced where they are.
    Replaces = 2,
    /// Open I-O with records which can be locked.
    Locks = 3,
    /// The same, and no page tells what it locks: UFI033.
    Unknown = 4,
    /// An EXTERNAL file whose programs differ in how it locks records.
    Differs = 5,
    /// It does not look at locks for records.
    Blind = 6,
}

/// The file, as this run has it open: once for all its files on one path.
#[derive(Debug)]
pub struct RunRecords {
    file: File,
    path: PathBuf,
    /// How many have the gate in this run, one in the other, and whether for this run alone.
    depth: Cell<usize>,
    is_alone: Cell<bool>,
    /// The bytes which this run holds.
    bytes: RefCell<BTreeSet<u64>>,
    /// The areas in which this run is, by their first bytes: the byte which it has, and for how many files.
    areas: RefCell<BTreeMap<u64, (u64, usize)>>,
    /// The locks on records: for each the sets of doubts, 0 for a certain one, with the byte.
    records: RefCell<BTreeMap<u64, Vec<(u8, u64)>>>,
    members: Cell<usize>,
}

impl Drop for RunRecords {
    fn drop(&mut self) {
        // What [`Turn`] and [`Member`] did not give back, as after an error. Not only by closing the file, as in [`crate::run_lock`]: a process which another
        // thread starts has the open file too until its program is there. On Windows the system unlocks what is left after closing, but "the time it takes
        // [...] depends upon available system resources", so "it is recommended that your process explicitly unlock all files it has locked"
        // (https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-lockfileex, Remarks): there with the ranges which were locked.
        #[cfg(unix)]
        let _ = unlock(&self.file, 0, 0);
        #[cfg(windows)]
        {
            let _ = unlock(&self.file, GATE, 1);
            for byte in self.bytes.take() {
                let _ = unlock(&self.file, byte, 1);
            }
        }
    }
}

/// While this is there the run has the gate.
#[derive(Debug)]
pub struct Turn(Rc<RunRecords>);

impl Drop for Turn {
    fn drop(&mut self) {
        let depth = self.0.depth.get() - 1;
        self.0.depth.set(depth);
        if depth == 0 {
            let _ = unlock(&self.0.file, GATE, 1);
        }
    }
}

/// A file of the run which is open: what it told goes with it.
#[derive(Debug)]
pub struct Member {
    pub runs: Rc<RunRecords>,
    areas: RefCell<Vec<u64>>,
}

impl Member {
    /// With the gate for this run alone. Once for each area.
    pub fn enter(&self, area: Area) -> io::Result<()> {
        self.enter_at(area.first(), AREA)
    }

    /// The same for the way in which it describes the records, a number below 2^34.
    pub fn enter_layout(&self, layout: u64) -> io::Result<()> {
        self.enter_at(LAYOUTS + layout * LAYOUT, LAYOUT)
    }

    fn enter_at(&self, first: u64, count: u64) -> io::Result<()> {
        if self.areas.borrow().contains(&first) {
            return Ok(());
        }
        self.runs.enter(first, count)?;
        self.areas.borrow_mut().push(first);
        Ok(())
    }
}

impl Drop for Member {
    fn drop(&mut self) {
        // Without the gate the bytes go when the run ends.
        let Ok(_turn) = self.runs.turn(true) else { return };
        self.areas.take().into_iter().for_each(|first| self.runs.leave(first));
        self.runs.members.set(self.runs.members.get() - 1);
        let is_last = self.runs.members.get() == 0 && matches!(self.runs.others(Area::Open), Ok(false));
        if is_last && self.runs.start().is_ok_and(|start| is_ours(&start)) && std::fs::remove_file(&self.runs.path).is_ok() {
            let _ = write_at(&self.runs.file, b"x", 0);
        }
    }
}

impl Area {
    fn first(self) -> u64 {
        BASE + self as u64 * AREA
    }
}

impl RunRecords {
    /// Opens the file `path`, which is made if it is not there, and takes the gate for this run alone. Only for a path which this run does not have open
    /// already.
    pub fn join(path: &Path) -> io::Result<(Rc<RunRecords>, Turn)> {
        for tried in 1.. {
            let is_last = tried >= TRIES;
            match opened(path) {
                Ok(file) => {
                    let runs = Rc::new(RunRecords {
                        file,
                        path: path.into(),
                        depth: Cell::new(0),
                        is_alone: Cell::new(false),
                        bytes: RefCell::default(),
                        areas: RefCell::default(),
                        records: RefCell::default(),
                        members: Cell::new(0),
                    });
                    let turn = runs.turn(true)?;
                    let start = runs.start()?;
                    if is_ours(&start) || start.as_slice() == HEADER.as_slice() && read_header(&runs.file).is_ok() {
                        return Ok((runs, turn));
                    }
                    if start[0] != b'x' || is_last {
                        return Err(io::Error::other("the file is not one of these files with locks"));
                    }
                    // It was removed after it was opened here.
                }
                Err((_, true)) if !is_last => {}
                Err((e, _)) => return Err(e),
            }
            std::thread::sleep(PAUSE);
        }
        unreachable!("ends at the last try")
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The open file itself, for the header and the entries of a relative or indexed file; only while this run has the gate.
    pub(crate) fn file(&self) -> &File {
        &self.file
    }

    /// After the file was removed by its last user: one which had opened it before finds that it is gone and starts again.
    pub(crate) fn mark_removed(&self) -> io::Result<()> {
        write_at(&self.file, b"x", 0)
    }

    /// Whether its last user has removed it, while this run was none. With the gate.
    pub(crate) fn is_removed(&self) -> bool {
        self.start().is_ok_and(|start| start.first() == Some(&b'x'))
    }

    /// Whether a file of this run which others can change beside it is open.
    pub(crate) fn is_user(&self) -> bool {
        self.members.get() > 0
    }

    /// Whether the file is still at its place: `Some(false)` if other runs have made another one there, `None` if none is there or it is not known. Its last user
    /// removes it, and can be killed before the mark; else something else removed it, also while this run is a user.
    pub(crate) fn is_at_its_place(&self) -> Option<bool> {
        crate::one_path::is_at(&self.file, &self.path)
    }

    /// Takes the gate, for this run alone or together with others who only look, and waits for it.
    pub fn turn(self: &Rc<Self>, is_alone: bool) -> io::Result<Turn> {
        let is_there = self.depth.get() > 0;
        if !is_there || is_alone && !self.is_alone.get() {
            if is_there {
                unlock(&self.file, GATE, 1)?;
            }
            lock(&self.file, is_alone, GATE, 1, true)?;
            self.is_alone.set(is_alone);
        }
        self.depth.set(self.depth.get() + 1);
        Ok(Turn(self.clone()))
    }

    /// One more file of the run which has it open. With the gate for this run alone.
    pub fn member(self: &Rc<Self>) -> Member {
        self.members.set(self.members.get() + 1);
        Member { runs: self.clone(), areas: RefCell::default() }
    }

    fn enter(&self, first: u64, count: u64) -> io::Result<()> {
        if let Some((_, users)) = self.areas.borrow_mut().get_mut(&first) {
            *users += 1;
            return Ok(());
        }
        let byte = self.first_free(first, count)?;
        self.areas.borrow_mut().insert(first, (byte, 1));
        if first == Area::Replaces.first() {
            self.count_change().inspect_err(|_| self.leave(first))?;
        }
        Ok(())
    }

    fn count_change(&self) -> io::Result<()> {
        let number = (self.changes()? + 1).to_be_bytes();
        // How it begins is written once only.
        if self.start()?.len() == MAGIC.len() { write_at(&self.file, &number, 8) } else { write_at(&self.file, &[*MAGIC, number].concat(), 0) }
    }

    fn start(&self) -> io::Result<Vec<u8>> {
        let mut start = [0; 8];
        let count = read_at(&self.file, &mut start, 0)?;
        Ok(start[..count].to_vec())
    }

    /// For tests: takes all of the area, so that no run can enter it as long as this is there.
    #[doc(hidden)]
    pub fn fill(&self, area: Area) -> io::Result<bool> {
        lock(&self.file, true, area.first(), AREA, false)
    }

    fn leave(&self, first: u64) {
        let mut areas = self.areas.borrow_mut();
        let Some((byte, users)) = areas.get_mut(&first) else { return };
        *users -= 1;
        if *users == 0 {
            self.give_back(*byte);
            areas.remove(&first);
        }
    }

    /// The number which grows when a run comes which can replace records.
    pub fn changes(&self) -> io::Result<u64> {
        let mut number = [0; 8];
        Ok(if read_at(&self.file, &mut number, 8)? == 8 { u64::from_be_bytes(number) } else { 0 })
    }

    /// Whether another run is in this area.
    pub fn others(&self, area: Area) -> io::Result<bool> {
        self.is_taken(area.first(), area.first() + AREA)
    }

    /// Whether another run describes the records in another way than `layout`.
    pub fn others_differ(&self, layout: u64) -> io::Result<bool> {
        let first = LAYOUTS + layout * LAYOUT;
        Ok(self.is_taken(LAYOUTS, first)? || self.is_taken(first + LAYOUT, LAYOUTS_END)?)
    }

    // -- records -------------------------------------------------------------

    /// How other runs have locked the record: the sets of doubts, 0 for a certain lock. With the gate.
    pub fn locked(&self, record: u64) -> io::Result<Vec<u8>> {
        let first = first_of(record)?;
        if !self.is_taken(first, first + SPAN)? {
            return Ok(Vec::new());
        }
        let mut all = Vec::new();
        for set in 0..(SPAN / SLOTS) {
            if self.is_taken(first + set * SLOTS, first + (set + 1) * SLOTS)? {
                all.push(set as u8);
            }
        }
        Ok(all)
    }

    /// The locks of this run on the record are these from now on.
    pub fn publish(self: &Rc<Self>, record: u64, sets: &BTreeSet<u8>) -> io::Result<()> {
        let had = self.records.borrow().get(&record).cloned().unwrap_or_default();
        let new: Vec<u8> = sets.iter().copied().filter(|set| !had.iter().any(|(s, _)| s == set)).collect();
        if new.is_empty() && had.len() == sets.len() {
            return Ok(());
        }
        let first = first_of(record)?;
        let mut now = had.clone();
        if !new.is_empty() {
            // The new ones first, so that a record which stays locked is never free between.
            let _turn = self.turn(true)?;
            for set in new {
                let byte = self.first_free(first + set as u64 * SLOTS, if set == 0 { 1 } else { SLOTS });
                match byte {
                    Ok(byte) => now.push((set, byte)),
                    Err(e) => {
                        self.records.borrow_mut().insert(record, now);
                        return Err(e);
                    }
                }
            }
        }
        now.retain(|(set, byte)| {
            let stays = sets.contains(set);
            if !stays {
                self.give_back(*byte);
            }
            stays
        });
        let mut records = self.records.borrow_mut();
        if now.is_empty() {
            records.remove(&record);
        } else {
            records.insert(record, now);
        }
        Ok(())
    }

    /// The records which this run has locked.
    pub fn published(&self) -> Vec<u64> {
        self.records.borrow().keys().copied().collect()
    }

    // -- bytes ---------------------------------------------------------------

    /// Takes the first byte of these which is free. With the gate for this run alone.
    fn first_free(&self, first: u64, count: u64) -> io::Result<u64> {
        for byte in first..first + count {
            if !self.bytes.borrow().contains(&byte) && lock(&self.file, true, byte, 1, false)? {
                self.bytes.borrow_mut().insert(byte);
                return Ok(byte);
            }
        }
        Err(io::Error::other("no lock is free"))
    }

    fn give_back(&self, byte: u64) {
        if self.bytes.borrow_mut().remove(&byte) {
            let _ = unlock(&self.file, byte, 1);
        }
    }

    /// Whether another run holds one of the bytes from `from` to before `to`.
    fn is_taken(&self, from: u64, to: u64) -> io::Result<bool> {
        let bytes = self.bytes.borrow();
        let mut at = from;
        for own in bytes.range(from..to).copied().chain([to]) {
            if at < own {
                if !lock(&self.file, false, at, own - at, false)? {
                    return Ok(true);
                }
                unlock(&self.file, at, own - at)?;
            }
            at = own + 1;
        }
        Ok(false)
    }
}

/// In the byte of a key which tells whether it has duplicates: it has SUPPRESS, whose character is the next byte.
const SPARSE: u8 = 2;

/// The same: it is a split key, whose further parts follow, their number in 4 bytes, and the start and the end of each.
const SPLIT: u8 = 4;
/// More parts than this has no key: what tells them is no description.
const MOST_PARTS: usize = 4096;

/// A key in a [`Description`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct KeyPlace {
    /// Its start and its end.
    pub(crate) place: (u64, u64),
    pub(crate) duplicates: bool,
    /// The character of SUPPRESS.
    pub(crate) sparse: Option<u8>,
    /// The further parts of a split key.
    pub(crate) more: Vec<(u64, u64)>,
}

/// How a relative or indexed file describes its records, as the header of a side file with entries keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Description {
    /// 0 relative, 1 fixed, 2 varying, 3 counted, 4 headed.
    pub(crate) kind: u8,
    pub(crate) largest: u64,
    pub(crate) keys: Vec<KeyPlace>,
}

impl Description {
    pub(crate) fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.length());
        out.push(self.kind);
        out.extend(self.largest.to_be_bytes());
        out.extend((self.keys.len() as u32).to_be_bytes());
        for k in &self.keys {
            out.extend(k.place.0.to_be_bytes());
            out.extend(k.place.1.to_be_bytes());
            out.push(u8::from(k.duplicates) | if k.sparse.is_some() { SPARSE } else { 0 } | if k.more.is_empty() { 0 } else { SPLIT });
            out.extend(k.sparse);
            if !k.more.is_empty() {
                out.extend((k.more.len() as u32).to_be_bytes());
                k.more.iter().for_each(|p| out.extend([p.0.to_be_bytes(), p.1.to_be_bytes()].concat()));
            }
        }
        out
    }

    /// How many bytes [`Self::bytes`] has.
    pub(crate) fn length(&self) -> usize {
        let more = |k: &KeyPlace| if k.more.is_empty() { 0 } else { 4 + 16 * k.more.len() };
        13 + self.keys.iter().map(|k| 17 + usize::from(k.sparse.is_some()) + more(k)).sum::<usize>()
    }

    /// Whether some key has SUPPRESS.
    pub(crate) fn is_sparse(&self) -> bool {
        self.keys.iter().any(|k| k.sparse.is_some())
    }

    /// Whether some key has several parts.
    pub(crate) fn is_split(&self) -> bool {
        self.keys.iter().any(|k| !k.more.is_empty())
    }

    /// The number in the areas of layouts: the same for two runs which describe the records in the same way.
    pub(crate) fn number(&self) -> u64 {
        sum(&self.bytes()) & ((1 << 34) - 1)
    }
}

/// A change of a relative or indexed file, in the side file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    pub(crate) kind: u8,
    /// For a relative file the number of the record, for an indexed one its place: the place in the data file and then of the entries.
    pub(crate) number: u64,
    /// The length of the record, as the file has it.
    pub(crate) length: u64,
    pub(crate) record: Vec<u8>,
}

impl Entry {
    fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(29 + self.record.len());
        out.push(self.kind);
        out.extend(self.number.to_be_bytes());
        out.extend(self.length.to_be_bytes());
        out.extend((self.record.len() as u32).to_be_bytes());
        out.extend(&self.record);
        let check = sum(&out);
        out.extend(check.to_be_bytes());
        out
    }
}

/// Checksum of bytes: FNV-1a with 64 bits; Java has the same.
pub(crate) fn sum(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Where the entries begin: after the magic, the count of changes, the description and the two states of the data file.
pub(crate) fn entries_at(description: &Description) -> u64 {
    16 + description.length() as u64 + 32
}

/// The description, the state of the data file when the entries began, and its state after they were applied (0, 0 if not written yet): length
/// and checksum of each.
pub(crate) type Header = (Description, (u64, u64), (u64, u64));

fn not_the_format() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "the changes beside the file are not one of these")
}

pub(crate) fn read_start(file: &File) -> io::Result<Vec<u8>> {
    let mut start = [0; 8];
    let count = read_at(file, &mut start, 0)?;
    Ok(start[..count].to_vec())
}

/// The header of a side file of version 2, or `None` if it does not begin with [`HEADER`]. `Err` if it is not one of this format.
pub(crate) fn read_header(file: &File) -> io::Result<Option<Header>> {
    if read_start(file)?.as_slice() != HEADER.as_slice() {
        return Ok(None);
    }
    let mut first = [0u8; 13];
    if read_at(file, &mut first, 16)? != 13 {
        return Err(not_the_format());
    }
    let count = u32::from_be_bytes(first[9..13].try_into().unwrap()) as usize;
    if count > 1024 {
        return Err(not_the_format());
    }
    // The longest there can be without split keys: a key with SUPPRESS has one byte more. What is behind it can be entries or nothing.
    let read = |most: usize| -> io::Result<_> {
        let mut rest = vec![0u8; most];
        let read = read_at(file, &mut rest, 29)?;
        rest.truncate(read);
        let mut all = first.to_vec();
        all.extend(&rest);
        let (description, used) = parse_description(&all)?;
        let states = all.get(used..used + 32).ok_or_else(not_the_format)?.to_vec();
        Ok((description, states))
    };
    let (description, states) = read(18 * count + 32).or_else(|_| read(1 << 20))?;
    let number = |at: usize| u64::from_be_bytes(states[at..at + 8].try_into().unwrap());
    Ok(Some((description, (number(0), number(8)), (number(16), number(24)))))
}

pub(crate) fn parse_description(bytes: &[u8]) -> io::Result<(Description, usize)> {
    if bytes.len() < 13 {
        return Err(not_the_format());
    }
    let kind = bytes[0];
    let largest = u64::from_be_bytes(bytes[1..9].try_into().unwrap());
    let count = u32::from_be_bytes(bytes[9..13].try_into().unwrap()) as usize;
    if count > 1024 {
        return Err(not_the_format());
    }
    let mut keys = Vec::with_capacity(count);
    let mut at = 13;
    for _ in 0..count {
        let key = bytes.get(at..at + 17).ok_or_else(not_the_format)?;
        let start = u64::from_be_bytes(key[..8].try_into().unwrap());
        let end = u64::from_be_bytes(key[8..16].try_into().unwrap());
        at += 17;
        let sparse = match key[16] & SPARSE {
            0 => None,
            _ => {
                at += 1;
                Some(*bytes.get(at - 1).ok_or_else(not_the_format)?)
            }
        };
        let mut more = Vec::new();
        if key[16] & SPLIT != 0 {
            let parts = bytes.get(at..at + 4).ok_or_else(not_the_format)?;
            let parts = u32::from_be_bytes(parts.try_into().unwrap()) as usize;
            at += 4;
            if parts == 0 || parts > MOST_PARTS {
                return Err(not_the_format());
            }
            let all = bytes.get(at..at + 16 * parts).ok_or_else(not_the_format)?;
            let number = |b: &[u8]| u64::from_be_bytes(b.try_into().unwrap());
            more.extend(all.chunks_exact(16).map(|p| (number(&p[..8]), number(&p[8..]))));
            at += 16 * parts;
        }
        keys.push(KeyPlace { place: (start, end), duplicates: key[16] & !(SPARSE | SPLIT) != 0, sparse, more });
    }
    Ok((Description { kind, largest, keys }, at))
}

/// Writes the header at offset 16; the magic is not changed.
pub(crate) fn write_header(file: &File, (description, a, b): &Header) -> io::Result<()> {
    let mut out = description.bytes();
    out.extend(a.0.to_be_bytes());
    out.extend(a.1.to_be_bytes());
    out.extend(b.0.to_be_bytes());
    out.extend(b.1.to_be_bytes());
    write_at(file, &out, 16)
}

/// Whether the last user of the file has put its changes into the data file, whose state is `now`: it has marked the file, which it removed then, or was killed
/// before that and has only told the state with the changes; or another run has begun again with the file since, and cut the entries, of which this run has read
/// those before `at`. `now` can be the state before the changes too.
pub(crate) fn is_saved(file: &File, at: u64, now: (u64, u64)) -> bool {
    read_start(file).is_ok_and(|start| start.first() == Some(&b'x')) || saved_state(file).is_some_and(|b| b == now) || is_cut(file, at).unwrap_or(false)
}

/// The state of the data file with the changes, which a CLOSE tells before it writes that.
pub(crate) fn saved_state(file: &File) -> Option<(u64, u64)> {
    read_header(file).ok().flatten().map(|(_, _, b)| b).filter(|b| *b != (0, 0))
}

/// Whether the entries before `at`, which were read, are there no more: see [`begin_again`].
pub(crate) fn is_cut(file: &File, at: u64) -> io::Result<bool> {
    Ok(file.metadata()?.len() < at)
}

/// Makes the file one of version 2; the header has to be there already.
pub(crate) fn write_version_2(file: &File) -> io::Result<()> {
    write_at(file, HEADER, 0)
}

/// The entries from `from` on, where the good ones end, and whether something at the end was cut off (a half entry). `Err` if bytes are not entries
/// and not only a half one at the end.
pub(crate) fn read_entries(file: &File, from: u64, largest: u64) -> io::Result<(Vec<Entry>, u64, bool)> {
    let len = file.metadata()?.len();
    if len < from {
        return Err(not_the_format());
    }
    let mut entries = Vec::new();
    let mut at = from;
    while at < len {
        let remaining = len - at;
        if remaining < 29 {
            return Ok((entries, at, true));
        }
        let mut head = [0u8; 21];
        if read_at(file, &mut head, at)? != 21 {
            return Ok((entries, at, true));
        }
        let (kind, number, length) = (head[0], u64::from_be_bytes(head[1..9].try_into().unwrap()), u64::from_be_bytes(head[9..17].try_into().unwrap()));
        let size = u32::from_be_bytes(head[17..21].try_into().unwrap()) as u64;
        if !matches!(kind, WRITE | REWRITE | DELETE) || kind == DELETE && (size != 0 || length != 0) || size > largest {
            return Err(not_the_format());
        }
        let total = 29 + size;
        if remaining < total {
            return Ok((entries, at, true));
        }
        let mut record = vec![0u8; size as usize];
        if size > 0 && read_at(file, &mut record, at + 21)? != size as usize {
            return Ok((entries, at, true));
        }
        let mut check = [0u8; 8];
        if read_at(file, &mut check, at + 21 + size)? != 8 {
            return Ok((entries, at, true));
        }
        let mut hashed = head.to_vec();
        hashed.extend(&record);
        if sum(&hashed) != u64::from_be_bytes(check) {
            // A full entry with a bad checksum is not a half one at the end.
            return Err(not_the_format());
        }
        entries.push(Entry { kind, number, length, record });
        at += total;
    }
    Ok((entries, at, false))
}

/// Adds the entry at `at` and cuts off anything after it. Gives where the next entry begins.
pub(crate) fn append_entry(file: &File, at: u64, entry: &Entry) -> io::Result<u64> {
    let bytes = entry.bytes();
    write_at(file, &bytes, at)?;
    let end = at + bytes.len() as u64;
    file.set_len(end)?;
    Ok(end)
}

pub(crate) fn cut(file: &File, at: u64) -> io::Result<()> {
    file.set_len(at)
}

/// Begins again with a data file which has the changes already, whose state is `now`: no entries, and a header which tells that state. The entries go
/// first: a run which stops between the two leaves the old header, by which the data file has the changes. The other way round the next OPEN would
/// apply the entries once more.
pub(crate) fn begin_again(file: &File, description: &Description, now: (u64, u64)) -> io::Result<()> {
    cut(file, entries_at(description))?;
    #[cfg(test)]
    if STOPS.get() {
        return Err(io::Error::other("stopped after the entries were cut"));
    }
    write_header(file, &(description.clone(), now, (0, 0)))
}

#[cfg(test)]
thread_local! {
    /// Whether [`begin_again`] stops in the middle, as a run which is killed there.
    pub(crate) static STOPS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// For WRITETHROUGH: the entry is on the disk before the statement has ended.
pub(crate) fn sync_data(file: &File) -> io::Result<()> {
    file.sync_data()
}

/// What the side file of a relative or indexed file tells of the data beside it, which every dialect looks at before OPEN.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SideState {
    /// Nothing, or changes which are in the data file already, or none: the data can be read as it is.
    Current,
    /// Changes which are not in the data file yet, which it still has the state it had when they began.
    Pending,
    /// A later version's, or a version 2 which cannot be read.
    Later,
    /// Ours, but the data file fits neither the state before the changes nor the state after them.
    Differs,
    /// Ours, but the entries cannot be read: a full entry with a wrong checksum, or bytes which are not entries.
    Broken,
}

/// Why the file `path`, which is there, cannot be read: what it has is not known then. `None` also where nothing is there, or where the folder cannot be
/// looked into, as the data beside it cannot be opened then.
pub(crate) fn unreadable(path: &Path) -> Option<io::Error> {
    for tried in 1.. {
        // A pipe would wait for one who writes.
        if !std::fs::metadata(path).is_ok_and(|m| m.is_file()) {
            return None;
        }
        match File::open(path).and_then(|file| read_start(&file)) {
            Ok(_) => return None,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return None,
            // Windows does not open a file which its last user has removed while another run still has it.
            Err(_) if cfg!(windows) && tried < TRIES => std::thread::sleep(PAUSE),
            Err(e) => return Some(e),
        }
    }
    unreachable!("ends at the last try")
}

/// Whether the file `path` is there and is none of these: something else has the name. It is left as it is.
pub(crate) fn is_foreign(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file()) && File::open(path).and_then(|file| read_start(&file)).is_ok_and(|start| !is_ours(&start) && !start.starts_with(FAMILY))
}

pub(crate) fn side_state(side: &Path, data: &Path) -> SideState {
    if !std::fs::metadata(side).is_ok_and(|m| m.is_file()) {
        return SideState::Current;
    }
    let Ok(file) = File::open(side) else { return SideState::Current };
    let Ok(start) = read_start(&file) else { return SideState::Current };
    if is_ours(&start) || !start.starts_with(FAMILY) {
        return SideState::Current;
    }
    if start.as_slice() != HEADER.as_slice() {
        return SideState::Later;
    }
    let Ok(Some((description, a, b))) = read_header(&file) else { return SideState::Later };
    let state = std::fs::read(data).ok().map(|bytes| (bytes.len() as u64, sum(&bytes)));
    if b != (0, 0) && state == Some(b) {
        return SideState::Current;
    }
    if state != Some(a) {
        return SideState::Differs;
    }
    match read_entries(&file, entries_at(&description), description.largest) {
        Ok((entries, ..)) if entries.is_empty() => SideState::Current,
        Ok(_) => SideState::Pending,
        Err(_) => SideState::Broken,
    }
}

/// Whether the file at `side` is one of these, of any version, and not something of others which has the name.
pub(crate) fn is_side_file(side: &Path) -> bool {
    std::fs::metadata(side).is_ok_and(|m| m.is_file()) && File::open(side).and_then(|f| read_start(&f)).is_ok_and(|start| is_ours(&start) || start.starts_with(FAMILY))
}

/// Whether a file which begins so has only what is told here. Nothing, or a part of [`MAGIC`] where the disk was full, is as a new one.
fn is_ours(start: &[u8]) -> bool {
    MAGIC.starts_with(start)
}

/// Whether the file `path` is there and has what only a later version knows. The data beside it can be old then. A header of version 2 which
/// can be read is ours.
pub fn is_of_later_version(path: &Path) -> bool {
    // A pipe would wait for one who writes.
    if !std::fs::metadata(path).is_ok_and(|m| m.is_file()) {
        return false;
    }
    let Ok(file) = File::open(path) else { return false };
    let Ok(start) = read_start(&file) else { return false };
    if is_ours(&start) || !start.starts_with(FAMILY) {
        return false;
    }
    !(start.as_slice() == HEADER.as_slice() && read_header(&file).is_ok())
}

fn first_of(record: u64) -> io::Result<u64> {
    if record > LAST_RECORD {
        return Err(io::Error::other("the file is too long for locks on its records"));
    }
    Ok(RECORDS + record * SPAN)
}

/// How long is waited until a READ of a record which another run has locked is tried again.
#[derive(Debug)]
pub struct Pause(Duration);

impl Pause {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Pause {
        Pause(Duration::from_millis(1))
    }

    pub fn wait(&mut self) {
        std::thread::sleep(self.0);
        self.0 = (self.0 * 2).min(Duration::from_millis(50));
    }
}

// -- the system --------------------------------------------------------------

#[cfg(unix)]
fn read_at(file: &File, bytes: &mut [u8], at: u64) -> io::Result<usize> {
    std::os::unix::fs::FileExt::read_at(file, bytes, at)
}

#[cfg(windows)]
fn read_at(file: &File, bytes: &mut [u8], at: u64) -> io::Result<usize> {
    std::os::windows::fs::FileExt::seek_read(file, bytes, at)
}

#[cfg(not(any(unix, windows)))]
fn read_at(_: &File, _: &mut [u8], _: u64) -> io::Result<usize> {
    Err(io::ErrorKind::Unsupported.into())
}

fn write_at(mut file: &File, bytes: &[u8], at: u64) -> io::Result<()> {
    io::Seek::seek(&mut file, io::SeekFrom::Start(at))?;
    file.write_all(bytes)
}

/// Locks `count` bytes from `at` on, for this run alone or together with others. `false`: another run has one of them, unless it `waits`.
#[cfg(any(target_os = "linux", target_os = "android", target_vendor = "apple"))]
fn lock(file: &File, is_alone: bool, at: u64, count: u64, waits: bool) -> io::Result<bool> {
    set(file, if is_alone { libc::F_WRLCK as _ } else { libc::F_RDLCK as _ }, at, count, waits)
}

#[cfg(any(target_os = "linux", target_os = "android", target_vendor = "apple"))]
fn unlock(file: &File, at: u64, count: u64) -> io::Result<()> {
    set(file, libc::F_UNLCK as _, at, count, false).map(drop)
}

/// As in [`crate::run_lock`], the locks belong to the open file, and those of Java are seen by them.
#[cfg(any(target_os = "linux", target_os = "android", target_vendor = "apple"))]
fn set(file: &File, kind: libc::c_short, at: u64, count: u64, waits: bool) -> io::Result<bool> {
    use std::os::fd::AsRawFd;
    // SAFETY: a structure of numbers, for which 0 is valid; `l_pid` has to be 0.
    let mut bytes: libc::flock = unsafe { std::mem::zeroed() };
    bytes.l_type = kind;
    bytes.l_whence = libc::SEEK_SET as _;
    bytes.l_start = at as _;
    bytes.l_len = count as _;
    loop {
        // SAFETY: the descriptor is open as long as the file, and the structure is only read.
        if unsafe { libc::fcntl(file.as_raw_fd(), if waits { libc::F_OFD_SETLKW } else { libc::F_OFD_SETLK }, &bytes) } != -1 {
            return Ok(true);
        }
        let e = io::Error::last_os_error();
        match e.raw_os_error() {
            Some(libc::EINTR) => {}
            Some(libc::EAGAIN | libc::EACCES) if !waits => return Ok(false),
            _ => return Err(e),
        }
    }
}

#[cfg(windows)]
mod system {
    use std::ffi::c_void;

    /// OVERLAPPED, which tells where the bytes begin.
    #[repr(C)]
    pub(super) struct Place {
        internal: [usize; 2],
        offset: u32,
        offset_high: u32,
        event: *mut c_void,
    }

    impl Place {
        pub(super) fn at(at: u64) -> Place {
            Place { internal: [0; 2], offset: at as u32, offset_high: (at >> 32) as u32, event: std::ptr::null_mut() }
        }
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        pub(super) fn LockFileEx(file: *mut c_void, flags: u32, reserved: u32, low: u32, high: u32, place: *mut Place) -> i32;
        pub(super) fn UnlockFileEx(file: *mut c_void, reserved: u32, low: u32, high: u32, place: *mut Place) -> i32;
    }

    pub(super) const FAIL_IMMEDIATELY: u32 = 1;
    pub(super) const EXCLUSIVE: u32 = 2;
    pub(super) const ERROR_LOCK_VIOLATION: i32 = 33;
}

#[cfg(windows)]
fn lock(file: &File, is_alone: bool, at: u64, count: u64, waits: bool) -> io::Result<bool> {
    use std::os::windows::io::AsRawHandle;
    let flags = if is_alone { system::EXCLUSIVE } else { 0 } | if waits { 0 } else { system::FAIL_IMMEDIATELY };
    let mut place = system::Place::at(at);
    // SAFETY: the handle is open as long as the file, and is one whose operations have ended when the call has, so that the structure is not needed after it.
    if unsafe { system::LockFileEx(file.as_raw_handle(), flags, 0, count as u32, (count >> 32) as u32, &mut place) } != 0 {
        return Ok(true);
    }
    let e = io::Error::last_os_error();
    if !waits && e.raw_os_error() == Some(system::ERROR_LOCK_VIOLATION) { Ok(false) } else { Err(e) }
}

#[cfg(windows)]
fn unlock(file: &File, at: u64, count: u64) -> io::Result<()> {
    use std::os::windows::io::AsRawHandle;
    let mut place = system::Place::at(at);
    // SAFETY: as in `lock`.
    if unsafe { system::UnlockFileEx(file.as_raw_handle(), 0, count as u32, (count >> 32) as u32, &mut place) } != 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

#[cfg(not(any(target_os = "linux", target_os = "android", target_vendor = "apple", windows)))]
fn lock(_: &File, _: bool, _: u64, _: u64, _: bool) -> io::Result<bool> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(not(any(target_os = "linux", target_os = "android", target_vendor = "apple", windows)))]
fn unlock(_: &File, _: u64, _: u64) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("cobaltite-run-records-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// As a run of its own: the locks belong to the open file.
    fn run(path: &Path, areas: &[Area]) -> Member {
        let (runs, _turn) = RunRecords::join(path).unwrap();
        let member = runs.member();
        areas.iter().for_each(|a| member.enter(*a).unwrap());
        member
    }

    fn key(start: u64, end: u64, duplicates: bool, sparse: Option<u8>) -> KeyPlace {
        KeyPlace { place: (start, end), duplicates, sparse, more: Vec::new() }
    }

    /// The further parts of a split key (HRLHLHPDF209) are behind its flags and its character; the header is read back with many of them.
    #[test]
    fn header_with_a_split_key() {
        let side = folder("split").join("data.cobaltite-records");
        let more: Vec<(u64, u64)> = (0..100).map(|n| (2 * n, 2 * n + 1)).collect();
        let desc = Description { kind: 1, largest: 300, keys: vec![KeyPlace { more: vec![(0, 1)], ..key(4, 6, false, None) }, KeyPlace { more, ..key(1, 2, true, Some(b' ')) }] };
        let bytes = desc.bytes();
        assert_eq!((bytes.len(), desc.length(), &bytes[29..34]), (13 + 17 + 20 + 18 + 1604, bytes.len(), &[4, 0, 0, 0, 1][..]));
        assert_eq!(parse_description(&bytes).unwrap(), (desc.clone(), bytes.len()));
        assert!((13..bytes.len()).all(|n| parse_description(&bytes[..n]).is_err()));
        let mut all = HEADER.to_vec();
        all.resize(16, 0);
        std::fs::write(&side, &all).unwrap();
        let file = std::fs::OpenOptions::new().read(true).write(true).open(&side).unwrap();
        let header = (desc.clone(), (1, 2), (3, 4));
        write_header(&file, &header).unwrap();
        assert_eq!(read_header(&file).unwrap(), Some(header));
        // The order of the parts counts.
        let other = Description { keys: vec![KeyPlace { more: vec![(4, 6)], ..key(0, 1, false, None) }, desc.keys[1].clone()], ..desc.clone() };
        assert_ne!(other.number(), desc.number());
    }

    fn sets(all: &[u8]) -> BTreeSet<u8> {
        all.iter().copied().collect()
    }

    /// Each run finds what the others tell and not what it tells itself, and the last one removes the file.
    #[test]
    fn who_is_there() {
        let folder = folder("who");
        let path = folder.join("records");
        let one = run(&path, &[Area::Open, Area::Locks]);
        assert!(!one.runs.others(Area::Open).unwrap() && !one.runs.others(Area::Locks).unwrap());
        let two = run(&path, &[Area::Open]);
        let three = run(&path, &[Area::Open]);
        assert!(one.runs.others(Area::Open).unwrap() && !one.runs.others(Area::Locks).unwrap());
        assert!(two.runs.others(Area::Open).unwrap() && two.runs.others(Area::Locks).unwrap() && !two.runs.others(Area::Blind).unwrap());
        // A second file of the first run, which is closed first.
        let again = one.runs.member();
        again.enter(Area::Locks).unwrap();
        drop(one);
        assert!(two.runs.others(Area::Locks).unwrap());
        drop(again);
        assert!(!two.runs.others(Area::Locks).unwrap() && path.exists());
        drop(three);
        assert!(!two.runs.others(Area::Open).unwrap());
        drop(two);
        assert!(!path.exists());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// A process which another thread starts has the open file of this run until its program is there, and with it the locks. What this run did not give back
    /// one by one is free all the same when it has closed the file.
    #[test]
    #[cfg(unix)]
    fn free_while_a_process_which_starts_has_the_file() {
        let folder = folder("started");
        let path = folder.join("records");
        let other = run(&path, &[Area::Open]);
        let (runs, turn) = RunRecords::join(&path).unwrap();
        assert!(runs.fill(Area::Differs).unwrap());
        // The same open file, as such a process has it.
        let theirs = runs.file.try_clone().unwrap();
        drop(turn);
        assert!(other.runs.others(Area::Differs).unwrap());
        drop(runs);
        assert!(!other.runs.others(Area::Differs).unwrap());
        drop((theirs, other));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Descriptions of the records which are not the same are found, whichever is the smaller number.
    #[test]
    fn layouts() {
        let folder = folder("layouts");
        let path = folder.join("records");
        let (one, two) = (run(&path, &[Area::Open]), run(&path, &[Area::Open]));
        for (own, theirs) in [(80, 80), (80, 81), (81, 80), ((1 << 32) + 1, 80)] {
            let (a, b) = (one.runs.member(), two.runs.member());
            a.enter_layout(own).unwrap();
            assert!(!a.runs.others_differ(own).unwrap());
            b.enter_layout(theirs).unwrap();
            assert_eq!((a.runs.others_differ(own).unwrap(), b.runs.others_differ(theirs).unwrap()), (own != theirs, own != theirs));
        }
        drop((one, two));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// A lock on a record, also far behind, is there for the others and not for the run which has it; those with the same doubts are there for each run.
    #[test]
    fn records_of_two_runs() {
        let folder = folder("records");
        let path = folder.join("records");
        let (one, two, three) = (run(&path, &[Area::Open]), run(&path, &[Area::Open]), run(&path, &[Area::Open]));
        for record in [0, 1, LAST_RECORD] {
            one.runs.publish(record, &sets(&[0])).unwrap();
            assert_eq!((one.runs.locked(record).unwrap(), two.runs.locked(record).unwrap()), (vec![], vec![0]), "{record}");
            // Another run cannot have a certain lock too, and what it had stays.
            two.runs.publish(record, &sets(&[3])).unwrap();
            assert!(two.runs.publish(record, &sets(&[0, 3])).is_err());
            three.runs.publish(record, &sets(&[3, 7])).unwrap();
            assert_eq!(one.runs.locked(record).unwrap(), [3, 7]);
            two.runs.publish(record, &sets(&[])).unwrap();
            assert_eq!(one.runs.locked(record).unwrap(), [3, 7]);
            one.runs.publish(record, &sets(&[2])).unwrap();
            assert_eq!((one.runs.published(), two.runs.locked(record).unwrap()), (vec![record], vec![2, 3, 7]));
            one.runs.publish(record, &sets(&[])).unwrap();
            three.runs.publish(record, &sets(&[])).unwrap();
            assert_eq!((one.runs.published(), two.runs.locked(record).unwrap()), (vec![], vec![]));
        }
        assert!(one.runs.publish(LAST_RECORD + 1, &sets(&[0])).is_err());
        drop((one, two, three));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// The number tells that a run which replaces records was there, also if it is gone.
    #[test]
    fn changes_are_counted() {
        let folder = folder("changes");
        let path = folder.join("records");
        let reader = run(&path, &[Area::Open]);
        assert_eq!(reader.runs.changes().unwrap(), 0);
        drop(run(&path, &[Area::Open]));
        assert_eq!(reader.runs.changes().unwrap(), 0);
        drop(run(&path, &[Area::Open, Area::Replaces]));
        drop(run(&path, &[Area::Open, Area::Replaces]));
        assert_eq!(reader.runs.changes().unwrap(), 2);
        drop(reader);
        // What a killed run leaves is taken over, and something else is not.
        std::fs::write(&path, [&MAGIC[..], &7u64.to_be_bytes()].concat()).unwrap();
        let next = run(&path, &[Area::Open, Area::Replaces]);
        assert_eq!(next.runs.changes().unwrap(), 8);
        drop(next);
        std::fs::write(&path, b"text").unwrap();
        assert!(RunRecords::join(&path).unwrap_err().to_string().contains("is not one of these files"));
        assert_eq!(std::fs::read(&path).unwrap(), b"text");
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// What a later version keeps in it is not for this one: such a file is refused, and it is not removed or written over, also if it became one while a run
    /// has it open. One in which only a part of the beginning is there is as a new one.
    #[test]
    fn a_file_of_a_later_version_stays() {
        let folder = folder("later");
        let path = folder.join("records");
        let later = b"cobrec3\n\0\0\0\0\0\0\0\x04entries";
        assert!(!is_of_later_version(&path));
        std::fs::write(&path, later).unwrap();
        assert!(is_of_later_version(&path) && RunRecords::join(&path).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), later);
        std::fs::write(&path, b"cobr").unwrap();
        let one = run(&path, &[Area::Open, Area::Replaces]);
        assert_eq!((one.runs.changes().unwrap(), is_of_later_version(&path)), (1, false));
        std::fs::write(&path, later).unwrap();
        let again = one.runs.member();
        drop(one);
        again.enter(Area::Replaces).unwrap();
        assert_eq!(again.runs.changes().unwrap(), 5);
        drop(again);
        assert_eq!(std::fs::read(&path).unwrap(), b"cobrec3\n\0\0\0\0\0\0\0\x05entries");
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// A key with SUPPRESS has its character behind the byte of the duplicates; the header is read back, whether there are entries or not.
    #[test]
    fn header_with_a_suppressed_key() {
        let side = folder("sparse").join("data.cobaltite-records");
        let desc = Description { kind: 1, largest: 6, keys: vec![key(0, 2, false, None), key(2, 4, true, Some(b'A')), key(4, 6, false, Some(0))] };
        let bytes = desc.bytes();
        assert_eq!((bytes.len(), &bytes[46..48], &bytes[64..]), (13 + 17 + 18 + 18, &[3, b'A'][..], &[2, 0][..]));
        assert_eq!(parse_description(&bytes).unwrap(), (desc.clone(), bytes.len()));
        assert!((13..bytes.len()).all(|n| parse_description(&bytes[..n]).is_err()));
        let mut all = HEADER.to_vec();
        all.resize(16, 0);
        std::fs::write(&side, &all).unwrap();
        let file = std::fs::OpenOptions::new().read(true).write(true).open(&side).unwrap();
        let header = (desc.clone(), (1, 2), (3, 4));
        write_header(&file, &header).unwrap();
        assert_eq!(entries_at(&desc), file.metadata().unwrap().len());
        assert_eq!(read_header(&file).unwrap(), Some(header.clone()));
        write_at(&file, &[9; 40], entries_at(&desc)).unwrap();
        assert_eq!(read_header(&file).unwrap(), Some(header));
        // Without the character it is another description, so that two runs do not take each other for the same.
        let other = Description { keys: vec![key(0, 2, false, None), key(2, 4, true, None), key(4, 6, false, Some(0))], ..desc.clone() };
        assert_ne!(other.number(), desc.number());
    }

    /// The header and the entries of a relative or indexed file are read back, a half entry at the end is cut off, and what is beside the data
    /// says whether the changes are in it.
    #[test]
    fn header_and_entries() {
        let folder = folder("entries");
        let (side, data) = (folder.join("data.cobaltite-records"), folder.join("data"));
        std::fs::write(&data, b"old data").unwrap();
        let desc = Description { kind: 1, largest: 6, keys: vec![key(0, 3, false, None), key(3, 6, true, None)] };
        let a = (b"old data".len() as u64, sum(b"old data"));
        let header = (desc.clone(), a, (0, 0));
        std::fs::write(&side, b"").unwrap();
        let file = std::fs::OpenOptions::new().read(true).write(true).open(&side).unwrap();
        write_header(&file, &header).unwrap();
        write_version_2(&file).unwrap();
        assert_eq!(read_header(&file).unwrap(), Some(header.clone()));
        let at = entries_at(&desc);
        assert_eq!(at, 16 + 13 + 34 + 32);
        let one = Entry { kind: WRITE, number: 0, length: 6, record: b"001one".to_vec() };
        let two = Entry { kind: REWRITE, number: 0, length: 6, record: b"001new".to_vec() };
        let end = append_entry(&file, at, &one).unwrap();
        assert_eq!(append_entry(&file, end, &two).unwrap(), end + 29 + 6);
        assert_eq!(read_entries(&file, at, 6).unwrap(), (vec![one.clone(), two.clone()], end + 35, false));
        // A full entry with a bad checksum is not a half one at the end.
        let good = std::fs::read(&side).unwrap();
        let mut bad = good.clone();
        *bad.last_mut().unwrap() ^= 1;
        std::fs::write(&side, &bad).unwrap();
        assert!(read_entries(&file, at, 6).is_err());
        // A half entry after them is cut off, and the good ones stay.
        let mut bytes = good.clone();
        bytes.extend(&two.bytes()[..10]);
        std::fs::write(&side, &bytes).unwrap();
        let file = std::fs::OpenOptions::new().read(true).write(true).open(&side).unwrap();
        assert_eq!(read_entries(&file, at, 6).unwrap(), (vec![one.clone(), two], end + 35, true));
        cut(&file, end).unwrap();
        assert_eq!(read_entries(&file, at, 6).unwrap(), (vec![one], end, false));
        assert_eq!(side_state(&side, &data), SideState::Pending);
        // Nothing of another file, and something which is not an entry in the middle, is an error.
        bytes.extend(&[0xFF; 40]);
        std::fs::write(&side, &bytes).unwrap();
        assert!(read_entries(&file, at, 6).is_err());
        assert_eq!((is_of_later_version(&side), side_state(&side, &data)), (false, SideState::Broken));
        // With the state after the changes the data has them already.
        std::fs::write(&side, &good).unwrap();
        write_header(&file, &(desc.clone(), a, (6, sum(b"001new")))).unwrap();
        assert_eq!(side_state(&side, &data), SideState::Pending);
        std::fs::write(&data, b"something else").unwrap();
        assert_eq!(side_state(&side, &data), SideState::Differs);
        std::fs::write(&data, b"001new").unwrap();
        assert_eq!(side_state(&side, &data), SideState::Current);
        // A file of a later version is not ours, and a version 2 which cannot be read is not either.
        std::fs::write(&side, b"cobrec2\nshort").unwrap();
        assert!(is_of_later_version(&side) && side_state(&side, &data) == SideState::Later);
        std::fs::write(&side, b"cobrec3\n\0\0\0\0\0\0\0\0").unwrap();
        assert!(is_of_later_version(&side) && side_state(&side, &data) == SideState::Later);
        std::fs::write(&side, b"cobrec1\n\0\0\0\0\0\0\0\0").unwrap();
        assert_eq!((is_of_later_version(&side), side_state(&side, &data)), (false, SideState::Current));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Many who come and go, each time with the file made and removed: with the gate each is alone, and those who share it never find each other's question.
    #[test]
    fn many_at_the_gate() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let folder = folder("many");
        let path = folder.join("records");
        let inside = AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for i in 0..8 {
                let (path, inside) = (&path, &inside);
                scope.spawn(move || {
                    for _ in 0..60 {
                        let member = run(path, &[Area::Open]);
                        for _ in 0..5 {
                            let turn = member.runs.turn(true).unwrap();
                            assert_eq!(inside.fetch_add(1, Ordering::SeqCst), 0);
                            // In the same run it is there already.
                            drop(member.runs.turn(false).unwrap());
                            assert!(member.runs.locked(5).unwrap().is_empty());
                            member.runs.publish(5, &sets(&[0])).unwrap();
                            member.runs.publish(5, &sets(&[])).unwrap();
                            inside.fetch_sub(1, Ordering::SeqCst);
                            drop(turn);
                            let _turn = member.runs.turn(false).unwrap();
                            assert_eq!(inside.load(Ordering::SeqCst), 0);
                            assert!(member.runs.locked(5).unwrap().is_empty(), "{i}");
                        }
                    }
                });
            }
        });
        assert!(!path.exists());
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
