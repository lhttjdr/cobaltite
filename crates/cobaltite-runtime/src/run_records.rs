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
const MAGIC: &[u8; 8] = b"cobrec1\n";
/// How all versions of it begin.
const FAMILY: &[u8] = b"cobrec";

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
                    if is_ours(&start) {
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

/// Whether a file which begins so has only what is told here. Nothing, or a part of [`MAGIC`] where the disk was full, is as a new one.
fn is_ours(start: &[u8]) -> bool {
    MAGIC.starts_with(start)
}

/// Whether the file `path` is there and has what only a later version knows. The data beside it can be old then.
pub fn is_of_later_version(path: &Path) -> bool {
    // A pipe would wait for one who writes.
    if !std::fs::metadata(path).is_ok_and(|m| m.is_file()) {
        return false;
    }
    let Ok(file) = File::open(path) else { return false };
    let mut start = [0; 8];
    let count = read_at(&file, &mut start, 0).unwrap_or(0);
    start[..count].starts_with(FAMILY) && !is_ours(&start[..count])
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
        let later = b"cobrec2\n\0\0\0\0\0\0\0\x04entries";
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
        assert_eq!(std::fs::read(&path).unwrap(), b"cobrec2\n\0\0\0\0\0\0\0\x05entries");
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
