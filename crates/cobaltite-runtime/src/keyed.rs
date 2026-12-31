//! Indexed and relative files.
//!
//! They are in memory while open, and written when closed; [`crate::run_lock`]
//! keeps other runs of Micro Focus programs away meanwhile. An indexed file is
//! kept as a sequential one, which is also what one gets from the mainframe by
//! copying it. Its records can be in any order when it is opened; those with
//! the same value for an alternate key are read in that order. So they are
//! written in the order of the first key, except where that would not be
//! right for another one. If no order is right for all alternate keys, the
//! file has them before the records, see [`ORDERS`].
//!
//! A relative file is kept as GnuCOBOL does it: for each number the length of
//! the record in 8 bytes, zero if there is none, and then room for the
//! longest.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs::File;
use std::io;
use std::io::ErrorKind;
use std::ops::{Bound, Range};
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::time::{Duration, SystemTime};

use crate::charset;
use crate::file_keys::{self, FileKeys};
use crate::headed::{Headed, FILE_HEADER};
use crate::files::{self, FileRules, OpenMode, Organization, Status, AT_END, BROKEN_INDEX, OK, RECORD_LOCKED, RECORD_ZERO, WAS_MISSING};
use crate::one_path::{KeyedLayout, LockedBy};
use crate::record_locks::{Doubt, ReadLock, RecordLocks, Table};
use crate::run_records::{self, Area, Entry, RunRecords};
use cobaltite_rules::unspecified::{Decision, Refusal};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Access {
    Sequential,
    Random,
    Dynamic,
}

/// A key of an indexed file.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Key {
    /// Where it is in the records.
    pub place: Range<usize>,
    pub duplicates: bool,
    /// [MF] SUPPRESS of an alternate key: a record whose key has only this character is not in the index of the key (fhmisc, fhexfh).
    #[serde(default)]
    pub sparse: Option<u8>,
    /// [MF] The parts of a split key after `place`, "in the order specified" (HRLHLHPDF209): its value is all of them, one after the other.
    #[serde(default)]
    pub more: Vec<Range<usize>>,
}

impl Key {
    /// Where it is, part for part.
    pub fn parts(&self) -> impl Iterator<Item = &Range<usize>> {
        std::iter::once(&self.place).chain(&self.more)
    }

    /// How many bytes its value has.
    pub fn length(&self) -> usize {
        self.parts().map(|p| p.len()).sum()
    }

    /// The byte after the last one which it has in a record.
    pub fn end(&self) -> usize {
        self.parts().map(|p| p.end).max().unwrap_or(0)
    }

    /// The value in a record, which is long enough.
    fn value(&self, record: &[u8]) -> Vec<u8> {
        self.parts().flat_map(|p| &record[p.clone()]).copied().collect()
    }


    /// The value which a record has in the index of this key, or none for one which is suppressed there.
    fn value_of(&self, record: &[u8]) -> Option<Vec<u8>> {
        let value = self.value(record);
        (!self.sparse.is_some_and(|c| value.iter().all(|&b| b == c))).then_some(value)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    Less,
    LessOrEqual,
    Equal,
    GreaterOrEqual,
    Greater,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Next,
    Previous,
}

/// What is read next, seen from the last position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Opened {
        /// READ PREVIOUS was told already that there is nothing before.
        ended: bool,
    },
    /// START found the record there, which is not read yet.
    Found,
    /// The record there was read, whether it still exists or not.
    Read,
    /// There was no more record in this direction.
    Ended(Direction),
    /// START found nothing. GnuCOBOL tells the end for READ NEXT then, but READ PREVIOUS gives
    /// the record at the position, though it is not one before it.
    NotFound,
    /// Nothing can be read on.
    Lost,
}

const DUPLICATE_FOLLOWS: Status = *b"02";
const WRONG_LENGTH: Status = *b"04";
const NOT_FOUND: Status = *b"23";
const EXISTS: Status = *b"22";
const OUT_OF_ORDER: Status = *b"21";
const NO_SUCH_NUMBER: Status = *b"24";
const DOES_NOT_FIT: Status = *b"39";
const BOUNDARY: Status = *b"44";

/// What is told with the status 39 for a file which `has_one_length`. `KeyedFile.java` has the same text.
fn one_length_text(path: &str, size: usize) -> String {
    format!(
        "warning: {path} is an indexed file whose records all have {size} characters, not one with records of several lengths. Older versions of \
         the Java runtime wrote such files: docs/using/java-files.md tells how to convert it"
    )
}

/// [MF] Why an OPEN with NOKEYCHECK of a file whose keys do not match is refused (HRCDRHCDIR3Z), see
/// [`KeyedFile::without_key_check`].
pub fn unchecked_keys_text(name: &str) -> String {
    format!(
        "not supported: OPEN of {name} with NOKEYCHECK, as the keys of its records do not match those of the program: \
         its page tells only that I/O which names such a key gets 3/9, not what other I/O does with the file (HRCDRHCDIR3Z)"
    )
}

/// [MF] Why keys of an indexed file which do not match those of the file are not checked when it is opened, so that
/// such an OPEN is refused (see [`KeyedFile::unchecked_by`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unchecked {
    /// NOKEYCHECK (HRCDRHCDIR3Z), see [`unchecked_keys_text`].
    Directive,
    /// A program of COBOL 3.2, whose run-time tunable isam_open_key_check is FALSE, its default: "Specifies whether or
    /// not the key descriptions specified in the program should be verified with those in an existing file during open
    /// processing" (ch 26, p. 19 of the System Reference Vol 2 of COBOL 3.2, B2433-90046), see [`unchecked_keys_of_cobol_32_text`].
    Cobol32,
    /// Level 10 alone, COBOL 3.2 or Object COBOL 4.1, with isam_open_key_check FALSE, see [`unchecked_keys_of_cobol_32_text`].
    Level10,
    /// A program of COBOL 3.2 (false) or of level 10 alone (true) in a run whose configuration later levels read, by the
    /// first program of the run, which have no isam_open_key_check: whether 3.2 checks the keys is not known, see
    /// [`unchecked_keys_not_read_text`].
    NotRead(bool),
}

/// [MF] Why an OPEN of a file whose keys do not match is refused for a program of COBOL 3.2 (`level_10` false) or of level
/// 10 alone in a run whose run-time configuration was read by the rules of a later level: what the file sets for
/// isam_open_key_check is not read (ch 26, p. 19 of the System Reference Vol 2, B2433-90046).
pub fn unchecked_keys_not_read_text(name: &str, level_10: bool) -> String {
    let (by, which) = if level_10 { ("a program of level 10 alone", " (level 10 is 3.2 or Object COBOL 4.1)") } else { ("a program of COBOL 3.2", "") };
    format!(
        "not supported: OPEN of {name} by {by}{which}, as the keys of its records do not match those of the program, and the \
         run-time configuration of this run was read by the rules of a later level, those of its first program, which \
         have no isam_open_key_check: whether 3.2 checks the keys at OPEN is not known ({})",
        crate::configuration::PAGE_32
    )
}

/// [MF] Why an OPEN of a file whose keys do not match is refused for a program of COBOL 3.2 (`level_10` false) or of level
/// 10 alone with isam_open_key_check FALSE, its default, with which 3.2 does not verify the keys at OPEN, while TRUE gives
/// 39 (rule 6 of OPEN, p. 58, status 39, p. 80, and Fixed File Attributes, p. 85, of the Language Reference of 3.2).
pub fn unchecked_keys_of_cobol_32_text(name: &str, level_10: bool) -> String {
    let page = crate::configuration::PAGE_32;
    if level_10 {
        format!(
            "not supported: OPEN of {name}, as the keys of its records do not match those of the program: COBOL 3.2 does not \
             verify them when the file is opened, as the run-time tunable isam_open_key_check is FALSE, its default ({page}), \
             and Object COBOL 4.1 is run here as later levels are, which check them and give 39 (KEYCHECK, HRCDRHCDIR3Z) \
             (level 10 is 3.2 or Object COBOL 4.1: name the product, as MF:COBOL-3.2 or MF:OC-4.1, or set isam_open_key_check=TRUE)"
        )
    } else {
        format!(
            "not supported: OPEN of {name} by a program of COBOL 3.2, as the keys of its records do not match those of the \
             program, and the run-time tunable isam_open_key_check is FALSE, its default, with which the keys are not \
             verified when the file is opened: no page of 3.2 tells what the OPEN and other I/O then do with the file \
             ({page}); with isam_open_key_check=TRUE such an OPEN gives 39 (Language Reference of COBOL 3.2, pp. 58, 80 \
             and 85, BB243390047.15064)"
        )
    }
}

/// [MF] What NOKEYCHECK does with a file which has the record of its keys, by the pages of the release.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum UncheckedKeys {
    /// Nothing is looked at by OPEN, and READ or START with KEY gives 39 for a key which is none of the file: HRCDRHCDIR3Z, rhcdir3z of
    /// Server Express 4.0 to 5.1, and cyadir from 2.0.11 SP1 on.
    #[default]
    AtUse,
    /// The number of keys only is not looked at (cyadir), and the keys which the program has must be keys of the file, else 39 at OPEN: fhcnfg of
    /// Server Express 2.0, fhexfh of Object COBOL 4.1.
    AtOpen,
}

/// How the keys which the program has are those of the file, see [`KeyedFile::look`].
enum Look {
    Fits,
    Status(Status),
    /// The keys differ, and the product or the run-time configuration does not look at them: [`KeyedFile::refused_open`].
    Unchecked,
    Refused(String),
}

/// The refusal of an OPEN at a point of behaviour no manual settles: the text of the place, `place`, with what the
/// registry adds. Neither point (URR054, URR055) records a value which a level could take (`unspecified/run.toml`).
pub(crate) fn unsettled(decision: Decision<'_>, place: String) -> String {
    match decision {
        Decision::Refuse(r) => r.with(&place),
        Decision::Accept { value, notice } => format!("{place} ({}: {} takes {value}, which the indexed files of Cobaltite do not execute)", notice.code, notice.level),
    }
}

/// See [`KeyedFile::refused_open`].
fn refused_keys(why: Unchecked, name: &str, policy: &cobaltite_rules::unspecified::Policy) -> String {
    use crate::running::decide;
    match why {
        Unchecked::Directive => unsettled(decide("URR055", policy), unchecked_keys_text(name)),
        Unchecked::Cobol32 => unsettled(decide("URR054", policy), unchecked_keys_of_cobol_32_text(name, false)),
        Unchecked::Level10 => unchecked_keys_of_cobol_32_text(name, true),
        Unchecked::NotRead(level_10) => unchecked_keys_not_read_text(name, level_10),
    }
}

const FAILED: Status = *b"30";
const NUMBER_TOO_LARGE: Status = *b"14";

/// The largest number of a record, so that a wrong one does not fill the disk.
const MAX_NUMBER: u64 = 100_000_000;

/// What a file starts with which has the orders for its alternate keys. After
/// it there are 8 bytes for each record and alternate key: where the record is
/// among all by that key. The records follow, in the order of the first key.
pub(crate) const ORDERS: &[u8] = b"cobaltite indexed file 1\n\0\0\0\0\0\0\0";

/// `bytes` are all of the area if a relative file is for GnuCOBOL, which keeps
/// also what is after the record.
#[derive(Clone)]
struct Record {
    bytes: Vec<u8>,
    length: usize,
}

/// Why the last READ, START, WRITE, REWRITE or DELETE is refused, see [`KeyedFile::refused_change`].
pub(crate) enum Stopped {
    /// Another file deleted the record after it was read: UFI028 and UFI030.
    Deleted(cobaltite_rules::unspecified::Refusal),
    /// [MF] It is not known whether another file has locked the record, or (`true`) one of another run: UFI034 to UFI036.
    Lock(cobaltite_rules::unspecified::Refusal, bool),
    /// [MF] Another file has locked the record, and the READ, WITH WAIT or (`false`) by RETRYLOCK, goes on only when it is free.
    Waits(bool),
    /// [MF] READ NEXT after READ PREVIOUS found no record before the first one: UFI038.
    First(cobaltite_rules::unspecified::Refusal),
    /// [MF] REWRITE of a line by a shorter one: UFI009.
    ShorterLine(cobaltite_rules::unspecified::Refusal),
    /// [MF] A point which no page settles, and what the file or the record is: UFI066 and UFI067.
    Unknown(cobaltite_rules::unspecified::Refusal, &'static str),
    /// The changes beside the data file cannot be read while the file is open.
    Side(String),
    /// [MF] With NOKEYCHECK the record key of the program is not that of the file, and the statement uses it without naming it: URR055.
    OtherKey(String),
}

impl Stopped {
    /// The message for the `statement` with the file `name`.
    pub(crate) fn told(self, name: &str, statement: &str) -> String {
        let of_record = format!("not supported: {statement} of a record of the file {name}");
        match self {
            Stopped::Deleted(r) => r.with(&format!("not supported: {statement} of the record of the file {name} which was read last, as another file deleted it meanwhile")),
            Stopped::Lock(r, true) => r.with(&format!("{of_record}, as it is not known whether another run still has it locked")),
            Stopped::Lock(r, false) => r.with(&format!("{of_record}, as it is not known whether another file of the run unit still has it locked")),
            Stopped::First(r) => r.with(&format!("not supported: READ NEXT of the file {name} after READ PREVIOUS found no record before the first one")),
            Stopped::Unknown(r, what) => r.with(&format!("not supported: {statement} of the file {name}, {what}")),
            Stopped::OtherKey(why) => format!("{of_record} {why}"),
            Stopped::ShorterLine(r) => r.with(&format!("not supported: {statement} by a shorter one of the line of the file {name} which was read last")),
            Stopped::Side(why) => format!("not supported: {statement} of a record of the file {name}: {why}"),
            Stopped::Waits(true) => format!(
                "{of_record} WITH WAIT: another file of the same run unit has locked it, which cannot free it while the READ waits, so it would wait for ever (HRLHLHPDFB03)"
            ),
            Stopped::Waits(false) => format!(
                "{of_record}: another file of the same run unit has locked it, and with RETRYLOCK, which RM sets too, the READ is repeated until it is free, so for ever \
                 (HRCDRHCDIR5P); with NORETRYLOCK its status is 9/068"
            ),
        }
    }
}

struct Open {
    /// Who has the locks for records.
    id: u64,
    path: PathBuf,
    mode: OpenMode,
    changed: bool,
    /// By the first key, or by the number, with its first byte first.
    records: BTreeMap<Vec<u8>, Record>,
    /// For each other key: by its value, and then a number which is larger
    /// for later ones. Gives the first key.
    others: Vec<BTreeMap<Vec<u8>, Vec<u8>>>,
    written: u64,
    /// How many records a relative file has room for, also where there is none. Only
    /// GnuCOBOL goes by that, see [`KeyedFile::has_room`].
    slots: u64,
    /// The key which records are read by.
    index: usize,
    /// The last position for each key, with its number if there can be duplicates. GnuCOBOL
    /// goes back to it when a READ or START by this key finds nothing.
    positions: Vec<Option<Vec<u8>>>,
    state: State,
    /// The record which was read last, for REWRITE and DELETE.
    last_read: Option<Vec<u8>>,
    stopped: Option<Stopped>,
    last_written: Option<Vec<u8>>,
    /// An OPTIONAL file which is not there.
    is_missing: bool,
    /// A relative file opened I-O whose directory is missing, as GnuCOBOL does it: nothing can be
    /// written.
    is_uncreated: bool,
    /// A directory opened for input as a relative file, as GnuCOBOL does it: reading on fails
    /// until START.
    is_directory: bool,
    /// No record was looked for yet.
    is_new: bool,
    /// What it has together with others, see [`Store`].
    store: Option<Rc<Store>>,
    /// Whether the fields of [`Content`] are here, and not in the store.
    holds: bool,
    /// [MF] That it is open, for the others on its path.
    held: Option<crate::one_path::Held>,
}

/// The records of a file, as the fields of [`Open`] with these names.
struct Content {
    records: BTreeMap<Vec<u8>, Record>,
    others: Vec<BTreeMap<Vec<u8>, Vec<u8>>>,
    written: u64,
    slots: u64,
}

/// A change of a relative or indexed file kept in the side file, or the side file itself for a run which has the data file alone.
#[derive(Debug)]
enum Side {
    /// The file which this run joined as one which has the data file open with others; its gate is taken around each operation.
    Shared(Rc<RunRecords>),
    /// The file itself, for a run which has the data file alone and finds changes of a killed run in it.
    Own { file: File, path: PathBuf },
}

impl Side {
    fn file(&self) -> &File {
        match self {
            Side::Shared(runs) => runs.file(),
            Side::Own { file, .. } => file,
        }
    }
}

/// What this run knows of the changes in the side file beside a relative or indexed file which it has open, see [`crate::run_records`].
#[derive(Debug)]
struct Ledger {
    side: Side,
    description: run_records::Description,
    /// Where the entries begin.
    entries_at: u64,
    /// Where the next entry begins: after the last which this run applied or added.
    at: u64,
    /// For an indexed file the key of each record by its place in the data file and then of the entries; none if it was deleted.
    ordinals: Vec<Option<Vec<u8>>>,
    /// The place of each record by its key (the number for a relative file).
    numbers: BTreeMap<Vec<u8>, u64>,
    /// The place of the next record which is written to an indexed file.
    next: u64,
    /// The length and checksum of the data file which this run read.
    base: (u64, u64),
    has_header: bool,
    /// Entries were in the file, or were added, which the data file does not have yet.
    had_entries: bool,
    /// What this run has told the other runs: the sets of doubts of the locks, by the place of the record.
    told: BTreeMap<u64, BTreeSet<u8>>,
    /// The side file can be written; one which is read only cannot.
    is_writable: bool,
}

impl Ledger {
    fn runs(&self) -> Option<Rc<RunRecords>> {
        match &self.side {
            Side::Shared(runs) => Some(runs.clone()),
            Side::Own { .. } => None,
        }
    }

    fn file(&self) -> &File {
        self.side.file()
    }

    fn is_shared(&self) -> bool {
        matches!(self.side, Side::Shared(_))
    }
}

/// What a file which other runs can have open too, and which joins the records of another file of the run, does with the changes beside the data file.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Joins {
    /// They are read already, or no other run can have the file open.
    AsItIs,
    /// The one which has the records does not read them: no other run could change the file while it was the only one.
    Begins,
    /// They were read alone, or from a side file which this run has left. The last user of that can have put them into the data file since.
    Moves,
}

/// Whether another file, of this run or of another one, has locked the record.
enum LockSeen {
    Nobody,
    /// Another file of this run.
    File,
    /// Another run.
    Run,
    /// Not known whether; and whether that is another run.
    Unknown(Refusal, bool),
}

/// Why CLOSE does not save changes whose side file something else has removed.
fn gone_text(side: &Path) -> String {
    format!("something else removed {}, which had them, and the file was opened or changed without them since", side.display())
}

/// Whether other runs have gone on with the data file at `path` without this side file: they have another one, or had one and have changed the data file.
fn is_of_others(runs: &RunRecords, ledger: &Ledger, path: &Path) -> bool {
    match runs.is_at_its_place() {
        Some(is) => !is,
        None => std::fs::read(path).is_ok_and(|bytes| data_state(&bytes) != ledger.base),
    }
}

fn data_state(bytes: &[u8]) -> (u64, u64) {
    (bytes.len() as u64, run_records::sum(bytes))
}

/// A file which is open, for all descriptions of the run which have it so: each sees what the others change.
///
/// A relative file has one for its path in every dialect, as GnuCOBOL writes each change to the file at once. An indexed file has
/// one if [`KeyedFile::with_one_store`] says so; else each description has it as it was when opened. Descriptions which only
/// read an indexed file have the same one only if they would find the same records in it, see [`KeyedFile::store_at`].
struct Store {
    /// See [`Records`].
    id: u64,
    path: PathBuf,
    is_relative: bool,
    /// How an indexed file is described: the fixed file attributes.
    organization: Organization,
    keys: Vec<Key>,
    /// By which record length the data file is read and written. Descriptions of a relative file which only read can have others, see [`Store::lengths`].
    largest: Cell<usize>,
    /// The record length of each description which has it open, by [`Open::id`].
    lengths: RefCell<Vec<(u64, usize)>>,
    /// How many of those who have it open can change it.
    writers: Cell<usize>,
    /// Whether one of those who have or had it open can change it: the CLOSE of the last one writes the data file then, also if that one only reads.
    was_writable: Cell<bool>,
    /// The file on the disk as it was read, or written by one of them. Not looked at for a relative file.
    stamp: Cell<Option<Stamp>>,
    /// While none of them uses it.
    content: RefCell<Option<Content>>,
    /// [MF] What those have locked which lock records, also while only one has the file open.
    locks: RefCell<Table>,
    /// [MF] The changes beside the data file which this run read and adds to, if it is shared or has changes of a killed run.
    ledger: RefCell<Option<Ledger>>,
}

/// By which one sees that a file on the disk is another one now, or has other bytes: the device and the number of the file on UNIX, the
/// length, and the time of the last change.
type Stamp = ((u64, u64), u64, Option<SystemTime>);

fn stamp(path: &Path) -> Option<Stamp> {
    let is = std::fs::metadata(path).ok()?;
    #[cfg(unix)]
    let id = {
        use std::os::unix::fs::MetadataExt;
        (is.dev(), is.ino())
    };
    #[cfg(not(unix))]
    let id = (0, 0);
    Some((id, is.len(), is.modified().ok()))
}

/// What an OPEN finds, see [`KeyedFile::store_at`].
enum Found {
    None,
    Store(Rc<Store>),
    /// It is open with other keys or lengths, and one of the two can change it.
    Differs,
}

/// By which [`crate::one_path`] tells whether two files have their records together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Records {
    /// None for a file which is not open and would have its records for itself.
    store: Option<u64>,
    pub(crate) is_relative: bool,
}

impl Records {
    pub(crate) fn are_those_of(&self, other: &Records) -> bool {
        self.store.is_some() && self.store == other.store
    }
}

thread_local! {
    /// By the paths of the files, the newest ones last.
    static STORES: RefCell<HashMap<PathBuf, Vec<Weak<Store>>>> = RefCell::new(HashMap::new());
    /// The last [`Open::id`] or [`Store::id`].
    static LAST_ID: Cell<u64> = const { Cell::new(0) };
    /// What [`KeyedFile::take_unsaved`] and [`SequentialFile::take_unsaved`](crate::files::SequentialFile::take_unsaved) told in this run,
    /// without the reasons.
    static UNSAVED: RefCell<HashSet<String>> = RefCell::default();
    /// The indexed files which this run made for programs of other dialects than Micro Focus, by their paths: the keys in the order of the one which made
    /// it, and what the file was when it was last written by it. The file itself does not tell its keys, and what it has in front for records with equal
    /// values ([`ORDERS`]) is in that order.
    static MADE: RefCell<HashMap<PathBuf, (Vec<Key>, Option<Stamp>)>> = RefCell::default();
    /// The indexed files which this run has open: id, path, longest record and whether Micro Focus. Another SELECT of the file which only reads takes the record length
    /// of the file from them where its own description is longer.
    static OPEN_FILES: RefCell<Vec<(u64, PathBuf, usize, bool)>> = RefCell::default();
}

/// Whether this warning, without its reason, is the first of its kind in the run.
pub(crate) fn is_told_first(text: &str) -> bool {
    UNSAVED.with_borrow_mut(|told| told.insert(text.into()))
}

/// At the end of a run: another one on this thread, as the next test case, tells it again.
pub fn forget_unsaved() {
    UNSAVED.with_borrow_mut(HashSet::clear);
    MADE.with_borrow_mut(HashMap::clear);
}

/// The name by which [`MADE`] has the file at `path`: this one, or another one of the same file, a hard link.
fn made_at(made: &HashMap<PathBuf, (Vec<Key>, Option<Stamp>)>, path: &Path) -> Option<PathBuf> {
    let is_it = |name: &&PathBuf| name.as_path() == path || crate::one_path::is_same(name, path) == Some(true);
    made.contains_key(path).then(|| path.into()).or_else(|| made.keys().find(is_it).cloned())
}

/// For each of the keys `theirs` the place of the one in `ours` which is the same but for its DUPLICATES; none if the two do not have the same keys. Their order is
/// no attribute of a file: the record key, and the place, the length and the number of the alternate keys are (X3.23-1985, IX-11, XVII-76).
fn same_keys(ours: &[Key], theirs: &[Key]) -> Option<Vec<usize>> {
    let mut free: Vec<usize> = (0..ours.len()).collect();
    let is_one = |a: &Key, b: &Key| a.place == b.place && a.more == b.more && a.sparse == b.sparse;
    let order: Option<Vec<usize>> = theirs.iter().map(|t| free.iter().position(|&i| is_one(&ours[i], t)).map(|at| free.remove(at))).collect();
    order.filter(|o| free.is_empty() && o.first() == Some(&0))
}

impl Drop for Store {
    fn drop(&mut self) {
        // At the end of the thread the list can be gone before the files.
        let _ = STORES.try_with(|stores| {
            let mut stores = stores.borrow_mut();
            if let Some(all) = stores.get_mut(&self.path) {
                all.retain(|s| s.strong_count() > 0);
                if all.is_empty() {
                    stores.remove(&self.path);
                }
            }
        });
    }
}

impl Open {
    /// Joins the descriptions which have the file open already, and takes what they have
    /// in it, unless it is written anew.
    fn join(&mut self, store: Rc<Store>, largest: usize) {
        let content = store.content.take();
        if let Some(content) = content.filter(|_| self.mode != OpenMode::Output) {
            self.take(content);
        }
        self.enter(store, largest);
    }

    /// Has its records in this store from now on; `largest`: the length of its longest record.
    fn enter(&mut self, store: Rc<Store>, largest: usize) {
        store.lengths.borrow_mut().push((self.id, largest));
        if self.mode != OpenMode::Input {
            store.writers.set(store.writers.get() + 1);
            store.was_writable.set(true);
            store.largest.set(largest);
        }
        self.store = Some(store);
    }

    fn take(&mut self, content: Content) {
        (self.records, self.others, self.written, self.slots) = (content.records, content.others, content.written, content.slots);
    }

    /// Takes the records to work with them.
    fn fetch(&mut self) {
        let Some(store) = self.store.as_ref().filter(|_| !self.holds) else { return };
        let content = store.content.take().expect("only one description uses the records at a time");
        self.take(content);
        self.holds = true;
    }

    /// Gives them back for the others.
    fn lend(&mut self) {
        let Some(store) = self.store.as_ref().filter(|_| self.holds) else { return };
        let content = Content { records: std::mem::take(&mut self.records), others: std::mem::take(&mut self.others), written: self.written, slots: self.slots };
        store.content.replace(Some(content));
        self.holds = false;
    }
}

/// After CLOSE, or when the program which has it open is gone.
impl Drop for Open {
    fn drop(&mut self) {
        let _ = OPEN_FILES.try_with(|all| all.borrow_mut().retain(|e| e.0 != self.id));
        self.lend();
        if let Some(store) = self.store.take() {
            store.locks.borrow_mut().free_all(self.id);
            store.lengths.borrow_mut().retain(|(id, _)| *id != self.id);
            if self.mode != OpenMode::Input {
                store.writers.set(store.writers.get() - 1);
            }
            KeyedFile::publish_remaining(&store);
        }
    }
}

pub struct KeyedFile {
    /// How the records of an indexed file are kept.
    organization: Organization,
    access: Access,
    /// None for a relative file.
    keys: Vec<Key>,
    largest: usize,
    /// The largest number which the RELATIVE KEY can have.
    last_number: u64,
    rules: FileRules,
    is_optional: bool,
    is_optional_for_update: bool,
    is_not_optional: bool,
    open: Option<Open>,
    /// See [`KeyedFile::with_fits`].
    fits: Option<(usize, usize)>,
    /// [MF] Why keys which do not match are not checked at OPEN, none with KEYCHECK, the default: see
    /// [`KeyedFile::unchecked_by`].
    unchecked: Option<Unchecked>,
    /// The policy for behaviour no manual settles of the program which describes the file, which the refusals of
    /// [`KeyedFile::refused_open`] ask: see [`KeyedFile::under`].
    policy: cobaltite_rules::unspecified::Policy,
    /// The last OPEN gave 39 as the keys of the records did not match those of the program.
    keys_differ: bool,
    /// [MF] See [`KeyedFile::without_lock`].
    is_unlocked: bool,
    /// See [`KeyedFile::with_one_store`].
    has_one_store: bool,
    /// [MF] How it locks its records, if it does: see [`KeyedFile::with_locks`].
    locks: Option<RecordLocks>,
    /// [MF] The phrase for locks of the READ which is executed.
    phrase: ReadLock,
    /// What it is called in the program, and the path of the last OPEN, for [`KeyedFile::take_unsaved`].
    called: Option<(String, PathBuf)>,
    unsaved: Option<String>,
    /// [MF] See [`KeyedFile::put_through`].
    puts_through: bool,
    /// [MF] What it has with other runs which can have the data file open too, from [`crate::one_path::Take`].
    runs: Option<Rc<RunRecords>>,
    /// Why the last OPEN is refused, for changes beside the data file which cannot be read by this program.
    open_refusal: Option<String>,
    /// [MF] A READ found its record locked by another run with WITH WAIT or RETRYLOCK, and is tried again.
    waiting: bool,
    /// [MF] A relative or indexed program of Micro Focus reads and adds the changes beside the data file.
    entries: bool,
    /// The keys of the program. Those in `keys` are of the file, as far as it tells them.
    described: Vec<Key>,
    /// For each key of the program the place in `keys` of the one which is the same.
    numbers: Vec<Option<usize>>,
    smallest: usize,
    /// [MF] What the file has recorded, or gets when it is made: see [`crate::file_keys`].
    recorded: Option<FileKeys>,
    /// Whether an OPEN by what the program has goes well with `recorded`.
    has_fitted: bool,
    /// [MF] See [`KeyedFile::recording_keys`].
    records_keys: bool,
    unchecked_keys: UncheckedKeys,
    warns_without_keys: bool,
    /// [MF] The next READ or START has no KEY, so it uses the record key without naming it.
    is_unnamed: bool,
}

/// Makes the file with this content, which is on the disk when this has ended if `through`.
fn write_new(path: &Path, content: &[u8], through: bool) -> std::io::Result<()> {
    use std::io::Write;
    if !through {
        return std::fs::write(path, content);
    }
    let mut file = std::fs::File::create(path)?;
    file.write_all(content)?;
    files::synced(&file)
}

impl Open {
    fn go_to(&mut self, index: usize, position: Vec<u8>, state: State) {
        (self.index, self.positions[index], self.state) = (index, Some(position), state);
    }

    /// Whether there is a record at this position.
    fn has(&self, index: usize, position: &[u8]) -> bool {
        match index {
            0 => self.records.contains_key(position),
            _ => self.others[index - 1].contains_key(position),
        }
    }
}

/// Whether a point is accepted: each which asks here has one value, which is that the OPEN goes on.
fn accepts(decision: Decision, tells: bool) -> Result<(), Refusal> {
    match decision {
        Decision::Refuse(r) => Err(r),
        Decision::Accept { notice, .. } => {
            if tells {
                cobaltite_rules::unspecified::note(&notice);
            }
            Ok(())
        }
    }
}

impl KeyedFile {
    /// `largest`: the length of the longest record.
    pub fn new(organization: Organization, access: Access, keys: Vec<Key>, largest: usize, rules: FileRules) -> KeyedFile {
        KeyedFile {
            organization,
            access,
            described: keys.clone(),
            numbers: (0..keys.len()).map(Some).collect(),
            keys,
            largest,
            last_number: u64::MAX,
            rules,
            is_optional: false,
            is_optional_for_update: false,
            is_not_optional: false,
            open: None,
            fits: None,
            unchecked: None,
            policy: cobaltite_rules::unspecified::Policy::default(),
            keys_differ: false,
            is_unlocked: false,
            has_one_store: false,
            locks: None,
            phrase: ReadLock::None,
            called: None,
            unsaved: None,
            puts_through: false,
            runs: None,
            open_refusal: None,
            waiting: false,
            entries: false,
            smallest: largest,
            recorded: None,
            has_fitted: true,
            records_keys: false,
            unchecked_keys: UncheckedKeys::AtUse,
            warns_without_keys: false,
            is_unnamed: false,
        }
    }

    /// [MF] How it describes its records, for the runs which have the file open together and for the header of the changes beside it.
    pub(crate) fn keyed_layout(&self) -> KeyedLayout {
        // Where it does not fit the OPEN tells so, and not that the two describe the file in another way.
        let (organization, largest) = match self.recorded.as_ref().filter(|_| !self.has_fitted) {
            Some(file) => (file.organization, file.largest),
            None => (self.organization, self.largest),
        };
        KeyedLayout { is_relative: self.keys.is_empty(), organization, largest, keys: self.keys.clone() }
    }

    /// [MF] Before OPEN: what it has with other runs which can have the data file open too.
    pub(crate) fn with_runs(&mut self, runs: Option<Rc<RunRecords>>) {
        self.runs = runs;
    }

    /// [MF] Before OPEN: whether this program of Micro Focus reads and adds the changes beside the data file.
    pub(crate) fn with_entries(&mut self, entries: bool) {
        self.entries = entries;
    }

    /// Why the last OPEN is refused, for the changes beside the data file; it is refused before anything else happens to the file.
    pub(crate) fn take_open_refusal(&mut self) -> Option<String> {
        self.open_refusal.take()
    }

    /// [MF] As `SequentialFile::put_through`: WRITE, REWRITE and DELETE write the whole file, as CLOSE does. One which cannot has the status,
    /// and its change is not in the file.
    pub(crate) fn put_through(&mut self, through: bool) {
        self.puts_through = through;
    }

    /// Does this change so. `status` finds the status in what it gives.
    fn through<T>(&mut self, work: impl FnOnce(&mut Self) -> T, status: impl Fn(&mut T) -> &mut Status) -> T {
        // With the changes beside the data file in the side file, each change is there as soon as its statement has ended.
        if self.puts_through && self.has_ledger() {
            return work(self);
        }
        let before = self.open.as_ref().filter(|_| self.puts_through).map(|o| {
            let content = Content { records: o.records.clone(), others: o.others.clone(), written: o.written, slots: o.slots };
            (content, o.last_written.clone(), o.changed)
        });
        let mut out = work(self);
        let Some((content, last_written, changed)) = before.filter(|_| status(&mut out)[0] == b'0') else { return out };
        let mut open = self.open.take().expect("is open");
        match self.put(&open) {
            Ok(()) => open.changed = false,
            Err((failed, _)) => {
                open.take(content);
                (open.last_written, open.changed) = (last_written, changed);
                *status(&mut out) = failed;
            }
        }
        self.open = Some(open);
        out
    }

    /// Before OPEN: what the messages about it name.
    pub fn named(&mut self, name: &str, path: &Path) {
        if self.open.is_none() {
            self.called = Some((name.into(), path.into()));
        }
    }

    /// After CLOSE: the warning that it could not save the file, once in the run for each file and path, also after CANCEL. The status tells it too,
    /// but a program need not look at that, and each WRITE before had 00. `warnUnsaved` in `CobolFile.java` has the same text.
    pub fn take_unsaved(&mut self) -> Option<String> {
        self.unsaved.take()
    }

    fn not_saved(&mut self, open: &Open, why: &str) {
        let Some((name, path)) = &self.called else { return };
        // This one is a writer itself. Another one which has the same records writes all of them at its CLOSE, if it changes one.
        let is_only = open.store.as_ref().is_none_or(|s| s.writers.get() <= 1);
        let lost = if is_only { "lost" } else { "lost unless another file of the run which has it open saves them at its CLOSE" };
        let text = format!("warning: the file {name} ({}) could not be saved, so the changes made to it since OPEN are {lost}: ", path.display());
        if is_told_first(&text) {
            self.unsaved = Some(format!("{text}{why}\n"));
        }
    }

    /// See [`SequentialFile::optional`](crate::files::SequentialFile::optional).
    pub fn access(&self) -> Access {
        self.access
    }

    pub fn optional(self, is_optional: bool) -> KeyedFile {
        KeyedFile { is_optional, ..self }
    }

    /// See [`SequentialFile::optional_for_update`](crate::files::SequentialFile::optional_for_update).
    pub fn optional_for_update(self, is_optional_for_update: bool) -> KeyedFile {
        KeyedFile { is_optional_for_update, ..self }
    }

    /// See [`SequentialFile::not_optional`](crate::files::SequentialFile::not_optional).
    pub fn not_optional(self, is_not_optional: bool) -> KeyedFile {
        KeyedFile { is_not_optional, ..self }
    }

    fn makes(&self, mode: OpenMode) -> bool {
        self.is_optional || self.is_optional_for_update && files::is_made_for_update(mode, self.is_not_optional)
    }

    /// It is open, but not there.
    pub fn is_missing(&self) -> bool {
        self.open.as_ref().is_some_and(|o| o.is_missing)
    }

    /// READ takes records with a length from `.0` to `.1` without telling that it is wrong,
    /// as VLR of IBM has it, see [`SequentialFile::with_fits`](crate::files::SequentialFile::with_fits).
    /// Without this, those which are longer than the area are wrong.
    pub fn with_fits(self, fits: Option<(usize, usize)>) -> KeyedFile {
        KeyedFile { fits, ..self }
    }

    /// [MF] A program of Micro Focus: a file which it makes begins with the record of its keys (`smallest`: its shortest record), and the keys of one which has
    /// that are looked at by OPEN; with NOKEYCHECK as `unchecked` says. `warns`: KEYCHECK was written, so a file without the record is told.
    pub fn recording_keys(self, smallest: usize, unchecked: UncheckedKeys, warns: bool) -> KeyedFile {
        KeyedFile { records_keys: true, unchecked_keys: unchecked, warns_without_keys: warns, ..self }.with_smallest(smallest)
    }

    /// The length of the shortest record.
    pub fn with_smallest(self, smallest: usize) -> KeyedFile {
        let smallest = if self.organization == Organization::Fixed { self.largest } else { smallest.min(self.largest) };
        KeyedFile { smallest, ..self }
    }

    /// Before a READ by a key or a START which has no KEY.
    pub(crate) fn by_unnamed_key(&mut self) {
        self.is_unnamed = true;
    }

    /// What a file which this program makes has recorded.
    fn own_record(&self) -> Option<FileKeys> {
        let is_kept = self.records_keys && !self.described.is_empty();
        is_kept.then(|| FileKeys { smallest: self.smallest, largest: self.largest, organization: self.organization, keys: self.described.clone() })
    }

    /// Before OPEN, also before others who have the file are looked for: takes the keys which the file has recorded.
    pub(crate) fn look_at(&mut self, path: &Path, mode: OpenMode) {
        self.has_fitted = self.open.is_some() || matches!(self.look(path, mode, false), Look::Fits);
    }

    /// `tells`: a point which is accepted is told.
    fn look(&mut self, path: &Path, mode: OpenMode, tells: bool) -> Look {
        if self.described.is_empty() {
            return Look::Fits;
        }
        if mode == OpenMode::Output {
            self.take_keys(self.own_record());
            return Look::Fits;
        }
        self.look_in(&file_keys::first_bytes(path), path, mode, tells)
    }

    /// From now on `keys` are those of the file, or of the program if the file has none recorded.
    fn take_keys(&mut self, recorded: Option<FileKeys>) {
        self.keys = recorded.as_ref().map_or_else(|| self.described.clone(), |r| r.keys.clone());
        self.numbers = self.described.iter().map(|own| self.keys.iter().position(|k| k == own)).collect();
        self.recorded = recorded;
    }

    /// An indexed file of another dialect than Micro Focus, whose SELECTs in one run have its records together, see [`crate::connection::OneWriter`].
    fn is_together(&self) -> bool {
        self.has_one_store && !self.described.is_empty() && !self.rules.has_micro_focus_statuses
    }

    /// From now on `keys` are in the order of these, which are the same ones: the orders of the records are by that. Each keeps its own DUPLICATES.
    fn take_order(&mut self, theirs: &[Key]) {
        let Some(order) = same_keys(&self.described, theirs) else { return };
        self.keys = order.iter().map(|&i| self.described[i].clone()).collect();
        self.numbers = (0..self.described.len()).map(|own| order.iter().position(|&i| i == own)).collect();
    }

    /// The same for the first bytes of the file, or all of them.
    fn look_in(&mut self, content: &[u8], path: &Path, mode: OpenMode, tells: bool) -> Look {
        let name = self.called.as_ref().map_or_else(|| "the file".to_string(), |(name, _)| name.clone());
        let file = match file_keys::start(content) {
            file_keys::Start::Without => {
                self.take_keys(None);
                return Look::Fits;
            }
            file_keys::Start::Later => {
                self.take_keys(None);
                return Look::Refused(file_keys::later_text(&name, path, mode));
            }
            file_keys::Start::Broken => {
                self.take_keys(None);
                return self.broken(path, mode);
            }
            file_keys::Start::With { keys, .. } => keys,
        };
        let has_same_sizes = (file.smallest, file.largest) == (self.smallest, self.largest);
        let is_same_kind = file.organization == self.organization && (self.organization != Organization::Fixed || has_same_sizes);
        let sizes = (file.smallest, file.largest);
        self.take_keys(Some(file));
        let is_part = self.numbers[0] == Some(0) && self.numbers.iter().all(Option::is_some);
        let has_same_keys = is_part && self.numbers.len() == self.keys.len();
        if !self.records_keys {
            // Of another dialect.
            return match has_same_keys && is_same_kind && has_same_sizes {
                true => Look::Fits,
                false if self.rules.has_gnucobol_statuses => {
                    Look::Refused(unsettled(crate::running::decide("UFI047", &self.policy), file_keys::gnucobol_text(&name, path, mode)))
                }
                false => Look::Status(DOES_NOT_FIT),
            };
        }
        if !is_same_kind {
            return Look::Status(DOES_NOT_FIT);
        }
        let keys = match self.unchecked {
            _ if has_same_keys => Look::Fits,
            None => Look::Status(DOES_NOT_FIT),
            Some(Unchecked::Directive) => match self.unchecked_keys {
                UncheckedKeys::AtUse => Look::Fits,
                UncheckedKeys::AtOpen if is_part => Look::Fits,
                UncheckedKeys::AtOpen => Look::Status(DOES_NOT_FIT),
            },
            Some(_) => Look::Unchecked,
        };
        if !matches!(keys, Look::Fits) || has_same_sizes {
            return keys;
        }
        match accepts(crate::running::decide("UFI045", &self.policy), tells) {
            Ok(()) => Look::Fits,
            Err(r) => Look::Refused(r.with(&file_keys::sizes_text(&name, path, mode, sizes, (self.smallest, self.largest)))),
        }
    }

    /// A damaged file with the record of its keys. 9/041 is a status of Micro Focus alone; what GnuCOBOL gives is UFI047, and the others have 39.
    fn broken(&self, path: &Path, mode: OpenMode) -> Look {
        if self.records_keys {
            return Look::Status(BROKEN_INDEX);
        }
        if !self.rules.has_gnucobol_statuses {
            return Look::Status(DOES_NOT_FIT);
        }
        let name = self.called.as_ref().map_or("the file", |(name, _)| name);
        let decision = crate::running::decide("UFI047", &self.policy);
        Look::Refused(unsettled(decision, file_keys::gnucobol_broken_text(name, path, mode)))
    }

    /// The status of an OPEN of a file whose content does not fit.
    fn unfit(&mut self, path: &Path, mode: OpenMode) -> Status {
        // The record of its keys fits, so the file is broken; but for the longest record, which can be another one here.
        if !self.recorded.as_ref().is_some_and(|file| file.largest <= self.largest) {
            return DOES_NOT_FIT;
        }
        match self.broken(path, mode) {
            Look::Refused(why) => {
                self.open_refusal = Some(why);
                FAILED
            }
            Look::Status(status) => status,
            Look::Fits | Look::Unchecked => unreachable!("it is damaged"),
        }
    }

    pub(crate) fn is_relative(&self) -> bool {
        self.described.is_empty()
    }

    /// The place among the keys of the file of this one of the program. `Err`: 39, as the file has no such key, with `stopped` if the statement does
    /// not name it, which the page of NOKEYCHECK does not tell (URR055).
    fn number_in_file(&mut self, index: usize) -> Result<usize, Status> {
        let is_unnamed = std::mem::take(&mut self.is_unnamed);
        if self.described.is_empty() {
            return Ok(index);
        }
        match self.numbers[index] {
            // An alternate key of the program can be the record key of the file, and the other way; but only where it is named.
            Some(number) if !is_unnamed || number == 0 => Ok(number),
            _ => {
                let stopped = is_unnamed.then(|| self.other_key());
                if let Some(open) = self.open.as_mut() {
                    open.state = State::Lost;
                    open.stopped = stopped;
                }
                Err(DOES_NOT_FIT)
            }
        }
    }

    /// Whether the record key of the program is another one than that of the file.
    fn has_other_record_key(&self) -> bool {
        self.numbers.first().is_some_and(|n| *n != Some(0))
    }

    fn other_key(&self) -> Stopped {
        let place = "with NOKEYCHECK, which uses the record key without naming it, as that is not the record key of the file: \
                     the page tells only that I/O which names such a key gets 3/9 (HRCDRHCDIR3Z)";
        Stopped::OtherKey(unsettled(crate::running::decide("URR055", &self.policy), place.into()))
    }

    /// Whether a record of this length is none of those which the file was made for.
    fn is_outside(&self, length: usize) -> bool {
        self.recorded.as_ref().is_some_and(|file| !(file.smallest..=file.largest).contains(&length))
    }

    /// [MF] NOKEYCHECK (HRCDRHCDIR3Z): "the file handler does not check the definitions of the keys when it opens
    /// the file", and I/O which names a key that does not match gets 3/9. In a file which has no
    /// record of its keys they are found only as records which do not fit them when OPEN reads the file, and what I/O
    /// which names no key does with such a file the page does not tell: so that OPEN is refused, see
    /// [`KeyedFile::refused_open`]. What a file with that record does [`KeyedFile::recording_keys`] tells.
    pub fn without_key_check(self, unchecked: bool) -> KeyedFile {
        self.unchecked_by(unchecked.then_some(Unchecked::Directive))
    }

    /// As [`KeyedFile::without_key_check`], for the reason `why`: NOKEYCHECK, or the run-time tunable
    /// isam_open_key_check FALSE of COBOL 3.2, with which the keys are not verified at OPEN either (ch 26, p. 19 of the
    /// System Reference Vol 2, B2433-90046); none if they are checked.
    pub fn unchecked_by(self, why: Option<Unchecked>) -> KeyedFile {
        KeyedFile { unchecked: why, ..self }
    }

    /// With the policy for behaviour no manual settles of the program which describes the file, which
    /// [`KeyedFile::refused_open`] asks for the points URR054 and URR055, and REWRITE and DELETE for UFI028 and UFI030.
    pub fn under(self, policy: cobaltite_rules::unspecified::Policy) -> KeyedFile {
        KeyedFile { policy, ..self }
    }

    /// [MF] Before an OPEN: why it is refused, if it is. UFI055 as in [`files::decide_folder`].
    pub(crate) fn refused_before(&self, name: &str, path: &Path, mode: OpenMode) -> Result<(), String> {
        let makes = self.makes(mode);
        if !self.rules.has_micro_focus_statuses || mode == OpenMode::Output {
            return Ok(());
        }
        if makes { Ok(()) } else { files::decide_folder(name, path, files::statement_of(mode), &self.policy) }
    }

    /// Why the last OPEN, which gave 39, is refused: when the keys did not match and are not checked at OPEN. With
    /// NOKEYCHECK and with isam_open_key_check FALSE of COBOL 3.2 this is a point of behaviour no manual settles,
    /// URR055 and URR054 (docs/unspecified-behaviour.md), which records no value, so it is refused at every level; a
    /// value recorded later is refused here too, with its code, until the file takes it. Level 10 alone and a
    /// configuration read by a later level stay plain refusals: what is missing there is which product, or which
    /// configuration, the run has, which the user can tell.
    pub fn refused_open(&self, name: &str) -> Option<String> {
        Some(refused_keys(self.unchecked.filter(|_| self.keys_differ)?, name, &self.policy))
    }

    /// Why the last READ, START, WRITE, REWRITE or DELETE (`statement`) is refused, whatever status it gave. The access is sequential, and another file deleted the
    /// record after it was read: no manual tells the status, UFI028, and UFI030 in GnuCOBOL (docs/unspecified-behaviour.md). Or it is not known whether
    /// another file has locked the record, UFI034 to UFI036, or the READ would wait for ever, or which record it reads, UFI038. Nothing was changed.
    pub fn refused_change(&mut self, name: &str, statement: &str) -> Option<String> {
        Some(self.open.as_mut()?.stopped.take()?.told(name, statement))
    }

    /// For a RELATIVE KEY with this many digits.
    pub fn with_digits(self, digits: u32) -> KeyedFile {
        KeyedFile { last_number: 10u64.checked_pow(digits).map_or(u64::MAX, |n| n - 1), ..self }
    }

    /// Whether what is after a record is kept as well.
    fn keeps_area(&self) -> bool {
        self.rules.keeps_rest_of_area && self.keys.is_empty()
    }

    /// Whether the room of records stays in the file when they are deleted.
    fn keeps_room(&self) -> bool {
        self.rules.has_gnucobol_statuses && self.keys.is_empty()
    }

    /// What opening a directory gives. GnuCOBOL cannot open it as an indexed file at all.
    fn directory_status(&self, mode: OpenMode) -> Status {
        if self.rules.has_gnucobol_statuses && !self.keys.is_empty() { *b"30" } else { self.rules.is_folder(mode) }
    }

    /// GnuCOBOL has nothing against DELETE and REWRITE of a record which is not there if
    /// the file has room for it. Neither does anything then.
    fn has_room(&self, open: &Open, number: Option<u64>) -> bool {
        self.keeps_room() && number.is_some_and(|n| (1..=open.slots).contains(&n))
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// [MF] After an OPEN: until CLOSE others find that it is open, see [`crate::one_path`].
    pub(crate) fn hold(&mut self, held: Option<crate::one_path::Held>) {
        if let Some(open) = &mut self.open {
            open.held = held;
        }
    }

    /// [MF] See [`Held::has_locks`](crate::one_path::Held::has_locks).
    pub(crate) fn has_locks(&self, name: &str, locks: &[RecordLocks]) -> Result<(), String> {
        self.open.as_ref().and_then(|o| o.held.as_ref()).map_or(Ok(()), |held| held.has_locks(name, locks))
    }

    /// [MF] For the next OPEN: whether no lock keeps other runs from the file. OPEN OUTPUT leaves what is there then, which another
    /// run can have open, and CLOSE puts the new file in its place.
    pub(crate) fn without_lock(&mut self, is_unlocked: bool) {
        self.is_unlocked = is_unlocked;
    }

    /// [MF] For the next OPEN: whether an indexed file has its records together with the others of the run unit which have it open and look at one path,
    /// "regardless of the location of the file connector" (HRLHLHCPRO01U019), as a relative file always has. In IBM and ISO 1985 it has too, see
    /// [`crate::connection::OneWriter`].
    pub(crate) fn with_one_store(&mut self, has_one_store: bool) {
        self.has_one_store = has_one_store;
    }

    /// [MF] What an OPEN of `path` would join now, by the rule of the OPEN itself ([`KeyedFile::store_at`]).
    /// None: it gets the status 39.
    pub(crate) fn joins(&self, path: &Path, mode: OpenMode) -> Option<Records> {
        if !self.has_fitted {
            return None;
        }
        let real = crate::run_lock::resolved(path);
        let is_relative = self.keys.is_empty();
        let now = if is_relative { None } else { stamp(&real) };
        match self.store_at(&real, mode, now) {
            Found::None => Some(Records { store: None, is_relative }),
            Found::Store(s) => Some(Records { store: Some(s.id), is_relative }),
            Found::Differs => None,
        }
    }

    /// [MF] Where the open file has its records.
    pub(crate) fn records(&self) -> Records {
        let store = self.open.as_ref().and_then(|o| o.store.as_ref()).map(|s| s.id);
        Records { store, is_relative: self.keys.is_empty() }
    }

    /// [MF] For the next OPEN: how it locks its records, if it does so.
    pub(crate) fn with_locks(&mut self, locks: Option<RecordLocks>) {
        self.locks = locks;
    }

    /// The store which an OPEN of the file at `path`, whose stamp is `now`, joins. One of an indexed file which was changed on the disk by
    /// something else is not joined: who opens the file finds what is there. While all only read, those who describe the
    /// file in another way have their own, each as if it were alone. Where one can change it that would not do, and the attributes of
    /// the file are those of who has it open: a conflict is 39 (HRLHLHPDFA07, HRLHLPDF613U907; keys with KEYCHECK, HRCDRHCDIR3Z). So it is for
    /// another record length of a relative file.
    ///
    /// Of Micro Focus only the same name leads to a store, as an OPEN by a hard link is refused or 9/065 before (`is_locked` of [`crate::one_path`]). The others find it
    /// by the file: another name of it, a hard link, is the same one. Where the system does not tell that, each name has records of its own.
    fn store_at(&self, path: &Path, mode: OpenMode, now: Option<Stamp>) -> Found {
        let is_relative = self.keys.is_empty();
        let all: Vec<Rc<Store>> = STORES.with_borrow(|s| {
            let is_it = |name: &Path| name == path || !self.rules.has_micro_focus_statuses && crate::one_path::is_same(name, path) == Some(true);
            let mut all: Vec<Rc<Store>> = s.iter().filter(|(name, _)| is_it(name)).flat_map(|(_, all)| all).filter_map(Weak::upgrade).filter(|s| s.is_relative == is_relative).collect();
            // The newest one last, whatever its name is.
            all.sort_by_key(|s| s.id);
            all
        });
        if is_relative {
            let differs = |s: &Rc<Store>| self.has_one_store && s.lengths.borrow().iter().any(|(_, n)| *n != self.largest) && (mode != OpenMode::Input || s.writers.get() > 0);
            return match all.into_iter().next_back() {
                Some(s) if differs(&s) => Found::Differs,
                found => found.map_or(Found::None, Found::Store),
            };
        }
        let is_together = self.is_together();
        // Nobody else has a file of Micro Focus which is opened OUTPUT (HRLHLHPDFA07).
        if !self.has_one_store || mode == OpenMode::Output && !is_together {
            return Found::None;
        }
        let current: Vec<Rc<Store>> = all.into_iter().rev().filter(|s| s.stamp.get() == now).collect();
        // Those who only read keep the records which they had at their OPEN. One which can write would put the old ones over the new file at its CLOSE, so
        // OUTPUT empties its store too.
        if mode == OpenMode::Output && current.iter().all(|s| s.writers.get() == 0) {
            return Found::None;
        }
        let has_same_keys = |s: &Rc<Store>| s.keys == self.keys || is_together && same_keys(&self.keys, &s.keys).is_some();
        let is_as_here = |s: &Rc<Store>| s.organization == self.organization && has_same_keys(s) && s.largest.get() == self.largest;
        if current.iter().any(|s| !is_as_here(s) && (mode != OpenMode::Input || s.writers.get() > 0)) {
            return Found::Differs;
        }
        current.into_iter().find(is_as_here).map_or(Found::None, Found::Store)
    }

    /// A new one for the file at `path`, which the next OPEN finds.
    fn new_store(&self, path: &Path, stamp: Option<Stamp>) -> Rc<Store> {
        let store = Rc::new(Store {
            id: LAST_ID.replace(LAST_ID.get() + 1),
            path: path.into(),
            is_relative: self.keys.is_empty(),
            organization: self.organization,
            keys: self.keys.clone(),
            largest: Cell::new(self.largest),
            lengths: RefCell::default(),
            writers: Cell::new(0),
            was_writable: Cell::new(false),
            stamp: Cell::new(stamp),
            content: RefCell::new(None),
            locks: RefCell::default(),
            ledger: RefCell::default(),
        });
        STORES.with_borrow_mut(|s| s.entry(path.into()).or_default().push(Rc::downgrade(&store)));
        store
    }

    // -- changes of two runs --------------------------------------------------

    /// Whether a READ may wait for another run: WITH WAIT, or RETRYLOCK.
    fn waiting_possible(&self) -> bool {
        self.phrase == ReadLock::Wait || self.locks.is_some_and(|l| l.retries)
    }

    /// Whether the open file has a side file with changes which this run reads and adds to: shared with another run, or the changes of a killed
    /// run.
    fn has_ledger(&self) -> bool {
        self.open.as_ref().and_then(|o| o.store.as_ref()).is_some_and(|s| s.ledger.borrow().is_some())
    }

    /// The side file which this run has joined with the others which have the data file open, and whether the next operation is for this run
    /// alone (I-O) or together with others who only look (INPUT).
    fn shared_ledger(&self) -> Option<(Rc<RunRecords>, bool)> {
        let open = self.open.as_ref()?;
        let store = open.store.as_ref()?;
        let led = store.ledger.borrow();
        let ledger = led.as_ref()?;
        let runs = ledger.runs()?;
        Some((runs, open.mode == OpenMode::Both))
    }

    /// See [`Joins`]. Not where another file of the run writes: this run has the data file alone then until all of its files are closed, and what is in the store
    /// is not what the data file has.
    fn joins_changes(&self, store: &Store) -> Joins {
        let Some(runs) = self.runs.as_ref().filter(|_| self.entries && store.writers.get() == 0) else { return Joins::AsItIs };
        match store.ledger.borrow().as_ref().map(Ledger::runs) {
            None => Joins::Begins,
            Some(Some(theirs)) if Rc::ptr_eq(&theirs, runs) => Joins::AsItIs,
            Some(_) => Joins::Moves,
        }
    }

    /// This run was no user of the side file since `store` read it, and becomes one again. Meanwhile the last user can have put the changes into the data file,
    /// whose state is `now`, the same as before if they took each other back: then this begins with that file, whose records are those in the store, as nobody
    /// could change one while a description of this run had it open and shared it with readers only. Else the changes go on from where they were read to.
    fn move_ledger(&mut self, open: &mut Open, store: &Rc<Store>, mode: OpenMode, now: (u64, u64), data_order: Vec<Vec<u8>>) -> Option<Status> {
        let (Some(runs), Some(mut ledger)) = (self.runs.clone(), store.ledger.take()) else { return None };
        if ledger.base != now || run_records::is_saved(ledger.file(), ledger.at, now) {
            return self.setup_ledger(open, store, now, data_order, mode);
        }
        ledger.side = Side::Shared(runs.clone());
        ledger.is_writable = true;
        ledger.told = BTreeMap::new();
        // What is there now is looked at anew.
        ledger.has_header = false;
        let moved = runs.turn(true).and_then(|_turn| {
            self.sync_with(open, &mut ledger, true)?;
            match ledger.had_entries && !ledger.has_header {
                // The last user would have put them into the data file, and told it in the side file.
                true => Err(io::Error::other("they are gone, as something else removed the file")),
                false => Ok(()),
            }
        });
        store.ledger.replace(Some(ledger));
        let why = moved.err()?;
        let (name, path) = self.called.as_ref().map_or(("F", open.path.as_path()), |(name, path)| (name, path));
        self.open_refusal = Some(format!(
            "not supported: OPEN {} of the file {name} ({}): the changes in {} cannot be read: {why}",
            crate::one_path::shown(mode),
            path.display(),
            runs.path().display()
        ));
        Some(FAILED)
    }

    fn new_ledger(&self, side: Side, description: &run_records::Description, base: (u64, u64), data_order: &[Vec<u8>], is_writable: bool) -> Ledger {
        let entries_at = run_records::entries_at(description);
        let mut ledger = Ledger {
            side,
            description: description.clone(),
            entries_at,
            at: entries_at,
            ordinals: Vec::new(),
            numbers: BTreeMap::new(),
            next: 0,
            base,
            has_header: false,
            had_entries: false,
            told: BTreeMap::new(),
            is_writable,
        };
        if self.keys.is_empty() {
            for key in data_order {
                ledger.numbers.insert(key.clone(), number_of(key));
            }
        } else {
            for (i, key) in data_order.iter().enumerate() {
                ledger.ordinals.push(Some(key.clone()));
                ledger.numbers.insert(key.clone(), i as u64);
            }
            ledger.next = data_order.len() as u64;
        }
        ledger
    }

    /// Before CLOSE of an open with a side file, or when this run alone has changes of a killed run: what the data file has, and the changes
    /// beside it. `Some(status)`: the OPEN is refused, and why is in `open_refusal`.
    fn setup_ledger(&mut self, open: &mut Open, store: &Rc<Store>, base: (u64, u64), data_order: Vec<Vec<u8>>, mode: OpenMode) -> Option<Status> {
        if !self.entries {
            return None;
        }
        let description = self.keyed_layout().description();
        let entries_at = run_records::entries_at(&description);
        let side_path = crate::run_lock::beside(&open.path, crate::one_path::RECORDS);
        let (name, shown_path) = match &self.called {
            Some((name, path)) => (name.clone(), path.clone()),
            None => ("F".to_string(), open.path.clone()),
        };
        let show = crate::one_path::shown(mode);
        let refused = |why: String| Some(why);
        let mut refusal = None;
        if let Some(runs) = self.runs.clone() {
            let turn = match runs.turn(true) {
                Ok(turn) => turn,
                Err(e) => {
                    self.open_refusal = refused(format!("not supported: OPEN {show} of the file {name} ({}): the changes beside it cannot be locked at {}: {e}", shown_path.display(), side_path.display()));
                    return Some(FAILED);
                }
            };
            let mut ledger = self.new_ledger(Side::Shared(runs.clone()), &description, base, &data_order, true);
            // `joined` looked at the header with the gate; a header which cannot be read here is an internal error.
            let header = match run_records::read_header(runs.file()) {
                Ok(header) => header,
                Err(_) => {
                    self.open_refusal = Some(format!("internal error: OPEN {show} of the file {name}: the header of the changes in {} cannot be read after joined accepted it", side_path.display()));
                    return Some(FAILED);
                }
            };
            let result = match header {
                Some((desc, a, b)) => {
                    if desc != ledger.description {
                        self.open_refusal = Some(format!("internal error: OPEN {show} of the file {name}: joined accepted another description in {}", side_path.display()));
                        return Some(FAILED);
                    } else if b != (0, 0) && ledger.base == b {
                        // The data file has the changes already: begin again with it and no entries.
                        match run_records::begin_again(runs.file(), &ledger.description, b) {
                            Ok(()) => {
                                ledger.base = b;
                                ledger.has_header = true;
                                Ok(())
                            }
                            Err(e) => {
                                refusal = Some(format!("not supported: OPEN {show} of the file {name} ({}): the changes in {} cannot be written: {e}", shown_path.display(), side_path.display()));
                                Err(())
                            }
                        }
                    } else if ledger.base == a {
                        ledger.has_header = true;
                        ledger.had_entries = !run_records::read_entries(runs.file(), entries_at, ledger.description.largest).map(|(e, ..)| e.is_empty()).unwrap_or(true);
                        Ok(())
                    } else {
                        refusal = Some(crate::one_path::differing_state_text(&name, &shown_path, mode, &side_path));
                        Err(())
                    }
                }
                None => {
                    // Only the count of changes: the entries begin here, when this run adds the first.
                    Ok(())
                }
            };
            if result.is_ok() {
                if let Err(e) = self.sync_with(open, &mut ledger, true) {
                    refusal = Some(format!("not supported: OPEN {show} of the file {name} ({}): the changes in {} cannot be read: {e}", shown_path.display(), side_path.display()));
                } else {
                    let len = ledger.file().metadata().map(|m| m.len()).unwrap_or(0);
                    if len > ledger.at {
                        if let Err(e) = run_records::cut(ledger.file(), ledger.at) {
                            refusal = Some(format!("not supported: OPEN {show} of the file {name} ({}): the changes in {} cannot be cut: {e}", shown_path.display(), side_path.display()));
                        }
                    }
                }
            }
            drop(turn);
            if let Some(why) = refusal {
                self.open_refusal = Some(why);
                return Some(FAILED);
            }
            store.ledger.replace(Some(ledger));
            return None;
        }
        // No other run: the runs which can have the data file open are kept out by the lock. What is there is the changes of a killed run, or a
        // version 1 without entries.
        let start: Vec<u8> = std::fs::metadata(&side_path)
            .ok()
            .filter(|m| m.is_file())
            .and_then(|_| File::open(&side_path).ok())
            .and_then(|f| run_records::read_start(&f).ok())
            .unwrap_or_default();
        if start.as_slice() != run_records::HEADER.as_slice() {
            // Something else with the name stays: the OPEN tells it, see `warn_foreign`.
            if !start.is_empty() && mode != OpenMode::Input && !run_records::is_foreign(&side_path) {
                let _ = std::fs::remove_file(&side_path);
            }
            return None;
        }
        let (file, is_writable) = match std::fs::OpenOptions::new().read(true).write(true).open(&side_path) {
            Ok(file) => (file, true),
            Err(_) => match File::open(&side_path) {
                Ok(file) => (file, false),
                Err(e) => {
                    self.open_refusal = refused(format!("not supported: OPEN {show} of the file {name} ({}): the changes in {} cannot be read: {e}", shown_path.display(), side_path.display()));
                    return Some(FAILED);
                }
            },
        };
        // A version 2 header which cannot be read was refused before as a later version; one which became so is an internal error.
        let header = match run_records::read_header(&file) {
            Ok(Some(header)) => header,
            _ => {
                self.open_refusal = Some(format!("internal error: OPEN {show} of the file {name}: the header of the changes in {} cannot be read", side_path.display()));
                return Some(FAILED);
            }
        };
        let (desc, a, b) = header;
        let mut ledger = self.new_ledger(Side::Own { file, path: side_path.clone() }, &description, base, &data_order, is_writable);
        if desc != ledger.description {
            self.open_refusal = refused(crate::one_path::header_differs_text(&name, &shown_path, mode, &side_path));
            return Some(FAILED);
        }
        let has_b = b != (0, 0) && ledger.base == b;
        if !has_b && ledger.base != a {
            self.open_refusal = refused(crate::one_path::differing_state_text(&name, &shown_path, mode, &side_path));
            return Some(FAILED);
        }
        let read = { run_records::read_entries(ledger.file(), entries_at, ledger.description.largest) };
        let (entries, end, cut) = match read {
            Ok(all) => all,
            Err(e) => {
                self.open_refusal = refused(format!("not supported: OPEN {show} of the file {name} ({}): the changes in {} cannot be read: {e}", shown_path.display(), side_path.display()));
                return Some(FAILED);
            }
        };
        if cut && is_writable {
            let _ = run_records::cut(ledger.file(), end);
        }
        if has_b {
            ledger.has_header = true;
            if is_writable {
                ledger.base = b;
                if let Err(e) = run_records::begin_again(ledger.file(), &ledger.description, b) {
                    self.open_refusal = refused(format!("not supported: OPEN {show} of the file {name} ({}): the changes in {} cannot be written: {e}", shown_path.display(), side_path.display()));
                    return Some(FAILED);
                }
                ledger.at = entries_at;
            } else {
                ledger.at = end;
            }
        } else {
            for entry in &entries {
                self.apply_entry(open, entry, &mut ledger);
            }
            ledger.has_header = true;
            ledger.had_entries = !entries.is_empty();
            ledger.at = end;
        }
        store.ledger.replace(Some(ledger));
        None
    }

    /// Before CLOSE: what this has, with the gate alone if it is shared.
    fn close_with_ledger(&mut self, open: &mut Open) -> Status {
        let Some(store) = open.store.clone() else { return self.save(open) };
        let Some(mut ledger) = store.ledger.borrow_mut().take() else { return self.save(open) };
        let mut result = OK;
        let side_of = |open: &Open| crate::run_lock::beside(&open.path, crate::one_path::RECORDS);
        if let Some(runs) = ledger.runs() {
            // Shared: with the gate alone the last run which can write puts the changes into the data file and removes the side file.
            match runs.turn(true) {
                // Its last user has put the changes into the data file and removed it. One with the name now is that of others.
                Ok(turn) if runs.is_removed() => drop(turn),
                Ok(turn) if is_of_others(&runs, &ledger, &open.path) => {
                    // So it was too if that one was killed before the mark: then it has told the state with the changes. Else something else removed it with
                    // the changes, and the others go on without them: the data file is theirs. The last user of the removed file does not write it either, and has to read
                    // first what the runs before it have changed there.
                    if runs.is_user() {
                        let _ = self.sync_with(open, &mut ledger, true);
                    }
                    let is_last = Rc::strong_count(&store) == 2 && !(runs.is_user() && runs.others(Area::Open).unwrap_or(true));
                    if is_last && store.was_writable.get() && ledger.had_entries && run_records::saved_state(runs.file()).is_none() && !run_records::is_cut(runs.file(), ledger.at).unwrap_or(false) {
                        self.not_saved(open, &gone_text(&side_of(open)));
                        result = FAILED;
                    }
                    drop(turn);
                }
                Ok(turn) => {
                    if let Err(e) = self.sync_with(open, &mut ledger, true) {
                        self.not_saved(open, &e.to_string());
                        result = self.rules.status(Err(e));
                    } else {
                        let is_last = Rc::strong_count(&store) == 2 && !runs.others(Area::Open).unwrap_or(true);
                        if is_last && store.was_writable.get() && (open.changed || ledger.had_entries) {
                            match self.save_with_state_b(open, &mut ledger) {
                                Ok(()) => {
                                    let _ = std::fs::remove_file(side_of(open));
                                    let _ = runs.mark_removed();
                                    ledger.had_entries = false;
                                    ledger.told = BTreeMap::new();
                                }
                                Err((failed, why)) => {
                                    self.not_saved(open, &why);
                                    result = failed;
                                }
                            }
                        } else if is_last && store.was_writable.get() && ledger.has_header && !ledger.had_entries {
                            // A header of version 2 without entries, as one which a run which stopped left: the data file is as it is.
                            let _ = std::fs::remove_file(side_of(open));
                            let _ = runs.mark_removed();
                            ledger.has_header = false;
                            ledger.told = BTreeMap::new();
                        }
                    }
                    drop(turn);
                }
                Err(e) => {
                    self.not_saved(open, &e.to_string());
                    result = self.rules.status(Err(e));
                }
            }
        } else {
            // Alone, with the changes of a killed run in the side file.
            let is_last = Rc::strong_count(&store) == 2;
            if is_last && store.was_writable.get() && (open.changed || ledger.had_entries || ledger.has_header) {
                if open.changed || ledger.had_entries {
                    match self.save_with_state_b(open, &mut ledger) {
                        Ok(()) => {
                            if let Side::Own { path, .. } = &ledger.side {
                                let _ = std::fs::remove_file(path);
                            }
                            ledger.had_entries = false;
                            ledger.has_header = false;
                        }
                        Err((failed, why)) => {
                            self.not_saved(open, &why);
                            result = failed;
                        }
                    }
                } else {
                    if let Side::Own { path, .. } = &ledger.side {
                        let _ = std::fs::remove_file(path);
                    }
                    ledger.has_header = false;
                }
            }
        }
        store.ledger.borrow_mut().replace(ledger);
        result
    }

    /// Writes the data file with its content, and notes its state in the header of the side file before it takes the place of the old one: a run
    /// which stops between the two is recognized.
    fn save_with_state_b(&mut self, open: &Open, ledger: &mut Ledger) -> Result<(), (Status, String)> {
        let Some(content) = self.content(open) else {
            return Err((FAILED, "a record is too long for the length which is before it in the file".into()));
        };
        if ledger.has_header {
            let header = (ledger.description.clone(), ledger.base, data_state(&content));
            if let Err(e) = run_records::write_header(ledger.file(), &header) {
                let why = e.to_string();
                return Err((self.rules.status(Err(e)), why));
            }
            if self.puts_through {
                let _ = run_records::sync_data(ledger.file());
            }
        }
        self.write_content(open, &content)
    }

    /// Applies the entries which are in the side file and which this run has not seen yet.
    fn sync_entries(&mut self, is_alone: bool) -> io::Result<()> {
        let Some(mut open) = self.open.take() else { return Ok(()) };
        let Some(store) = open.store.clone() else {
            self.open = Some(open);
            return Ok(());
        };
        let Some(mut ledger) = store.ledger.borrow_mut().take() else {
            self.open = Some(open);
            return Ok(());
        };
        // The records are in the store between two statements: without them here the changes would be lost with the next `fetch`.
        open.fetch();
        let result = self.sync_with(&mut open, &mut ledger, is_alone);
        open.lend();
        store.ledger.borrow_mut().replace(ledger);
        self.open = Some(open);
        result
    }

    fn sync_with(&self, open: &mut Open, ledger: &mut Ledger, is_alone: bool) -> io::Result<()> {
        if !ledger.is_shared() {
            return Ok(());
        }
        if !ledger.has_header {
            let start = { let file = ledger.file(); run_records::read_start(file) }?;
            if start.as_slice() != run_records::HEADER.as_slice() {
                return Ok(());
            }
            let header = { let file = ledger.file(); run_records::read_header(file) }?;
            let Some((desc, a, b)) = header else { return Ok(()) };
            if desc != ledger.description {
                // Descriptions which only read a relative file can have several record lengths. The run which wrote these has looked whether the data file is as it
                // describes it.
                let store = open.store.as_ref().filter(|s| s.is_relative);
                let length = store.and_then(|s| s.lengths.borrow().iter().map(|(_, n)| *n).find(|&n| KeyedLayout { largest: n, ..self.keyed_layout() }.description() == desc));
                let (Some(store), Some(length)) = (store, length) else {
                    return Err(io::Error::other("the changes beside the file describe the records in another way"));
                };
                store.largest.set(length);
                ledger.description = desc;
            }
            if b != (0, 0) && ledger.base == b {
                let (_, end, cut) = {
                    let file = ledger.file();
                    let all = run_records::read_entries(file, ledger.entries_at, ledger.description.largest)?;
                    if all.2 && is_alone && ledger.is_writable {
                        let _ = run_records::cut(file, all.1);
                    }
                    all
                };
                let _ = cut;
                // No run comes here: only the last CLOSE writes the state after the changes, while no other run has the file open, and who opens it later
                // has looked at the header at OPEN.
                if is_alone && ledger.is_writable {
                    run_records::begin_again(ledger.file(), &ledger.description, b)?;
                }
                ledger.base = b;
                ledger.has_header = true;
                ledger.had_entries = false;
                ledger.at = if is_alone && ledger.is_writable { ledger.entries_at } else { end };
                return Ok(());
            }
            if ledger.base != a {
                return Err(io::Error::other("the data file does not have the state the changes began with"));
            }
            ledger.has_header = true;
        } else if ledger.runs().is_some_and(|runs| !runs.is_user()) && run_records::is_cut(ledger.file(), ledger.at)? {
            // This run is no user any more, and has read them. The last user was killed after it had put them into the data file, and another run has begun
            // again with that. Nobody can write as long as this run has only files which share with readers.
            ledger.had_entries = false;
            return Ok(());
        }
        let (entries, end, cut) = {
            let file = ledger.file();
            run_records::read_entries(file, ledger.at, ledger.description.largest)?
        };
        for entry in &entries {
            self.apply_entry(open, entry, ledger);
        }
        if !entries.is_empty() {
            ledger.had_entries = true;
        }
        ledger.at = end;
        if cut && is_alone && ledger.is_writable {
            let _ = run_records::cut(ledger.file(), end);
        }
        Ok(())
    }

    /// Applies an entry of another run or of a killed run to the records of the open file.
    fn apply_entry(&self, open: &mut Open, entry: &Entry, ledger: &mut Ledger) {
        let record = Record { bytes: entry.record.clone(), length: entry.length as usize };
        if self.keys.is_empty() {
            let key = number_key(entry.number);
            match entry.kind {
                run_records::WRITE => {
                    open.records.insert(key.clone(), record);
                    open.slots = open.slots.max(entry.number);
                    ledger.numbers.insert(key, entry.number);
                }
                run_records::REWRITE => {
                    open.records.insert(key.clone(), record);
                    ledger.numbers.insert(key, entry.number);
                }
                run_records::DELETE => {
                    open.records.remove(&key);
                }
                _ => {}
            }
            return;
        }
        match entry.kind {
            run_records::WRITE => {
                if record.bytes.len() < self.keys[0].end() {
                    return;
                }
                let key = self.keys[0].value(&record.bytes);
                if ledger.ordinals.len() <= entry.number as usize {
                    ledger.ordinals.resize(entry.number as usize + 1, None);
                }
                ledger.ordinals[entry.number as usize] = Some(key.clone());
                ledger.numbers.insert(key.clone(), entry.number);
                ledger.next = ledger.next.max(entry.number + 1);
                self.add_others(open, &key, &record.bytes);
                open.records.insert(key, record);
            }
            run_records::REWRITE => {
                let Some(Some(key)) = ledger.ordinals.get(entry.number as usize).cloned() else { return };
                if let Some(old) = open.records.insert(key.clone(), record.clone()) {
                    self.remove_others(open, &key, &old.bytes, Some(&record.bytes));
                    self.add_others(open, &key, &record.bytes);
                } else {
                    self.add_others(open, &key, &record.bytes);
                }
            }
            run_records::DELETE => {
                let Some(Some(key)) = ledger.ordinals.get(entry.number as usize).cloned() else { return };
                if let Some(old) = open.records.remove(&key) {
                    self.remove_others(open, &key, &old.bytes, None);
                }
                if let Some(slot) = ledger.ordinals.get_mut(entry.number as usize) {
                    *slot = None;
                }
            }
            _ => {}
        }
    }

    /// Adds a change to the side file, if the open file has one, and remembers where the record is.
    fn record_change(&self, open: &Open, kind: u8, key: &[u8], number: u64, record: Option<&Record>) -> io::Result<()> {
        let Some(store) = &open.store else { return Ok(()) };
        let mut led = store.ledger.borrow_mut();
        let Some(ledger) = led.as_mut() else { return Ok(()) };
        if !ledger.is_writable {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, "the changes beside the file cannot be written"));
        }
        let place = match kind {
            run_records::WRITE => {
                if self.keys.is_empty() {
                    number
                } else {
                    ledger.next
                }
            }
            _ => match ledger.numbers.get(key) {
                Some(place) => *place,
                None => return Err(io::Error::other("the record has no place in the changes beside the file")),
            },
        };
        let entry = Entry {
            kind,
            number: place,
            length: record.map_or(0, |r| r.length as u64),
            record: record.map(|r| r.bytes.clone()).unwrap_or_default(),
        };
        if !ledger.has_header {
            // The header is of the one who writes it: the file on the disk will be written by its record length.
            ledger.description = self.keyed_layout().description();
            let header = (ledger.description.clone(), ledger.base, (0, 0));
            run_records::write_header(ledger.file(), &header)?;
            run_records::write_version_2(ledger.file())?;
            ledger.has_header = true;
            ledger.at = ledger.entries_at;
        }
        let end = run_records::append_entry(ledger.file(), ledger.at, &entry)?;
        ledger.at = end;
        ledger.had_entries = true;
        if self.puts_through {
            run_records::sync_data(ledger.file())?;
        }
        match kind {
            run_records::WRITE if !self.keys.is_empty() => {
                if ledger.ordinals.len() <= place as usize {
                    ledger.ordinals.resize(place as usize + 1, None);
                }
                ledger.ordinals[place as usize] = Some(key.to_vec());
                ledger.numbers.insert(key.to_vec(), place);
                ledger.next = ledger.next.max(place + 1);
            }
            run_records::WRITE | run_records::REWRITE => {
                ledger.numbers.insert(key.to_vec(), place);
            }
            _ => {}
        }
        Ok(())
    }

    /// The place under which the runs count the record of `key` for its lock.
    fn lock_number(&self, ledger: &Ledger, key: &[u8]) -> Option<u64> {
        if self.keys.is_empty() {
            Some(number_of(key))
        } else {
            ledger.numbers.get(key).copied()
        }
    }

    /// Tells the other runs which locks this run has now on the records of the file, with the gate held.
    fn publish_locks(&self) -> io::Result<()> {
        let Some(open) = self.open.as_ref() else { return Ok(()) };
        let Some(store) = open.store.as_ref() else { return Ok(()) };
        let mut led = store.ledger.borrow_mut();
        let Some(ledger) = led.as_mut() else { return Ok(()) };
        let Some(runs) = ledger.runs() else { return Ok(()) };
        let mut want: BTreeMap<u64, BTreeSet<u8>> = BTreeMap::new();
        {
            let table = store.locks.borrow();
            for key in table.keys() {
                let Some(number) = self.lock_number(ledger, key) else { continue };
                let sets = table.sets(key);
                if !sets.is_empty() {
                    want.insert(number, sets);
                }
            }
        }
        let old = ledger.told.clone();
        for (number, sets) in &want {
            if old.get(number) != Some(sets) {
                runs.publish(*number, sets)?;
            }
        }
        for (number, sets) in &old {
            if !want.contains_key(number) && !sets.is_empty() {
                runs.publish(*number, &BTreeSet::new())?;
            }
        }
        ledger.told = want;
        Ok(())
    }

    /// The same when a description of the file is gone: the locks which the others of this run still have stay.
    fn publish_remaining(store: &Rc<Store>) {
        let mut led = store.ledger.borrow_mut();
        let Some(ledger) = led.as_mut() else { return };
        let Some(runs) = ledger.runs() else { return };
        let mut want: BTreeMap<u64, BTreeSet<u8>> = BTreeMap::new();
        {
            let table = store.locks.borrow();
            for key in table.keys() {
                let number = if store.is_relative { Some(number_of(key)) } else { ledger.numbers.get(key).copied() };
                let Some(number) = number else { continue };
                let sets = table.sets(key);
                if !sets.is_empty() {
                    want.insert(number, sets);
                }
            }
        }
        if want == ledger.told {
            return;
        }
        let Ok(turn) = runs.turn(true) else { return };
        let old = ledger.told.clone();
        let mut is_done = true;
        for (number, sets) in &want {
            if old.get(number) != Some(sets) && runs.publish(*number, sets).is_err() {
                is_done = false;
                break;
            }
        }
        if is_done {
            for (number, sets) in &old {
                if !want.contains_key(number) && !sets.is_empty() && runs.publish(*number, &BTreeSet::new()).is_err() {
                    is_done = false;
                    break;
                }
            }
        }
        if is_done {
            ledger.told = want;
        }
        drop(turn);
    }

    /// Takes the gate of the other runs which share the file, applies what they changed since, runs `work`, and tells them the locks; `None`:
    /// the gate is not to be had, or what is there cannot be read.
    fn gated<T>(&mut self, work: impl FnOnce(&mut Self) -> T) -> Option<T> {
        let Some((runs, alone)) = self.shared_ledger() else { return Some(work(self)) };
        let Ok(turn) = runs.turn(alone) else {
            // The statement is not done: what it said of its key is not for the next one.
            self.is_unnamed = false;
            return None;
        };
        if let Err(e) = self.sync_entries(alone) {
            self.is_unnamed = false;
            if let Some(open) = self.open.as_mut() {
                open.stopped = Some(Stopped::Side(format!("the changes beside the data file cannot be read: {e}")));
            }
            return None;
        }
        let out = work(self);
        let published = self.publish_locks();
        drop(turn);
        if published.is_err() {
            return None;
        }
        Some(out)
    }

    pub fn open(&mut self, path: &Path, mode: OpenMode) -> Status {
        if self.open.is_some() {
            return *b"41";
        }
        if path.as_os_str().is_empty() {
            return files::without_name(&self.rules);
        }
        self.keys_differ = false;
        if let Some(left) = crate::in_place::left(&crate::run_lock::resolved(path)) {
            let name = self.called.as_ref().map_or("the file", |(name, _)| name);
            return self.not_fitted(Look::Refused(crate::in_place::left_text(crate::one_path::shown(mode), name, path, &left)));
        }
        match self.look(path, mode, true) {
            Look::Fits => self.has_fitted = true,
            other => return self.not_fitted(other),
        }
        // [MF] "OPEN attempted on a file which does not support the open mode" (HRLHLPDF613U907): CLOSE could not write it.
        if self.rules.has_micro_focus_statuses && matches!(mode, OpenMode::Both | OpenMode::Extend) && files::is_write_protected(path) {
            return *b"37";
        }
        let is_optional = self.makes(mode);
        let was_missing = is_optional && mode != OpenMode::Output && matches!(path.try_exists(), Ok(false));
        let is_missing = was_missing && mode == OpenMode::Input;
        let gnucobol_relative = self.rules.has_gnucobol_statuses && self.keys.is_empty();
        let is_directory = gnucobol_relative && mode == OpenMode::Input && path.is_dir();
        let mut is_uncreated = false;
        let is_kept = self.is_unlocked && mode == OpenMode::Output;
        let real = crate::run_lock::resolved(path);
        let is_stored = (self.keys.is_empty() || self.has_one_store) && !is_missing && !is_directory;
        // Before the file is read, so that a change after that is seen.
        let looks = is_stored && !self.keys.is_empty();
        let before = if looks { stamp(&real) } else { None };
        let store = match is_stored && !path.is_dir() {
            true => match self.store_at(&real, mode, before) {
                Found::None => None,
                Found::Store(store) => Some(store),
                Found::Differs => {
                    self.keys_differ = !self.keys.is_empty();
                    return DOES_NOT_FIT;
                }
            },
            false => None,
        };
        let joins = store.as_ref().map_or(Joins::AsItIs, |s| self.joins_changes(s));
        // [MF] One which can change a relative file writes it by its own record length. The records were read by another one, for a file which is closed since: the
        // data file has to fit this one too, as if it were alone.
        let is_by_another = self.has_one_store && self.keys.is_empty() && matches!(mode, OpenMode::Both | OpenMode::Extend) && store.as_ref().is_some_and(|s| s.largest.get() != self.largest);
        // Made if it is not there, and never emptied.
        let made = || std::fs::OpenOptions::new().write(true).create(true).truncate(false).open(path).map(drop);
        let content = match mode {
            _ if is_missing || is_directory => Ok(Vec::new()),
            _ if path.is_dir() => return self.directory_status(mode),
            // Another run can have made it meanwhile.
            _ if was_missing => made().and_then(|_| std::fs::read(path)).and_then(|there| match self.own_record().filter(|_| there.is_empty()) {
                Some(own) => std::fs::write(path, own.beginning(None)).map(|_| own.beginning(None)),
                None => Ok(there),
            }),
            _ if is_kept => made().map(|_| Vec::new()),
            OpenMode::Output => {
                let start = self.recorded.as_ref().map_or_else(Vec::new, |own| own.beginning(None));
                std::fs::write(path, &start).map(|_| start)
            }
            // Its records are in the store, whose slots may be of another size than here.
            _ if store.is_some() && joins == Joins::AsItIs && !is_by_another => std::fs::File::open(path).map(|_| Vec::new()),
            _ => crate::in_place::read(path),
        };
        let content = match content {
            Ok(c) => c,
            Err(e) if gnucobol_relative && was_missing && mode == OpenMode::Both && e.kind() == ErrorKind::NotFound => {
                is_uncreated = true;
                Vec::new()
            }
            Err(e) => return self.rules.not_opened(&e, mode, was_missing),
        };
        if !self.described.is_empty() && !content.is_empty() {
            // It was made here, or by another run since it was looked at.
            match self.look_in(&content, path, mode, false) {
                Look::Fits => {}
                other => return self.not_fitted(other),
            }
        }
        if self.is_together() && self.recorded.is_none() {
            let order = match &store {
                Some(store) => Some(store.keys.clone()),
                None if mode == OpenMode::Output || before.is_none() => None,
                None => MADE.with_borrow(|made| made_at(made, &real).and_then(|name| made.get(&name)).filter(|(_, stamp)| *stamp == before).map(|(keys, _)| keys.clone())),
            };
            if let Some(order) = order {
                self.take_order(&order);
            }
        }
        if self.warns_without_keys && self.recorded.is_none() && !content.is_empty() {
            let name = self.called.as_ref().map_or("the file", |(name, _)| name);
            let text = file_keys::without_keys_text(name, path);
            if is_told_first(&text) {
                eprintln!("{text}");
            }
        }
        if mode == OpenMode::Output {
            // It empties the file: changes which were kept beside the old one have nothing to be applied to.
            let side = crate::run_lock::beside(&real, crate::one_path::RECORDS);
            if !run_records::is_foreign(&side) {
                let _ = std::fs::remove_file(side);
            }
        }
        let state_of_data = data_state(&content);
        if is_by_another && self.records_in(&content, false, self.largest).is_none() {
            return DOES_NOT_FIT;
        }
        let is_joined_relative = store.is_some() && self.keys.is_empty();
        let content = if is_joined_relative { Vec::new() } else { content };
        let mut open = Open {
            id: LAST_ID.replace(LAST_ID.get() + 1),
            path: real,
            mode,
            changed: is_kept,
            records: BTreeMap::new(),
            others: vec![BTreeMap::new(); self.keys.len().saturating_sub(1)],
            written: 0,
            slots: if self.keys.is_empty() { content.len().div_ceil(8 + self.largest) as u64 } else { 0 },
            index: 0,
            positions: vec![None; self.keys.len().max(1)],
            state: State::Opened { ended: false },
            last_read: None,
            stopped: None,
            last_written: None,
            is_missing: is_missing || is_uncreated,
            is_uncreated,
            is_directory,
            is_new: true,
            store: None,
            holds: true,
            held: None,
        };
        let (orders, content) = match file_keys::start(&content) {
            file_keys::Start::With { has_orders, rest, .. } if !self.keys.is_empty() => (has_orders, rest),
            _ => match content.strip_prefix(ORDERS).filter(|_| !self.keys.is_empty()) {
                Some(rest) => (true, rest),
                None => (false, &content[..]),
            },
        };
        // [MF] With NOKEYCHECK a program can name only some of the alternate keys of the file (mgfile of Server Express
        // 4.0 SP2), whose orders are then not read here: see `without_key_check`.
        let Some((places, records)) = self.records_in(content, orders, self.largest).or_else(|| self.records_in_as_open(content, orders, mode, path)) else {
            self.keys_differ = orders && self.recorded.is_none();
            if self.recorded.is_none() && self.has_one_length(content, orders) {
                eprintln!("{}", one_length_text(&path.display().to_string(), self.largest));
            }
            return self.unfit(path, mode);
        };
        let mut data_order: Vec<Vec<u8>> = Vec::with_capacity(records.len());
        for (i, (key, record)) in records.into_iter().enumerate() {
            if self.conflict(&open, &key, &record.bytes) {
                self.keys_differ = self.recorded.is_none();
                return self.unfit(path, mode);
            }
            if orders {
                for ((k, others), place) in self.keys.iter().skip(1).zip(&mut open.others).zip(&places) {
                    // A suppressed one has no place.
                    match k.value_of(&record.bytes) {
                        Some(value) if place[i] > 0 => _ = others.insert([&value[..], &place[i].to_be_bytes()].concat(), key.clone()),
                        None if place[i] == 0 => {}
                        _ => {
                            self.keys_differ = self.recorded.is_none();
                            return self.unfit(path, mode);
                        }
                    }
                }
                open.written += 1;
            } else {
                self.add_others(&mut open, &key, &record.bytes);
            }
            data_order.push(key.clone());
            if open.records.insert(key, record).is_some() {
                self.keys_differ = self.recorded.is_none();
                return self.unfit(path, mode);
            }
        }
        // Two with the same place took the place of each other.
        let indexed = |k: &Key| open.records.values().filter(|r| k.value_of(&r.bytes).is_some()).count();
        if self.keys.iter().skip(1).zip(&open.others).any(|(k, o)| o.len() != indexed(k)) {
            self.keys_differ = self.recorded.is_none();
            return self.unfit(path, mode);
        }
        // Whose changes beside the data file are to be read from the beginning.
        let mut new_store: Option<Rc<Store>> = None;
        match store {
            Some(store) => {
                open.join(store.clone(), self.largest);
                if looks && mode == OpenMode::Output {
                    // It is another file now, which the next one has to find.
                    store.stamp.set(stamp(&open.path));
                    self.made(&open.path, store.stamp.get());
                }
                // An indexed file has them in the order of the data file, which was read for that.
                if is_joined_relative {
                    data_order = open.records.keys().cloned().collect();
                }
                match joins {
                    Joins::AsItIs => {}
                    Joins::Begins => new_store = Some(store),
                    Joins::Moves => {
                        if let Some(status) = self.move_ledger(&mut open, &store, mode, state_of_data, data_order) {
                            return status;
                        }
                        data_order = Vec::new();
                    }
                }
            }
            None if is_stored && !is_uncreated => {
                let is_made = was_missing || mode == OpenMode::Output;
                let now = if looks && is_made { stamp(&open.path) } else { before };
                if is_made {
                    self.made(&open.path, now);
                }
                let store = self.new_store(&open.path, now);
                open.enter(store.clone(), self.largest);
                new_store = Some(store);
            }
            None => {}
        }
        if let Some(store) = new_store {
            if let Some(status) = self.setup_ledger(&mut open, &store, state_of_data, data_order, mode) {
                return status;
            }
        }
        if mode == OpenMode::Extend && !self.rules.has_gnucobol_statuses {
            open.last_written = open.records.keys().next_back().cloned();
        }
        if self.knows_position() {
            open.positions[0] = open.records.keys().next().cloned();
        }
        open.lend();
        OPEN_FILES.with_borrow_mut(|all| all.push((open.id, open.path.clone(), self.largest, self.rules.has_micro_focus_statuses)));
        self.open = Some(open);
        if was_missing { WAS_MISSING } else { OK }
    }

    /// Notes in [`MADE`] that this OPEN made or emptied the file.
    fn made(&self, path: &Path, now: Option<Stamp>) {
        if self.is_together() {
            MADE.with_borrow_mut(|made| {
                let name = made_at(made, path).unwrap_or_else(|| path.into());
                made.insert(name, (self.keys.clone(), now))
            });
        }
    }

    /// The end of an OPEN of a file which `look` found not to fit.
    fn not_fitted(&mut self, look: Look) -> Status {
        self.has_fitted = false;
        match look {
            Look::Fits => OK,
            Look::Status(status) => status,
            Look::Unchecked => {
                self.keys_differ = true;
                DOES_NOT_FIT
            }
            Look::Refused(why) => {
                self.open_refusal = Some(why);
                FAILED
            }
        }
    }

    /// Whether the content is that of an indexed file with records of one length, where this one has records of several: older
    /// versions of the Java runtime wrote it so.
    fn has_one_length(&self, content: &[u8], orders: bool) -> bool {
        let mut rest = content;
        if orders {
            let Some((count, _)) = rest.split_first_chunk::<8>() else { return false };
            let before = u64::from_be_bytes(*count).checked_mul(8 * (self.keys.len() as u64 - 1)).and_then(|n| usize::try_from(n).ok()?.checked_add(8));
            let Some(records) = before.and_then(|n| rest.get(n..)) else { return false };
            rest = records;
        }
        let has_header = rest.split_first_chunk::<FILE_HEADER>().is_some_and(|(h, _)| Headed::from_file_header(h).is_some());
        self.organization == Organization::Headed && !self.keys.is_empty() && !rest.is_empty() && !has_header && rest.len() % self.largest == 0
    }

    /// The records of a fixed indexed file, read with the record length of another SELECT of this run which has the file open, where this description is longer
    /// and only reads (or is GnuCOBOL): each reads by its own description (X3.23-1985, IX-33). `None` where that does not fit or no such SELECT is open.
    #[allow(clippy::type_complexity)]
    fn records_in_as_open(&self, content: &[u8], orders: bool, mode: OpenMode, path: &Path) -> Option<(Vec<Vec<u64>>, Vec<(Vec<u8>, Record)>)> {
        if self.rules.has_micro_focus_statuses || self.keys.is_empty() || self.organization != Organization::Fixed || mode == OpenMode::Output {
            return None;
        }
        let all: Vec<(PathBuf, usize, bool)> = OPEN_FILES.with_borrow(|all| all.iter().map(|e| (e.1.clone(), e.2, e.3)).collect());
        for (other_path, other_largest, other_mf) in all {
            if other_mf || other_largest == self.largest || other_largest == 0 || content.len() % other_largest != 0 {
                continue;
            }
            if other_path != path && crate::one_path::is_same(&other_path, path) != Some(true) {
                continue;
            }
            if let Some(records) = self.records_in(content, orders, other_largest) {
                return Some(records);
            }
        }
        None
    }

    /// The records with their keys, and for each alternate key their places if
    /// the content has `orders`. `None` if this is not such a file.
    #[allow(clippy::type_complexity)]
    fn records_in(&self, content: &[u8], orders: bool, fixed: usize) -> Option<(Vec<Vec<u64>>, Vec<(Vec<u8>, Record)>)> {
        let mut out = Vec::new();
        if self.keys.is_empty() {
            let slots = content.chunks(8 + self.largest);
            for (i, slot) in slots.enumerate() {
                let (length, record) = slot.split_first_chunk::<8>()?;
                let length = u64::from_le_bytes(*length) as usize;
                if length > 0 {
                    let mut bytes = record.get(..length)?.to_vec();
                    if self.keeps_area() {
                        bytes = record.to_vec();
                        bytes.resize(self.largest, charset::local(b' '));
                    }
                    out.push((number_key(i as u64 + 1), Record { bytes, length }));
                }
            }
            return Some((Vec::new(), out));
        }
        // A file of Berkeley DB, which GnuCOBOL uses.
        if content.get(12..16) == Some(&[0x62, 0x31, 5, 0]) {
            return None;
        }
        let key_of = |r: &[u8]| (r.len() >= self.keys[0].end()).then(|| self.keys[0].value(r));
        let mut rest = content;
        let mut places = Vec::new();
        if orders {
            let (count, after) = rest.split_first_chunk::<8>()?;
            let size = usize::try_from(u64::from_be_bytes(*count)).ok()?.checked_mul(8)?;
            rest = after;
            for _ in 1..self.keys.len() {
                let (all, after) = rest.split_at_checked(size)?;
                places.push(all.chunks_exact(8).map(number_of).collect::<Vec<_>>());
                // Those which are written later come after these.
                // 0 is for a suppressed one, which is looked at with the record.
                if places.last()?.iter().any(|&p| p > u64::from_be_bytes(*count)) {
                    return None;
                }
                rest = after;
            }
        }
        let mut headed = Headed::of(self.largest);
        if self.organization == Organization::Headed && !rest.is_empty() {
            let (header, after) = rest.split_first_chunk::<FILE_HEADER>()?;
            headed = Headed::from_file_header(header)?.0;
            rest = after;
        }
        while !rest.is_empty() {
            let (length, header) = match self.organization {
                Organization::Fixed => (fixed, 0),
                Organization::Headed => (headed.length(rest.get(..headed.header_size())?)?, headed.header_size()),
                _ => {
                    let (h, _) = rest.split_first_chunk::<4>()?;
                    let more = if self.organization == Organization::Varying { 4 } else { 0 };
                    ((u16::from_be_bytes([h[0], h[1]]) as usize).checked_sub(more).filter(|_| h[2..] == [0, 0])?, 4)
                }
            };
            let record = rest.get(header..header + length).filter(|r| r.len() <= self.largest)?;
            if self.keys.iter().any(|k| k.end() > length) {
                return None;
            }
            out.push((key_of(record)?, Record { bytes: record.to_vec(), length }));
            let after = if self.organization == Organization::Headed { headed.padding(length) } else { 0 };
            rest = rest.get(header + length + after..)?;
        }
        if places.iter().any(|p| p.len() != out.len()) {
            return None;
        }
        Some((places, out))
    }

    /// The keys of the records in an order which is right for all alternate
    /// keys. `None` if there is none.
    fn common_order<'a>(&self, open: &'a Open) -> Option<Vec<&'a Vec<u8>>> {
        let mut next: BTreeMap<&Vec<u8>, Vec<&Vec<u8>>> = BTreeMap::new();
        let mut before: BTreeMap<&Vec<u8>, usize> = open.records.keys().map(|k| (k, 0)).collect();
        for others in &open.others {
            let same_value = |a: &[u8], b: &[u8]| a[..a.len() - 8] == b[..b.len() - 8];
            for ((a, first), (b, second)) in others.iter().zip(others.iter().skip(1)) {
                if same_value(a, b) {
                    next.entry(first).or_default().push(second);
                    *before.get_mut(second)? += 1;
                }
            }
        }
        let mut free: BTreeSet<&Vec<u8>> = before.iter().filter(|(_, n)| **n == 0).map(|(k, _)| *k).collect();
        let mut out = Vec::new();
        while let Some(key) = free.pop_first() {
            out.push(key);
            for &k in next.get(key).into_iter().flatten() {
                let n = before.get_mut(k)?;
                *n -= 1;
                if *n == 0 {
                    free.insert(k);
                }
            }
        }
        (out.len() == open.records.len()).then_some(out)
    }

    fn content(&self, open: &Open) -> Option<Vec<u8>> {
        let mut out = Vec::new();
        let mut orders = None;
        let order = self.common_order(open).unwrap_or_else(|| {
            let mut all = (open.records.len() as u64).to_be_bytes().to_vec();
            for others in &open.others {
                let places: BTreeMap<_, _> = others.values().zip(1u64..).collect();
                open.records.keys().for_each(|k| all.extend(places.get(k).copied().unwrap_or(0).to_be_bytes()));
            }
            orders = Some(all);
            open.records.keys().collect()
        });
        match &self.recorded {
            Some(file) => out.extend(file.beginning(orders.as_deref())),
            None => orders.iter().for_each(|all| {
                out.extend(ORDERS);
                out.extend(all);
            }),
        }
        let headed = Headed::of(self.largest);
        if self.organization == Organization::Headed && !self.keys.is_empty() {
            let shortest = open.records.values().map(|r| r.length).min().unwrap_or(self.largest);
            out.extend(headed.file_header(self.largest, shortest));
        }
        for (key, record) in order.into_iter().map(|k| (k, &open.records[k])) {
            let (length, record) = (record.length, &record.bytes);
            if self.keys.is_empty() {
                // The last CLOSE can be that of a description which only reads, with another record length.
                let slot = 8 + open.store.as_ref().filter(|_| self.has_one_store).map_or(self.largest, |s| s.largest.get());
                out.resize((number_of(key) as usize - 1) * slot, 0);
                out.extend((length as u64).to_le_bytes());
                out.extend(record);
                out.resize(number_of(key) as usize * slot, 0);
                continue;
            }
            if self.organization == Organization::Headed {
                out.extend(headed.record_header(record.len()));
                out.extend(record);
                out.resize(out.len() + headed.padding(record.len()), b' ');
                continue;
            }
            if self.organization != Organization::Fixed {
                let more = if self.organization == Organization::Varying { 4 } else { 0 };
                out.extend(u16::try_from(record.len() + more).ok()?.to_be_bytes());
                out.extend([0, 0]);
            }
            out.extend(record);
        }
        if self.keeps_room() {
            out.resize(open.slots as usize * (8 + self.largest), 0);
        }
        Some(out)
    }

    /// Works with the records, which another description of the file may have changed.
    fn sharing<T>(&mut self, work: impl FnOnce(&mut Self) -> T) -> T {
        if let Some(open) = self.open.as_mut() {
            open.fetch();
        }
        let out = work(self);
        if let Some(open) = self.open.as_mut() {
            open.lend();
        }
        out
    }

    /// See [`Self::write_here`].
    pub fn write(&mut self, area: &[u8], length: usize, number: Option<u64>) -> (Status, Option<u64>) {
        let out = self.gated(|f| {
            let out = f.sharing(|f| f.through(|f| f.write_here(area, length, number), |out| &mut out.0));
            f.ended(out.0);
            out
        });
        match out {
            Some((status, number)) => (status, number.filter(|_| status[0] == b'0')),
            None => (FAILED, None),
        }
    }

    /// See [`Self::read_on_here`].
    pub fn read_on(&mut self, area: &mut [u8], direction: Direction) -> (Status, usize, Option<u64>) {
        let before = self.waiting_possible().then(|| self.shared_ledger().map(|_| area.to_vec())).flatten();
        let mut pause = 1u64;
        loop {
            self.waiting = false;
            let out = self.gated(|f| {
                let out = f.sharing(|f| f.read_on_here(area, direction));
                if !(f.waiting && out.0 == RECORD_LOCKED) {
                    f.ended(out.0);
                }
                out
            });
            let out = out.unwrap_or((FAILED, 0, None));
            if self.waiting && out.0 == RECORD_LOCKED {
                self.waiting = false;
                std::thread::sleep(Duration::from_millis(pause));
                pause = (pause * 2).min(50);
                if let Some(before) = &before {
                    area.copy_from_slice(before);
                }
                continue;
            }
            return out;
        }
    }

    /// See [`Self::read_key_here`].
    pub fn read_key(&mut self, area: &mut [u8], index: usize, number: Option<u64>) -> (Status, usize, Option<u64>) {
        let before = self.waiting_possible().then(|| self.shared_ledger().map(|_| area.to_vec())).flatten();
        let mut pause = 1u64;
        loop {
            self.waiting = false;
            let out = self.gated(|f| {
                let out = f.sharing(|f| f.read_key_here(area, index, number));
                if !(f.waiting && out.0 == RECORD_LOCKED) {
                    f.ended(out.0);
                }
                out
            });
            let out = out.unwrap_or((FAILED, 0, None));
            if self.waiting && out.0 == RECORD_LOCKED {
                self.waiting = false;
                std::thread::sleep(Duration::from_millis(pause));
                pause = (pause * 2).min(50);
                if let Some(before) = &before {
                    area.copy_from_slice(before);
                }
                continue;
            }
            return out;
        }
    }

    /// See [`Self::start_here`].
    pub fn start(&mut self, area: &[u8], index: usize, length: usize, relation: Start, number: Option<u64>) -> Status {
        self.gated(|f| f.sharing(|f| f.start_here(area, index, length, relation, number))).unwrap_or(FAILED)
    }

    /// See [`Self::rewrite_here`].
    pub fn rewrite(&mut self, area: &[u8], length: usize, number: Option<u64>) -> Status {
        self.gated(|f| {
            let status = f.sharing(|f| f.through(|f| f.rewrite_here(area, length, number), |out| out));
            f.ended(status);
            status
        })
        .unwrap_or(FAILED)
    }

    /// See [`Self::delete_here`].
    pub fn delete(&mut self, area: &[u8], number: Option<u64>) -> Status {
        self.gated(|f| {
            let status = f.sharing(|f| f.through(|f| f.delete_here(area, number), |out| out));
            f.ended(status);
            status
        })
        .unwrap_or(FAILED)
    }

    // -- locks for records ---------------------------------------------------

    /// [MF] The next READs have this phrase for locks.
    pub(crate) fn with_phrase(&mut self, phrase: ReadLock) {
        self.phrase = phrase;
    }

    /// [MF] After an I/O other than START: where it failed, no page tells whether the lock of a file which locks one record is still there.
    pub(crate) fn ended(&mut self, status: Status) {
        if status[0] != b'0' && self.locks.is_some_and(|l| !l.is_multiple) {
            self.on_locks(|table, id| table.doubt_own(id, Doubt::Failed));
        }
    }

    /// [MF] COMMIT and ROLLBACK: it has no record locked any more (HRLHLHPDF808, HRLHLHPDFB06).
    pub fn free_locks(&mut self) {
        if self.gated(|f| f.on_locks(|table, id| table.free_all(id))).is_none() {
            self.on_locks(|table, id| table.free_all(id));
            let _ = self.publish_locks();
        }
    }

    /// [MF] UNLOCK: it frees "all record locks" which the run unit has on the file (HRLHLHPDFC0A). Whether those are meant which another file of
    /// the run unit has on the same path is the point UFI036.
    pub fn unlock(&mut self) {
        fn unlock(f: &mut KeyedFile) {
            f.on_locks(|table, id| {
                table.free_all(id);
                table.doubt_others(id, Doubt::Unlocked);
            });
        }
        if self.gated(unlock).is_none() {
            unlock(self);
            let _ = self.publish_locks();
        }
    }

    fn on_locks(&mut self, work: impl FnOnce(&mut Table, u64)) {
        let Some(open) = self.open.as_ref().filter(|_| self.locks.is_some()) else { return };
        if let Some(store) = &open.store {
            work(&mut store.locks.borrow_mut(), open.id);
        }
    }

    /// Whether another file, of this run or another one, has locked the record of `key`.
    fn locked_by(&self, open: &mut Open, key: &[u8]) -> io::Result<LockSeen> {
        if self.locks.is_none() {
            return Ok(LockSeen::Nobody);
        }
        if let Some(store) = &open.store {
            match crate::running::with_policy(&self.policy, |p| store.locks.borrow_mut().is_locked(key, open.id, p)) {
                Ok(true) => return Ok(LockSeen::File),
                Err(r) => return Ok(LockSeen::Unknown(r, false)),
                Ok(false) => {}
            }
        }
        let (Some(held), Some(store)) = (open.held.as_ref(), &open.store) else { return Ok(LockSeen::Nobody) };
        if held.runs().is_none() {
            return Ok(LockSeen::Nobody);
        }
        let number = {
            let led = store.ledger.borrow();
            match led.as_ref() {
                None => None,
                Some(ledger) => self.lock_number(ledger, key),
            }
        };
        let Some(number) = number else { return Ok(LockSeen::Nobody) };
        Ok(match crate::running::with_policy(&self.policy, |p| held.locked_by_runs(number, p)) {
            Ok(LockedBy::Nobody | LockedBy::File) => LockSeen::Nobody,
            Ok(LockedBy::Run) => LockSeen::Run,
            Ok(LockedBy::Unknown(r, _)) => LockSeen::Unknown(r, true),
            // Cannot be found: as one which may be locked, as Java does.
            Err(_) => LockSeen::File,
        })
    }

    /// Whether another file has locked the record. Where that is not known the statement is refused, and does nothing before.
    fn is_locked(&self, open: &mut Open, key: &[u8]) -> bool {
        match self.locked_by(open, key) {
            Ok(LockSeen::Nobody) => false,
            Ok(LockSeen::File | LockSeen::Run) => true,
            Ok(LockSeen::Unknown(r, is_run)) => {
                open.stopped = Some(Stopped::Lock(r, is_run));
                true
            }
            Err(_) => true,
        }
    }

    /// Before a READ gives this record: whether it has the status 9/068 instead of its own.
    fn meets_lock(&mut self, key: &[u8]) -> io::Result<LockSeen> {
        let Some(locks) = self.locks else { return Ok(LockSeen::Nobody) };
        let mut open = self.open.take().expect("is open");
        let seen = if locks.looks(open.mode, self.phrase) {
            self.locked_by(&mut open, key)
        } else {
            Ok(LockSeen::Nobody)
        };
        self.open = Some(open);
        seen
    }

    /// After a WRITE or REWRITE of the record: a file which locks one has none any more, and WRITELOCK locks it in one which locks several.
    fn wrote(&self, open: &Open, key: &[u8]) {
        let (Some(locks), Some(store)) = (self.locks, &open.store) else { return };
        match locks.is_multiple {
            false => store.locks.borrow_mut().free_all(open.id),
            true if locks.on_write && open.mode == OpenMode::Both => store.locks.borrow_mut().lock(key, open.id, None),
            true => {}
        }
    }

    pub fn close(&mut self) -> Status {
        let Some(mut open) = self.open.take() else { return *b"42" };
        open.fetch();
        self.close_with_ledger(&mut open)
    }

    /// Writes the file if it was changed.
    fn save(&mut self, open: &Open) -> Status {
        if !open.changed {
            return OK;
        }
        match self.put(open) {
            Ok(()) => OK,
            Err((status, why)) => {
                self.not_saved(open, &why);
                status
            }
        }
    }

    /// The same whether it was changed or not. `Err`: the status, and why it cannot.
    fn put(&self, open: &Open) -> Result<(), (Status, String)> {
        let Some(content) = self.content(open) else {
            return Err((FAILED, "a record is too long for the length which is before it in the file".into()));
        };
        self.write_content(open, &content)
    }

    /// Writes `content` in the place of the data file, as CLOSE does.
    fn write_content(&self, open: &Open, content: &[u8]) -> Result<(), (Status, String)> {
        // All of it is written before it takes the place of the old one, which is not that of a symbolic link to it.
        let mut name = open.path.file_name().unwrap_or_default().to_os_string();
        name.push(format!(".{}.new", std::process::id()));
        let new = open.path.with_file_name(name);
        let name = self.called.as_ref().map_or("the file", |(name, _)| name);
        let in_place = || crate::in_place::write(name, &open.path, &new, content);
        // Hard links: a new file would be that of this name only, and the others would keep the old records.
        let written = if crate::one_path::number_of_linked(&open.path).is_some() {
            in_place()
        } else {
            match write_new(&new, content, self.puts_through) {
                // The folder is closed to this run, but the file need not be.
                Err(e) if e.kind() == ErrorKind::PermissionDenied => in_place(),
                written => written.and_then(|_| crate::run_lock::replace(&new, &open.path)).map_err(Into::into),
            }
        };
        match written {
            Ok(()) => {
                if let Some(store) = open.store.as_ref().filter(|s| !s.is_relative) {
                    let now = stamp(&open.path);
                    MADE.with_borrow_mut(|made| {
                        let name = made_at(made, &open.path);
                        if let Some((_, stamp)) = name.and_then(|name| made.get_mut(&name)).filter(|(_, stamp)| *stamp == store.stamp.get()) {
                            *stamp = now;
                        }
                    });
                    store.stamp.set(now);
                }
                Ok(())
            }
            Err(crate::in_place::Broken { why: e, copy }) => {
                let _ = std::fs::remove_file(&new);
                let why = match copy {
                    None => e.to_string(),
                    Some(copy) => format!(
                        "{e}. It has parts of its old and its new content now, and is not opened any more: all of the new content is in {}. Copy that over the file, or delete it",
                        copy.display()
                    ),
                };
                Err((self.rules.status(Err(e)), why))
            }
        }
    }

    // -- keys ----------------------------------------------------------------

    /// Whether another record has the value of a key which has no duplicates.
    fn conflict(&self, open: &Open, key: &[u8], record: &[u8]) -> bool {
        self.keys.iter().skip(1).zip(&open.others).any(|(k, others)| {
            !k.duplicates && k.value_of(record).is_some_and(|value| same(others, &value).any(|(_, first)| first != key))
        })
    }

    fn add_others(&self, open: &mut Open, key: &[u8], record: &[u8]) {
        open.written += 1;
        for (k, others) in self.keys.iter().skip(1).zip(&mut open.others) {
            let Some(value) = k.value_of(record) else { continue };
            let old = same(others, &value).any(|(_, first)| *first == key);
            // It keeps its place among those with the same value.
            if !old {
                others.insert([&value[..], &open.written.to_be_bytes()].concat(), key.to_vec());
            }
        }
    }

    /// `except`: values which stay.
    fn remove_others(&self, open: &mut Open, key: &[u8], record: &[u8], except: Option<&[u8]>) {
        for (k, others) in self.keys.iter().skip(1).zip(&mut open.others) {
            let Some(value) = k.value_of(record) else { continue };
            if except.is_some_and(|e| k.value(e) == value) {
                continue;
            }
            let old = same(others, &value).find(|(_, first)| *first == key).map(|(k, _)| k.clone());
            old.map(|k| others.remove(&k));
        }
    }

    /// Whether several records have the value of some key which this one has. A suppressed value is "not stored" (fhmisc), so no other one is a duplicate
    /// of it, and the status is 00: 02 is for a write which "created a duplicate key value" (HRLHLPDF613U903, HRLHLPDF613U904).
    fn has_duplicates(&self, open: &Open, record: &[u8]) -> bool {
        !self.rules.has_gnucobol_statuses
            && self.keys.iter().skip(1).zip(&open.others).any(|(k, o)| k.value_of(record).is_some_and(|value| same(o, &value).nth(1).is_some()))
    }

    // -- statements ----------------------------------------------------------

    /// The record is at the start of the area. `number` is for a relative file
    /// the one which it is to get if the access is not sequential. Gives the
    /// one it got.
    fn write_here(&mut self, area: &[u8], length: usize, number: Option<u64>) -> (Status, Option<u64>) {
        let Some(mut open) = self.open.take() else { return (*b"48", None) };
        let out = self.write_to(&mut open, self.record(area, length), number);
        self.open = Some(open);
        out
    }

    fn record(&self, area: &[u8], length: usize) -> Record {
        let all = if self.keeps_area() { area } else { &area[..length] };
        Record { bytes: all.to_vec(), length }
    }

    /// Whether it is open so that WRITE can add records.
    pub(crate) fn can_write(&self) -> bool {
        self.open.as_ref().is_some_and(|o| self.is_for_writing(o.mode))
    }

    fn is_for_writing(&self, mode: OpenMode) -> bool {
        match mode {
            OpenMode::Output => true,
            OpenMode::Extend => self.access == Access::Sequential,
            OpenMode::Both => self.access != Access::Sequential,
            OpenMode::Input => false,
        }
    }

    /// The status of a REWRITE which can replace no record, whatever its own length is: the file is not open for it, or
    /// with sequential access none was read before it.
    pub(crate) fn cannot_rewrite(&self) -> Option<Status> {
        match &self.open {
            Some(o) if o.mode == OpenMode::Both => (self.access == Access::Sequential && o.last_read.is_none()).then_some(*b"43"),
            _ => Some(*b"49"),
        }
    }

    fn write_to(&self, open: &mut Open, whole: Record, number: Option<u64>) -> (Status, Option<u64>) {
        let record = &whole.bytes[..];
        let is_sequential = self.access == Access::Sequential;
        if !self.is_for_writing(open.mode) {
            return (*b"48", None);
        }
        if open.is_uncreated {
            return (*b"24", None);
        }
        if self.has_other_record_key() {
            open.stopped = Some(self.other_key());
            return (DOES_NOT_FIT, None);
        }
        if self.is_outside(whole.length) {
            return (BOUNDARY, None);
        }
        open.last_read = None;
        let (key, number) = if self.keys.is_empty() {
            let last = || match self.keeps_room() {
                true => open.slots,
                false => open.records.keys().next_back().map_or(0, |k| number_of(k)),
            };
            let next = || last() + 1;
            let n = if is_sequential { next() } else { number.unwrap_or(0) };
            if n == 0 && self.rules.has_micro_focus_statuses {
                return (RECORD_ZERO, None);
            }
            if n == 0 || n > MAX_NUMBER || (n > self.last_number && !self.rules.has_gnucobol_statuses) {
                return (NO_SUCH_NUMBER, None);
            }
            (number_key(n), Some(n))
        } else {
            (self.keys[0].value(record), None)
        };
        // [MF] An equal key is one out of order too: each has to be greater than those before it (NOSEQCHECK, HRFLRHEXFH1N).
        if is_sequential && !self.keys.is_empty() && open.last_written.as_ref().is_some_and(|last| *last >= key) {
            return (OUT_OF_ORDER, None);
        }
        if open.records.contains_key(&key) || self.conflict(open, &key, record) {
            return (EXISTS, None);
        }
        let place = if self.keys.is_empty() { number_of(&key) } else { 0 };
        if let Err(e) = self.record_change(open, run_records::WRITE, &key, place, Some(&whole)) {
            let status = self.rules.status(Err(e));
            return (status, None);
        }
        self.add_others(open, &key, record);
        let status = if self.has_duplicates(open, record) { DUPLICATE_FOLLOWS } else { OK };
        open.records.insert(key.clone(), whole);
        open.slots = open.slots.max(number.unwrap_or(0));
        self.wrote(open, &key);
        open.last_written = Some(key);
        open.changed = true;
        (status, number)
    }

    /// The next record. Gives its length and number as well.
    pub fn read_next(&mut self, area: &mut [u8]) -> (Status, usize, Option<u64>) {
        self.read_on(area, Direction::Next)
    }

    /// The next record, or the one before the last one read. After START it is the one which
    /// that found, in both directions.
    fn read_on_here(&mut self, area: &mut [u8], direction: Direction) -> (Status, usize, Option<u64>) {
        let knows_position = self.knows_position();
        let other_key = self.has_other_record_key().then(|| self.other_key());
        let Some(open) = self.open.as_mut().filter(|o| matches!(o.mode, OpenMode::Input | OpenMode::Both)) else {
            return (*b"47", 0, None);
        };
        open.last_read = None;
        open.is_new = false;
        let (index, state) = (open.index, open.state);
        if let Some(stopped) = other_key.filter(|_| matches!(state, State::Opened { .. })) {
            // Nothing named a key since OPEN.
            open.stopped = Some(stopped);
            return (DOES_NOT_FIT, 0, None);
        }
        if open.is_directory {
            return (FAILED, 0, None);
        }
        let all = Some((Bound::Unbounded, Bound::Unbounded));
        let upwards = |from: Bound<Vec<u8>>| Some((from, Bound::Unbounded));
        let downwards = |from: Bound<Vec<u8>>| Some((Bound::Unbounded, from));
        let is_over = match state {
            State::Lost => true,
            State::Opened { ended } => ended && direction == Direction::Previous,
            State::NotFound => direction == Direction::Next,
            State::Ended(d) => d == direction,
            State::Found | State::Read => false,
        };
        if is_over {
            // [MF] After a READ which failed without being at the end nothing is read on, in either direction (HRLHLPDF613U908).
            if !knows_position {
                open.state = State::Lost;
            }
            return (*b"46", 0, None);
        }
        let range = match (direction, state, open.positions[index].clone()) {
            (Direction::Next, State::Opened { .. } | State::Found, Some(k)) => upwards(Bound::Included(k)),
            (Direction::Next, State::Read, Some(k)) => upwards(Bound::Excluded(k)),
            (Direction::Next, ..) => all,
            (_, State::Opened { .. } | State::Lost, _) | (_, State::Found | State::Read, None) => None,
            (_, State::Found, Some(k)) => downwards(Bound::Included(k)),
            (_, State::Read, Some(k)) => downwards(Bound::Excluded(k)),
            (_, State::NotFound, Some(k)) if open.has(index, &k) => downwards(Bound::Included(k)),
            (_, State::NotFound | State::Ended(_), _) => all,
        };
        let pick = |k: &Vec<u8>, v: &Vec<u8>| (k.clone(), v.clone());
        let found = range.and_then(|range| match (index, direction) {
            (0, Direction::Next) => open.records.range(range).next().map(|(k, _)| pick(k, k)),
            (0, Direction::Previous) => open.records.range(range).next_back().map(|(k, _)| pick(k, k)),
            (_, Direction::Next) => open.others[index - 1].range(range).next().map(|(k, v)| pick(k, v)),
            (_, Direction::Previous) => open.others[index - 1].range(range).next_back().map(|(k, v)| pick(k, v)),
        });
        let Some((at, key)) = found else {
            open.state = match state {
                // [MF] After READ PREVIOUS found none, READ NEXT may follow. After the end nothing may be read on (HRLHLHPDFB03).
                _ if !knows_position && direction == Direction::Next => State::Lost,
                State::Opened { .. } if direction == Direction::Previous => State::Opened { ended: true },
                _ => State::Ended(direction),
            };
            return (AT_END, 0, None);
        };
        // [MF] The page has READ NEXT follow then, and does not tell which record it reads (HRLHLHPDFB03). Its value is the first one.
        let was_before_first = matches!(state, State::Opened { ended: true } | State::Ended(Direction::Previous));
        if was_before_first && direction == Direction::Next && !self.rules.has_gnucobol_statuses {
            if let Err(r) = crate::running::decide("UFI038", &self.policy).noted() {
                open.stopped = Some(Stopped::First(r));
                return (AT_END, 0, None);
            }
        }
        if self.keys.is_empty() && number_of(&key) > self.last_number {
            if !self.rules.has_gnucobol_statuses {
                open.state = State::Lost;
            }
            return (NUMBER_TOO_LARGE, 0, None);
        }
        open.go_to(index, at.clone(), State::Read);
        let repeats = index > 0 && !self.rules.has_gnucobol_statuses && {
            let length = at.len() - 8;
            let next = open.others[index - 1].range((Bound::Excluded(at.clone()), Bound::Unbounded)).next();
            next.is_some_and(|(k, _)| k[..length] == at[..length])
        };
        self.give(key, area, repeats)
    }

    /// The record with the value which the area has for a key, or with this
    /// number.
    fn read_key_here(&mut self, area: &mut [u8], index: usize, number: Option<u64>) -> (Status, usize, Option<u64>) {
        let Some(open) = self.open.as_mut().filter(|o| matches!(o.mode, OpenMode::Input | OpenMode::Both)) else {
            self.is_unnamed = false;
            return (*b"47", 0, None);
        };
        open.last_read = None;
        let index = match self.number_in_file(index) {
            Ok(index) => index,
            Err(status) => return (status, 0, None),
        };
        let open = self.open.as_mut().expect("is open");
        if std::mem::take(&mut open.is_new) && open.is_missing && self.rules.has_gnucobol_statuses {
            // Only the first time.
            open.state = State::Lost;
            return (AT_END, 0, None);
        }
        let value = match self.keys.get(index) {
            Some(k) => k.value(area),
            None => number_key(number.unwrap_or(0)),
        };
        if index == 0 {
            if !open.records.contains_key(&value) {
                self.lose_position(0, value);
                return (NOT_FOUND, 0, None);
            }
            open.go_to(0, value.clone(), State::Read);
            return self.give(value, area, false);
        }
        let mut found = same(&open.others[index - 1], &value).map(|(k, first)| (k.clone(), first.clone()));
        let (first, repeats) = (found.next(), found.next().is_some() && !self.rules.has_gnucobol_statuses);
        drop(found);
        let Some((at, key)) = first else {
            self.lose_position(index, value);
            return (NOT_FOUND, 0, None);
        };
        open.go_to(index, at, State::Read);
        self.give(key, area, repeats)
    }

    /// Whether the position of an indexed file is still known when there was no record.
    fn knows_position(&self) -> bool {
        self.rules.has_gnucobol_statuses && !self.keys.is_empty()
    }

    /// There is no record with this value of a key.
    fn lose_position(&mut self, index: usize, value: Vec<u8>) {
        let knows_position = self.knows_position();
        let open = self.open.as_mut().expect("is open");
        match () {
            // GnuCOBOL goes on as before, but by this key and from its last position.
            _ if knows_position => open.index = index,
            // A relative file is where the record would be, but the end stays told, and zero is
            // no number.
            _ if self.rules.has_gnucobol_statuses => {
                if open.state != State::Lost && number_of(&value) > 0 {
                    open.go_to(0, value, State::Read);
                }
            }
            _ => open.state = State::Lost,
        }
    }

    /// READ gives this record. Where another file has locked it the area has it too, and the position stays at it, so that READ NEXT comes to it again
    /// (BKFHFHSHAFS010, HRLHLHPDFB03).
    fn give(&mut self, key: Vec<u8>, area: &mut [u8], repeats: bool) -> (Status, usize, Option<u64>) {
        let phrase = self.phrase;
        let locks = self.locks;
        let seen = match self.meets_lock(&key) {
            Ok(seen) => seen,
            Err(_) => return (FAILED, 0, None),
        };
        let mut open = self.open.take().expect("is open");
        let (n, full, length, number) = {
            let record = &open.records[&key];
            let n = record.bytes.len().min(area.len());
            area[..n].copy_from_slice(&record.bytes[..n]);
            if !self.rules.keeps_rest_of_area {
                area[n..].fill(charset::local(b' '));
            }
            (n, record.bytes.len(), record.length, self.keys.is_empty().then(|| number_of(&key)))
        };
        match seen {
            LockSeen::Nobody => {}
            LockSeen::File => {
                open.state = State::Found;
                let stopped = match phrase {
                    ReadLock::Wait => Some(Stopped::Waits(true)),
                    _ if locks.is_some_and(|l| l.retries) => Some(Stopped::Waits(false)),
                    _ => None,
                };
                if open.stopped.is_none() {
                    open.stopped = stopped;
                }
                self.open = Some(open);
                // Whether the RELATIVE KEY gets it is asked by who reads: UFI037.
                return (RECORD_LOCKED, length, number);
            }
            LockSeen::Run => {
                open.state = State::Found;
                if phrase == ReadLock::Wait || locks.is_some_and(|l| l.retries) {
                    self.waiting = true;
                }
                self.open = Some(open);
                return (RECORD_LOCKED, length, number);
            }
            LockSeen::Unknown(r, is_run) => {
                open.stopped = Some(Stopped::Lock(r, is_run));
                open.state = State::Found;
                self.open = Some(open);
                return (RECORD_LOCKED, length, number);
            }
        }
        if let (Some(locks), Some(store)) = (self.locks, &open.store) {
            let mut table = store.locks.borrow_mut();
            if !locks.is_multiple {
                table.free_all(open.id);
            }
            if let Some(doubt) = locks.by_read(open.mode, phrase) {
                table.lock(&key, open.id, doubt);
            }
        }
        let is_wrong = match self.fits {
            Some((from, to)) => length < from || length > to,
            // Only a record which another description of the file wrote can be longer. cobc 3.2
            // gives the part which fits, with 00.
            None => n < full && !self.rules.has_gnucobol_statuses,
        };
        let status = if is_wrong { WRONG_LENGTH } else if repeats { DUPLICATE_FOLLOWS } else { OK };
        open.last_read = Some(key);
        self.open = Some(open);
        (status, length, number)
    }

    /// START: reading goes on with the first record of which the first `length`
    /// bytes of the key compare with those of the area, or the last one for
    /// less.
    fn start_here(&mut self, area: &[u8], index: usize, length: usize, relation: Start, number: Option<u64>) -> Status {
        let knows_position = self.knows_position();
        let Some(open) = self.open.as_mut().filter(|o| matches!(o.mode, OpenMode::Input | OpenMode::Both)) else {
            self.is_unnamed = false;
            return *b"47";
        };
        open.last_read = None;
        open.is_new = false;
        open.is_directory = false;
        let index = match self.number_in_file(index) {
            Ok(index) => index,
            Err(status) => return status,
        };
        let open = self.open.as_mut().expect("is open");
        let value = match self.keys.get(index) {
            Some(k) => {
                let mut value = k.value(area);
                value.truncate(length);
                value
            }
            None => number_key(number.unwrap_or(0)),
        };
        let found = match index {
            0 => position(&open.records, &value, relation),
            _ => position(&open.others[index - 1], &value, relation),
        };
        match found {
            Some(k) => {
                open.go_to(index, k, State::Found);
                OK
            }
            None => {
                (open.index, open.state) = (index, if knows_position { State::NotFound } else { State::Lost });
                NOT_FOUND
            }
        }
    }

    /// Which record REWRITE and DELETE are for.
    fn current(&self, open: &mut Open, area: &[u8], number: Option<u64>) -> Result<Vec<u8>, Status> {
        if open.mode != OpenMode::Both {
            return Err(*b"49");
        }
        let last = open.last_read.take();
        open.stopped = None;
        if self.has_other_record_key() {
            open.stopped = Some(self.other_key());
            return Err(DOES_NOT_FIT);
        }
        if self.access == Access::Sequential {
            let key = last.ok_or(*b"43")?;
            if open.records.contains_key(&key) {
                return Ok(key);
            }
            // Another file which has the records too deleted it after the READ. The value of UFI030 is that nothing is done, as cobc 3.2 has it.
            let (decided, status) = match self.keeps_room() {
                true => (crate::running::decide("UFI030", &self.policy), OK),
                false => (crate::running::decide("UFI028", &self.policy), NOT_FOUND),
            };
            open.stopped = decided.noted().err().map(Stopped::Deleted);
            return Err(status);
        }
        let key = match self.keys.first() {
            Some(k) => k.value(area),
            None => number_key(number.unwrap_or(0)),
        };
        if open.records.contains_key(&key) {
            return Ok(key);
        }
        Err(NOT_FOUND)
    }

    /// The record is at the start of the area.
    fn rewrite_here(&mut self, area: &[u8], length: usize, number: Option<u64>) -> Status {
        let Some(mut open) = self.open.take() else { return *b"49" };
        let status = self.rewrite_in(&mut open, self.record(area, length), number);
        self.open = Some(open);
        status
    }

    fn rewrite_in(&self, open: &mut Open, whole: Record, number: Option<u64>) -> Status {
        let record = &whole.bytes[..];
        let key = match self.current(open, record, number) {
            Ok(key) => key,
            Err(NOT_FOUND) if self.knows_position() && self.conflict(open, &self.keys[0].value(record), record) => return EXISTS,
            Err(NOT_FOUND) if self.knows_position() => return OUT_OF_ORDER,
            Err(NOT_FOUND) if self.has_room(open, number) => return OK,
            Err(NOT_FOUND) if self.keeps_room() && number.unwrap_or(0) == 0 => return NO_SUCH_NUMBER,
            Err(status) => return status,
        };
        if self.is_outside(whole.length) {
            return BOUNDARY;
        }
        if self.is_locked(open, &key) {
            return RECORD_LOCKED;
        }
        if self.keys.first().is_some_and(|k| k.value(record) != key) {
            return OUT_OF_ORDER;
        }
        if self.conflict(open, &key, record) {
            return EXISTS;
        }
        if let Err(e) = self.record_change(open, run_records::REWRITE, &key, 0, Some(&whole)) {
            return self.rules.status(Err(e));
        }
        let old = open.records.insert(key.clone(), whole.clone()).expect("the record exists");
        if self.keeps_area() {
            open.records.entry(key.clone()).and_modify(|r| r.length = old.length);
        }
        self.remove_others(open, &key, &old.bytes, Some(record));
        self.add_others(open, &key, record);
        self.wrote(open, &key);
        open.changed = true;
        if self.has_duplicates(open, record) { DUPLICATE_FOLLOWS } else { OK }
    }

    /// `area`: what has the key.
    fn delete_here(&mut self, area: &[u8], number: Option<u64>) -> Status {
        let Some(mut open) = self.open.take() else { return *b"49" };
        let status = match self.current(&mut open, area, number) {
            Ok(key) if self.is_locked(&mut open, &key) => RECORD_LOCKED,
            Ok(key) => {
                if let Err(e) = self.record_change(&open, run_records::DELETE, &key, 0, None) {
                    let status = self.rules.status(Err(e));
                    self.open = Some(open);
                    return status;
                }
                let old = open.records.remove(&key).expect("the record exists");
                self.remove_others(&mut open, &key, &old.bytes, None);
                if let (Some(locks), Some(store)) = (self.locks, &open.store) {
                    let mut table = store.locks.borrow_mut();
                    if locks.is_multiple { table.free(&key, open.id) } else { table.free_all(open.id) }
                }
                open.changed = true;
                OK
            }
            Err(NOT_FOUND) if self.has_room(&open, number) => OK,
            Err(NOT_FOUND) if self.keeps_room() && number.unwrap_or(0) == 0 => NO_SUCH_NUMBER,
            Err(status) => status,
        };
        self.open = Some(open);
        status
    }
}

/// Where START finds the first bytes of a key.
fn position<T>(all: &BTreeMap<Vec<u8>, T>, value: &[u8], relation: Start) -> Option<Vec<u8>> {
    let from = || all.range(value.to_vec()..).map(|r| r.0);
    let after = || from().find(|k| k[..value.len()] > *value);
    let found = match relation {
        Start::Equal => from().next().filter(|k| k.starts_with(value)),
        Start::GreaterOrEqual => from().next(),
        Start::Greater => after(),
        Start::Less => all.range(..value.to_vec()).next_back().map(|r| r.0),
        Start::LessOrEqual => match after() {
            Some(end) => all.range(..end.clone()).next_back().map(|r| r.0),
            None => all.keys().next_back(),
        },
    };
    found.cloned()
}

/// Those with this value of a key, in the order in which they were written.
fn same<'a>(others: &'a BTreeMap<Vec<u8>, Vec<u8>>, value: &[u8]) -> impl Iterator<Item = (&'a Vec<u8>, &'a Vec<u8>)> {
    let end = [value, &[0xFF; 8]].concat();
    others.range(value.to_vec()..=end)
}

fn number_key(n: u64) -> Vec<u8> {
    n.to_be_bytes().to_vec()
}

fn number_of(key: &[u8]) -> u64 {
    u64::from_be_bytes(key.try_into().expect("the key is a number"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("cobaltite-{}-{name}", std::process::id()))
    }

    fn next(f: &mut KeyedFile) -> String {
        let mut area = *b"????";
        let (status, ..) = f.read_next(&mut area);
        String::from_utf8([&status[..], &area[..]].concat()).unwrap()
    }

    #[test]
    fn directories() {
        let directory = std::env::temp_dir();
        let gnucobol = FileRules { has_gnucobol_statuses: true, ..FileRules::default() };
        let keys = vec![Key { place: 0..2, duplicates: false, sparse: None, more: Vec::new() }];
        for mode in [OpenMode::Input, OpenMode::Output, OpenMode::Both, OpenMode::Extend] {
            let indexed = KeyedFile::new(Organization::Fixed, Access::Dynamic, keys.clone(), 4, gnucobol).open(&directory, mode);
            assert_eq!(indexed, *b"30", "{mode:?}");
        }
        let relative = |access, rules| KeyedFile::new(Organization::Fixed, access, Vec::new(), 4, rules);
        for mode in [OpenMode::Output, OpenMode::Both, OpenMode::Extend] {
            assert_eq!(relative(Access::Dynamic, gnucobol).open(&directory, mode), *b"37", "{mode:?}");
        }
        assert_eq!(relative(Access::Dynamic, FileRules::default()).open(&directory, OpenMode::Input), *b"37");
        // GnuCOBOL opens it for input, but reading on from the start fails.
        let mut area = *b"????";
        let mut f = relative(Access::Dynamic, gnucobol);
        assert_eq!(f.open(&directory, OpenMode::Input), OK);
        assert_eq!([f.read_next(&mut area).0, f.read_next(&mut area).0], [*b"30", *b"30"]);
        assert_eq!([f.read_key(&mut area, 0, Some(1)).0, f.read_next(&mut area).0], [*b"23", *b"30"]);
        assert_eq!(f.start(&area, 0, 0, Start::GreaterOrEqual, Some(1)), *b"23");
        assert_eq!(f.write(b"ABCD", 4, Some(1)).0, *b"48");
        assert_eq!(f.close(), OK);
        let mut f = relative(Access::Sequential, gnucobol);
        assert_eq!(f.open(&directory, OpenMode::Input), OK);
        assert_eq!(f.start(&area, 0, 0, Start::GreaterOrEqual, Some(1)), *b"23");
        assert_eq!(f.read_next(&mut area).0, *b"46");
        assert_eq!(f.close(), OK);
    }

    /// The data file has the changes beside it already, as a run was killed before it removed them, and the next run is killed after it cut the entries:
    /// the header still tells both states, so nothing is applied again (HRLHLHPDFA07). Alone, and with other runs.
    #[test]
    fn stopped_between_the_entries_and_the_header_hrlhlhpdfa07() {
        let folder = path("between");
        std::fs::create_dir_all(&folder).unwrap();
        let data = folder.join("data");
        let side = crate::run_lock::beside(&data, crate::one_path::RECORDS);
        let file = || KeyedFile::new(Organization::Fixed, Access::Dynamic, Vec::new(), 4, FileRules::default());
        for is_shared in [false, true] {
            let mut f = file();
            assert_eq!((f.open(&data, OpenMode::Output), f.write(b"new.", 4, Some(1)).0, f.close()), (OK, OK, OK));
            let there = std::fs::read(&data).unwrap();
            let (before, after) = ((1, 1), data_state(&there));
            let description = file().keyed_layout().description();
            let entries_at = run_records::entries_at(&description);
            {
                let file = File::options().read(true).write(true).create(true).truncate(true).open(&side).unwrap();
                run_records::write_header(&file, &(description.clone(), before, after)).unwrap();
                run_records::write_version_2(&file).unwrap();
                let entry = run_records::Entry { kind: run_records::WRITE, number: 1, length: 4, record: b"old.".to_vec() };
                run_records::append_entry(&file, entries_at, &entry).unwrap();
            }
            let open = || {
                let mut f = file();
                f.with_entries(true);
                if is_shared {
                    let (runs, turn) = RunRecords::join(&side).unwrap();
                    drop(turn);
                    f.with_runs(Some(runs));
                }
                let status = f.open(&data, OpenMode::Both);
                (f, status)
            };
            run_records::STOPS.set(true);
            let (mut stopped, status) = open();
            run_records::STOPS.set(false);
            assert_eq!(status, FAILED, "{is_shared}");
            assert!(stopped.take_open_refusal().unwrap().contains("cannot be written: stopped after the entries were cut"), "{is_shared}");
            drop(stopped);
            {
                let file = File::open(&side).unwrap();
                assert_eq!(run_records::read_header(&file).unwrap(), Some((description.clone(), before, after)), "{is_shared}");
                assert_eq!(file.metadata().unwrap().len(), entries_at, "{is_shared}");
            }
            let (mut f, status) = open();
            assert_eq!(status, OK, "{is_shared}: {:?}", f.take_open_refusal());
            assert_eq!(run_records::read_header(&File::open(&side).unwrap()).unwrap(), Some((description, after, (0, 0))), "{is_shared}");
            let mut area = *b"????";
            assert_eq!((f.read_key(&mut area, 0, Some(1)).0, area), (OK, *b"new."), "{is_shared}");
            assert_eq!(f.close(), OK, "{is_shared}");
            assert_eq!((std::fs::read(&data).unwrap(), side.exists()), (there, false), "{is_shared}");
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// An OPTIONAL relative file opened I-O in a directory which is not there, as cobc 3.2 does it.
    #[test]
    fn uncreated() {
        let path = path("uncreated").join("file");
        let gnucobol = FileRules { has_gnucobol_statuses: true, ..FileRules::default() };
        let relative = |access, rules| KeyedFile::new(Organization::Fixed, access, Vec::new(), 4, rules).optional(true);
        assert_eq!(relative(Access::Dynamic, FileRules::default()).open(&path, OpenMode::Both), *b"30");
        let mut area = *b"ABCD";
        let mut f = relative(Access::Dynamic, gnucobol);
        assert_eq!(f.open(&path, OpenMode::Both), WAS_MISSING);
        assert_eq!([f.read_key(&mut area, 0, Some(1)).0, f.read_key(&mut area, 0, Some(1)).0], [AT_END, *b"23"]);
        assert_eq!(f.start(&area, 0, 0, Start::GreaterOrEqual, Some(1)), *b"23");
        assert_eq!(f.write(b"ABCD", 4, Some(1)).0, *b"24");
        assert_eq!([f.rewrite(b"ABCD", 4, Some(1)), f.delete(b"ABCD", Some(1))], [*b"23", *b"23"]);
        assert_eq!(f.close(), OK);
        let mut f = relative(Access::Sequential, gnucobol);
        assert_eq!(f.open(&path, OpenMode::Both), WAS_MISSING);
        assert_eq!(f.read_next(&mut area).0, AT_END);
        assert_eq!(f.write(b"ABCD", 4, None).0, *b"48");
        assert_eq!([f.rewrite(b"ABCD", 4, None), f.delete(b"ABCD", None)], [*b"43", *b"43"]);
        assert_eq!(f.close(), OK);
        // As cobc 3.2 does with random access.
        let mut f = relative(Access::Random, gnucobol);
        assert_eq!(f.open(&path, OpenMode::Both), WAS_MISSING);
        assert_eq!(f.read_key(&mut area, 0, Some(1)).0, AT_END);
        assert_eq!(f.write(b"ABCD", 4, Some(1)).0, *b"24");
        assert_eq!([f.rewrite(b"ABCD", 4, Some(1)), f.delete(b"ABCD", Some(1))], [*b"23", *b"23"]);
        assert_eq!(f.close(), OK);
        assert!(!path.parent().unwrap().exists());
        assert_eq!(relative(Access::Sequential, gnucobol).open(&path, OpenMode::Extend), *b"30");
    }

    #[test]
    fn indexed() {
        let path = path("indexed");
        let keys = vec![Key { place: 0..2, duplicates: false, sparse: None, more: Vec::new() }, Key { place: 2..3, duplicates: true, sparse: None, more: Vec::new() }];
        let file = || KeyedFile::new(Organization::Fixed, Access::Dynamic, keys.clone(), 4, FileRules::default());
        let mut f = file();
        assert_eq!(f.open(&path, OpenMode::Both), *b"35");
        assert_eq!(f.open(&path, OpenMode::Output), OK);
        for (record, status) in [(b"b1x1", b"00"), (b"a1y2", b"00"), (b"a2x3", b"02"), (b"b1z4", b"22")] {
            assert_eq!(f.write(record, 4, None).0, *status);
        }
        assert_eq!(f.close(), OK);
        assert_eq!(std::fs::read(&path).unwrap(), b"a1y2b1x1a2x3");
        assert_eq!(f.open(&path, OpenMode::Both), OK);
        assert_eq!([next(&mut f), next(&mut f)], ["00a1y2", "00a2x3"]);
        let mut area = *b"??x?";
        assert_eq!(f.read_key(&mut area, 1, None).0, *b"02");
        assert_eq!((&area, next(&mut f), next(&mut f), next(&mut f)), (b"b1x1", "00a2x3".into(), "00a1y2".into(), "10????".into()));
        assert_eq!(next(&mut f), "46????");
        // By a part of the key.
        let starts = [
            (Start::Equal, "00a1y2"), (Start::Greater, "00b1x1"), (Start::GreaterOrEqual, "00a1y2"),
            (Start::LessOrEqual, "00a2x3"), (Start::Less, "46????"),
        ];
        for (relation, expected) in starts {
            f.start(b"a???", 0, 1, relation, None);
            assert_eq!(next(&mut f), expected, "{relation:?}");
        }
        assert_eq!(f.rewrite(b"b1y9", 4, None), *b"02");
        assert_eq!(f.delete(b"a1??", None), OK);
        assert_eq!(f.rewrite(b"a1y9", 4, None), *b"23");
        f.start(b"??y?", 1, 1, Start::Equal, None);
        assert_eq!([next(&mut f), next(&mut f)], ["00b1y9", "10????"]);
        assert_eq!(f.close(), OK);
        assert_eq!(std::fs::read(&path).unwrap(), b"a2x3b1y9");
        std::fs::write(&path, b"a2x3a2x4").unwrap();
        assert_eq!(file().open(&path, OpenMode::Input), *b"39");
        std::fs::remove_file(&path).unwrap();
    }

    /// Each key has its own position, which a READ or START that finds nothing goes back to.
    /// All as cobc 3.2 has it.
    #[test]
    fn backwards() {
        let path = path("backwards");
        let keys = vec![Key { place: 0..1, duplicates: false, sparse: None, more: Vec::new() }, Key { place: 1..2, duplicates: true, sparse: None, more: Vec::new() }];
        let rules = FileRules { has_gnucobol_statuses: true, ..FileRules::default() };
        let mut f = KeyedFile::new(Organization::Fixed, Access::Dynamic, keys, 2, rules);
        f.open(&path, OpenMode::Output);
        for record in [b"1c", b"3b", b"5b", b"7a"] {
            assert_eq!(f.write(record, 2, None).0, OK);
        }
        f.close();
        f.open(&path, OpenMode::Both);
        // `<` and `>` read, the others are for the key with this value, `s` for START.
        let mut does = |steps: &str| -> String {
            let one = |step: &str| {
                let mut area = [*step.as_bytes().last().unwrap(); 2];
                let status = match step {
                    ">" => f.read_on(&mut area, Direction::Next).0,
                    "<" => f.read_on(&mut area, Direction::Previous).0,
                    _ => {
                        let index = usize::from(area[0].is_ascii_lowercase());
                        match step.starts_with('s') {
                            true => return String::from_utf8(f.start(&area, index, 1, Start::Equal, None).to_vec()).unwrap(),
                            false => f.read_key(&mut area, index, None).0,
                        }
                    }
                };
                String::from_utf8(if status == OK { area } else { status }.to_vec()).unwrap()
            };
            steps.split(' ').map(one).collect::<Vec<_>>().join(" ")
        };
        assert_eq!(does("< < 9 < >"), "10 46 23 46 1c");
        assert_eq!(does("sb > > 9 >"), "00 3b 5b 23 3b");
        assert_eq!(does("z > z <"), "23 1c 23 5b");
        assert_eq!(does("7 > > z > < s9 > < >"), "7a 10 46 23 46 1c 23 46 7a 10");
        std::fs::remove_file(&path).unwrap();
    }

    /// [MF] READ PREVIOUS (HRLHLHPDFB03): at the start of the file there is the end, after which only READ NEXT may follow; which record that reads is the point
    /// UFI038. After the end, and after a READ or a START which failed, nothing is read on, 46 (HRLHLPDF613U908). 02 tells of the next record with the same key,
    /// also when reading backwards (HRLHLPDF613U904).
    #[test]
    fn backwards_for_micro_focus_ufi038_hrlhlhpdfb03_hrlhlpdf613u904_hrlhlpdf613u908() {
        let path = path("backwards-mf");
        let keys = vec![Key { place: 0..1, duplicates: false, sparse: None, more: Vec::new() }, Key { place: 1..2, duplicates: true, sparse: None, more: Vec::new() }];
        let mut policy = cobaltite_rules::unspecified::Policy::default();
        policy.take("UFI038=unguaranteed").unwrap();
        let mut f = KeyedFile::new(Organization::Fixed, Access::Dynamic, keys.clone(), 2, FileRules::default()).under(policy);
        f.open(&path, OpenMode::Output);
        for record in [b"1c", b"3b", b"5b", b"7a"] {
            assert_eq!(f.write(record, 2, None).0[0], b'0');
        }
        f.close();
        // `<` and `>` read, the others are for the key with this value, `s` for START.
        let mut does = |steps: &str| -> String {
            assert_eq!(f.open(&path, OpenMode::Both), OK);
            let mut out = Vec::new();
            for step in steps.split(' ') {
                let mut area = [*step.as_bytes().last().unwrap(); 2];
                let index = usize::from(area[0].is_ascii_lowercase());
                let status = match step {
                    ">" => f.read_on(&mut area, Direction::Next).0,
                    "<" => f.read_on(&mut area, Direction::Previous).0,
                    _ if step.starts_with('s') => f.start(&area, index, 1, Start::Equal, None),
                    _ => f.read_key(&mut area, index, None).0,
                };
                let has_record = status[0] == b'0' && !step.starts_with('s');
                out.push(format!("{}{}", String::from_utf8_lossy(&status), if has_record { String::from_utf8_lossy(&area) } else { "".into() }));
            }
            f.close();
            out.join(" ")
        };
        assert_eq!(does("< > < >"), "10 001c 10 001c");
        assert_eq!(does("< < > < >"), "10 46 46 46 46");
        assert_eq!(does("1 < < >"), "001c 10 46 46");
        assert_eq!(does("7 > > <"), "007a 10 46 46");
        assert_eq!(does("5 < > > <"), "005b 003b 005b 007a 005b");
        assert_eq!(does("7 > < >"), "007a 10 46 46");
        assert_eq!(does("9 <"), "23 46");
        assert_eq!(does("s9 <"), "23 46");
        assert_eq!(does("sb < < < >"), "00 023b 007a 10 007a");
        assert_eq!(does("c < < >"), "001c 005b 023b 005b");
        let mut f = KeyedFile::new(Organization::Fixed, Access::Dynamic, keys, 2, FileRules::default());
        assert_eq!(f.open(&path, OpenMode::Input), OK);
        assert_eq!((f.read_on(&mut [0; 2], Direction::Previous).0, f.refused_change("F", "READ")), (AT_END, None));
        f.read_on(&mut [0; 2], Direction::Next);
        let text = f.refused_change("F", "READ").unwrap();
        assert!(text.starts_with("not supported: READ NEXT of the file F after READ PREVIOUS found no record before the first one (UFI038 "), "{text}");
        f.close();
        std::fs::remove_file(&path).unwrap();
    }

    /// Records with the same value of an alternate key stay in the order in
    /// which they got it.
    #[test]
    fn orders() {
        let path = path("orders");
        let key = |place| Key { place, duplicates: true, sparse: None, more: Vec::new() };
        let keys = vec![Key { place: 0..1, duplicates: false, sparse: None, more: Vec::new() }, key(1..2), key(2..3)];
        let mut f = KeyedFile::new(Organization::Fixed, Access::Dynamic, keys, 3, FileRules { keeps_rest_of_area: true, writes_without_line: true, has_gnucobol_statuses: true, ..FileRules::default() });
        let order = |f: &mut KeyedFile, index: usize| {
            let mut out = String::new();
            assert_eq!(f.start(b"?xx", index, 1, Start::Equal, None), OK);
            let mut area = [0; 3];
            while f.read_next(&mut area).0 == OK {
                out.push(area[0] as char);
            }
            out
        };
        f.open(&path, OpenMode::Output);
        for record in [b"cxx", b"axx", b"bxx"] {
            assert_eq!(f.write(record, 3, None).0, OK);
        }
        f.close();
        assert_eq!(std::fs::read(&path).unwrap(), b"cxxaxxbxx");
        f.open(&path, OpenMode::Both);
        assert_eq!([order(&mut f, 1), order(&mut f, 2)], ["cab", "cab"]);
        // It becomes the last one, but only for the key which changes.
        f.rewrite(b"c?x", 3, None);
        f.rewrite(b"cxx", 3, None);
        f.close();
        assert!(std::fs::read(&path).unwrap().starts_with(ORDERS));
        f.open(&path, OpenMode::Both);
        assert_eq!([order(&mut f, 1), order(&mut f, 2)], ["abc", "cab"]);
        f.write(b"0xx", 3, None);
        f.delete(b"a??", None);
        assert_eq!([order(&mut f, 1), order(&mut f, 2)], ["bc0", "cb0"]);
        f.close();
        let content = std::fs::read(&path).unwrap();
        std::fs::write(&path, &content[..content.len() - 3]).unwrap();
        assert_eq!(f.open(&path, OpenMode::Input), *b"39");
        std::fs::remove_file(&path).unwrap();
    }

    /// Each sees at once what the other changes, as with GnuCOBOL.
    #[test]
    fn two_descriptions() {
        let path = path("two-descriptions");
        let gnucobol = FileRules { has_gnucobol_statuses: true, ..FileRules::default() };
        let file = || KeyedFile::new(Organization::Fixed, Access::Dynamic, Vec::new(), 2, gnucobol);
        let (mut one, mut two) = (file(), file());
        assert_eq!(one.open(&path, OpenMode::Output), OK);
        assert_eq!(one.write(b"aa", 2, Some(1)).0, OK);
        assert_eq!(one.close(), OK);
        assert_eq!((one.open(&path, OpenMode::Both), two.open(&path, OpenMode::Both)), (OK, OK));
        assert_eq!(one.write(b"bb", 2, Some(2)).0, OK);
        let mut area = [0; 2];
        assert_eq!((two.read_key(&mut area, 0, Some(2)).0, &area), (OK, b"bb"));
        assert_eq!(two.rewrite(b"cc", 2, Some(1)), OK);
        assert_eq!((one.read_key(&mut area, 0, Some(1)).0, &area), (OK, b"cc"));
        assert_eq!(two.delete(&area, Some(2)), OK);
        assert_eq!(one.read_key(&mut area, 0, Some(2)).0, *b"23");
        assert_eq!(two.write(b"dd", 2, Some(3)).0, OK);
        assert_eq!(two.close(), OK);
        assert_eq!(one.start(&area, 0, 2, Start::Greater, Some(0)), OK);
        assert_eq!([one.read_next(&mut area), one.read_next(&mut area)], [(OK, 2, Some(1)), (OK, 2, Some(3))]);
        assert_eq!(one.close(), OK);
        // The file has what both changed, and is no longer shared.
        assert_eq!(one.open(&path, OpenMode::Input), OK);
        assert_eq!([one.read_next(&mut area), one.read_next(&mut area)], [(OK, 2, Some(1)), (OK, 2, Some(3))]);
        assert_eq!(one.close(), OK);
        assert!(STORES.with_borrow(|s| s.is_empty()));
        std::fs::remove_file(&path).unwrap();
    }

    /// An indexed file with the first two bytes as its key and the third one as another key, as the versions of Micro Focus open it which look at one
    /// path.
    fn told() -> KeyedFile {
        let keys = vec![Key { place: 0..2, duplicates: false, sparse: None, more: Vec::new() }, Key { place: 2..3, duplicates: true, sparse: None, more: Vec::new() }];
        let mut f = KeyedFile::new(Organization::Fixed, Access::Dynamic, keys, 4, FileRules::default());
        f.with_one_store(true);
        f
    }

    /// A file for [`told`] with the records 01ax, 02ay and 03bz.
    fn made_for_told(name: &str) -> PathBuf {
        let path = path(name);
        std::fs::write(&path, b"01ax02ay03bz").unwrap();
        path
    }

    /// Two file connectors of a run unit have one indexed file (HRLHLHCPRO01U019): each finds at once what the other one wrote, replaced and deleted, by each
    /// key and when it reads on, and CLOSE of both keeps it all.
    #[test]
    fn one_store_of_an_indexed_file_hrlhlhcpro01u019() {
        let path = made_for_told("one-store");
        let (mut one, mut two) = (told(), told());
        assert_eq!((one.open(&path, OpenMode::Both), two.open(&path, OpenMode::Both)), (OK, OK));
        let mut area = *b"    ";
        assert_eq!((one.read_next(&mut area).0, &area), (OK, b"01ax"));
        assert_eq!(two.delete(b"02ay", None), OK);
        assert_eq!(two.write(b"04bw", 4, None).0, DUPLICATE_FOLLOWS);
        assert_eq!(two.write(b"01??", 4, None).0, EXISTS);
        // The one which was read is before the next one, also as that is another one now.
        assert_eq!((one.read_next(&mut area).0, &area), (OK, b"03bz"));
        assert_eq!((one.read_next(&mut area).0, &area), (OK, b"04bw"));
        assert_eq!(one.rewrite(b"04cw", 4, None), OK);
        area = *b"  c ";
        assert_eq!((two.read_key(&mut area, 1, None).0, &area), (OK, b"04cw"));
        area = *b"02  ";
        assert_eq!(one.read_key(&mut area, 0, None).0, NOT_FOUND);
        // Those with the same value of a key are in the order in which they got it, whoever wrote them.
        assert_eq!((one.write(b"06dd", 4, None).0, two.write(b"05dd", 4, None).0), (OK, DUPLICATE_FOLLOWS));
        assert_eq!(one.start(b"  d ", 1, 1, Start::Equal, None), OK);
        assert_eq!((one.read_next(&mut area).0, &area), (DUPLICATE_FOLLOWS, b"06dd"));
        assert_eq!((one.read_next(&mut area).0, &area), (OK, b"05dd"));
        assert_eq!(two.close(), OK);
        assert_eq!(one.delete(b"01ax", None), OK);
        assert_eq!(one.close(), OK);
        assert_eq!(STORES.with_borrow(|s| s.len()), 0);
        let mut again = told();
        assert_eq!(again.open(&path, OpenMode::Input), OK);
        let all: Vec<[u8; 4]> = std::iter::from_fn(|| (again.read_next(&mut area).0 != AT_END).then_some(area)).collect();
        assert_eq!(all, [*b"03bz", *b"04cw", *b"05dd", *b"06dd"]);
        assert_eq!(again.close(), OK);
        std::fs::remove_file(&path).unwrap();
    }

    /// A record which was read with sequential access and then deleted by another file connector: 43 is only for a last READ which failed (HRLHLHPDFB07,
    /// HRLHLHPDF80B), so it is the point UFI028, refused by default; `unguaranteed` gives 23. Nothing is changed, and the next one is 43.
    #[test]
    fn a_record_deleted_after_its_read_ufi028_hrlhlhpdfb07_hrlhlhpdf80b() {
        let path = made_for_told("deleted");
        for level in ["refuse", "measured", "unguaranteed"] {
            let mut policy = cobaltite_rules::unspecified::Policy::default();
            policy.take(&format!("UFI028={level}")).unwrap();
            let mut one = KeyedFile { access: Access::Sequential, ..told() }.under(policy);
            let mut two = told();
            let mut area = *b"    ";
            assert_eq!((one.open(&path, OpenMode::Both), two.open(&path, OpenMode::Both)), (OK, OK));
            for statement in ["REWRITE", "DELETE"] {
                assert_eq!(one.read_next(&mut area).0, OK);
                let read = area;
                assert_eq!(two.delete(&read, None), OK);
                let change = |f: &mut KeyedFile| if statement == "DELETE" { f.delete(&read, None) } else { f.rewrite(&read, 4, None) };
                assert_eq!(change(&mut one), NOT_FOUND, "{level}");
                let refused = one.refused_change("F", statement);
                assert_eq!(refused.is_none(), level == "unguaranteed", "{refused:?}");
                let start = format!("not supported: {statement} of the record of the file F which was read last, as another file deleted it meanwhile (UFI028 ");
                assert!(refused.is_none_or(|text| text.starts_with(&start)), "{level}");
                assert_eq!((change(&mut one), one.refused_change("F", statement)), (*b"43", None), "{level}");
                assert_eq!(two.write(&read, 4, None).0[0], b'0');
            }
            assert_eq!((one.close(), two.close()), (OK, OK));
        }
        cobaltite_rules::unspecified::take_reached();
        std::fs::remove_file(&path).unwrap();
    }

    /// One who reads has the store from its OPEN on, so it finds what one who comes later writes, also after that one closed the file
    /// (HRLHLHCPRO01U019). Another one who comes then has the same store, as CLOSE wrote the file, and one after a change by something else has not.
    #[test]
    fn a_reader_was_first_hrlhlhcpro01u019() {
        let path = made_for_told("reader-first");
        let (mut reads, mut writes, mut later) = (told(), told(), told());
        let mut area = *b"    ";
        assert_eq!((reads.open(&path, OpenMode::Input), writes.open(&path, OpenMode::Both)), (OK, OK));
        assert_eq!(writes.write(b"04cc", 4, None).0, OK);
        assert_eq!(writes.close(), OK);
        area[..2].copy_from_slice(b"04");
        assert_eq!((reads.read_key(&mut area, 0, None).0, &area), (OK, b"04cc"));
        assert_eq!(later.open(&path, OpenMode::Input), OK);
        let stores = || STORES.with_borrow(|s| s.values().map(Vec::len).sum::<usize>());
        assert_eq!(stores(), 1);
        assert_eq!(later.close(), OK);
        std::fs::write(&path, b"07aa08aa").unwrap();
        assert_eq!(later.open(&path, OpenMode::Input), OK);
        assert_eq!(stores(), 2);
        assert_eq!((later.read_next(&mut area).0, &area), (OK, b"07aa"));
        assert_eq!((reads.read_next(&mut area).0, later.close(), reads.close()), (AT_END, OK, OK));
        assert_eq!(stores(), 0);
        std::fs::remove_file(&path).unwrap();
    }

    /// Other keys or another length: two who only read have the file each as it describes it, as before. Where one of them can change it the second OPEN has
    /// 39, in both orders (HRLHLHPDFA07, HRLHLPDF613U907; HRCDRHCDIR3Z), and is refused with NOKEYCHECK.
    #[test]
    fn other_attributes_hrlhlhpdfa07_hrlhlpdf613u907_hrcdrhcdir3z() {
        let path = made_for_told("attributes");
        let with = |keys: Vec<Key>, largest| {
            let mut f = KeyedFile::new(Organization::Fixed, Access::Dynamic, keys, largest, FileRules::default());
            f.with_one_store(true);
            f
        };
        let one_key = || with(vec![Key { place: 0..2, duplicates: false, sparse: None, more: Vec::new() }], 4);
        let shorter = || with(told().keys.clone(), 3);
        // 12 bytes are 3 records of 4 and 4 of 3, so that each description fits the file.
        std::fs::write(&path, b"011213141516").unwrap();
        for other in [&one_key as &dyn Fn() -> KeyedFile, &shorter] {
            let (mut one, mut two) = (told(), other());
            assert_eq!((one.open(&path, OpenMode::Input), two.open(&path, OpenMode::Input)), (OK, OK));
            assert_eq!((one.close(), two.close()), (OK, OK));
            for (first, second) in [(OpenMode::Input, OpenMode::Both), (OpenMode::Both, OpenMode::Input), (OpenMode::Both, OpenMode::Both)] {
                assert_eq!((one.open(&path, first), two.open(&path, second)), (OK, DOES_NOT_FIT), "{first:?} {second:?}");
                assert!(!two.is_open() && two.refused_open("F").is_none());
                assert_eq!(one.close(), OK);
                assert_eq!(two.open(&path, second), OK);
                assert_eq!(two.close(), OK);
            }
        }
        let (mut one, mut two) = (told(), one_key().without_key_check(true));
        two.with_one_store(true);
        assert_eq!((one.open(&path, OpenMode::Both), two.open(&path, OpenMode::Input)), (OK, DOES_NOT_FIT));
        assert!(two.refused_open("F").is_some_and(|why| why.contains("NOKEYCHECK") && why.contains("HRCDRHCDIR3Z")));
        assert_eq!(one.close(), OK);
        std::fs::remove_file(&path).unwrap();
    }

    /// The other dialects, and the versions which do not look at the files of their run unit (UFI024), have an indexed file each as it was
    /// when opened, also beside one which has a store.
    #[test]
    fn indexed_files_each_as_it_was_ufi024() {
        let path = made_for_told("each");
        for is_told in [false, true] {
            let (mut one, mut two) = (told(), told());
            one.with_one_store(is_told);
            two.with_one_store(false);
            let mut area = *b"01  ";
            assert_eq!((one.open(&path, OpenMode::Both), two.open(&path, OpenMode::Input)), (OK, OK));
            assert_eq!(one.delete(b"01ax", None), OK);
            assert_eq!((two.read_key(&mut area, 0, None).0, &area), (OK, b"01ax"), "{is_told}");
            assert_eq!((one.close(), two.close()), (OK, OK));
            std::fs::write(&path, b"01ax02ay03bz").unwrap();
        }
        std::fs::remove_file(&path).unwrap();
    }

    /// A description which is gone without CLOSE leaves nothing behind.
    #[test]
    fn gone_without_close() {
        let path = made_for_told("gone");
        let (mut one, mut two) = (told(), told());
        assert_eq!((one.open(&path, OpenMode::Input), two.open(&path, OpenMode::Both)), (OK, OK));
        assert_eq!(two.write(b"04cc", 4, None).0, OK);
        drop(two);
        let mut area = *b"01  ";
        assert_eq!(one.read_key(&mut area, 0, None).0, OK);
        STORES.with_borrow(|s| assert!(s.values().flatten().all(|s| s.upgrade().is_some_and(|s| s.writers.get() == 0))));
        drop(one);
        assert!(STORES.with_borrow(|s| s.is_empty()));
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn relative() {
        let path = path("relative");
        let file = |access| KeyedFile::new(Organization::Fixed, access, Vec::new(), 2, FileRules::default());
        let mut f = file(Access::Random);
        assert_eq!(f.open(&path, OpenMode::Output), OK);
        assert_eq!(f.write(b"cc", 2, Some(3)), (OK, Some(3)));
        assert_eq!(f.write(b"aa", 2, Some(1)), (OK, Some(1)));
        assert_eq!([f.write(b"aa", 2, Some(1)).0, f.write(b"aa", 2, Some(0)).0], [*b"22", *b"24"]);
        assert_eq!(f.close(), OK);
        assert_eq!(std::fs::read(&path).unwrap(), b"\x02\0\0\0\0\0\0\0aa\0\0\0\0\0\0\0\0\0\0\x02\0\0\0\0\0\0\0cc");
        let mut f = file(Access::Sequential);
        assert_eq!(f.open(&path, OpenMode::Both), OK);
        let mut area = [0; 2];
        assert_eq!(f.read_next(&mut area), (OK, 2, Some(1)));
        assert_eq!(f.read_next(&mut area), (OK, 2, Some(3)));
        assert_eq!([f.delete(&area, None), f.delete(&area, None)], [OK, *b"43"]);
        assert_eq!(f.close(), OK);
        assert_eq!(f.open(&path, OpenMode::Extend), OK);
        assert_eq!(f.write(b"bb", 2, None), (OK, Some(2)));
        assert_eq!(f.close(), OK);
        std::fs::remove_file(&path).unwrap();
    }

    /// VLR of IBM: READ gives 04 for records of other lengths than those of the program,
    /// in keyed files as in sequential ones.
    #[test]
    fn lengths_by_vlr() {
        let path = path("vlr");
        let file = |largest| KeyedFile::new(Organization::Varying, Access::Random, Vec::new(), largest, FileRules::default());
        let mut f = file(4);
        assert_eq!(f.open(&path, OpenMode::Output), OK);
        assert_eq!([f.write(b"ab", 2, Some(1)).0, f.write(b"abcd", 4, Some(2)).0], [OK, OK]);
        assert_eq!(f.close(), OK);
        let read = |fits| {
            let mut f = file(4).with_fits(fits);
            assert_eq!(f.open(&path, OpenMode::Input), OK);
            let mut area = *b"wxyz";
            let all = [1, 2].map(|n| f.read_key(&mut area, 0, Some(n)));
            assert_eq!(f.close(), OK);
            (all, area)
        };
        assert_eq!(read(Some((3, 4))), ([(*b"04", 2, Some(1)), (OK, 4, Some(2))], *b"abcd"));
        assert_eq!(read(Some((2, 3))).0.map(|r| r.0), [OK, *b"04"]);
        // Without VLR only those which are longer than the area, but a file with such
        // records cannot be opened.
        assert_eq!(read(None).0.map(|r| r.0), [OK, OK]);
        assert_eq!(file(3).open(&path, OpenMode::Input), *b"39");
        std::fs::remove_file(&path).unwrap();
    }

    /// As cobc 3.2 has it: what is deleted leaves its room in the file.
    #[test]
    fn room_for_records() {
        let path = path("room");
        let rules = FileRules { keeps_rest_of_area: true, has_gnucobol_statuses: true, ..FileRules::default() };
        let file = |access| KeyedFile::new(Organization::Fixed, access, Vec::new(), 2, rules);
        let mut f = file(Access::Dynamic);
        f.open(&path, OpenMode::Output);
        assert_eq!([f.write(b"aa", 2, Some(1)).0, f.write(b"cc", 2, Some(3)).0], [OK, OK]);
        f.close();
        f.open(&path, OpenMode::Both);
        // The second one was never there.
        assert_eq!([3, 3, 2, 4, 0].map(|n| f.delete(b"??", Some(n))), [OK, OK, OK, *b"23", *b"24"]);
        assert_eq!([3, 4, 0].map(|n| f.rewrite(b"xx", 2, Some(n))), [OK, *b"23", *b"24"]);
        assert_eq!(f.read_key(&mut [0; 2], 0, Some(3)).0, *b"23");
        f.close();
        let mut f = file(Access::Sequential);
        f.open(&path, OpenMode::Extend);
        assert_eq!(f.write(b"dd", 2, None), (OK, Some(4)));
        f.close();
        std::fs::remove_file(&path).unwrap();
    }

    /// NOKEYCHECK of Micro Focus (HRCDRHCDIR3Z): where the keys of the program do not match the records, the OPEN
    /// which gives 39 with KEYCHECK is refused, as the page does not tell what other I/O does; where they match, or
    /// the 39 is not for the keys, nothing changes.
    #[test]
    fn unchecked_keys_hrcdrhcdir3z() {
        let path = path("unchecked-keys");
        let file = |place, unchecked| {
            KeyedFile::new(Organization::Fixed, Access::Dynamic, vec![Key { place, duplicates: false, sparse: None, more: Vec::new() }], 3, FileRules::default())
                .without_key_check(unchecked)
        };
        let mut f = file(0..2, false);
        assert_eq!(f.open(&path, OpenMode::Output), OK);
        assert_eq!([f.write(b"aaX", 3, None).0, f.write(b"bbX", 3, None).0], [OK, OK]);
        assert_eq!(f.close(), OK);
        // The key in the third byte has the same value twice.
        let mut checked = file(2..3, false);
        assert_eq!((checked.open(&path, OpenMode::Input), checked.refused_open("F")), (*b"39", None));
        let mut unchecked = file(2..3, true);
        assert_eq!(unchecked.open(&path, OpenMode::Input), *b"39");
        let r = unchecked.refused_open("F").unwrap();
        assert!(r.starts_with(&unchecked_keys_text("F")) && r.contains("URR055"), "{r}");
        assert!(unchecked_keys_text("F").ends_with("(HRCDRHCDIR3Z)"));
        // Keys which match: as with KEYCHECK.
        let mut matching = file(0..2, true);
        assert_eq!(matching.open(&path, OpenMode::Input), OK);
        assert_eq!(matching.close(), OK);
        // A 39 which is not for the keys: a record cut short.
        let content = std::fs::read(&path).unwrap();
        std::fs::write(&path, &content[..content.len() - 1]).unwrap();
        let mut cut = file(0..2, true);
        assert_eq!((cut.open(&path, OpenMode::Input), cut.refused_open("F")), (*b"39", None));
        std::fs::remove_file(&path).unwrap();
    }

    /// isam_open_key_check FALSE of COBOL 3.2, its default, with which the keys are not verified at OPEN (ch 26, p. 19
    /// of the System Reference Vol 2, B2433-90046: BB243390046.15153/19): an OPEN which would give 39 as the keys do not
    /// match is refused, with why, for 3.2 and for level 10 alone; with TRUE (none) it gives 39 (Language Reference of
    /// 3.2, pp. 58, 80 and 85).
    #[test]
    fn unchecked_keys_of_cobol_3_2_bb243390046_15153_19() {
        let path = path("unchecked-keys-32");
        let file = |place, why| {
            KeyedFile::new(Organization::Fixed, Access::Dynamic, vec![Key { place, duplicates: false, sparse: None, more: Vec::new() }], 3, FileRules::default())
                .unchecked_by(why)
        };
        let mut f = file(0..2, None);
        assert_eq!(f.open(&path, OpenMode::Output), OK);
        assert_eq!([f.write(b"aaX", 3, None).0, f.write(b"bbX", 3, None).0], [OK, OK]);
        assert_eq!(f.close(), OK);
        let mut checked = file(2..3, None);
        assert_eq!((checked.open(&path, OpenMode::Input), checked.refused_open("F")), (*b"39", None));
        for (why, text) in [
            (Unchecked::Cobol32, unchecked_keys_of_cobol_32_text("F", false)),
            (Unchecked::Level10, unchecked_keys_of_cobol_32_text("F", true)),
            (Unchecked::NotRead(false), unchecked_keys_not_read_text("F", false)),
            (Unchecked::NotRead(true), unchecked_keys_not_read_text("F", true)),
        ] {
            let mut unchecked = file(2..3, Some(why));
            assert_eq!(unchecked.open(&path, OpenMode::Input), *b"39");
            let r = unchecked.refused_open("F").unwrap();
            // Only 3.2 with isam_open_key_check FALSE is the point URR054; the others are plain refusals.
            assert!(r.starts_with(&text) && r.contains("URR054") == (why == Unchecked::Cobol32) && !r.contains("URR055"), "{r}");
            let mut matching = file(0..2, Some(why));
            assert_eq!(matching.open(&path, OpenMode::Input), OK);
            assert_eq!(matching.close(), OK);
        }
        assert!(unchecked_keys_of_cobol_32_text("F", false).contains("isam_open_key_check is FALSE") && unchecked_keys_of_cobol_32_text("F", false).contains("BB243390046.15153/19"));
        assert!(unchecked_keys_of_cobol_32_text("F", true).contains("name the product, as MF:COBOL-3.2 or MF:OC-4.1"));
        // Read by a later level, whatever the file sets: not "FALSE, its default".
        assert!(unchecked_keys_not_read_text("F", false).contains("read by the rules of a later level") && !unchecked_keys_not_read_text("F", false).contains("its default"));
        std::fs::remove_file(&path).unwrap();
    }

    /// NOKEYCHECK lets a program name only some of the alternate keys of a file (mgfile of Server Express 4.0 SP2;
    /// HRCDRHCDIR3Z). A file which keeps an order of its records for the others is not read without them, so that OPEN
    /// is refused; with KEYCHECK it gives 39.
    #[test]
    fn unchecked_keys_of_a_subset_hrcdrhcdir3z() {
        let path = path("unchecked-subset");
        let rules = FileRules { keeps_rest_of_area: true, writes_without_line: true, has_gnucobol_statuses: true, ..FileRules::default() };
        let key = |place| Key { place, duplicates: true, sparse: None, more: Vec::new() };
        let all = vec![Key { place: 0..1, duplicates: false, sparse: None, more: Vec::new() }, key(1..2), key(2..3)];
        let mut f = KeyedFile::new(Organization::Fixed, Access::Dynamic, all, 3, rules);
        f.open(&path, OpenMode::Output);
        for record in [b"cxx", b"axx", b"bxx"] {
            assert_eq!(f.write(record, 3, None).0, OK);
        }
        f.close();
        f.open(&path, OpenMode::Both);
        f.rewrite(b"c?x", 3, None);
        f.rewrite(b"cxx", 3, None);
        f.close();
        assert!(std::fs::read(&path).unwrap().starts_with(ORDERS));
        let primary = |unchecked| KeyedFile::new(Organization::Fixed, Access::Dynamic, vec![Key { place: 0..1, duplicates: false, sparse: None, more: Vec::new() }], 3, rules).without_key_check(unchecked);
        let mut checked = primary(false);
        assert_eq!((checked.open(&path, OpenMode::Input), checked.refused_open("F")), (*b"39", None));
        let mut unchecked = primary(true);
        assert_eq!(unchecked.open(&path, OpenMode::Input), *b"39");
        let r = unchecked.refused_open("F").unwrap();
        assert!(r.starts_with(&unchecked_keys_text("F")) && r.contains("URR055"), "{r}");
        std::fs::remove_file(&path).unwrap();
    }
}
