//! [MF] The routines for byte-stream files: CBL_CREATE_FILE, CBL_OPEN_FILE, CBL_READ_FILE, CBL_WRITE_FILE, CBL_CLOSE_FILE and
//! CBL_FLUSH_FILE (HRCLRHCALL1O, HRCLRHCALL3G, HRCLRHCALL3K, HRCLRHCALL57, HRCLRHCALL1K, HRCLRHCALL25;
//! design/mf-library-byte-streams.md). The interpreter and compiled programs give the places of the arguments and how a name of
//! a file is found, and store what comes of it. `CobolByteFiles.java` has the same rules.
//!
//! A handle is a number of the run unit: any program of it can use the handle, and CANCEL does not close the file. The files are
//! open until CBL_CLOSE_FILE or the end of the run ([`close_all`]).

use std::cell::RefCell;
use std::fs::{File, OpenOptions};
use std::io::{self, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use cobaltite_rules::libraries::{Does, Executed, Usage};
use cobaltite_rules::unspecified::{registry, Policy};

use crate::library::{place, text_up_to, At, Changed, End};
use crate::one_path::{self, is_same, LOCK};
use crate::record_locks::run_unit;
use crate::run_lock::{self, Alone, RunLock, Taken, TRIES};

/// "always the standard ANSI'74 file status", the first byte times 256 and the second (HRCLRHCALL04, HRCLRHCALL7J): 1/0.
const AT_END: u16 = 0x3130;
/// The numbers of the run-time system, 9/nnn: File not found (HRERRHRERR0F).
pub(crate) const NOT_FOUND: u16 = nine(13);
/// The file is locked (HRERRHRERR1F).
const DENIED: u16 = nine(65);
/// Of these no page tells that a routine gives them (UCA053): the errors whose texts fit.
pub(crate) const NO_FOLDER: u16 = nine(9);
pub(crate) const IS_FOLDER: u16 = nine(21);
const WRONG_MODE: u16 = nine(34);
pub(crate) const NO_RIGHTS: u16 = nine(37);
pub(crate) const NO_NAME: u16 = nine(104);
const NOT_OPEN: u16 = nine(142);

pub(crate) const fn nine(error: u8) -> u16 {
    0x3900 + error as u16
}

/// What a point of the registry says after the name of the routine; Java has the same texts.
pub const OVER_THE_END: &str = "which read fewer bytes than byte-count, up to the end of the file, and whose status is used";
pub const SIZE_ONLY: &str = "with flags 128, whose buffer is used after it";
pub const FAILED: &str = "which failed, and whose status is used other than in a comparison with 0";
pub const GAP: &str = "with a file-offset behind the end of the file";
pub const COBOL_OPEN: &str = "of a file which the run has open by a COBOL OPEN";

/// The status after a call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    Number(u16),
    /// Not 0. The number, which is that of `unguaranteed`, is a point: its code (UCA053, UCA057 or UCA058) and place.
    Failed(u16, &'static str, String),
    /// Not told at all: UCA051 with this place, and 0 with `unguaranteed`.
    Untold(String),
}

impl Status {
    /// What the item of the status gets.
    pub fn number(&self) -> u16 {
        match self {
            Status::Number(n) | Status::Failed(n, ..) => *n,
            Status::Untold(_) => 0,
        }
    }
}

/// What comes of a call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Done {
    pub changed: Vec<Changed>,
    pub untold_buffer: Option<UntoldBuffer>,
    pub status: Status,
}

/// An argument of which no page tells whether it is as before: the buffer of CBL_READ_FILE with flags 128 (UCA052), and the details
/// of a file which does not exist (UCA059).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UntoldBuffer {
    /// The parameter; none before it is BY VALUE.
    pub which: usize,
    pub code: &'static str,
    pub place: String,
}

/// Where the name of a file leads, by the mapping of file names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Located {
    Path(PathBuf),
    /// No regular file: a device or a command, or a name which the mapping does not take.
    Not(&'static str),
}

/// What the mapping of file names gives, as OPEN gets it.
pub fn located(found: Result<Result<PathBuf, crate::files::Device>, crate::files::Status>) -> Located {
    match found {
        Ok(Ok(path)) => Located::Path(path),
        Ok(Err(_)) => Located::Not("a device or a command"),
        Err(_) => Located::Not("a name which the mapping of file names gives no place"),
    }
}

/// What the interpreter and compiled programs give. A routine reads its arguments only by this, so that exactly the bytes which it
/// asks for have to be known (design/mf-library-memory.md, "The bytes which a routine uses").
pub trait Caller {
    /// `count` bytes of a parameter from the place `from` on, which have to be known and not undefined. Of 0 nothing is asked.
    fn read(&self, which: usize, from: usize, count: usize) -> Result<Vec<u8>, String>;
    /// The bytes of a parameter from `from` on, at most so many, up to the first which is not known or undefined. This is no read:
    /// what the routine uses of them it gets by [`Caller::read`].
    fn known(&self, which: usize, from: usize, most: usize) -> Vec<u8>;
    /// A text which starts at `from`, up to its end and with the byte which ends it, or its `most` bytes if none does.
    fn read_text(&self, which: usize, from: usize, most: usize, end: End) -> Result<Vec<u8>, String> {
        text_up_to(end, most, &|at, count| self.read(which, from + at, count), &|at, most| self.known(which, from + at, most), &|b| self.starts(b))
    }
    /// Which of these bytes start a character, in the encoding of the source.
    fn starts(&self, bytes: &[u8]) -> Vec<bool>;
    /// Where the file of this name is, as OPEN finds it, with the description of the input before; `creating` as OPEN OUTPUT.
    fn locate(&self, name: &[u8], creating: bool) -> Result<Located, String>;
    /// Where the folder of this name is, for a routine which makes, removes or changes one; None if the description of the input
    /// does not let it.
    fn folder(&self, name: &[u8]) -> Result<Option<PathBuf>, String>;
    /// The value of an environment variable, as the program gets it.
    fn variable(&self, name: &[u8]) -> Result<Option<Vec<u8>>, String>;
    fn policy(&self) -> &Policy;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Mode {
    reads: bool,
    writes: bool,
    /// access-mode with 64 added: the file can be larger than 4 GB.
    is_large: bool,
    denies_reading: bool,
    denies_writing: bool,
}

impl Mode {
    /// None for a value which the page does not have (UCA055).
    fn of(does: Does, access: u8, deny: u8) -> Option<Mode> {
        let (reads, writes) = match access & !64 {
            1 => (true, false),
            2 => (false, true),
            3 => (true, true),
            // "Must be 0" in the older chapters: it opens the file for output.
            0 if does == Does::CreateFile && access == 0 => (false, true),
            _ => return None,
        };
        if deny > 3 || !reads && deny != 0 {
            return None;
        }
        Some(Mode { reads, writes, is_large: access & 64 != 0, denies_reading: matches!(deny, 0 | 2), denies_writing: matches!(deny, 0 | 1) })
    }

    fn goes_with(self, other: Mode) -> bool {
        let denied = |by: Mode, to: Mode| by.denies_reading && to.reads || by.denies_writing && to.writes;
        !denied(self, other) && !denied(other, self)
    }

    /// Whether files which only read, and let others only read, can be beside it.
    fn only_reads(self) -> bool {
        self.reads && !self.writes && !self.denies_reading
    }

    /// Whether a file which writes, or keeps others from reading, can be beside it, by the deny-mode of that one.
    fn can_be_shared(self) -> bool {
        !self.denies_writing || !self.denies_reading && !self.only_reads()
    }
}

/// Beside the lock of COBOL files while a file is open so that by the deny modes one which has the lock too, or needs it alone,
/// could be there.
const SHARED: &str = ".cobaltite-bytes";

/// What keeps other runs from the file. The handles of this run which have the file have it together.
#[derive(Debug, Default)]
struct Lease {
    shared: RefCell<Option<RunLock>>,
    /// Of a reader which denies writing.
    mark: RefCell<Option<Rc<RunLock>>>,
    lock: Option<Rc<RunLock>>,
}

#[derive(Debug)]
struct Handle {
    number: u32,
    unit: usize,
    file: File,
    path: PathBuf,
    mode: Mode,
    /// That it needs the lock for this run alone. It goes before the lock.
    _alone: Option<Alone>,
    lease: Rc<Lease>,
}

#[derive(Default)]
struct Files {
    last: u32,
    open: Vec<Handle>,
}

thread_local! {
    /// A run is on one thread.
    static FILES: RefCell<Files> = RefCell::default();
}

/// At the end of the run: "Any byte-stream file open when a STOP RUN is executed is automatically closed" (HRCLRHCALL1K).
pub fn close_all() {
    FILES.with_borrow_mut(|f| *f = Files::default());
    crate::whole_files::forget();
    crate::current_folder::forget();
}

/// Before a COBOL OPEN: whether a routine has the file open in this run (UCA056).
pub(crate) fn has_open(path: &Path) -> bool {
    FILES.with_borrow(|f| f.open.iter().any(|h| is_same(&h.path, path) != Some(false)))
}

/// Executes a CALL whose arguments have no fault (`Executed::fault`), but for the store. `at` has a place for each parameter which is
/// not BY VALUE, and `values` the numbers of the others. All which is refused is found before the file or a parameter is changed.
pub fn execute(e: &Executed, at: &[At], values: &[i128], caller: &dyn Caller) -> Result<Done, String> {
    for (p, a) in e.parameters.iter().filter(|p| p.usage != Usage::Length).zip(at) {
        if p.bytes.is_some_and(|n| n > a.size as u64) {
            return Err(format!("not supported: {}", e.shorter(p)));
        }
    }
    let call = Call { e, at, caller };
    match e.does {
        Does::CreateFile | Does::OpenFile => call.open(),
        Does::ReadFile => call.read(),
        Does::WriteFile => call.write(),
        Does::CloseFile => call.close(),
        Does::FlushFile => call.on_handle(call.handle()?, NOT_OPEN_FOR_IT, |h| h.file.sync_data().map(|_| number(0))),
        does if does.is_whole_file() => crate::whole_files::execute(&call, values),
        _ => unreachable!("no routine for a file"),
    }
}

const NOT_OPEN_FOR_IT: u16 = WRONG_MODE;

fn number(n: u16) -> Done {
    Done { changed: Vec::new(), untold_buffer: None, status: Status::Number(n) }
}

/// What CBL_READ_FILE and CBL_WRITE_FILE get in numbers.
struct Numbers {
    handle: u32,
    offset: u64,
    count: usize,
    /// CBL_READ_FILE with flags 128: only the size of the file is asked for.
    is_size: bool,
}

pub(crate) struct Call<'a> {
    pub(crate) e: &'a Executed,
    pub(crate) at: &'a [At],
    pub(crate) caller: &'a dyn Caller,
}

impl Call<'_> {
    fn failed(&self, n: u16) -> Done {
        Done { status: Status::Failed(n, "UCA053", place(self.e, FAILED)), ..number(0) }
    }

    pub(crate) fn decide(&self, code: &str, what: &str) -> Result<(), String> {
        registry().decide(code, self.caller.policy()).noted().map(|_| ()).map_err(|r| r.with(&place(self.e, what)))
    }

    pub(crate) fn byte(&self, which: usize) -> Result<u8, String> {
        Ok(self.caller.read(which, 0, 1)?[0])
    }

    /// X(4) COMP-X or X(8) COMP-X.
    fn count(&self, which: usize, bytes: usize) -> Result<u64, String> {
        Ok(self.caller.read(which, 0, bytes)?.iter().fold(0, |n, b| n << 8 | u64::from(*b)))
    }

    /// X(4) COMP-5.
    fn handle(&self) -> Result<u32, String> {
        Ok(u32::from_ne_bytes(self.caller.read(0, 0, 4)?.try_into().expect("it has four bytes")))
    }

    pub(crate) fn system(&self, why: &io::Error) -> String {
        place(self.e, &format!("which the system ended with an error for which no status is told: {why}"))
    }

    /// Does something with the file of the handle `number`; `none` is the status if there is none.
    fn on_handle(&self, number: u32, none: u16, what: impl FnOnce(&mut Handle) -> io::Result<Done>) -> Result<Done, String> {
        FILES.with_borrow_mut(|f| match f.open.iter_mut().find(|h| h.number == number && h.unit == run_unit()) {
            Some(h) => what(h).map_err(|e| self.system(&e)),
            None => Ok(self.failed(none)),
        })
    }

    fn close(&self) -> Result<Done, String> {
        let handle = self.handle()?;
        let is_open = FILES.with_borrow_mut(|f| {
            let at = f.open.iter().position(|h| h.number == handle && h.unit == run_unit());
            at.map(|i| f.open.remove(i)).is_some()
        });
        Ok(if is_open { number(0) } else { self.failed(NOT_OPEN) })
    }

    fn open(&self) -> Result<Done, String> {
        let creating = self.e.does == Does::CreateFile;
        let (access, deny, device) = (self.byte(1)?, self.byte(2)?, self.byte(3)?);
        let Some(mode) = Mode::of(self.e.does, access, deny) else {
            self.decide("UCA055", &format!("with access-mode {access} and deny-mode {deny}"))?;
            unreachable!("a point without a value is accepted at no level");
        };
        if device != 0 {
            self.decide("UCA055", &format!("with device {device}"))?;
        }
        let name = name_of(&self.caller.read_text(0, 0, self.at[0].size, End::Name)?, &|b| self.caller.starts(b));
        if name.is_empty() {
            return Ok(self.failed(NO_NAME));
        }
        let path = match self.caller.locate(&name, creating)? {
            Located::Path(path) => path,
            Located::Not(what) => return Err(place(self.e, &format!("of {what}, which is no file"))),
        };
        if is_in_library(&path) {
            return Err(place(self.e, "of a file in a library (.lbr), which is not done yet"));
        }
        if one_path::is_open(&path) {
            self.decide("UCA056", COBOL_OPEN)?;
        }
        match std::fs::metadata(&path) {
            Ok(m) if m.is_dir() => return Ok(self.failed(IS_FOLDER)),
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::NotFound => {
                let folder = path.parent().filter(|p| !p.as_os_str().is_empty());
                if folder.is_some_and(|p| !p.is_dir()) || creating && names_a_folder(&path) {
                    return Ok(self.failed(NO_FOLDER));
                }
                if !creating {
                    return Ok(number(NOT_FOUND));
                }
            }
            Err(e) if e.kind() == ErrorKind::PermissionDenied => return Ok(self.failed(NO_RIGHTS)),
            Err(e) if e.kind() == ErrorKind::NotADirectory => return Ok(self.failed(NO_FOLDER)),
            Err(e) => return Err(self.system(&e)),
        }
        // Who makes a file empty writes it.
        let changes = Mode { writes: mode.writes || creating, ..mode };
        let shared = FILES.with_borrow(|f| {
            let same = f.open.iter().filter(|h| is_same(&h.path, &path) == Some(true));
            same.map(|h| changes.goes_with(h.mode).then(|| h.lease.clone())).collect::<Option<Vec<_>>>()
        });
        let Some(shared) = shared else { return Ok(number(DENIED)) };
        // `alone` is given back on each way out from here on.
        let (lease, alone) = match self.lease(&path, changes, shared.into_iter().next())? {
            Some(lease) => lease,
            None => return Ok(number(DENIED)),
        };
        if let Some(what) = one_path::left_beside(&path, changes.writes && lease.lock.is_some()) {
            return Err(place(self.e, &what));
        }
        // It is emptied only by one who can have it as the page tells.
        let opened = match creating {
            true => OpenOptions::new().read(mode.reads).write(true).create(true).truncate(true).open(&path),
            false => OpenOptions::new().read(mode.reads).write(mode.writes).open(&path),
        };
        let file = match opened {
            Ok(file) => file,
            Err(e) if matches!(e.kind(), ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem) => return Ok(self.failed(NO_RIGHTS)),
            Err(e) => return Err(self.system(&e)),
        };
        let handle = FILES.with_borrow_mut(|f| {
            f.last += 1;
            f.open.push(Handle { number: f.last, unit: run_unit(), file, path, mode, _alone: alone, lease });
            f.last
        });
        Ok(Done { changed: vec![Changed { which: 4, start: 0, bytes: handle.to_ne_bytes().to_vec() }], ..number(0) })
    }

    /// Keeps other runs from the file, as far as the deny modes tell; `own`: what other handles of this run have. None if another
    /// run has it so that this call is denied. The lock is that of COBOL files, which the ones which only read have together
    /// ([`crate::one_path`]).
    fn lease(&self, path: &Path, mode: Mode, own: Option<Rc<Lease>>) -> Result<Option<(Rc<Lease>, Option<Alone>)>, String> {
        if std::fs::metadata(path).is_ok_and(|m| !m.is_file()) {
            return Ok(Some((own.unwrap_or_default(), None)));
        }
        let place_of_lock = run_lock::beside(path, LOCK);
        let is_alone = !mode.only_reads();
        let before = own.clone();
        let taken = match own {
            Some(lease) => match &lease.lock {
                Some(lock) if is_alone && !lock.wait_to_strengthen(TRIES).unwrap_or(false) => None,
                _ => Some(lease),
            },
            None => match run_lock::take(&place_of_lock, is_alone, TRIES) {
                Ok(Taken::Lock(lock)) => Some(Rc::new(Lease { lock: Some(Rc::new(lock)), ..Lease::default() })),
                Ok(Taken::Busy) => None,
                Err(why) => {
                    if is_alone {
                        one_path::warn_unlocked(&path.file_name().unwrap_or_default().to_string_lossy(), path, place_of_lock, &why);
                    }
                    Some(Rc::default())
                }
            },
        };
        let mark = run_lock::beside(path, SHARED);
        let Some(lease) = taken else {
            // Who denies writing is denied by one who has the lock alone: that one writes, or denies reading.
            let is_certain = mode.denies_writing && (mode.denies_reading || mode.only_reads());
            // This run can have the mark itself, which does not tell that another one has it.
            let is_without_it = || match before.as_ref().and_then(|l| l.shared.borrow().as_ref().map(|own| !own.is_with_others(TRIES))) {
                Some(is_free) => is_free,
                None => run_lock::is_free(&mark, TRIES).unwrap_or(true),
            };
            if is_certain || !mark.exists() || is_without_it() {
                return Ok(None);
            }
            return Err(place(self.e, &format!("of the file {}, which another run has open with a deny-mode by which both could have it: that is not done here, and nothing was opened", path.display())));
        };
        let alone = lease.lock.as_ref().filter(|_| is_alone).map(Alone::of);
        if mode.only_reads() && mode.denies_writing && lease.lock.is_some() && lease.mark.borrow().is_none() {
            match one_path::mark_of_reader(path) {
                Ok(mark) => *lease.mark.borrow_mut() = mark,
                Err(()) => return Ok(None),
            }
        }
        if mode.can_be_shared() && lease.shared.borrow().is_none() {
            if let Ok(Taken::Lock(lock)) = run_lock::take(&mark, false, TRIES) {
                *lease.shared.borrow_mut() = Some(lock);
            }
        }
        Ok(Some((lease, alone)))
    }

    /// The numbers of CBL_READ_FILE or CBL_WRITE_FILE, each read once, and that these can be. With flags 128 CBL_READ_FILE uses
    /// neither the offset, which only gets the size, nor the count (HRCLRHCALL3K).
    fn numbers(&self) -> Result<Numbers, String> {
        let (handle, flags) = (self.handle()?, self.byte(3)?);
        let is_size = self.e.does == Does::ReadFile && flags == 128;
        let (offset, count) = if is_size { (0, 0) } else { (self.count(1, 8)?, self.count(2, 4)?) };
        if flags != 0 && !is_size {
            self.decide("UCA055", &format!("with flags {flags}"))?;
        }
        // "It is your responsibility to ensure that the buffer is large enough" (HRCLRHCALL3K).
        if count > self.at[4].size as u64 {
            self.decide("UCA055", &format!("with byte-count {count}, more than the {} bytes of buffer", self.at[4].size))?;
        }
        let is_large = FILES.with_borrow(|f| f.open.iter().find(|h| h.number == handle && h.unit == run_unit()).is_none_or(|h| h.mode.is_large));
        if offset > u64::from(u32::MAX) && !is_large {
            self.decide("UCA055", &format!("with file-offset {offset}, for which 64 has to be added to access-mode"))?;
        }
        Ok(Numbers { handle, offset, count: count as usize, is_size })
    }

    fn read(&self) -> Result<Done, String> {
        let Numbers { handle, offset, count, is_size } = self.numbers()?;
        self.on_handle(handle, NOT_OPEN_FOR_IT, |h| {
            if !h.mode.reads {
                return Ok(self.failed(WRONG_MODE));
            }
            let size = h.file.metadata()?.len();
            if is_size {
                let changed = vec![Changed { which: 1, start: 0, bytes: size.to_be_bytes().to_vec() }];
                return Ok(Done { changed, untold_buffer: Some(UntoldBuffer { which: 4, code: "UCA052", place: place(self.e, SIZE_ONLY) }), status: Status::Number(0) });
            }
            if offset >= size {
                return Ok(number(AT_END));
            }
            h.file.seek(SeekFrom::Start(offset))?;
            let mut bytes = Vec::new();
            (&mut h.file).take(count as u64).read_to_end(&mut bytes)?;
            let status = if bytes.len() < count { Status::Untold(place(self.e, OVER_THE_END)) } else { Status::Number(0) };
            Ok(Done { changed: vec![Changed { which: 4, start: 0, bytes }], untold_buffer: None, status })
        })
    }

    fn write(&self) -> Result<Done, String> {
        let Numbers { handle, offset, count, .. } = self.numbers()?;
        // Before the handle and the file are looked at: a buffer which is not known ends the run whatever these are.
        let bytes = if count > 0 { self.caller.read(4, 0, count)? } else { Vec::new() };
        let gap = std::cell::Cell::new(false);
        let write = |h: &mut Handle, accepts_gap: bool| {
            if !h.mode.writes {
                return Ok(self.failed(WRONG_MODE));
            }
            // "causes the file to be truncated or extended to the size specified in the file-offset field" (HRCLRHCALL57).
            if count == 0 {
                h.file.set_len(offset)?;
                return Ok(number(0));
            }
            if !accepts_gap && offset > h.file.metadata()?.len() {
                gap.set(true);
                return Ok(number(0));
            }
            h.file.seek(SeekFrom::Start(offset))?;
            h.file.write_all(&bytes)?;
            Ok(number(0))
        };
        let done = self.on_handle(handle, NOT_OPEN_FOR_IT, |h| write(h, false))?;
        if !gap.get() {
            return Ok(done);
        }
        self.decide("UCA054", GAP)?;
        self.on_handle(handle, NOT_OPEN_FOR_IT, |h| write(h, true))
    }
}

/// The name in these bytes: up to a space or X"00", or what is in double quotation marks, of which two together are one
/// (HRCLRHCALL0A, HRRTRHRTCF11). `starts` as [`Caller::starts`]: only a byte which is a character of its own ends it.
pub(crate) fn name_of(bytes: &[u8], starts: &dyn Fn(&[u8]) -> Vec<bool>) -> Vec<u8> {
    let starts = starts(bytes);
    let is = |i: usize, b: u8| bytes.get(i) == Some(&b) && starts.get(i).copied().unwrap_or(true);
    let (mut out, mut i, mut is_quoted) = (Vec::new(), 0, false);
    while i < bytes.len() {
        if is(i, b'"') {
            if is_quoted && is(i + 1, b'"') {
                out.push(b'"');
                i += 1;
            } else {
                is_quoted = !is_quoted;
            }
        } else if is(i, 0) || is(i, b' ') && !is_quoted {
            break;
        } else {
            out.push(bytes[i]);
        }
        i += 1;
    }
    // Quotation marks which do not end: the item can end before them, with the spaces behind the name.
    if is_quoted {
        out.truncate(out.iter().rposition(|b| *b != b' ').map_or(0, |last| last + 1));
    }
    out
}

/// Whether the path has a separator at its end, so that it can only name a folder: "a.dat/" is no file, also if there is one of the name a.dat.
pub(crate) fn names_a_folder(path: &Path) -> bool {
    path.as_os_str().as_encoded_bytes().last().is_some_and(|b| std::path::is_separator(char::from(*b)))
}

/// Whether a folder of the path is a library of Micro Focus (HRCLRHCALL3K).
pub(crate) fn is_in_library(path: &Path) -> bool {
    path.ancestors().skip(1).any(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lbr")) && !p.is_dir())
}

#[cfg(test)]
mod tests {
    use super::*;
    use cobaltite_rules::libraries::{executed, Library};
    use cobaltite_rules::unspecified::Level;

    struct Given {
        arguments: Vec<Vec<u8>>,
        folder: PathBuf,
        policy: Policy,
    }

    impl Caller for Given {
        fn read(&self, which: usize, from: usize, count: usize) -> Result<Vec<u8>, String> {
            Ok(self.arguments[which][from..from + count].to_vec())
        }

        fn known(&self, which: usize, from: usize, most: usize) -> Vec<u8> {
            self.arguments[which][from..from + most].to_vec()
        }

        fn starts(&self, bytes: &[u8]) -> Vec<bool> {
            vec![true; bytes.len()]
        }

        fn locate(&self, name: &[u8], _: bool) -> Result<Located, String> {
            Ok(Located::Path(self.folder.join(std::str::from_utf8(name).unwrap())))
        }

        fn folder(&self, _: &[u8]) -> Result<Option<PathBuf>, String> {
            Ok(None)
        }

        fn variable(&self, _: &[u8]) -> Result<Option<Vec<u8>>, String> {
            Ok(None)
        }

        fn policy(&self) -> &Policy {
            &self.policy
        }
    }

    struct Folder(PathBuf, Policy);

    impl Folder {
        fn new(name: &str) -> Folder {
            let folder = std::env::temp_dir().join(format!("cobaltite-byte-files-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&folder);
            std::fs::create_dir_all(&folder).unwrap();
            Folder(folder, Policy::default())
        }

        fn call(&self, name: &str, arguments: &[&[u8]]) -> Result<Done, String> {
            let given = Given { arguments: arguments.iter().map(|a| a.to_vec()).collect(), folder: self.0.clone(), policy: self.1.clone() };
            let at: Vec<At> = arguments.iter().map(|a| At { start: 0, size: a.len(), room: a.len() }).collect();
            execute(executed(Some(Library::MicroFocus), name).unwrap(), &at, &[], &given)
        }

        /// The handle, or the status.
        fn open(&self, routine: &str, file: &str, access: u8, deny: u8) -> Result<Vec<u8>, u16> {
            let done = self.call(routine, &[file.as_bytes(), &[access], &[deny], &[0], &[0; 4]]).unwrap();
            done.changed.first().map(|c| c.bytes.clone()).ok_or(done.status.number())
        }

        fn read(&self, handle: &[u8], offset: u64, count: u32, flags: u8, size: usize) -> Result<Done, String> {
            self.call("CBL_READ_FILE", &[handle, &offset.to_be_bytes(), &count.to_be_bytes(), &[flags], &vec![b'.'; size]])
        }

        fn write(&self, handle: &[u8], offset: u64, bytes: &[u8]) -> Result<Done, String> {
            self.call("CBL_WRITE_FILE", &[handle, &offset.to_be_bytes(), &(bytes.len() as u32).to_be_bytes(), &[0], bytes])
        }

        fn has(&self, name: &str) -> Vec<u8> {
            std::fs::read(self.0.join(name)).unwrap()
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            close_all();
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    const NEW: &str = "CBL_CREATE_FILE";
    const OPEN: &str = "CBL_OPEN_FILE";

    /// HRCLRHCALL1O, HRCLRHCALL57, HRCLRHCALL3K, HRCLRHCALL1K and HRCLRHCALL25.
    #[test]
    fn a_file_is_made_written_read_and_closed() {
        let f = Folder::new("whole");
        let h = f.open(NEW, "a.dat ", 3, 0).unwrap();
        for (offset, bytes) in [(0, &b"HELLO"[..]), (5, b"WORLD"), (2, b"--")] {
            assert_eq!(f.write(&h, offset, bytes), Ok(number(0)));
        }
        assert_eq!(f.has("a.dat"), b"HE--OWORLD");
        assert_eq!(f.read(&h, 5, 5, 0, 8).unwrap(), Done { changed: vec![Changed { which: 4, start: 0, bytes: b"WORLD".to_vec() }], ..number(0) });
        assert_eq!(f.read(&h, 3, 0, 0, 8).unwrap().status, Status::Number(0));
        let size = f.read(&h, 9, 0, 128, 8).unwrap();
        assert_eq!((size.changed, size.untold_buffer.is_some()), (vec![Changed { which: 1, start: 0, bytes: 10u64.to_be_bytes().to_vec() }], true));
        assert_eq!(f.call("CBL_FLUSH_FILE", &[&h]), Ok(number(0)));
        assert_eq!(f.write(&h, 3, b"").map(|d| d.status), Ok(Status::Number(0)));
        assert_eq!(f.write(&h, 6, b"").map(|d| d.status), Ok(Status::Number(0)));
        assert_eq!(f.has("a.dat"), b"HE-\0\0\0");
        assert_eq!(f.call("CBL_CLOSE_FILE", &[&h]), Ok(number(0)));
        assert_eq!(f.call("CBL_CLOSE_FILE", &[&h]).unwrap().status.number(), 14734);
        assert_eq!(std::fs::read_dir(&f.0).unwrap().count(), 1, "no lock is left");
    }

    /// The end of the file (HRCLRHCALL3K, HRCLRHCALL7C, HRLHLHASTA02): 1/0 at it, and what is not told of a read over it.
    #[test]
    fn the_end_of_the_file() {
        let f = Folder::new("end");
        std::fs::write(f.0.join("a.dat"), b"ABCD").unwrap();
        let h = f.open(OPEN, "a.dat", 1, 0).unwrap();
        assert_eq!((f.read(&h, 4, 1, 0, 9), f.read(&h, 9, 0, 0, 9)), (Ok(number(12592)), Ok(number(12592))));
        let over = f.read(&h, 1, 9, 0, 9).unwrap();
        assert!(matches!(&over.status, Status::Untold(t) if t.contains("HRCLRHCALL3K")) && over.changed[0].bytes == b"BCD");
    }

    /// HRCLRHCALL7J, HRERRHRERR0F; the others are numbers which no page tells (UCA053).
    #[test]
    fn failures() {
        let f = Folder::new("failures");
        std::fs::write(f.0.join("a.dat"), b"ABCD").unwrap();
        assert_eq!(f.open(OPEN, "none.dat", 1, 0), Err(14605));
        for (name, number) in [("no/a.dat", 14601), (".", 14613), ("   ", 14696), ("\0", 14696)] {
            let done = f.call(OPEN, &[name.as_bytes(), &[1], &[0], &[0], &[0; 4]]).unwrap();
            assert!(matches!(done.status, Status::Failed(n, ..) if n == number), "{name:?}: {done:?}");
        }
        let (reads, writes) = (f.open(OPEN, "a.dat", 1, 3).unwrap(), f.open(NEW, "b.dat", 0, 0).unwrap());
        assert_eq!((f.write(&reads, 0, b"X").unwrap().status.number(), f.read(&writes, 0, 1, 0, 1).unwrap().status.number()), (14626, 14626));
        assert_eq!((f.read(&[9; 4], 0, 1, 0, 1).unwrap().status.number(), f.has("a.dat")), (14626, b"ABCD".to_vec()));
    }

    /// UCA055 and UCA054 (HRCLRHCALL3G, HRCLRHCALL3K, HRCLRHCALL57): refused before the file is touched.
    #[test]
    fn what_no_page_tells_is_refused_before_the_file() {
        let mut f = Folder::new("points");
        std::fs::write(f.0.join("a.dat"), b"ABCD").unwrap();
        let h = f.open(OPEN, "a.dat", 3, 3).unwrap();
        for level in [Level::Refuse, Level::Unguaranteed] {
            f.1 = Policy::all(level);
            for (access, deny, device) in [(2, 1, 0), (0, 0, 0), (4, 0, 0), (64, 0, 0), (68, 0, 0), (1, 4, 0), (1, 0, 1)] {
                let text = f.call(OPEN, &[b"a.dat", &[access], &[deny], &[device], &[0; 4]]).unwrap_err();
                assert!(text.contains("UCA055"), "{access} {deny} {device}: {text}");
            }
            assert!(f.call(NEW, &[b"new.dat", &[64], &[0], &[0], &[0; 4]]).unwrap_err().contains("UCA055") && !f.0.join("new.dat").exists());
            for text in [f.read(&h, 0, 5, 0, 4), f.read(&h, 0, 1, 1, 4), f.read(&h, 1 << 32, 1, 0, 4), f.write(&h, 1 << 32, b"")] {
                assert!(text.as_ref().unwrap_err().contains("UCA055"), "{text:?}");
            }
        }
        f.1 = Policy::default();
        assert!(f.write(&h, 6, b"X").unwrap_err().contains("UCA054") && f.has("a.dat") == b"ABCD");
        f.1 = Policy::all(Level::Unguaranteed);
        assert_eq!((f.write(&h, 6, b"X"), f.has("a.dat")), (Ok(number(0)), b"ABCD\0\0X".to_vec()));
    }

    /// deny-mode 0 denies both, 1 writing, 2 reading, 3 nothing (HRCLRHCALL3G); 9/065 (HRFLRHFSTA02).
    #[test]
    fn deny_modes() {
        let f = Folder::new("deny");
        std::fs::write(f.0.join("a.dat"), b"ABCD").unwrap();
        for (deny, reads, writes) in [(0, false, false), (1, true, false), (2, false, true), (3, true, true)] {
            let h = f.open(OPEN, "a.dat", 1, deny).unwrap();
            // A second one which writes only has deny-mode 0, by which it denies the first one reading.
            for (access, goes) in [(1, reads), (2, false), (3, reads && writes)] {
                let other = f.open(OPEN, "a.dat", access, if access == 2 { 0 } else { 3 });
                assert_eq!(other.as_ref().err(), (!goes).then_some(&14657), "{deny} {access}");
                if let Ok(other) = other {
                    assert_eq!(f.call("CBL_CLOSE_FILE", &[&other]), Ok(number(0)));
                }
            }
            assert_eq!(f.open(NEW, "a.dat", 1, 3).is_ok(), reads && writes, "{deny}");
            close_all();
            std::fs::write(f.0.join("a.dat"), b"ABCD").unwrap();
            drop(h);
        }
        let h = f.open(NEW, "b.dat", 3, 3).unwrap();
        let other = f.open(OPEN, "b.dat", 3, 3).unwrap();
        assert_eq!((f.write(&h, 0, b"ONE"), f.read(&other, 0, 3, 0, 3).unwrap().changed[0].bytes.clone()), (Ok(number(0)), b"ONE".to_vec()));
    }

    /// HRCLRHCALL0A, HRCLRHCALL3G and HRRTRHRTCF11; a byte within a character ends no name.
    #[test]
    fn names() {
        let all = |b: &[u8]| vec![true; b.len()];
        for (bytes, name) in [
            (&b"a.dat  x"[..], &b"a.dat"[..]),
            (b"a.dat\0x", b"a.dat"),
            (b"a.dat", b"a.dat"),
            (b"\"a b.dat\" x", b"a b.dat"),
            (b"\"a \"\"b\"\".dat\"\0", b"a \"b\".dat"),
            (b"  a.dat", b""),
        ] {
            assert_eq!(name_of(bytes, &all), name, "{bytes:?}");
        }
        assert_eq!(name_of(b"x\"\x20y z", &|b| (0..b.len()).map(|i| i != 1 && i != 2).collect()), b"x\"\x20y");
        assert!(is_in_library(Path::new("dir/a.LBR/b.dat")) && !is_in_library(Path::new("dir/a.lbr")));
    }
}
