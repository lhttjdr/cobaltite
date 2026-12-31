//! [MF] Two files of a run unit which are open at once on one path.
//!
//! "Before access to a shared file is allowed through an OPEN statement, the sharing mode and the open mode must be allowed
//! by all other file connectors that are currently associated with the file", also those "within the same run unit", and the
//! conflict "can exist regardless of the location of the file connector" (Sharing Mode, HRLHLHCPRO01U019 of Visual COBOL 2.3
//! Update 2; lrcpro of Net Express 3.0 and Server Express 1.0 on). Which modes go together is Table 14-3 of OPEN
//! (HRLHLHPDFA07; lrpdfa). The first of these which is there tells how a file is shared (BKFHFHSHAFS002, HRLHLHCPRO01U019): SHARING
//! of the OPEN, SHARING of the SELECT, WITH LOCK of the OPEN (no other), LOCK MODE IS EXCLUSIVE (no other), LOCK MODE IS MANUAL or
//! AUTOMATIC (all). Files which go together then lock single records: [`crate::record_locks`]. Without them INPUT is shared with
//! those who only read, and OUTPUT, I-O and EXTEND with nobody. AUTOLOCK, and FILESHARE with it, share
//! INPUT, I-O and EXTEND with all (HRCDRHCDIR1F, HRCDRHCDIR36). So does LOCKING of the directive MS for relative and indexed
//! files, which locks records unless it is EXCLUSIVE, and is AUTOMATIC without the clause (HRLHLHDMSO01U913). EXCLUSIVE, where it is written, is
//! for no other, as LOCK MODE IS EXCLUSIVE (HRLHLHPDF61F), but for line sequential files (HRLHLHPDF61FU904). The OPEN which is not allowed has the file status 9/065
//! (BKFHFHSHAFS012), and nothing happens to the file. The processes of a run, those of the service groups of OpenTP1, are on the
//! same thread and in the same list: for them the rule is the same (HRLHLHCPRO01U019).
//!
//! Two sequential files need locks for records only where one of them is a record sequential file open I-O: "Record sequential files opened for
//! INPUT can be shared between run units but records cannot be locked", EXTEND with AUTOLOCK has "No lock", and in a line sequential file "records
//! cannot be locked" in any mode (10.1.6.5.3, 10.1.6.5.4 and Tables 10-5 and 10-6 of lrpdf6, Server Express 2.0; HRLHLHPDF611, BKFHFHSHAFS003). What
//! they have together is [`Together`].
//!
//! Between separate runs the rule is that one too. A file is locked for it by [`crate::run_lock`] from its
//! OPEN to its CLOSE, together with others for INPUT, else alone ([`OnePath::take`]). Sequential files are open together as the table has it, and
//! tell each other by [`crate::run_records`] how they have it open and which records are locked. Here all versions agree: files opened OUTPUT,
//! I-O or EXTEND are exclusive by default in COBOL 3.2 too (its release notes, main.1), which always looked at the requests of
//! another run unit ("Detection of multiple OPENs", changes.1), and in Object COBOL 4.1, with 9/065 (6.2.1 and 6.2.2 of fhmusr).
//!
//! A file which is open OUTPUT, or a relative or indexed one which is open EXTEND, is always exclusive by a general rule of OPEN, while
//! the table lets others have it with SHARING WITH ALL OTHER or READ ONLY (HRLHLHPDFA07): where the two differ it is the point UFI025.
//!
//! COBOL 3.2 and Object COBOL 4.1 do not look at the files of the same run unit on UNIX unless the run-time tunable
//! `same_proc_excl_detection` is TRUE, and no page tells what each of two such files then sees of the other: UFI024.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashSet};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

use cobaltite_rules::unspecified::{Decision, Policy, Refusal};
use serde::{Deserialize, Serialize};

use crate::files::{OpenMode, Organization};
use crate::keyed::{Key, Records};
use crate::record_locks::{doubted, found_in_a_run, run_unit, Locks, RecordLocks, Table};
use crate::run_lock::{self, Alone, RunLock};
use crate::run_records::{self, Area, Description, Member, RunRecords, SideState, Turn};

/// How a file is shared other than by its mode alone. Who shares it with those who write too needs a lock for each record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Shares {
    /// AUTOLOCK or FILESHARE.
    Directive,
    /// LOCKING IS MANUAL or AUTOMATIC of a relative or indexed file with MS.
    Records,
    /// LOCK MODE IS MANUAL or AUTOMATIC (HRLHLHPDF209), or the directive RM, which sets it (HRCDRHCDIR5R).
    LockMode,
    /// LOCK MODE IS EXCLUSIVE, LOCKING IS EXCLUSIVE of MS, OPEN WITH LOCK or SHARING WITH NO OTHER.
    NoOther,
    /// SHARING WITH READ ONLY.
    ReadOnly,
    /// SHARING WITH ALL OTHER.
    AllOther,
}

/// How the OPEN itself shares the file, in place of what the SELECT tells: LOCKING with MS (HRLHLHDMSO01U914), or SHARING or WITH LOCK
/// (HRLHLHPDFA07).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locking {
    /// LOCKING IS EXCLUSIVE or NO LOCKING of a line sequential file: by its mode alone.
    Exclusive,
    /// MANUAL or AUTOMATIC.
    Records { is_manual: bool },
    /// SHARING WITH NO OTHER, WITH LOCK, or LOCKING IS EXCLUSIVE and NO LOCKING of a file which is not line sequential.
    NoOther,
    /// SHARING WITH READ ONLY.
    ReadOnly,
    /// SHARING WITH ALL OTHER.
    AllOther,
}

/// How a file of a program is shared.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OnePath {
    /// The version is one whose pages tell that the files of the same run unit are looked at.
    pub is_told: bool,
    /// `None`: by its mode alone. More than one for an EXTERNAL file whose programs, of those which were called, differ in it.
    pub shares: Vec<Option<Shares>>,
    /// How it locks its records, if it is not line sequential and locks for records are done: then two files can have the path open which need
    /// them. None where they are not: such an OPEN is refused. More than one for an EXTERNAL file whose programs differ in it.
    #[serde(default)]
    pub locks: Vec<RecordLocks>,
    /// It is line sequential: its records are never locked.
    #[serde(default)]
    pub is_lines: bool,
    /// That of the program, for UFI024, UFI025 and UFI033.
    pub policy: Policy,
}

/// With whom a file is shared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sharing {
    NoOther,
    ReadOnly,
    AllOther,
}

/// By the list of BKFHFHSHAFS002. Files opened OUTPUT, and relative and indexed ones opened EXTEND, are always exclusive
/// (HRLHLHPDFA07).
fn sharing(mode: OpenMode, shares: Option<Shares>, is_keyed: bool) -> Sharing {
    match mode {
        OpenMode::Output => Sharing::NoOther,
        OpenMode::Extend if is_keyed => Sharing::NoOther,
        _ => written(mode, shares, is_keyed),
    }
}

/// The same without that rule for a file with SHARING, whose words Table 14-3 has for each mode (UFI025).
fn written(mode: OpenMode, shares: Option<Shares>, is_keyed: bool) -> Sharing {
    match (shares, mode) {
        (Some(Shares::NoOther), _) => Sharing::NoOther,
        (Some(Shares::ReadOnly), _) => Sharing::ReadOnly,
        (Some(Shares::AllOther), _) => Sharing::AllOther,
        (_, OpenMode::Output) => Sharing::NoOther,
        (_, OpenMode::Extend) if is_keyed => Sharing::NoOther,
        (Some(Shares::Directive | Shares::Records | Shares::LockMode), _) => Sharing::AllOther,
        (None, OpenMode::Input) => Sharing::ReadOnly,
        (None, OpenMode::Both | OpenMode::Extend) => Sharing::NoOther,
    }
}

/// Table 14-3: whether an OPEN is normal while another one has the file.
fn is_normal(new: (OpenMode, Sharing), other: (OpenMode, Sharing)) -> bool {
    let allows = |sharing, mode| match sharing {
        Sharing::NoOther => false,
        Sharing::ReadOnly => mode == OpenMode::Input,
        Sharing::AllOther => true,
    };
    new.0 != OpenMode::Output && allows(new.1, other.0) && allows(other.1, new.0)
}

/// An open file, or one to be opened: its mode, how it is shared, and whether it is relative or indexed.
type Opening = (OpenMode, Option<Shares>, bool);

/// What the pages tell of an OPEN while another one has the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    /// Both can have it.
    Normal,
    /// The status is 9/065.
    Locked,
    /// UFI025.
    Unsettled,
}

fn verdict(new: Opening, other: Opening) -> Verdict {
    let general = |(mode, shares, is_keyed): Opening| (mode, sharing(mode, shares, is_keyed));
    let by_table = |(mode, shares, is_keyed): Opening| (mode, written(mode, shares, is_keyed));
    match (is_normal(general(new), general(other)), is_normal(by_table(new), by_table(other))) {
        (true, true) => Verdict::Normal,
        (false, false) => Verdict::Locked,
        _ => Verdict::Unsettled,
    }
}

/// Whether another OPEN than INPUT beside INPUT can go together with this one, for some way in which that one shares the file.
/// `is_settled`: the general rule alone counts, which is the value of UFI025, and not the words of SHARING.
fn can_be_shared((mode, shares, is_keyed): Opening, is_settled: bool) -> bool {
    let is = |s| s == Sharing::AllOther || s == Sharing::ReadOnly && mode != OpenMode::Input;
    is(sharing(mode, shares, is_keyed)) || !is_settled && is(written(mode, shares, is_keyed))
}

/// How a sequential file has its records on the disk, as far as two which are open together have to agree in it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Layout {
    pub(crate) organization: Organization,
    pub(crate) largest: usize,
}

impl Layout {
    /// Records without their length are found by that of the description.
    fn is_as(self, other: Layout) -> bool {
        self.organization == other.organization && (self.organization != Organization::Fixed || self.largest == other.largest)
    }

    /// The same number for those which agree, by which another run tells it.
    fn number(self) -> u64 {
        let other = match self.organization {
            Organization::Fixed => return self.largest as u64,
            Organization::Varying => 1,
            Organization::Counted => 2,
            Organization::Headed => 3,
            Organization::Lines => 4,
            Organization::Print => 5,
            Organization::LineAdvancing => 6,
        };
        (1 << 32) + other
    }
}

/// How a relative or indexed file describes its records, as far as two runs which have it open together must agree.
#[derive(Clone, Debug)]
pub(crate) struct KeyedLayout {
    pub(crate) is_relative: bool,
    pub(crate) organization: Organization,
    pub(crate) largest: usize,
    pub(crate) keys: Vec<Key>,
}

impl KeyedLayout {
    pub(crate) fn description(&self) -> Description {
        let kind = match () {
            _ if self.is_relative => 0,
            _ if self.organization == Organization::Fixed => 1,
            _ if self.organization == Organization::Varying => 2,
            _ if self.organization == Organization::Counted => 3,
            _ => 4,
        };
        let part = |p: &std::ops::Range<usize>| (p.start as u64, p.end as u64);
        let keys = self.keys.iter().map(|k| run_records::KeyPlace { place: part(&k.place), duplicates: k.duplicates, sparse: k.sparse, more: k.more.iter().map(part).collect() });
        let keys = keys.collect();
        Description { kind, largest: self.largest as u64, keys }
    }

    pub(crate) fn number(&self) -> u64 {
        self.description().number()
    }
}

/// What the sequential files have together which are open on one path in this run.
#[derive(Debug, Default)]
pub(crate) struct Together {
    /// The locks for their records, by where these start in the file.
    pub(crate) locks: RefCell<Table>,
    /// How many records were replaced. Who reads can have the old ones in its buffer.
    pub(crate) replaced: Cell<u64>,
    /// What each of them has with other runs, if these can have it open too: more than one for hard links.
    runs: RefCell<Vec<Rc<RunRecords>>>,
    /// A relative or indexed file: its locks are kept by [`crate::keyed`], not here.
    is_keyed: bool,
}

/// What keeps other runs from a file. Files of this run which are open on one path have it together.
#[derive(Debug)]
pub(crate) struct Lease {
    /// That it is open, for the other runs which can have a sequential file too. It goes first.
    member: Option<Member>,
    /// That this file needs the lock for this run alone. It goes before the lock.
    alone: Option<Alone>,
    lock: Rc<RunLock>,
    /// Beside the lock while the file can be open together with one which writes ([`can_be_shared`]): it tells another run which is shared in that way,
    /// and finds the lock taken, that both could have the file open.
    shared: Option<Rc<RunLock>>,
    /// Of this file alone: what tells the other group of sequential files that it is open, see [`marked`].
    mark: Option<Rc<RunLock>>,
    /// For a file with several names: what tells the runs which open it by another one, see [`OnePath::apart_by_names`].
    names: Option<Rc<RunLock>>,
}

impl Lease {
    /// What the file has together with other runs.
    pub(crate) fn runs(&self) -> Option<Rc<RunRecords>> {
        self.member.as_ref().map(|m| m.runs.clone())
    }

    /// The run has the file alone until its last file is closed, if it has it so: [MF] after an OPEN which went well.
    pub(crate) fn stays_alone(&self) {
        if let Some(alone) = &self.alone {
            alone.stays();
        }
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        // This one and its `alone` have the lock, and nobody else of the run: it goes now, and is not given to others before.
        if Rc::strong_count(&self.lock) <= 2 {
            self.stays_alone();
        }
    }
}

/// What [`OnePath::take`] gives.
pub(crate) enum Elsewhere {
    /// The OPEN goes on, and other runs are kept from the file while this is there. None for what is no regular file.
    Free(Option<Rc<Lease>>),
    /// The OPEN goes on, but no lock can be had, for the reason of the second at the place of the first: see [`warn_unlocked`].
    Unlocked(PathBuf, std::io::Error),
    /// The OPEN goes on with the lock, which I-O of records has alone then, but without what the runs tell each other of the records, for the reason of the
    /// third at the place of the second: see [`warn_without_records`].
    WithoutRecords(Rc<Lease>, PathBuf, std::io::Error),
    /// Another run has it so that the status is 9/065.
    Locked,
}

/// What the names of the files with the locks have after that of the data.
pub(crate) const LOCK: &str = ".cobaltite-lock";
const SHARED: &str = ".cobaltite-shared";
/// Sequential files which write and which others can have open too.
const WRITES: &str = ".cobaltite-writes";
/// Sequential files for INPUT beside which nobody can write.
const READS: &str = ".cobaltite-reads";
/// Files which write and share only with readers: nobody who writes may be there, nor a reader which shares only with readers.
const FOR_READERS: &str = ".cobaltite-for-readers";
/// What the runs tell each other which have a sequential file open together, and the changes of relative and indexed files, see
/// [`crate::run_records`].
pub(crate) const RECORDS: &str = ".cobaltite-records";
/// Who has the lock on this one makes one of the other two and then looks for the other one.
const GATE: &str = ".cobaltite-gate";
/// Where the runs tell each other of a file with several names, hard links, as no folder is that of all of them. It is the same for each user, other
/// than that for temporary files, which a variable can move.
pub(crate) const OF_NAMES: &str = "/var/tmp";
/// How often it is waited for. It is given back at once, unless the system stops the run which has it; then the others go on without it.
const TRIES_OF_GATE: usize = 100;

/// What the run knows of the length of a relative or indexed file which it has open: that of the description which opened it first, or made it anew last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FileLength {
    pub(crate) largest: usize,
    /// Records of several lengths, which only an indexed file tells apart.
    pub(crate) is_varying: bool,
    /// The name of the file of the program whose description that is.
    pub(crate) by: String,
    /// That one was opened OUTPUT.
    pub(crate) is_made: bool,
}

struct Holder {
    id: u64,
    /// The run unit which opened it, [`run_unit`].
    unit: usize,
    name: String,
    path: PathBuf,
    mode: OpenMode,
    shares: Vec<Option<Shares>>,
    locks: Vec<RecordLocks>,
    is_told: bool,
    /// Where a relative or indexed file has its records, and the locks for them. None for a sequential one.
    records: Option<Records>,
    /// None for a sequential one.
    length: Option<FileLength>,
    /// None for a relative or indexed one.
    layout: Option<Layout>,
    together: Rc<Together>,
    lease: Option<Rc<Lease>>,
}

impl Holder {
    /// The file, for messages.
    fn whose(&self) -> String {
        match self.unit == run_unit() {
            true => format!("the file {} of the same run unit", self.name),
            false => format!("the file {} of another process of the run, a run unit of its own,", self.name),
        }
    }

    /// What the pages tell of the OPEN `new` while this one has the file, for each way in which this one can share it.
    fn verdicts(&self, new: Opening) -> impl Iterator<Item = Verdict> + '_ {
        self.shares.iter().map(move |&theirs| verdict(new, (self.mode, theirs, self.layout.is_none())))
    }

    /// Why the pages do not tell what this file, or the one which `mode` and `locks` are of, locks: `None` if they do.
    fn unsettled_locks(&self, mode: OpenMode, locks: &[RecordLocks]) -> Option<Unsettled> {
        if self.locks.len() > 1 || locks.len() > 1 {
            return Some(Unsettled::Programs);
        }
        let is_unknown = |mode, locks: &[RecordLocks]| mode == OpenMode::Both && locks.iter().any(|l| l.by == Locks::Unknown);
        (is_unknown(self.mode, &self.locks) || is_unknown(mode, locks)).then_some(Unsettled::NoLockMode)
    }
}

/// The length by which the run has the file at `path` open, if the description `new` of another OPEN of it, in `mode`, has another one, whatever the two modes are, but for
/// OPEN OUTPUT beside files which only read, which makes the file anew (Enterprise COBOL 6.5 Programming Guide, p. 207: "Maximum record size", "Record type"; X3.23-1985,
/// VIII-4, IX-5, XVII-75). Of GnuCOBOL two indexed files which both have records of several lengths go on, as with cobc 3.2.
pub(crate) fn described_otherwise(path: &Path, new: &Records, mode: OpenMode, is_gnucobol: bool) -> Option<FileLength> {
    OPEN.with_borrow(|open| {
        let same = || open.all.iter().filter(|h| h.records.is_some_and(|r| r.is_relative == new.is_relative) && is_same(&h.path, path) == Some(true));
        if mode == OpenMode::Output && same().all(|h| h.mode == OpenMode::Input) {
            return None;
        }
        let differs = |l: &&FileLength| {
            let is_other_type = !new.is_relative && l.is_varying != new.is_varying;
            let goes_on = is_gnucobol && !new.is_relative && l.is_varying && new.is_varying;
            (l.largest != new.largest || is_other_type) && !goes_on
        };
        same().filter_map(|h| h.length.as_ref()).filter(differs).next_back().cloned()
    })
}

/// The message of GnuCOBOL for [`described_otherwise`]: `theirs` is what the file has, `new` the description of the file `name` whose OPEN ends the run.
pub(crate) fn other_length_text(name: &str, path: &Path, mode: OpenMode, new: &Records, theirs: &FileLength) -> String {
    let is_relative = new.is_relative;
    let with = |largest: usize, is_varying: bool| match () {
        _ if is_relative => format!("with a longest record of {largest} characters"),
        _ if is_varying => format!("with records of several lengths, up to {largest} characters"),
        _ => format!("with records of {largest} characters"),
    };
    let by = &theirs.by;
    let has = if theirs.is_made { format!("made anew by the file {by}") } else { format!("by the file {by}") };
    let has = if theirs.is_made { format!(", {has}") } else { format!(" {has}") };
    let what = match is_relative {
        true => "cobc 3.2 opens it too, and each of the two then reads and writes parts of the records of the other one",
        false => "cobc 3.2 opens it too, as its file has the length of each record, which the file here does not have for records of one length",
    };
    let records = if is_relative { "longest record" } else { "records" };
    let remedy = match () {
        _ if theirs.is_made => format!("Open it by a description with the {records} of the file {by}"),
        _ => {
            let another = if is_relative { "another one" } else { "others" };
            format!("Give both files the {records} with which the data file was made. To use {another}, copy the records into a new file first")
        }
    };
    format!(
        "not supported: OPEN {} of the file {name} ({}) {}, while the run has it open{has} {}: {what}. The file was not opened. {remedy}",
        shown(mode),
        path.display(),
        with(new.largest, new.is_varying),
        with(theirs.largest, theirs.is_varying)
    )
}

/// Why it is not known what a file locks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unsettled {
    /// The programs which have an EXTERNAL file differ in it.
    Programs,
    /// UFI033.
    NoLockMode,
}

/// After the place: why two files are not open together.
const LAYOUTS_DIFFER: &str = "and the two do not describe its records in the same way, in the ORGANIZATION, in whether their length varies, or in the length which all \
                              have: both can have it open (HRLHLHPDFA07), which is not done here then";

fn without_locks(refused: &str) -> String {
    format!(
        "{refused}: with AUTOLOCK, FILESHARE, MS, RM, LOCK MODE or SHARING both may have it open \
         (HRCDRHCDIR1F, HRCDRHCDIR36, HRLHLHDMSO01U913, HRCDRHCDIR5R, HRLHLHPDF209, HRLHLHCPRO01U019; HRLHLHPDFA07), with locks for each record, which are not done here; the file was not opened"
    )
}

fn programs_differ(name: &str) -> String {
    format!(
        "AUTOLOCK, FILESHARE, RM, MS, WRITELOCK, DETECTLOCK, RETRYLOCK or the LOCKING or LOCK MODE clause is not the same in the programs which have \
         the EXTERNAL file {name}, and no page tells by which of them its records are locked (HRLHLHPDF409, HRLHLHPDF209)"
    )
}

#[derive(Default)]
struct Holders {
    last: u64,
    all: Vec<Holder>,
}

thread_local! {
    /// The files which are open. A run is on one thread.
    static OPEN: RefCell<Holders> = RefCell::default();
    static CLOSED_WITH_LOCK: RefCell<Vec<Rc<(usize, PathBuf)>>> = RefCell::default();
    /// Where no lock could be had: it is not waited for again there at each OPEN.
    static UNAVAILABLE: RefCell<HashSet<PathBuf>> = RefCell::default();
    /// Those of them which were told. An OPEN INPUT is not, so that a later one which writes still is.
    static WARNED: RefCell<HashSet<PathBuf>> = RefCell::default();
}

/// Tells, once for each file, that the file `name` at `path` is open without a lock, so that nothing gets lost silently. A program which
/// has the file for itself does not have to end for that.
pub(crate) fn warn_unlocked(name: &str, path: &Path, place: PathBuf, why: &std::io::Error) {
    let text = format!(
        "warning: other runs are not kept from the file {name} ({}) while it is open, so what one of them writes can be lost: no lock can be had at {}: {why}",
        path.display(),
        place.display()
    );
    if WARNED.with_borrow_mut(|warned| warned.insert(place)) {
        eprintln!("{text}");
    }
}

/// The same where only the locks for records are missing: `is_alone` tells that no other run can have the file meanwhile.
pub(crate) fn warn_without_records(name: &str, path: &Path, is_alone: bool, place: PathBuf, why: &std::io::Error) {
    let what = if is_alone {
        format!("no other run can have the file {name} ({}) open until it is closed", path.display())
    } else {
        format!("the file {name} ({}) is open without the locks between runs, so a READ can give a part of a record which another run writes, or an old one", path.display())
    };
    let text = format!("warning: {what}: no locks for records can be had at {}: {why}", place.display());
    if WARNED.with_borrow_mut(|warned| warned.insert(place)) {
        eprintln!("{text}");
    }
}

/// Whether a COBOL OPEN has the file at `path` in this run: for the routines for byte-stream files.
pub(crate) fn is_open(path: &Path) -> bool {
    OPEN.with_borrow(|open| open.all.iter().any(|h| is_same(&h.path, path) != Some(false)))
}

/// Tells, once for each file, if something else has the name of the file of changes beside the relative or indexed file `name`. Where the file
/// is shared [`warn_without_records`] tells more.
pub(crate) fn warn_foreign(name: &str, path: &Path) {
    let place = run_lock::beside(path, RECORDS);
    if !run_records::is_foreign(&place) {
        return;
    }
    let text = format!("warning: {}, beside the file {name} ({}), is not a file of changes of Cobaltite, and stays as it is", place.display(), path.display());
    if WARNED.with_borrow_mut(|warned| warned.insert(place)) {
        eprintln!("{text}");
    }
}

/// Before OPEN of a file of any dialect: `Err` if changes beside it cannot be read by this program: a file which this run may not read, one of a
/// later version, changes of relative or indexed files which are not in the data yet and which it cannot apply (`can_apply`: a program of Micro
/// Focus which will read them), or a data file which fits neither of the states the changes name. `mode` OUTPUT of a relative or indexed file
/// discards changes of this version which are there: it empties the file.
pub(crate) fn refused_by_side_file(name: &str, path: &Path, mode: OpenMode, is_keyed: bool, can_apply: bool) -> Result<(), String> {
    if path.as_os_str().is_empty() || path.is_dir() {
        return Ok(());
    }
    if crate::byte_files::has_open(path) {
        // "You must not use byte-stream I/O and COBOL I/O on the same file" (fhbyte of Server Express 2.0); no value is recorded.
        let place = format!("not supported: OPEN {} of the file {name} ({}), which a routine for byte-stream files has open in this run", shown(mode), path.display());
        crate::running::decide("UCA056", &Policy::default()).noted().map_err(|r| r.with(&place))?;
    }
    let place = run_lock::beside(path, RECORDS);
    let why = match unreadable_text(&place) {
        Some(why) => Some(why),
        // The program reads the header and the entries of the side file itself, with the data it reads at OPEN.
        None if is_keyed && can_apply => run_records::is_of_later_version(&place).then(|| state_text(SideState::Later, &place)).flatten(),
        None => match run_records::side_state(&place, path) {
            SideState::Differs | SideState::Pending if is_keyed && mode == OpenMode::Output => None,
            state => state_text(state, &place),
        },
    };
    match why {
        Some(why) => Err(format!("not supported: OPEN {} of the file {name} ({}): {why}", shown(mode), path.display())),
        None => Ok(()),
    }
}

/// Why the data file `path` cannot be used by a program which reads it without a file of COBOL and applies no changes: see [`refused_by_side_file`].
pub fn changes_beside(path: &Path) -> Option<String> {
    let place = run_lock::beside(path, RECORDS);
    unreadable_text(&place).or_else(|| state_text(run_records::side_state(&place, path), &place))
}

fn unreadable_text(place: &Path) -> Option<String> {
    run_records::unreadable(place).map(|e| format!("{} cannot be read, and it can have changes which are not in the file yet: {e}", place.display()))
}

fn state_text(state: SideState, place: &Path) -> Option<String> {
    let place = place.display();
    Some(match state {
        SideState::Current => return None,
        SideState::Later => format!("{place} is of a later version of Cobaltite and can have changes which are not in the file yet, so only that version can open it"),
        SideState::Differs => format!("the data file does not have the length and checksum which it had when the changes in {place} were written, so they cannot be applied"),
        SideState::Broken => format!("the changes in {place} cannot be read: a full entry has a wrong checksum, or the bytes are not entries"),
        SideState::Pending => format!("{place} has changes of Micro Focus programs which are not in the data file yet, and this program cannot apply them"),
    })
}

/// Before a routine of Micro Focus has the file at `path` whole or its bytes: what to say if a run which was ended has left changes beside it
/// which are not in it, as [`refused_by_side_file`] for OPEN. `is_alone`: this run has the lock on the file alone and changes it. What is beside
/// it and is in the data already goes then, as the data will no longer fit it.
pub(crate) fn left_beside(path: &Path, is_alone: bool) -> Option<String> {
    let place = run_lock::beside(path, RECORDS);
    if let Some(why) = unreadable_text(&place) {
        return Some(format!("of the file {}: {why}; nothing was changed", path.display()));
    }
    let why = match run_records::side_state(&place, path) {
        SideState::Current => {
            if is_alone && run_records::is_side_file(&place) {
                let _ = std::fs::remove_file(&place);
            }
            return None;
        }
        SideState::Pending => "has changes of Micro Focus programs which are not in the data file yet",
        SideState::Later => "is of a later version of Cobaltite and can have changes which are not in the file yet",
        SideState::Differs => "has changes for a data file of another length or checksum, so it is not known whether they are in it",
        SideState::Broken => "has changes which cannot be read",
    };
    Some(format!("of the file {}: {} {why}; nothing was changed", path.display(), place.display()))
}

/// The mark of one which reads and lets nobody write, see [`marked`]. `Err`: another run writes.
pub(crate) fn mark_of_reader(path: &Path) -> Result<Option<Rc<RunLock>>, ()> {
    marked(path, READS, false, &[WRITES, FOR_READERS])
}

/// Why two relative or indexed files of different records cannot be open together between runs.
const KEYED_LAYOUTS_DIFFER: &str = "and the two do not describe its records in the same way, in the keys, in the record length, or in whether it is relative or indexed: both can have it open (HRLHLHPDFA07), which is not done here then";

/// Why a run which has changes in the side file reads what is there cannot be used by this program.
pub(crate) fn differing_state_text(name: &str, path: &Path, mode: OpenMode, side: &Path) -> String {
    format!(
        "not supported: OPEN {} of the file {name} ({}): the data file does not have the length and checksum which it had when the changes in {} were written, so they cannot be applied",
        shown(mode),
        path.display(),
        side.display()
    )
}

/// Why a side file with a header of another description cannot be used.
pub(crate) fn header_differs_text(name: &str, path: &Path, mode: OpenMode, side: &Path) -> String {
    format!("not supported: OPEN {} of the file {name} ({}): {} describes the records in another way, {KEYED_LAYOUTS_DIFFER}", shown(mode), path.display(), side.display())
}

/// Who has a record locked.
pub(crate) enum LockedBy {
    Nobody,
    /// Another file of this run.
    File,
    /// Another run, which can free it meanwhile.
    Run,
    /// That is not known, of another file or (`true`) of another run.
    Unknown(Refusal, bool),
}

/// While this is there the file is open. The last one is what a sequential file has with other runs.
#[derive(Debug)]
pub(crate) struct Held(u64, Rc<Together>, Option<Rc<RunRecords>>);

impl Held {
    /// Who has the locks for records.
    pub(crate) fn id(&self) -> u64 {
        self.0
    }

    /// What a sequential file has with the others on its path.
    pub(crate) fn together(&self) -> &Together {
        &self.1
    }

    /// What the file has with other runs, if it can have it open with them.
    pub(crate) fn runs(&self) -> Option<Rc<RunRecords>> {
        self.2.clone()
    }

    /// Whether the record of a sequential file which starts at `at` is locked by another file, of this run or of another one.
    pub(crate) fn is_locked(&self, at: u64, policy: &Policy) -> std::io::Result<LockedBy> {
        let key = at.to_be_bytes();
        let (had, found) = {
            let mut table = self.1.locks.borrow_mut();
            (!table.is_empty(), table.is_locked(&key, self.0, policy))
        };
        if had {
            // One which is accepted as none is gone for the other runs too.
            self.publish(Some(at))?;
        }
        match found {
            Ok(true) => return Ok(LockedBy::File),
            Err(r) => return Ok(LockedBy::Unknown(r, false)),
            Ok(false) => {}
        }
        self.locked_by_runs(at, policy)
    }

    /// The same for the record which another run counts under `at`: a relative file its number, an indexed one its place in the data file and
    /// then of the entries. Nothing of this run is looked at here.
    pub(crate) fn locked_by_runs(&self, at: u64, policy: &Policy) -> std::io::Result<LockedBy> {
        let mut why = None;
        for set in self.sets_of_runs(at)? {
            found_in_a_run();
            if set == 0 {
                return Ok(LockedBy::Run);
            }
            why = why.or_else(|| doubted(set, policy));
        }
        Ok(why.map_or(LockedBy::Nobody, |r| LockedBy::Unknown(r, true)))
    }

    /// The locks of other runs on the record, a certain one first.
    fn sets_of_runs(&self, at: u64) -> std::io::Result<Vec<u8>> {
        let mut all = Vec::new();
        for runs in self.all_runs() {
            let _turn = runs.turn(false)?;
            all.extend(runs.locked(at)?);
        }
        all.sort();
        Ok(all)
    }

    /// The gates of all names by which this run has the file open, to be taken before anything else is waited for: always in the same order, so that no two
    /// runs which have the same names open wait for each other.
    pub(crate) fn turns(&self, is_alone: bool) -> std::io::Result<Vec<Turn>> {
        self.all_runs().iter().map(|runs| runs.turn(is_alone)).collect()
    }

    /// Each once, in the order of the bytes of their paths, which Java has too.
    fn all_runs(&self) -> Vec<Rc<RunRecords>> {
        let mut all: Vec<Rc<RunRecords>> = Vec::new();
        for runs in self.1.runs.borrow().iter() {
            if !all.iter().any(|r| Rc::ptr_eq(r, runs)) {
                all.push(runs.clone());
            }
        }
        all.sort_by(|a, b| a.path().as_os_str().as_encoded_bytes().cmp(b.path().as_os_str().as_encoded_bytes()));
        all
    }

    /// Tells the other runs which locks this one has now on the record which starts at `at`, or on all.
    pub(crate) fn publish(&self, at: Option<u64>) -> std::io::Result<()> {
        let table = self.1.locks.borrow();
        for runs in self.all_runs() {
            let records: BTreeSet<u64> = match at {
                Some(at) => BTreeSet::from([at]),
                None => runs.published().into_iter().chain(table.keys().filter_map(|k| k.try_into().ok()).map(u64::from_be_bytes)).collect(),
            };
            for record in records {
                runs.publish(record, &table.sets(&record.to_be_bytes()))?;
            }
        }
        Ok(())
    }

    /// Another program which was called has the open file `name`, an EXTERNAL one, too, so that these are its locks now. `Err`: another file has
    /// the path open too, or another run, and it is not known any more what each of them locks.
    pub(crate) fn has_locks(&self, name: &str, locks: &[RecordLocks]) -> Result<(), String> {
        self.has_locks_here(name, locks)?;
        let Some(runs) = self.2.as_ref().filter(|_| locks.len() > 1) else { return Ok(()) };
        let told = OPEN.with_borrow(|open| {
            let own = open.all.iter().find(|h| h.id == self.0)?;
            Some((own.mode, own.path.clone(), own.lease.clone()?))
        });
        let Some((mode, path, lease)) = told else { return Ok(()) };
        let place = format!("not supported: the file {name} ({}) is open {}", path.display(), shown(mode));
        let is_apart = || -> std::io::Result<bool> {
            let _turn = runs.turn(true)?;
            if runs.others(Area::Open)? && (mode == OpenMode::Both || runs.others(Area::Locks)?) {
                return Ok(true);
            }
            lease.member.as_ref().map_or(Ok(()), |m| m.enter(Area::Differs)).map(|_| false)
        };
        match is_apart() {
            Ok(false) => Ok(()),
            Ok(true) => Err(format!("{place}, and another run has it open: {}", programs_differ(name))),
            Err(e) => Err(format!("{place}, and whether another run has it open cannot be found at {}: {e}", runs.path().display())),
        }
    }

    fn has_locks_here(&self, name: &str, locks: &[RecordLocks]) -> Result<(), String> {
        OPEN.with_borrow_mut(|open| {
            let Some(own) = open.all.iter_mut().find(|h| h.id == self.0) else { return Ok(()) };
            own.locks = locks.to_vec();
            let (mode, path) = (own.mode, own.path.clone());
            // Records are locked only by one which is open I-O.
            let is_other = |h: &&Holder| h.id != self.0 && (mode == OpenMode::Both || h.mode == OpenMode::Both) && is_same(&h.path, &path) == Some(true);
            match open.all.iter().find(is_other).filter(|_| locks.len() > 1) {
                Some(h) => Err(format!(
                    "not supported: the file {name} ({}) is open {}, and {} has it open {}: {}",
                    path.display(),
                    shown(mode),
                    h.whose(),
                    shown(h.mode),
                    programs_differ(name)
                )),
                None => Ok(()),
            }
        })
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        // CLOSE frees them (BKFHFHSHAFS008). The locks of a relative or indexed file are kept by [`crate::keyed`].
        if !self.1.is_keyed {
            self.1.locks.borrow_mut().free_all(self.0);
            let _ = self.publish(None);
        }
        if let Some(own) = &self.2 {
            let mut all = self.1.runs.borrow_mut();
            if let Some(i) = all.iter().position(|r| Rc::ptr_eq(r, own)) {
                all.swap_remove(i);
            }
        }
        // At the end of the thread the list can be gone before the files.
        let _ = OPEN.try_with(|open| open.borrow_mut().all.retain(|h| h.id != self.0));
    }
}

/// What a file on the disk is known by, whatever its name is.
#[derive(Clone, Copy, Debug)]
struct Identity {
    /// The device and the number of the file on UNIX, and on Windows the serial number of the volume and the index of the file. None where the
    /// system does not tell them, as for some drives of a network.
    number: Option<(u64, u64)>,
    /// When it was made, on Windows: names of one file have that together.
    made: Option<SystemTime>,
}

/// None if no file is there.
#[cfg(unix)]
fn identity(path: &Path) -> Option<Identity> {
    use std::os::unix::fs::MetadataExt;
    let is = std::fs::metadata(path).ok()?;
    Some(Identity { number: Some((is.dev(), is.ino())), made: None })
}

#[cfg(windows)]
fn identity(path: &Path) -> Option<Identity> {
    use std::os::windows::fs::OpenOptionsExt;
    /// FILE_FLAG_BACKUP_SEMANTICS: without it a folder cannot be opened.
    const FOLDERS_TOO: u32 = 0x0200_0000;
    // Without a right to read or write, which is enough for this, and possible whoever has the file open.
    let file = match std::fs::OpenOptions::new().access_mode(0).custom_flags(FOLDERS_TOO).open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        Err(_) => return Some(Identity { number: None, made: None }),
    };
    identity_of(&file)
}

#[cfg(not(any(unix, windows)))]
fn identity(path: &Path) -> Option<Identity> {
    path.exists().then_some(Identity { number: None, made: None })
}

/// Whether the file at `path` is the open one: `None` if no file is there, or if it is not known.
pub(crate) fn is_at(file: &File, path: &Path) -> Option<bool> {
    are_one(identity_of(file)?, identity(path)?)
}

#[cfg(unix)]
fn identity_of(file: &File) -> Option<Identity> {
    use std::os::unix::fs::MetadataExt;
    let is = file.metadata().ok()?;
    Some(Identity { number: Some((is.dev(), is.ino())), made: None })
}

#[cfg(windows)]
fn identity_of(file: &File) -> Option<Identity> {
    let number = winapi_util::file::information(file).ok().map(|i| (i.volume_serial_number(), i.file_index()));
    // An index of only zeros or only ones is none.
    Some(Identity { number: number.filter(|n| !matches!(n.1, 0 | u64::MAX)), made: file.metadata().and_then(|m| m.created()).ok() })
}

#[cfg(not(any(unix, windows)))]
fn identity_of(_: &File) -> Option<Identity> {
    None
}

/// The device and the number of a file which has other names too, hard links. None on Windows, where Java does not tell them, so that no run
/// would find the others.
#[cfg(unix)]
pub(crate) fn number_of_linked(path: &Path) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(path).ok().filter(|m| m.is_file() && m.nlink() > 1).map(|m| (m.dev(), m.ino()))
}

#[cfg(not(unix))]
pub(crate) fn number_of_linked(_: &Path) -> Option<(u64, u64)> {
    None
}

/// Whether two files are one: `None` if that is not known.
fn are_one(a: Identity, b: Identity) -> Option<bool> {
    if matches!((a.made, b.made), (Some(a), Some(b)) if a != b) {
        return Some(false);
    }
    Some(a.number? == b.number?)
}

/// Whether two paths are of one file which is there, whatever they look like: also two hard links. `None` if that is not known.
pub(crate) fn is_same(a: &Path, b: &Path) -> Option<bool> {
    if matches!((std::fs::canonicalize(a), std::fs::canonicalize(b)), (Ok(a), Ok(b)) if a == b) {
        return Some(true);
    }
    match (identity(a), identity(b)) {
        #[cfg(test)]
        (Some(_), Some(_)) if tests::HAS_NO_NUMBERS.get() => None,
        (Some(a), Some(b)) => are_one(a, b),
        _ => Some(false),
    }
}

pub(crate) fn shown(mode: OpenMode) -> &'static str {
    match mode {
        OpenMode::Input => "INPUT",
        OpenMode::Output => "OUTPUT",
        OpenMode::Both => "I-O",
        OpenMode::Extend => "EXTEND",
    }
}

/// Files which have the lock on `path` together although Table 14-3 does not let both be open (HRLHLHPDFA07): one which writes and is shared with
/// all ([`WRITES`]), one for INPUT which is shared only with readers ([`READS`]), and one which writes and shares only with readers
/// ([`FOR_READERS`], alone). Each makes a mark, `ours`, for its own group, alone or shared, and then looks for the marks of the groups it
/// cannot be beside in another run; if one is there it takes its own off again. Only one run does that at a time ([`GATE`]): so of two which come at
/// once one has the file, and nobody finds the mark of one which fails. Where the gate stays busy it goes on without it. As the mark comes before the
/// look, runs of both groups never have the file together then either; two which come in the same moment can both fail. Gives the mark, none where it
/// cannot be had. `Err`: another run is there.
fn marked(path: &Path, ours: &str, is_alone: bool, theirs: &[&str]) -> Result<Option<Rc<RunLock>>, ()> {
    // Where this file cannot be made the marks cannot either.
    let gate = run_lock::wait(&run_lock::beside(path, GATE), TRIES_OF_GATE).unwrap_or(None);
    // Others who look have the lock for a moment. With the gate there are none.
    let tries = if gate.is_some() { 1 } else { run_lock::TRIES };
    // Dropped before the gate if the other group is there.
    let mark = match taken_mark(&run_lock::beside(path, ours), is_alone, |l| l.mark.as_ref()) {
        Ok(Some(mark)) => Some(mark),
        // Another of this group has the mark, which is alone.
        _ if is_alone => return Err(()),
        _ => None,
    };
    if theirs.iter().any(|name| has_mark(path, name, tries)) {
        return Err(());
    }
    drop(gate);
    Ok(mark)
}

/// The lock at `place` which an open file of this run has, where `of` tells.
fn of_this_run(place: &Path, of: fn(&Lease) -> Option<&Rc<RunLock>>) -> Option<Rc<RunLock>> {
    OPEN.with_borrow(|open| open.all.iter().filter_map(|h| of(h.lease.as_ref()?)).find(|m| m.path() == place).cloned())
}

/// A mark: that which this run has already, as a run has one lock on a file ([`RunLock::is_with_others`]), or a new one. None if another one has it so that it cannot be had.
fn taken_mark(place: &Path, is_alone: bool, of: fn(&Lease) -> Option<&Rc<RunLock>>) -> std::io::Result<Option<Rc<RunLock>>> {
    if let Some(own) = of_this_run(place, of).filter(|own| !is_alone && own.is_held()) {
        return Ok(Some(own));
    }
    Ok(match run_lock::take(place, is_alone, run_lock::TRIES)? {
        run_lock::Taken::Lock(mark) => Some(Rc::new(mark)),
        run_lock::Taken::Busy => None,
    })
}

/// Whether another run has the mark `of` beside `path`, also where this run has it too. What the files of this run may was looked at before.
fn has_mark(path: &Path, of: &str, tries: usize) -> bool {
    let place = run_lock::beside(path, of);
    match of_this_run(&place, |l| l.mark.as_ref()) {
        Some(own) => own.is_with_others(tries),
        None => place.exists() && !run_lock::is_free(&place, tries).unwrap_or(true),
    }
}

/// A file which this run has without an OPEN of COBOL, as the DAM files and TAM tables of OpenTP1: together with other runs as long as all of them
/// only read it, else alone. It has the lock and the marks of a file for INPUT which shares only with readers, or of one which shares with nobody, so that
/// it is kept from an OPEN in another run too.
#[derive(Debug)]
pub struct Apart {
    lock: RunLock,
    _mark: Option<Rc<RunLock>>,
}

impl Apart {
    /// `None`: another run has the file. `Err`: no lock can be had beside it.
    pub fn take(path: &Path, updates: bool) -> std::io::Result<Option<Apart>> {
        let place = run_lock::beside(path, LOCK);
        if updates {
            return Ok(run_lock::wait(&place, run_lock::TRIES)?.map(|lock| Apart { lock, _mark: None }));
        }
        let run_lock::Taken::Lock(lock) = run_lock::take(&place, false, run_lock::TRIES)? else { return Ok(None) };
        Ok(mark_of_reader(path).ok().map(|mark| Apart { lock, _mark: mark }))
    }

    /// Whether this run has the file alone now, before its first update.
    pub fn for_updates(&self) -> std::io::Result<bool> {
        self.lock.wait_to_strengthen(run_lock::TRIES)
    }

    /// Whether it has the lock for updates.
    pub fn is_for_updates(&self) -> bool {
        self.lock.is_alone()
    }

    /// Whether it still has the lock, see [`RunLock::strengthen`].
    pub fn is_held(&self) -> bool {
        self.lock.is_held()
    }
}

/// A file of the run unit which CLOSE WITH LOCK closed, as long as this is there.
pub(crate) struct ClosedWithLock(Rc<(usize, PathBuf)>);

impl Drop for ClosedWithLock {
    fn drop(&mut self) {
        CLOSED_WITH_LOCK.with_borrow_mut(|all| all.retain(|c| !Rc::ptr_eq(c, &self.0)));
    }
}

/// Notes that the file at `path` was closed WITH LOCK.
pub(crate) fn closed_with_lock(path: &Path) -> ClosedWithLock {
    let closed = Rc::new((run_unit(), std::fs::canonicalize(path).unwrap_or_else(|_| path.into())));
    CLOSED_WITH_LOCK.with_borrow_mut(|all| all.push(closed.clone()));
    ClosedWithLock(closed)
}

/// Whether a file of this run unit was closed WITH LOCK at this path.
pub(crate) fn is_closed_with_lock(path: &Path) -> bool {
    let is_it = |c: &Rc<(usize, PathBuf)>| c.0 == run_unit() && (c.1 == path || is_same(&c.1, path) == Some(true));
    CLOSED_WITH_LOCK.with_borrow(|all| all.iter().any(is_it))
}

/// Whether this run has the file at `path` open.
pub(crate) fn is_open_here(path: &Path) -> bool {
    OPEN.with_borrow(|open| open.all.iter().any(|h| is_same(&h.path, path) != Some(false)))
}

fn refused_beside_a_run(name: &str, path: &Path, mode: OpenMode) -> String {
    format!("not supported: OPEN {} of the file {name} ({}), which another run has open", shown(mode), path.display())
}

/// Why the OPEN of a file which another run has ends the run, where the dialect has no status for it.
pub(crate) fn no_status_text(name: &str, path: &Path, mode: OpenMode) -> String {
    format!(
        "{}: X3.23-1985 leaves the status for that to the implementor (9x, VIII-5, IX-6), and there is none here; the file was not opened. \
         Start this run again when the other one has closed it",
        refused_beside_a_run(name, path, mode)
    )
}

/// How a relative or indexed file of another dialect than Micro Focus is shared: by its mode alone. One run writes it (SHAREOPTIONS 1, z/OS DFSMS Using
/// Data Sets, SC23-6855-02, p. 199; cobc 3.2, measured with relative files), or several read it. With that none of the points of the policy is met.
pub(crate) fn for_one_writer() -> OnePath {
    OnePath { is_told: true, shares: vec![None], locks: Vec::new(), is_lines: false, policy: Policy::default() }
}

/// [`OnePath::take`] for such a file. No clause of the program comes here: the lowering leaves out those of GnuCOBOL, which
/// change nothing in cobc 3.2 either. [`OnePath::is_locked`] is not asked, as it is for the files of one run of Micro Focus.
///
/// In Windows the lock of a process which has ended can stay for a moment: "the time it takes for the operating system to unlock these locks depends upon
/// available system resources" (LockFileEx, Microsoft Learn). [`run_lock::take`] tries again by itself only for one who reads.
pub(crate) fn take_for_one_writer(name: &str, path: &Path, mode: OpenMode) -> Result<Elsewhere, String> {
    let tries = if cfg!(windows) && mode != OpenMode::Input { run_lock::TRIES } else { 1 };
    let how = for_one_writer();
    for _ in 1..tries {
        match how.take(name, path, mode, None, None, false, None)? {
            Elsewhere::Locked => std::thread::sleep(run_lock::PAUSE),
            taken => return Ok(taken),
        }
    }
    how.take(name, path, mode, None, None, false, None)
}

impl OnePath {
    /// Another program which was called describes the file, an EXTERNAL one, too.
    pub(crate) fn also(&mut self, shares: Option<Shares>, locks: Option<RecordLocks>) {
        if !self.shares.contains(&shares) {
            self.shares.push(shares);
        }
        if let Some(locks) = locks.filter(|l| !self.locks.contains(l)) {
            self.locks.push(locks);
        }
    }

    /// How an OPEN with `locking`, or without it, locks records.
    pub(crate) fn locks(&self, locking: Option<Locking>) -> Vec<RecordLocks> {
        let mut locks = self.locks.clone();
        if let Some(Locking::Records { is_manual }) = locking {
            let by = if is_manual { Locks::Manual } else { Locks::Automatic };
            locks.iter_mut().for_each(|l| (l.by, l.is_multiple) = (by, is_manual));
            locks.dedup();
        }
        locks
    }

    /// How an OPEN with `locking`, or without it, can share the file.
    fn ways(&self, locking: Option<Locking>) -> Vec<Option<Shares>> {
        match locking {
            None => self.shares.clone(),
            Some(Locking::Exclusive) => vec![None],
            Some(Locking::Records { .. }) => vec![Some(Shares::Records)],
            Some(Locking::NoOther) => vec![Some(Shares::NoOther)],
            Some(Locking::ReadOnly) => vec![Some(Shares::ReadOnly)],
            Some(Locking::AllOther) => vec![Some(Shares::AllOther)],
        }
    }

    /// Whether others can write a sequential or relative or indexed file too while this OPEN has it, where they are shared with all: EXTEND, I-O
    /// of a line sequential one, whose records are not locked, and I-O of another one with locks for its records. "Records that are appended to the
    /// file are in unspecified order" then (lrpdfb of Server Express 2.0; HRLHLHPDFB03).
    pub(crate) fn writes_with_others(&self, mode: OpenMode, locking: Option<Locking>, is_keyed: bool) -> bool {
        let is_possible = match mode {
            OpenMode::Extend => !is_keyed,
            OpenMode::Both => self.is_lines || run_records::IS_POSSIBLE && !self.locks.is_empty(),
            OpenMode::Input | OpenMode::Output => false,
        };
        is_possible && self.is_for_all(mode, is_keyed, &self.ways(locking))
    }

    /// Whether a file is shared with all in each of these ways.
    fn is_for_all(&self, mode: OpenMode, is_keyed: bool, ways: &[Option<Shares>]) -> bool {
        ways.iter().all(|&own| sharing(mode, own, is_keyed) == Sharing::AllOther)
    }

    /// Whether an OPEN writes and shares only with readers (SHARING WITH READ ONLY of I-O, or of EXTEND of a sequential file): it can be beside
    /// readers, and nobody else.
    fn writes_for_readers(&self, mode: OpenMode, locking: Option<Locking>, is_keyed: bool) -> bool {
        let is_written = matches!(mode, OpenMode::Both | OpenMode::Extend) && !(is_keyed && mode == OpenMode::Extend);
        is_written && self.ways(locking).iter().all(|&own| written(mode, own, is_keyed) == Sharing::ReadOnly)
    }

    /// Once this run has the lock on a file which is shared with all, or which writes for readers: tells the other runs which have it open how
    /// this one does. `Ok(Err(_))`: why the run is refused, as the two of them cannot have it open together.
    #[allow(clippy::too_many_arguments)]
    fn joined(
        &self,
        name: &str,
        path: &Path,
        mode: OpenMode,
        locking: Option<Locking>,
        layout: Option<Layout>,
        keyed: Option<&KeyedLayout>,
        by_sort: bool,
    ) -> std::io::Result<Result<Member, String>> {
        let place = run_lock::beside(path, RECORDS);
        let own = OPEN.with_borrow(|open| open.all.iter().filter_map(|h| h.lease.as_ref()?.runs()).find(|r| r.path() == place));
        let (runs, _turn) = match own {
            Some(runs) => {
                let turn = runs.turn(true)?;
                (runs, turn)
            }
            None => RunRecords::join(&place)?,
        };
        let locks = self.locks(locking);
        let is_blind = !self.is_lines && (locks.is_empty() || by_sort);
        let has_locks = mode == OpenMode::Both && !self.is_lines;
        let is_unknown = has_locks && locks.iter().any(|l| l.by == Locks::Unknown);
        // Without I-O of records none of them is locked.
        if runs.others(Area::Open)? && (has_locks || runs.others(Area::Locks)?) {
            let refused = refused_beside_a_run(name, path, mode);
            if is_blind || runs.others(Area::Blind)? {
                return Ok(Err(without_locks(&refused)));
            }
            if let Some(layout) = layout.as_ref() {
                if runs.others_differ(layout.number())? {
                    return Ok(Err(format!("{refused}, {LAYOUTS_DIFFER}")));
                }
            } else if let Some(keyed) = keyed {
                if runs.others_differ(keyed.number())? {
                    return Ok(Err(format!("{refused}, {KEYED_LAYOUTS_DIFFER}")));
                }
            }
            if locks.len() > 1 || runs.others(Area::Differs)? {
                return Ok(Err(format!("{refused}: {}", programs_differ(if locks.len() > 1 { name } else { "of the other run" }))));
            }
            if is_unknown || runs.others(Area::Unknown)? {
                // The value is that it locks nothing.
                if let Err(r) = crate::running::decide("UFI033", &self.policy).noted() {
                    return Ok(Err(r.with(&refused)));
                }
            }
        }
        let layout_number = match (layout, keyed) {
            (Some(layout), _) => layout.number(),
            (_, Some(keyed)) => keyed.number(),
            _ => 0,
        };
        // A relative or indexed file which has entries keeps in its header how its records are described: the same must be here.
        if let Some(keyed) = keyed {
            match run_records::read_header(runs.file()) {
                Ok(Some((description, ..))) => {
                    if description != keyed.description() {
                        return Ok(Err(header_differs_text(name, path, mode, &place)));
                    }
                }
                Ok(None) => {}
                Err(_) => {
                    return Ok(Err(format!(
                        "not supported: OPEN {} of the file {name} ({}): {} is not one of these files of changes",
                        shown(mode),
                        path.display(),
                        place.display()
                    )))
                }
            }
        }
        let member = runs.member();
        member.enter(Area::Open)?;
        member.enter_layout(layout_number)?;
        let areas = [
            (mode == OpenMode::Both, Area::Replaces),
            (has_locks, Area::Locks),
            (is_unknown, Area::Unknown),
            (locks.len() > 1, Area::Differs),
            (is_blind, Area::Blind),
        ];
        areas.into_iter().filter(|a| a.0).try_for_each(|(_, area)| member.enter(area))?;
        Ok(Ok(member))
    }

    /// Before the OPEN itself of a sequential file which other runs can have open too: while this is there no other run makes it. So nobody finds one
    /// without the header which it starts with, and no two write that.
    pub(crate) fn alone_to_make(&self, path: &Path, mode: OpenMode, locking: Option<Locking>, is_keyed: bool) -> Option<RunLock> {
        if path.as_os_str().is_empty() {
            return None;
        }
        let is_there = std::fs::metadata(path).map(|m| m.len() > 0 || !m.is_file());
        let is_meant = match mode {
            OpenMode::Input => !is_keyed && matches!(is_there, Ok(false)),
            _ => !is_there.unwrap_or(false) && self.writes_with_others(mode, locking, is_keyed),
        };
        if is_meant { run_lock::wait(&run_lock::beside(path, GATE), TRIES_OF_GATE).unwrap_or(None) } else { None }
    }

    /// Before OPEN of the file `name`: `true` if another one has it so that the status is 9/065. `Err`: why the run is
    /// refused. A path of no regular file, as `/dev/null`, holds no records which one could lose.
    /// `by_sort`: USING or GIVING opens it, which cannot go together with locks for records. `joins`: with whom the OPEN would have its records
    /// together, none if its status is 39. Two which both can have the file open need that, as neither sees the locks and the changes of the other
    /// one without it. `layout`: that of a sequential file, none for a relative or indexed one.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn is_locked(
        &self,
        name: &str,
        path: &Path,
        mode: OpenMode,
        locking: Option<Locking>,
        layout: Option<Layout>,
        by_sort: bool,
        joins: &dyn Fn() -> Option<Records>,
    ) -> Result<bool, String> {
        if !path.is_file() {
            return Ok(false);
        }
        let is_keyed = layout.is_none();
        let ours = self.ways(locking);
        let locks = self.locks(locking);
        OPEN.with_borrow(|open| {
            let is_told = |h: &Holder| h.is_told && self.is_told;
            // Two which only read are no question, but where one of them has the file for itself. The versions which do not look at
            // the files of the run unit open them all the same, and neither changes what the other reads.
            let only_read = |h: &Holder| {
                let is_free = || ours.iter().all(|&own| h.verdicts((mode, own, is_keyed)).all(|v| v == Verdict::Normal));
                mode == OpenMode::Input && h.mode == OpenMode::Input && (!is_told(h) || is_free())
            };
            let (mut others, mut unknown) = (Vec::new(), None);
            for h in open.all.iter().filter(|&h| !only_read(h)) {
                match is_same(&h.path, path) {
                    Some(true) => others.push(h),
                    Some(false) => {}
                    None => unknown = unknown.or(Some(h)),
                }
            }
            let refuses = |h: &Holder, own| is_told(h) && h.verdicts((mode, own, is_keyed)).all(|v| v == Verdict::Locked);
            if ours.iter().all(|&own| others.iter().any(|h| refuses(h, own))) {
                return Ok(true);
            }
            if let Some(h) = unknown {
                return Err(format!(
                    "not supported: OPEN {} of the file {name} ({}), as {} has {} open {}, and the system does not tell whether \
                     these are two names, hard links, of one file, which the two could not have open together (HRLHLHCPRO01U019)",
                    shown(mode),
                    path.display(),
                    h.whose(),
                    h.path.display(),
                    shown(h.mode)
                ));
            }
            for h in others {
                let place = format!(
                    "not supported: OPEN {} of the file {name} ({}), which {} has open {}",
                    shown(mode),
                    path.display(),
                    h.whose(),
                    shown(h.mode)
                );
                if is_told(h) {
                    let all: Vec<Verdict> = ours.iter().flat_map(|&own| h.verdicts((mode, own, is_keyed))).collect();
                    // Whether it is 9/065 depends on the program which counts.
                    if all.contains(&Verdict::Normal) && all.iter().any(|v| *v != Verdict::Normal) {
                        let external = if ours.len() > 1 { name } else { h.name.as_str() };
                        return Err(format!(
                            "{place}: AUTOLOCK, FILESHARE, MS or the LOCKING, LOCK MODE or SHARING clause is not the same in the programs which have the EXTERNAL file {external}, \
                             and no page tells which program counts; by one of them the status is 9/065, by another one both can have it open \
                             (HRCDRHCDIR1F, HRLHLHDMSO01U913; HRLHLHPDFA07)"
                        ));
                    }
                    if !all.contains(&Verdict::Normal) {
                        // Its only value is 9/065.
                        crate::running::decide("UFI025", &self.policy).noted().map_err(|r| r.with(&place))?;
                        return Ok(true);
                    }
                    let unsettled = || match h.unsettled_locks(mode, &locks) {
                        None => Ok(()),
                        Some(Unsettled::Programs) => Err(format!("{place}: {}", programs_differ(if locks.len() > 1 { name } else { &h.name }))),
                        // The value is that it locks nothing.
                        Some(Unsettled::NoLockMode) => crate::running::decide("UFI033", &self.policy).noted().map(drop).map_err(|r| r.with(&place)),
                    };
                    let has_locks = !locks.is_empty() && !h.locks.is_empty();
                    if let (Some(own), Some(theirs)) = (layout, h.layout) {
                        let needs_locks = !self.is_lines && (mode == OpenMode::Both || h.mode == OpenMode::Both);
                        if !own.is_as(theirs) {
                            return Err(format!("{place}, {LAYOUTS_DIFFER}"));
                        }
                        if !needs_locks {
                            continue;
                        }
                        if has_locks && !by_sort {
                            unsettled()?;
                            continue;
                        }
                    }
                    if !by_sort && has_locks && is_keyed && h.layout.is_none() {
                        // With 39 nothing is opened.
                        let Some(records) = joins() else { continue };
                        if !h.records.is_some_and(|theirs| records.are_those_of(&theirs)) {
                            let why = match () {
                                _ if h.path != run_lock::resolved(path) => "by another name, a hard link, and only files which are open by one name have their records together here",
                                _ if h.records.is_some_and(|theirs| theirs.is_relative != records.is_relative) => "and one of the two is relative and the other one indexed",
                                _ => "and which something else changed on the disk after that, so that the two do not have the same records",
                            };
                            return Err(format!("{place}, {why}: both can have it open (HRLHLHPDFA07), with locks for each record, which are not done here"));
                        }
                        unsettled()?;
                        continue;
                    }
                    let has = |all: &[Shares]| h.shares.iter().chain(&ours).flatten().any(|s| all.contains(s));
                    let why = match () {
                        _ if has(&[Shares::Records]) => "with MS a relative or indexed file has LOCKING IS AUTOMATIC or MANUAL unless it is EXCLUSIVE, so that both can have it open (HRLHLHDMSO01U913; HRLHLHPDFA07)",
                        _ if has(&[Shares::LockMode, Shares::ReadOnly, Shares::AllOther]) => {
                            "with LOCK MODE IS MANUAL or AUTOMATIC, which RM sets too, or with SHARING both can have it open (HRLHLHPDF209, HRCDRHCDIR5R, HRLHLHCPRO01U019; HRLHLHPDFA07)"
                        }
                        _ => "with AUTOLOCK or FILESHARE both can have it open (HRCDRHCDIR1F, HRCDRHCDIR36; HRLHLHPDFA07)",
                    };
                    return Err(format!("{place}: {why}, with locks for each record, which are not done here"));
                }
                crate::running::decide("UFI024", &self.policy).noted().map_err(|r| r.with(&place))?;
            }
            Ok(false)
        })
    }

    /// For a file with several names, hard links, whose device and number are `number`: the table of OPEN is of the file and not of its name (HRLHLHPDFA07).
    /// Each run which has it open makes a mark in [`OF_NAMES`] with the number of the file, a checksum of the name it uses, whether it writes (`w`) or
    /// reads (`r`), and with whom it can be together: with a writer (`s`), if it writes with readers only (`o`), by the words of SHARING but not by the general
    /// rule (`u`, UFI025), if it reads and has the file for itself (`a`), or none of these. Only one run at a time makes one and then looks for those of other names. `Ok(Err(()))`: 9/065.
    /// `Err`: both could have it open, but relative and indexed files have their changes beside the name.
    #[allow(clippy::type_complexity)]
    fn apart_by_names(&self, name: &str, path: &Path, number: (u64, u64), mode: OpenMode, locking: Option<Locking>, is_keyed: bool) -> Result<Result<Option<Rc<RunLock>>, ()>, String> {
        let writes = mode != OpenMode::Input;
        let ways = self.ways(locking);
        let can_be = |is_settled| ways.iter().any(|&own| can_be_shared((mode, own, is_keyed), is_settled));
        // A reader which shares with no other keeps other readers out too (HRLHLHPDF61F).
        let is_alone = !writes && ways.contains(&Some(Shares::NoOther));
        let shares = match () {
            _ if is_alone => "a",
            _ if !can_be(false) => "",
            _ if !can_be(true) => "u",
            _ if writes && !ways.iter().any(|&own| written(mode, own, is_keyed) == Sharing::AllOther) => "o",
            _ => "s",
        };
        let file = format!("cobaltite-{:x}-{:x}-", number.0, number.1);
        let ours = format!("{file}{:016x}-", run_records::sum(run_lock::resolved(path).as_os_str().as_encoded_bytes()));
        let folder = Path::new(OF_NAMES);
        let gate = run_lock::wait(&folder.join(format!("{file}gate")), TRIES_OF_GATE).unwrap_or(None);
        let tries = if gate.is_some() { 1 } else { run_lock::TRIES };
        let place = folder.join(format!("{ours}{}{}", if writes { "w" } else { "r" }, shares));
        let mark = match taken_mark(&place, false, |l| l.names.as_ref()) {
            Ok(Some(mark)) => Some(mark),
            Ok(None) => return Ok(Err(())),
            // The locks beside the name are still there, and the marks of others are looked at.
            Err(e) => {
                warn_unlocked(name, path, place, &e);
                None
            }
        };
        let mut is_refused = false;
        let others = std::fs::read_dir(folder).map_err(|e| warn_unlocked(name, path, folder.into(), &e));
        for entry in others.into_iter().flatten().flatten() {
            let other = entry.file_name().to_string_lossy().into_owned();
            let Some(how) = other.strip_prefix(&file).filter(|_| !other.starts_with(&ours)).and_then(|rest| rest.split_once('-')).map(|(_, how)| how) else { continue };
            if !how.starts_with(['w', 'r']) {
                continue;
            }
            // Two which only read go together, but where one of them has the file for itself.
            if !writes && !is_alone && !how.starts_with('w') && how != "ra" {
                continue;
            }
            // What the files of this run may was looked at before; but another run can have the mark of this one too, as both read by that name.
            let is_free = match of_this_run(&entry.path(), |l| l.names.as_ref()) {
                Some(own) => Ok(!own.is_with_others(tries)),
                None => run_lock::is_free(&entry.path(), tries),
            };
            match is_free {
                Ok(true) => continue,
                Ok(false) => {}
                // Whether a run has the file by that name is not known.
                Err(e) => {
                    warn_unlocked(name, path, entry.path(), &e);
                    continue;
                }
            }
            let (theirs, both_write) = (&how[1..], writes && how.starts_with('w'));
            let is_for_nobody = |shares: &str| shares.is_empty() || shares == "a";
            if is_for_nobody(shares) || is_for_nobody(theirs) || both_write && (shares == "o" || theirs == "o") {
                return Ok(Err(()));
            }
            // The records of a sequential file are written where they are, so it can go on.
            is_refused |= is_keyed || shares == "u" || theirs == "u";
        }
        if is_refused {
            return Err(format!(
                "{} by another name, a hard link: both could have it open (HRLHLHPDFA07), and only runs which open it by one name have their records together \
                 here; the file was not opened. Use the same name in both programs",
                refused_beside_a_run(name, path, mode)
            ));
        }
        Ok(Ok(mark))
    }

    /// Before OPEN of the file `name`, after [`OnePath::is_locked`]: takes the file for this run, or tells that another run has it, or that no lock
    /// can be had. `Err`: why the run is refused. Who reads has the lock together with others, and so have files which write where others can do
    /// it too ([`OnePath::writes_with_others`], and those which write and share only with readers); those of the groups which do not go together
    /// find the mark of the other one ([`marked`]). `layout`, `keyed` and `by_sort` as in [`OnePath::is_locked`].
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn take(&self, name: &str, path: &Path, mode: OpenMode, locking: Option<Locking>, layout: Option<Layout>, by_sort: bool, keyed: Option<&KeyedLayout>) -> Result<Elsewhere, String> {
        let is_keyed = layout.is_none();
        // Looked at once: between two looks another run can make the file or put a new one in its place.
        let is_other = path.as_os_str().is_empty() || std::fs::metadata(path).is_ok_and(|m| !m.is_file());
        if is_other {
            return Ok(Elsewhere::Free(None));
        }
        // The locks beside the data go by its name.
        let names = match number_of_linked(path) {
            Some(number) => match self.apart_by_names(name, path, number, mode, locking, is_keyed)? {
                Ok(mark) => Cell::new(mark),
                Err(()) => return Ok(Elsewhere::Locked),
            },
            None => Cell::new(None),
        };
        let place = run_lock::beside(path, LOCK);
        let ways = self.ways(locking);
        // The programs of an EXTERNAL file agree in whether it is shared with no other (`externals` of cobaltite-ir).
        let is_alone = ways.contains(&Some(Shares::NoOther));
        let for_readers = self.writes_for_readers(mode, locking, is_keyed);
        let is_for_all = self.is_for_all(mode, is_keyed, &ways);
        let is_exclusive = is_alone || mode != OpenMode::Input && !self.writes_with_others(mode, locking, is_keyed) && !for_readers;
        // Whether a reader makes no mark: it shares with all, so it can be beside a writer.
        let is_reader_for_all = mode == OpenMode::Input && ways.iter().all(|&own| sharing(mode, own, is_keyed) == Sharing::AllOther);
        let can_be = |is_settled| ways.iter().any(|&own| can_be_shared((mode, own, is_keyed), is_settled));
        let is_shared = can_be(matches!(crate::running::decide("UFI025", &self.policy), Decision::Accept { .. }));
        let is_by_words = |how| ways.iter().any(|&own| written(mode, own, is_keyed) == how);
        // Those who have the lock together, but not alone, and do not all go together.
        let mark = || match () {
            // It has the lock alone, but by the words of SHARING another one could be beside it: the mark tells that one which.
            _ if is_exclusive && is_shared => {
                let ours = if is_by_words(Sharing::AllOther) { WRITES } else { FOR_READERS };
                Ok(taken_mark(&run_lock::beside(path, ours), false, |l| l.mark.as_ref()).unwrap_or(None))
            }
            _ if is_exclusive => Ok(None),
            _ if for_readers => marked(path, FOR_READERS, true, &[WRITES, READS]),
            _ if mode != OpenMode::Input => marked(path, WRITES, false, &[READS, FOR_READERS]),
            _ if !is_reader_for_all => marked(path, READS, false, &[WRITES, FOR_READERS]),
            _ => Ok(None),
        };
        let had = |lock: Rc<RunLock>, shared: Option<Rc<RunLock>>, mark: Option<Rc<RunLock>>, is_own: bool| -> Result<Elsewhere, String> {
            // From here on each way out gives it back.
            let own_alone = Cell::new(is_exclusive.then(|| Alone::of(&lock)));
            let free = |member, lock, shared, mark| Rc::new(Lease { member, alone: own_alone.take(), lock, shared, mark, names: names.take() });
            let may_join = run_records::IS_POSSIBLE && !is_exclusive && (is_for_all || for_readers) && (layout.is_some() || keyed.is_some());
            if !may_join {
                return Ok(Elsewhere::Free(Some(free(None, lock, shared, mark))));
            }
            let e = match self.joined(name, path, mode, locking, layout, keyed, by_sort) {
                Ok(member) => return Ok(Elsewhere::Free(Some(free(Some(member?), lock, shared, mark)))),
                Err(e) => e,
            };
            let records = run_lock::beside(path, RECORDS);
            if mode != OpenMode::Both || self.is_lines {
                return Ok(Elsewhere::WithoutRecords(free(None, lock, shared, mark), records, e));
            }
            // Two who replace records and do not see the locks of each other would lose what the other one wrote: so it has the file alone.
            let alone = if is_own {
                lock.strengthen().unwrap_or(false).then_some(lock)
            } else {
                drop(lock);
                match run_lock::take(&place, true, run_lock::TRIES) {
                    Ok(run_lock::Taken::Lock(lock)) => Some(Rc::new(lock)),
                    _ => None,
                }
            };
            match alone {
                Some(lock) => {
                    own_alone.set(Some(Alone::of(&lock)));
                    Ok(Elsewhere::WithoutRecords(free(None, lock, shared, mark), records, e))
                }
                None => Err(format!("{}, and no locks for records can be had at {}: {e}; the file was not opened", refused_beside_a_run(name, path, mode), records.display())),
            }
        };
        // Those of this run were looked at before.
        let own = OPEN.with_borrow(|open| open.all.iter().filter_map(|h| h.lease.as_ref()).find(|l| l.lock.path() == place).cloned());
        if let Some(lease) = own {
            if !lease.lock.is_held() {
                // Another run came between, see [`RunLock::strengthen`]: what the open files of this one have can be old. So it is until they are closed.
                return Ok(Elsewhere::Locked);
            }
            let is_ours = match is_exclusive {
                true => lease.lock.strengthen(),
                false => Ok(lease.lock.is_held()),
            };
            match is_ours {
                Ok(true) => match mark() {
                    Ok(mark) => return had(lease.lock.clone(), lease.shared.clone(), mark, true),
                    Err(()) => return Ok(Elsewhere::Locked),
                },
                Ok(false) if !lease.lock.is_held() => return Ok(Elsewhere::Locked),
                Ok(false) => {}
                Err(e) => return Ok(Elsewhere::Unlocked(place, e)),
            }
        }
        let place_of_shared = run_lock::beside(path, SHARED);
        // Before the lock itself, so that who finds that one taken finds this one too. Without it the lock still keeps others away.
        let shared = match is_shared {
            true => match run_lock::take(&place_of_shared, false, run_lock::TRIES) {
                Ok(run_lock::Taken::Lock(lock)) => Some(Rc::new(lock)),
                _ => None,
            },
            false => None,
        };
        let tries = if UNAVAILABLE.with_borrow(|places| places.contains(&place)) { 1 } else { run_lock::TRIES };
        match run_lock::take(&place, is_exclusive, tries) {
            Ok(run_lock::Taken::Lock(lock)) => match mark() {
                Ok(mark) => return had(Rc::new(lock), shared, mark, false),
                // The mark of a group which may not be beside this one.
                Err(()) => return Ok(Elsewhere::Locked),
            },
            Ok(run_lock::Taken::Busy) => drop(shared),
            Err(e) => {
                UNAVAILABLE.with_borrow_mut(|places| places.insert(place.clone()));
                return Ok(Elsewhere::Unlocked(place, e));
            }
        }
        // The lock was Busy: another run has the file alone, or is OUTPUT, or EXTEND of a relative or indexed file. Where the table does not let
        // the two open together it is 9/065 (HRLHLHPDFA07).
        if mode == OpenMode::Output || !can_be(false) {
            return Ok(Elsewhere::Locked);
        }
        // One which can be beside a writer has taken the second lock; without it the other one is alone by the general rule.
        let is_without_it = match of_this_run(&place_of_shared, |l| l.shared.as_ref()) {
            Some(own) => !own.is_with_others(run_lock::TRIES),
            None => run_lock::is_free(&place_of_shared, run_lock::TRIES).unwrap_or(false),
        };
        if is_without_it {
            return Ok(Elsewhere::Locked);
        }
        let refused = refused_beside_a_run(name, path, mode);
        if !ways.iter().all(|&own| can_be_shared((mode, own, is_keyed), false)) {
            return Err(format!(
                "{refused}: AUTOLOCK, FILESHARE, MS or the LOCKING, LOCK MODE or SHARING clause is not the same in the programs which have the EXTERNAL file {name}, \
                 and no page tells which program counts; by one of them the status is 9/065, by another one both can have it open \
                 (HRCDRHCDIR1F, HRLHLHDMSO01U913; HRLHLHPDFA07)"
            ));
        }
        // Whether the words of SHARING let both have it is told by the marks. One who comes at the same time and finds the lock taken too has the second
        // lock for a moment, but no mark: `marked` makes one which it takes off again only with the gate, so the look is with it too.
        let gate = run_lock::wait(&run_lock::beside(path, GATE), TRIES_OF_GATE).unwrap_or(None);
        let tries = if gate.is_some() { 1 } else { run_lock::TRIES };
        let is_by_table = match () {
            _ if has_mark(path, FOR_READERS, tries) => mode == OpenMode::Input && is_by_words(Sharing::AllOther),
            _ if has_mark(path, WRITES, tries) => is_by_words(Sharing::AllOther),
            // One of those who only read shares with readers only, whatever the others do.
            _ if mode != OpenMode::Input && has_mark(path, READS, tries) => false,
            // Beside those which only read this one is alone itself.
            _ => is_exclusive,
        };
        drop(gate);
        if !is_by_table {
            return Ok(Elsewhere::Locked);
        }
        // The other one is alone by the general rule (OUTPUT, or EXTEND of a relative or indexed file) while the table lets both have it: UFI025.
        crate::running::decide("UFI025", &self.policy).noted().map_err(|r| r.with(&refused))?;
        Ok(Elsewhere::Locked)
    }

    /// After OPEN of the file `name`, which stays open as long as what this gives is there, and with it `lease`.
    /// `records`: where it has them, if it is relative or indexed; else `layout`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn hold(
        &self,
        name: &str,
        path: &Path,
        mode: OpenMode,
        locking: Option<Locking>,
        records: Option<Records>,
        layout: Option<Layout>,
        lease: Option<Rc<Lease>>,
    ) -> Option<Held> {
        if !path.is_file() {
            return None;
        }
        let path = std::fs::canonicalize(path).unwrap_or_else(|_| path.into());
        let runs = lease.as_ref().and_then(|l| l.runs());
        let held = OPEN.with_borrow_mut(|open| {
            open.last += 1;
            let other = open.all.iter().find(|h| layout.is_some() && h.layout.is_some() && is_same(&h.path, &path) == Some(true));
            let together = other.map(|h| h.together.clone()).unwrap_or_else(|| Rc::new(Together { is_keyed: layout.is_none(), ..Together::default() }));
            together.runs.borrow_mut().extend(runs.clone());
            let held = Held(open.last, together.clone(), runs);
            let length = records.map(|r| FileLength { largest: r.largest, is_varying: r.is_varying, by: name.into(), is_made: mode == OpenMode::Output });
            // The file which was made anew has this length from now on, also for those which still read it.
            if let (OpenMode::Output, Some(made), Some(r)) = (mode, &length, records) {
                let same = |h: &&mut Holder| h.records.is_some_and(|theirs| theirs.is_relative == r.is_relative) && is_same(&h.path, &path) == Some(true);
                open.all.iter_mut().filter(same).for_each(|h| h.length = Some(made.clone()));
            }
            open.all.push(Holder {
                id: open.last,
                unit: run_unit(),
                name: name.into(),
                path,
                mode,
                shares: self.ways(locking),
                locks: self.locks(locking),
                is_told: self.is_told,
                records,
                length,
                layout,
                together,
                lease,
            });
            held
        });
        // The locks which others of this run have by another name of the file. A keyed file keeps them in `keyed`, not here.
        if !held.1.is_keyed {
            let _ = held.publish(None);
        }
        Some(held)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODES: [OpenMode; 4] = [OpenMode::Input, OpenMode::Output, OpenMode::Both, OpenMode::Extend];
    /// Of a sequential file.
    const LAYOUT: Option<Layout> = Some(Layout { organization: Organization::Fixed, largest: 4 });

    thread_local! {
        /// As on a drive for which the system does not tell the numbers of the files.
        pub(super) static HAS_NO_NUMBERS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    /// Two names of one file, hard links, are found by the numbers of the file, on Windows as on UNIX, and another file is another one (HRLHLHCPRO01U019:
    /// "regardless of the location of the file connector"). Where the system tells no numbers the second OPEN is refused, unless both only read.
    #[test]
    fn hard_links_are_one_file_hrlhlhcpro01u019() {
        let folder = std::env::temp_dir().join(format!("cobaltite-one-path-hard-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let [there, hard, other] = ["there", "hard", "other"].map(|name| folder.join(name));
        std::fs::write(&there, b"text").unwrap();
        std::fs::hard_link(&there, &hard).unwrap();
        std::fs::write(&other, b"text").unwrap();
        assert_eq!((is_same(&there, &hard), is_same(&there, &other), is_same(&there, &folder.join("none"))), (Some(true), Some(false), Some(false)));
        // Folders too, which Windows opens only when asked for one.
        let below = folder.join("below");
        std::fs::create_dir(&below).unwrap();
        assert_eq!((is_same(&below, &folder), is_same(&below.join(".."), &folder)), (Some(false), Some(true)));
        // Also while it is open, for reading and for writing.
        let file = std::fs::OpenOptions::new().read(true).write(true).open(&there).unwrap();
        assert_eq!((is_same(&there, &hard), is_same(&hard, &other)), (Some(true), Some(false)));
        drop(file);

        let by = OnePath { is_told: true, shares: vec![None], locks: Vec::new(), is_lines: false, policy: Policy::default() };
        let opened = |path: &Path, mode| by.is_locked("G", path, mode, None, LAYOUT, false, &|| None);
        for first in [OpenMode::Both, OpenMode::Input] {
            let held = by.hold("F", &there, first, None, None, LAYOUT, None);
            for second in MODES {
                let reads = first == OpenMode::Input && second == OpenMode::Input;
                assert_eq!((opened(&hard, second), opened(&other, second)), (Ok(!reads), Ok(false)), "{first:?} {second:?}");
                HAS_NO_NUMBERS.set(true);
                // The same path is the same file all the same.
                assert_eq!(opened(&there, second), Ok(!reads), "{first:?} {second:?}");
                for path in [&hard, &other] {
                    match opened(path, second) {
                        Ok(is_locked) => assert!(reads && !is_locked, "{first:?} {second:?}"),
                        Err(text) => {
                            assert!(!reads && text.starts_with(&format!("not supported: OPEN {} of the file G (", shown(second))), "{text}");
                            assert!(text.contains("as the file F of the same run unit has ") && text.contains("the system does not tell whether these are two names, hard links, of one file"), "{text}");
                        }
                    }
                }
                HAS_NO_NUMBERS.set(false);
            }
            drop(held);
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// What is known by the numbers and by the time at which a file was made: other times are other files.
    #[test]
    fn what_a_file_is_known_by() {
        let at = |s| Some(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(s));
        let is = |number, made| Identity { number, made };
        assert_eq!(are_one(is(Some((1, 2)), at(1)), is(Some((1, 2)), at(1))), Some(true));
        assert_eq!(are_one(is(Some((1, 2)), None), is(Some((1, 3)), None)), Some(false));
        assert_eq!(are_one(is(Some((1, 2)), None), is(Some((2, 2)), None)), Some(false));
        assert_eq!(are_one(is(Some((1, 2)), at(1)), is(Some((1, 2)), at(2))), Some(false));
        assert_eq!(are_one(is(None, at(1)), is(None, at(2))), Some(false));
        assert_eq!((are_one(is(None, at(1)), is(None, at(1))), are_one(is(Some((1, 2)), at(1)), is(None, None))), (None, None));
    }

    /// Without the clauses only two files for INPUT go together (BKFHFHSHAFS002 with Table 14-3 of HRLHLHPDFA07).
    #[test]
    fn only_readers_share_a_file_hrlhlhpdfa07_bkfhfhshafs002() {
        for new in MODES {
            for other in MODES {
                let normal = is_normal((new, sharing(new, None, false)), (other, sharing(other, None, false)));
                assert_eq!(normal, new == OpenMode::Input && other == OpenMode::Input, "{new:?} over {other:?}");
            }
        }
    }

    /// With AUTOLOCK all but OUTPUT go together, and EXTEND of a relative or indexed file does not (HRCDRHCDIR1F,
    /// HRLHLHPDFA07); over a file for INPUT of a program without it, only INPUT.
    #[test]
    fn autolock_shares_all_but_output_hrcdrhcdir1f() {
        let shares = Some(Shares::Directive);
        for new in MODES {
            for other in MODES {
                let normal = is_normal((new, sharing(new, shares, false)), (other, sharing(other, shares, false)));
                assert_eq!(normal, new != OpenMode::Output && other != OpenMode::Output, "{new:?} over {other:?}");
                let keyed = is_normal((new, sharing(new, shares, true)), (other, sharing(other, shares, true)));
                let shared = |m| matches!(m, OpenMode::Input | OpenMode::Both);
                assert_eq!(keyed, shared(new) && shared(other), "{new:?} over {other:?}, with keys");
            }
            let over_reader = is_normal((new, sharing(new, shares, false)), (OpenMode::Input, sharing(OpenMode::Input, None, false)));
            assert_eq!(over_reader, new == OpenMode::Input, "{new:?}");
        }
    }

    /// SHARING as it is written, by Table 14-3 (HRLHLHPDFA07): READ ONLY lets others only read, ALL OTHER lets them write too, NO OTHER, WITH
    /// LOCK and LOCK MODE IS EXCLUSIVE keep readers out as well; an OPEN OUTPUT never succeeds. LOCK MODE IS MANUAL or AUTOMATIC is as ALL
    /// OTHER (BKFHFHSHAFS002).
    #[test]
    fn sharing_by_the_table_hrlhlhpdfa07_bkfhfhshafs002() {
        use OpenMode::{Both, Extend, Input, Output};
        let (no, read, all) = (Some(Shares::NoOther), Some(Shares::ReadOnly), Some(Shares::AllOther));
        let told = |new, own, other, theirs| verdict((new, own, false), (other, theirs, false));
        for other in MODES {
            for theirs in [None, no, read, all] {
                for new in MODES {
                    assert_eq!(told(new, no, other, theirs), Verdict::Locked, "{new:?} over {other:?} {theirs:?}");
                    assert_eq!(told(other, theirs, new, no), Verdict::Locked, "{other:?} {theirs:?} over {new:?}");
                }
                assert_eq!(told(Output, all, other, theirs), Verdict::Locked, "over {other:?} {theirs:?}");
            }
        }
        for new in [Both, Extend] {
            assert_eq!(told(new, read, Input, all), Verdict::Normal);
            assert_eq!(told(new, read, Input, read), Verdict::Locked);
            assert_eq!(told(new, read, Both, all), Verdict::Locked);
            assert_eq!(told(new, all, Input, read), Verdict::Locked);
            assert_eq!(told(new, all, Both, read), Verdict::Locked);
            assert_eq!(told(new, all, Both, all), Verdict::Normal);
        }
        assert_eq!(told(Input, read, Input, read), Verdict::Normal);
        assert_eq!(told(Input, read, Both, all), Verdict::Locked);
        assert_eq!(told(Input, all, Both, read), Verdict::Normal);
        for new in MODES {
            for other in MODES {
                let by_mode = told(new, Some(Shares::Directive), other, Some(Shares::Directive));
                assert_eq!(told(new, Some(Shares::LockMode), other, Some(Shares::LockMode)), by_mode, "{new:?} over {other:?}");
            }
        }
    }

    /// UFI025: with SHARING the table lets others have a file which is open OUTPUT, or a relative or indexed one which is open EXTEND, and
    /// a general rule of the same page does not (HRLHLHPDFA07). LOCK MODE and AUTOLOCK do not share these (HRLHLHPDF209).
    #[test]
    fn output_with_sharing_ufi025_hrlhlhpdfa07() {
        use OpenMode::{Both, Extend, Input, Output};
        let (read, all) = (Some(Shares::ReadOnly), Some(Shares::AllOther));
        for (new, own, other, theirs, is_keyed) in [
            (Input, all, Output, all, false),
            (Input, all, Output, read, false),
            (Both, all, Output, all, false),
            (Input, all, Extend, all, true),
            (Both, Some(Shares::LockMode), Extend, all, true),
            (Extend, all, Both, all, true),
            (Extend, read, Input, all, true),
        ] {
            assert_eq!(verdict((new, own, is_keyed), (other, theirs, is_keyed)), Verdict::Unsettled, "{new:?} {own:?} over {other:?} {theirs:?}");
        }
        for (new, own, other, theirs) in [(Input, None, Output, all), (Both, all, Output, read), (Input, all, Output, Some(Shares::LockMode)), (Output, all, Input, all)] {
            assert_eq!(verdict((new, own, true), (other, theirs, true)), Verdict::Locked, "{new:?} {own:?} over {other:?} {theirs:?}");
        }
        assert_eq!(verdict((Extend, all, false), (Extend, all, false)), Verdict::Normal);
    }

    /// Two runs with a relative index file, by each sharing and mode: what the table does not allow is 9/065, and what it allows is open together
    /// with locks for the records (HRLHLHPDFA07). Where the general rule and the words of SHARING differ (UFI025: OUTPUT, or EXTEND of a relative
    /// or indexed file) the second run asks the point: refused by default, 9/065 with `unguaranteed`. The locks belong to the open files, so those
    /// of one process which does not note them in its list are as those of two runs.
    #[test]
    fn two_runs_by_the_table_hrlhlhpdfa07_hrcdrhcdir1f_bkfhfhshafs012() {
        // LOCKING with MS and LOCK MODE are here as AUTOLOCK, see `sharing`.
        let all = [None, Some(Shares::Directive), Some(Shares::NoOther), Some(Shares::ReadOnly), Some(Shares::AllOther)];
        let keyed = KeyedLayout { is_relative: true, organization: Organization::Fixed, largest: 4, keys: Vec::new() };
        let lock = RecordLocks { by: Locks::Automatic, is_multiple: false, on_write: false, detects: true, retries: false };
        // Each at the same time in a folder of its own, as an OPEN waits before it finds that it cannot have the file.
        let beside = |i: usize, theirs: Option<Shares>, is_settled: bool| {
            let mut policy = Policy::default();
            if is_settled {
                policy.take("UFI025=unguaranteed").unwrap();
            }
            let by = |shares: &[Option<Shares>]| OnePath { is_told: true, shares: shares.to_vec(), locks: vec![lock], is_lines: false, policy: policy.clone() };
            let folder = std::env::temp_dir().join(format!("cobaltite-one-path-{}-{i}-{is_settled}", std::process::id()));
            std::fs::create_dir_all(&folder).unwrap();
            let path = folder.join("data");
            std::fs::write(&path, b"").unwrap();
            for other in MODES {
                let Ok(Elsewhere::Free(Some(lease))) = by(&[theirs]).take("F", &path, other, None, None, false, Some(&keyed)) else { panic!("{other:?} alone") };
                for own in all {
                    for new in MODES {
                        let what = format!("{new:?} with {own:?} over {other:?} with {theirs:?}");
                        let told = verdict((new, own, true), (other, theirs, true));
                        match by(&[own]).take("G", &path, new, None, None, false, Some(&keyed)) {
                            Ok(Elsewhere::Free(second)) => assert!(told == Verdict::Normal && second.is_some(), "{what}"),
                            Ok(Elsewhere::Locked) => assert!(told == Verdict::Locked || is_settled && told == Verdict::Unsettled, "{what}"),
                            Ok(Elsewhere::Unlocked(place, e) | Elsewhere::WithoutRecords(_, place, e)) => panic!("{what}: {}: {e}", place.display()),
                            Err(text) => {
                                assert!(told == Verdict::Unsettled && !is_settled && text.contains("which another run has open") && text.contains("UFI025"), "{what}: {text}")
                            }
                        }
                    }
                }
                // An EXTERNAL file whose programs differ: where one of them could share it, the run is refused.
                if theirs == Some(Shares::Directive) && other == OpenMode::Both {
                    assert!(by(&[None, Some(Shares::Directive)]).take("G", &path, OpenMode::Both, None, None, false, Some(&keyed)).is_err());
                }
                // A program which has the path as a sequential file is kept out as well.
                assert!(matches!(by(&[None]).take("G", &path, OpenMode::Both, None, LAYOUT, false, None), Ok(Elsewhere::Locked)), "{other:?} with {theirs:?}");
                drop(lease);
                assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "{other:?} with {theirs:?}");
            }
            std::fs::remove_dir_all(&folder).unwrap();
        };
        std::thread::scope(|scope| {
            for (i, theirs) in all.into_iter().enumerate() {
                let beside = &beside;
                scope.spawn(move || beside(i, theirs, false));
                scope.spawn(move || beside(i, theirs, true));
            }
        });
    }

    /// A sequential file which is shared with no other keeps other runs from it, also two for INPUT (HRLHLHPDF209, HRLHLHPDFA07), and
    /// is not opened while one of them has the file.
    #[test]
    fn sequential_file_for_one_run_hrlhlhpdf209_hrlhlhpdfa07() {
        let folder = std::env::temp_dir().join(format!("cobaltite-sequential-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("data");
        std::fs::write(&path, b"").unwrap();
        let by = |shares| OnePath { is_told: true, shares: vec![shares], locks: Vec::new(), is_lines: false, policy: Policy::default() };
        for mode in MODES {
            let Ok(Elsewhere::Free(Some(lease))) = by(Some(Shares::NoOther)).take("F", &path, mode, None, LAYOUT, false, None) else { panic!("{mode:?} alone") };
            for own in [None, Some(Shares::NoOther), Some(Shares::LockMode), Some(Shares::AllOther), Some(Shares::ReadOnly)] {
                for new in MODES {
                    assert!(matches!(by(own).take("G", &path, new, None, LAYOUT, false, None), Ok(Elsewhere::Locked)), "{new:?} with {own:?} over {mode:?}");
                }
            }
            drop(lease);
            let Ok(Elsewhere::Free(Some(lease))) = by(None).take("F", &path, mode, None, LAYOUT, false, None) else { panic!("{mode:?} without a clause") };
            for new in MODES {
                assert!(matches!(by(Some(Shares::NoOther)).take("G", &path, new, None, LAYOUT, false, None), Ok(Elsewhere::Locked)), "{new:?} over {mode:?}");
            }
            drop(lease);
            assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "{mode:?}");
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Two runs with a sequential file. By the table they go together or the second one has 9/065 (HRLHLHPDFA07): so without a clause only two for
    /// INPUT do, and with AUTOLOCK, LOCK MODE IS MANUAL or AUTOMATIC or SHARING WITH ALL OTHER all but OUTPUT. Where that needs locks for records,
    /// which is beside I-O of a record sequential file and not of a line sequential one (HRLHLHPDF611), it is refused for a version without them.
    #[test]
    fn sequential_file_of_two_runs_hrlhlhpdf209_hrlhlhpdfa07_hrlhlhpdf611() {
        use OpenMode::{Both, Output};
        let beside = |theirs: Option<Shares>, other: OpenMode, is_lines: bool| {
            let by = |shares| OnePath { is_told: true, shares: vec![shares], locks: Vec::new(), is_lines, policy: Policy::default() };
            let folder = std::env::temp_dir().join(format!("cobaltite-sequential-two-{theirs:?}-{other:?}-{is_lines}-{}", std::process::id()).replace(['(', ')'], "-"));
            std::fs::create_dir_all(&folder).unwrap();
            let path = folder.join("data");
            std::fs::write(&path, b"").unwrap();
            let Ok(Elsewhere::Free(Some(lease))) = by(theirs).take("F", &path, other, None, LAYOUT, false, None) else { panic!("{other:?} with {theirs:?}") };
            for own in [None, Some(Shares::Directive), Some(Shares::LockMode), Some(Shares::AllOther)] {
                for new in MODES {
                    let what = format!("{new:?} with {own:?} over {other:?} with {theirs:?}, lines: {is_lines}");
                    let is_free = verdict((new, own, false), (other, theirs, false)) == Verdict::Normal && (is_lines || new != Both && other != Both);
                    let can_be = can_be_shared((new, own, false), false) && can_be_shared((other, theirs, false), false);
                    match by(own).take("G", &path, new, None, LAYOUT, false, None) {
                        Ok(Elsewhere::Free(Some(_))) => assert!(is_free, "{what}"),
                        Ok(Elsewhere::Locked) => assert!(!is_free && (new == Output || !can_be), "{what}"),
                        Err(text) => assert!(!is_free && new != Output && can_be && text.contains("which another run has open"), "{what}: {text}"),
                        _ => panic!("{what}: no lock"),
                    }
                }
            }
            drop(lease);
            assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "{other:?} with {theirs:?}");
            std::fs::remove_dir_all(&folder).unwrap();
        };
        // Each which is refused waits a moment for the lock which tells it.
        std::thread::scope(|scope| {
            for theirs in [None, Some(Shares::Directive), Some(Shares::LockMode), Some(Shares::AllOther)] {
                for other in MODES {
                    let beside = &beside;
                    scope.spawn(move || beside(theirs, other, false));
                    scope.spawn(move || beside(theirs, other, true));
                }
            }
        });
    }

    /// With locks for their records two runs have a record sequential file open I-O together (HRLHLHPDFA07, HRLHLHPDFB03), if both can look at them, describe the
    /// records in the same way, and each file has one rule for what it locks; and the point UFI033 is asked. What another run has written at the place of
    /// the locks is told.
    #[test]
    fn sequential_records_of_two_runs_hrlhlhpdfa07_hrlhlhpdfb03_hrlhlhpdf409() {
        use OpenMode::{Both, Extend, Input};
        let folder = std::env::temp_dir().join(format!("cobaltite-sequential-records-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("data");
        std::fs::write(&path, b"").unwrap();
        let locks = |by| RecordLocks { by, is_multiple: false, on_write: false, detects: true, retries: false };
        let by = |locks: &[RecordLocks]| {
            OnePath { is_told: true, shares: vec![Some(Shares::LockMode)], locks: locks.to_vec(), is_lines: false, policy: Policy::default() }
        };
        let (one, both) = ([locks(Locks::Manual)], [locks(Locks::Manual), locks(Locks::Automatic)]);
        let unknown = [locks(Locks::Unknown)];
        let longer = Some(Layout { organization: Organization::Fixed, largest: 5 });
        // What the first and the second have, and what the text of the refusal has.
        type Side<'a> = (&'a [RecordLocks], OpenMode, Option<Layout>, bool);
        let plain = |mode| -> Side { (&one, mode, LAYOUT, false) };
        let cases: [(Side, Side, &str); 14] = [
            (plain(Both), plain(Both), ""),
            (plain(Both), plain(Input), ""),
            (plain(Extend), plain(Both), ""),
            (plain(Both), (&[], Input, LAYOUT, false), "with locks for each record, which are not done here"),
            ((&[], Extend, LAYOUT, false), plain(Both), "with locks for each record, which are not done here"),
            (plain(Both), (&one, Input, LAYOUT, true), "with locks for each record, which are not done here"),
            (plain(Both), (&one, Both, longer, false), "do not describe its records in the same way"),
            ((&one, Input, longer, false), plain(Both), "do not describe its records in the same way"),
            ((&one, Input, longer, false), plain(Extend), ""),
            (plain(Both), (&both, Input, LAYOUT, false), "programs which have the EXTERNAL file G,"),
            ((&both, Both, LAYOUT, false), plain(Input), "programs which have the EXTERNAL file of the other run,"),
            (plain(Input), (&unknown, Both, LAYOUT, false), "UFI033"),
            ((&unknown, Both, LAYOUT, false), plain(Both), "UFI033"),
            ((&unknown, Input, LAYOUT, false), plain(Both), ""),
        ];
        for (i, (first, second, why)) in cases.into_iter().enumerate() {
            let taken = |name: &str, (locks, mode, layout, by_sort): Side| by(locks).take(name, &path, mode, None, layout, by_sort, None);
            let Ok(Elsewhere::Free(Some(lease))) = taken("F", first) else { panic!("{i}: alone") };
            match taken("G", second) {
                Ok(Elsewhere::Free(Some(_))) => assert_eq!(why, "", "{i}"),
                Err(text) => assert!(!why.is_empty() && text.starts_with("not supported: OPEN ") && text.contains("which another run has open") && text.contains(why), "{i}: {text}"),
                _ => panic!("{i}"),
            }
            drop(lease);
            assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "{i}");
        }
        std::fs::write(folder.join("data.cobaltite-records"), b"text").unwrap();
        // The lock stays: I-O has the file alone, and is refused beside another run, and those who do not replace records are there together.
        let open = |mode| by(&one).take("F", &path, mode, None, LAYOUT, false, None);
        let Ok(Elsewhere::WithoutRecords(first, place, e)) = open(Both) else { panic!("something else is there") };
        assert!(place.ends_with("data.cobaltite-records") && e.to_string().contains("is not one of these files"), "{e}");
        for mode in [Both, Extend, Input] {
            assert!(open(mode).is_err_and(|text| text.contains("which another run has open")), "{mode:?}");
        }
        drop(first);
        for mode in [Extend, Input] {
            let Ok(Elsewhere::WithoutRecords(first, ..)) = open(mode) else { panic!("{mode:?}") };
            assert!(matches!(open(Extend), Ok(Elsewhere::WithoutRecords(..))) && matches!(open(Input), Ok(Elsewhere::WithoutRecords(..))), "{mode:?}");
            assert!(open(Both).is_err_and(|text| text.contains("which another run has open, and no locks for records can be had at ")), "{mode:?}");
            drop(first);
        }
        std::fs::remove_dir_all(&folder).unwrap();
        cobaltite_rules::unspecified::take_reached();
    }

    /// Two runs which each have a file open by two names, hard links, and look at its records by one of them each, one by the first and one by the second: they never
    /// wait for each other (HRLHLHPDFB03, HRLHLHPDFA07). Each thread is as a run of its own.
    #[cfg(unix)]
    #[test]
    fn two_names_of_a_file_in_two_runs_hrlhlhpdfb03_hrlhlhpdfa07() {
        let folder = std::env::temp_dir().join(format!("cobaltite-two-names-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let names = [folder.join("data"), folder.join("link")];
        std::fs::write(&names[0], b"").unwrap();
        std::fs::hard_link(&names[0], &names[1]).unwrap();
        let (told, tells) = std::sync::mpsc::channel();
        for own in 0..2 {
            let (names, told) = (names.clone(), told.clone());
            std::thread::spawn(move || {
                let locks = RecordLocks { by: Locks::Manual, is_multiple: false, on_write: false, detects: true, retries: false };
                let rule = OnePath { is_told: true, shares: vec![Some(Shares::LockMode)], locks: vec![locks], is_lines: false, policy: Policy::default() };
                let open = |path: &PathBuf| {
                    let Ok(Elsewhere::Free(lease)) = rule.take("F", path, OpenMode::Both, None, LAYOUT, false, None) else { panic!("{}", path.display()) };
                    rule.hold("F", path, OpenMode::Both, None, None, LAYOUT, lease).unwrap()
                };
                // In another order in each.
                let held = [open(&names[own]), open(&names[1 - own])];
                assert_eq!(held[0].all_runs().len(), 2);
                for i in 0..3000u64 {
                    let _turns = held[0].turns(i % 3 != 0).unwrap();
                    assert!(matches!(held[0].is_locked(i, &rule.policy), Ok(LockedBy::Nobody)));
                }
                drop(held);
                told.send(own).unwrap();
            });
        }
        for _ in 0..2 {
            tells.recv_timeout(std::time::Duration::from_secs(120)).expect("both end");
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Beside a run which extends the file with AUTOLOCK one who writes and shares only with readers has 9/065 by the table (HRLHLHPDFA07).
    #[test]
    fn a_writer_for_readers_beside_one_which_extends_hrlhlhpdfa07() {
        let folder = std::env::temp_dir().join(format!("cobaltite-sequential-for-readers-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("data");
        std::fs::write(&path, b"").unwrap();
        let by = |shares| OnePath { is_told: true, shares: vec![Some(shares)], locks: Vec::new(), is_lines: false, policy: Policy::default() };
        let Ok(Elsewhere::Free(Some(lease))) = by(Shares::Directive).take("F", &path, OpenMode::Extend, None, LAYOUT, false, None) else { panic!("alone") };
        for mode in [OpenMode::Extend, OpenMode::Both] {
            assert!(matches!(by(Shares::ReadOnly).take("G", &path, mode, None, LAYOUT, false, None), Ok(Elsewhere::Locked)), "{mode:?}");
        }
        drop(lease);
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// SHARING WITH READ ONLY for INPUT lets others read only (HRLHLHPDFA07): beside a sequential file which writes without a clause, or with AUTOLOCK, it is
    /// 9/065 whichever was first. Files of one run are looked at before, and do not find the marks of each other.
    #[test]
    fn sequential_reader_beside_a_writer_hrlhlhpdfa07() {
        let folder = std::env::temp_dir().join(format!("cobaltite-sequential-marks-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("data");
        std::fs::write(&path, b"").unwrap();
        let by = |shares| OnePath { is_told: true, shares: vec![shares], locks: Vec::new(), is_lines: false, policy: Policy::default() };
        let reader = (Some(Shares::ReadOnly), OpenMode::Input);
        for writer in [(None, OpenMode::Both), (None, OpenMode::Extend), (Some(Shares::Directive), OpenMode::Both), (Some(Shares::Directive), OpenMode::Extend)] {
            for (first, second) in [(reader, writer), (writer, reader)] {
                let what = format!("{second:?} after {first:?}");
                let Ok(Elsewhere::Free(Some(lease))) = by(first.0).take("F", &path, first.1, None, LAYOUT, false, None) else { panic!("{first:?} alone") };
                assert!(matches!(by(second.0).take("G", &path, second.1, None, LAYOUT, false, None), Ok(Elsewhere::Locked)), "{what}");
                let held = by(first.0).hold("F", &path, first.1, None, None, LAYOUT, Some(lease));
                assert!(held.is_some());
                let Ok(Elsewhere::Free(Some(lease))) = by(second.0).take("G", &path, second.1, None, LAYOUT, false, None) else { panic!("{what}, in one run") };
                // The mark of the second stays when the first is closed. What the first told of AUTOLOCK does too, so a third is not opened either way.
                drop(held);
                let third = by(first.0).take("H", &path, first.1, None, LAYOUT, false, None);
                assert!(matches!(third, Ok(Elsewhere::Locked)) || first.0 == Some(Shares::Directive) && third.is_err(), "{what}");
                drop(lease);
                assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "{what}");
            }
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// One who extends the file with AUTOLOCK and fails again and again, as a reader with SHARING WITH READ ONLY has it, does not keep other readers out;
    /// and of a reader and one who extends which come at once exactly one has it (HRLHLHPDFA07). Each thread is as a run of its own.
    #[test]
    fn one_which_fails_keeps_nobody_out_hrlhlhpdfa07() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Barrier;
        let folder = std::env::temp_dir().join(format!("cobaltite-sequential-gate-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("data");
        std::fs::write(&path, b"").unwrap();
        let by = |shares| OnePath { is_told: true, shares: vec![shares], locks: Vec::new(), is_lines: false, policy: Policy::default() };
        let read = || by(Some(Shares::ReadOnly)).take("R", &path, OpenMode::Input, None, LAYOUT, false, None);
        let write = || by(Some(Shares::Directive)).take("W", &path, OpenMode::Extend, None, LAYOUT, false, None);
        let Ok(Elsewhere::Free(Some(first))) = read() else { panic!("alone") };
        let is_over = AtomicBool::new(false);
        std::thread::scope(|scope| {
            let writer = scope.spawn(|| {
                let mut always_failed = true;
                while !is_over.load(Ordering::SeqCst) {
                    always_failed &= matches!(write(), Ok(Elsewhere::Locked));
                }
                always_failed
            });
            let kept_out = (0..200).filter(|_| !matches!(read(), Ok(Elsewhere::Free(Some(_))))).count();
            is_over.store(true, Ordering::SeqCst);
            assert_eq!(kept_out, 0);
            assert!(writer.join().unwrap());
        });
        drop(first);
        // Both keep what they have until the other one has tried.
        let (start, tried) = (Barrier::new(2), Barrier::new(2));
        let had = |open: &dyn Fn() -> Result<Elsewhere, String>| -> Vec<bool> {
            let once = |_| {
                start.wait();
                let is = open();
                tried.wait();
                matches!(is, Ok(Elsewhere::Free(Some(_))))
            };
            (0..100).map(once).collect()
        };
        std::thread::scope(|scope| {
            let writer = scope.spawn(|| had(&write));
            let readers = had(&read);
            for (i, (r, w)) in readers.into_iter().zip(writer.join().unwrap()).enumerate() {
                assert!(r != w, "{i}: reader {r}, writer {w}");
            }
        });
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// While something keeps the gate, as a run which the system stopped, two who extend the file with AUTOLOCK are open together all the same, one with
    /// SHARING WITH READ ONLY still finds them, and of a reader and a writer which come at once never both have the file (HRLHLHPDFA07).
    #[test]
    fn a_gate_which_stays_closed_hrlhlhpdfa07() {
        let folder = std::env::temp_dir().join(format!("cobaltite-sequential-closed-gate-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("data");
        std::fs::write(&path, b"").unwrap();
        let by = |shares| OnePath { is_told: true, shares: vec![shares], locks: Vec::new(), is_lines: false, policy: Policy::default() };
        let extend = Some(Shares::Directive);
        let Ok(run_lock::Taken::Lock(gate)) = run_lock::take(&run_lock::beside(&path, GATE), true, 1) else { panic!("no gate") };
        let Ok(Elsewhere::Free(Some(first))) = by(extend).take("F", &path, OpenMode::Extend, None, LAYOUT, false, None) else { panic!("the first") };
        let Ok(Elsewhere::Free(Some(second))) = by(extend).take("G", &path, OpenMode::Extend, None, LAYOUT, false, None) else { panic!("the second") };
        assert!(matches!(by(Some(Shares::ReadOnly)).take("H", &path, OpenMode::Input, None, LAYOUT, false, None), Ok(Elsewhere::Locked)));
        drop((first, second));
        let Ok(Elsewhere::Free(Some(reader))) = by(Some(Shares::ReadOnly)).take("H", &path, OpenMode::Input, None, LAYOUT, false, None) else { panic!("the reader") };
        assert!(matches!(by(extend).take("F", &path, OpenMode::Extend, None, LAYOUT, false, None), Ok(Elsewhere::Locked)));
        drop(reader);
        // Each thread is as a run of its own, and keeps what it has until the other one has tried.
        let (start, tried) = (std::sync::Barrier::new(2), std::sync::Barrier::new(2));
        let had = |shares, mode| -> Vec<bool> {
            let once = |_| {
                start.wait();
                let is = by(shares).take("F", &path, mode, None, LAYOUT, false, None);
                tried.wait();
                matches!(is, Ok(Elsewhere::Free(Some(_))))
            };
            (0..5).map(once).collect()
        };
        std::thread::scope(|scope| {
            let writer = scope.spawn(|| had(extend, OpenMode::Extend));
            let readers = had(Some(Shares::ReadOnly), OpenMode::Input);
            for (i, (r, w)) in readers.into_iter().zip(writer.join().unwrap()).enumerate() {
                assert!(!(r && w), "{i}: both have it");
            }
        });
        drop(gate);
        // Two which let go at the same moment can leave an empty file, which the next one removes.
        for (shares, mode) in [(extend, OpenMode::Extend), (Some(Shares::ReadOnly), OpenMode::Input)] {
            assert!(matches!(by(shares).take("F", &path, mode, None, LAYOUT, false, None), Ok(Elsewhere::Free(Some(_)))), "{mode:?}");
        }
        let left: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(left, ["data"]);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Who finds the lock taken looks for the marks with the gate: while another run has it, which can make or take off a mark then, the look waits, and finds what is
    /// there after that. Here it is the mark of one which writes and shares with all by the words of SHARING, so the point UFI025 (HRLHLHPDFA07).
    #[test]
    fn the_look_for_marks_waits_for_the_gate_ufi025_hrlhlhpdfa07() {
        let folder = std::env::temp_dir().join(format!("cobaltite-look-with-gate-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("data");
        std::fs::write(&path, b"").unwrap();
        let had = |of, is_alone| match run_lock::take(&run_lock::beside(&path, of), is_alone, 1) {
            Ok(run_lock::Taken::Lock(lock)) => lock,
            _ => panic!("no {of}"),
        };
        let open = || {
            let one_path = OnePath { is_told: true, shares: vec![Some(Shares::AllOther)], locks: Vec::new(), is_lines: false, policy: Policy::default() };
            one_path.take("F", &path, OpenMode::Input, None, None, false, None)
        };
        let _others = (had(LOCK, true), had(SHARED, false));
        // Without a mark the other one is alone, and nothing is asked.
        assert!(matches!(open(), Ok(Elsewhere::Locked)));
        let gate = had(GATE, true);
        std::thread::scope(|scope| {
            let looks = scope.spawn(|| open().err());
            // Longer than it tries the lock, and shorter than it waits for the gate.
            std::thread::sleep(run_lock::PAUSE * (run_lock::TRIES + TRIES_OF_GATE / 2) as u32);
            assert!(!looks.is_finished());
            let _mark = had(WRITES, false);
            drop(gate);
            let why = looks.join().unwrap().expect("is refused");
            assert!(why.contains("which another run has open") && why.contains("UFI025"), "{why}");
        });
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Where no lock can be had a sequential file is open all the same, and that is told, with a clause and without one (HRLHLHPDF209, HRLHLHPDFA07).
    #[test]
    fn sequential_file_without_a_lock_hrlhlhpdf209() {
        let folder = std::env::temp_dir().join(format!("cobaltite-sequential-none-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("data");
        std::fs::write(&path, b"").unwrap();
        std::fs::write(folder.join("data.cobaltite-lock"), b"text").unwrap();
        let by = |shares| OnePath { is_told: true, shares: vec![shares], locks: Vec::new(), is_lines: false, policy: Policy::default() };
        for shares in [None, Some(Shares::Directive), Some(Shares::LockMode), Some(Shares::NoOther)] {
            assert!(matches!(by(shares).take("F", &path, OpenMode::Both, None, LAYOUT, false, None), Ok(Elsewhere::Unlocked(..))), "{shares:?}");
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Several runs with AUTOLOCK which come at the same time while one without it has the file: for a moment each has the lock which
    /// tells that it shares the file, but it is the one without it who keeps them out, with 9/065 (HRLHLHPDFA07).
    #[test]
    fn runs_which_come_at_once_hrlhlhpdfa07_hrcdrhcdir1f() {
        let folder = std::env::temp_dir().join(format!("cobaltite-at-once-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("data");
        std::fs::write(&path, b"").unwrap();
        let by = |shares| OnePath { is_told: true, shares: vec![shares], locks: Vec::new(), is_lines: false, policy: Policy::default() };
        let Ok(Elsewhere::Free(Some(_lease))) = by(None).take("F", &path, OpenMode::Both, None, None, false, None) else { panic!("alone") };
        let place = run_lock::beside(&path, SHARED);
        let Ok(run_lock::Taken::Lock(moment)) = run_lock::take(&place, false, 1) else { panic!("{}", place.display()) };
        let is_over = std::sync::atomic::AtomicBool::new(false);
        std::thread::scope(|scope| {
            let is_over = &is_over;
            scope.spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(40));
                drop(moment);
                is_over.store(true, std::sync::atomic::Ordering::SeqCst);
            });
            // On a busy machine the moment can be longer than `take` waits, which then refuses: what comes after it counts.
            loop {
                let was_over = is_over.load(std::sync::atomic::Ordering::SeqCst);
                if matches!(by(Some(Shares::Directive)).take("G", &path, OpenMode::Both, None, None, false, None), Ok(Elsewhere::Locked)) {
                    break;
                }
                assert!(!was_over, "nobody shares the file any more");
            }
        });
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Two files of one run which are open together (INPUT twice, or UFI024 with `unguaranteed`) have one lock, which is there
    /// until the last one is closed, and is for this run alone as soon as one of them writes.
    #[test]
    fn files_of_one_run_have_the_lock_together_ufi024() {
        let folder = std::env::temp_dir().join(format!("cobaltite-one-lease-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("data");
        std::fs::write(&path, b"").unwrap();
        let rule = OnePath { is_told: false, shares: vec![None], locks: Vec::new(), is_lines: false, policy: Policy::default() };
        let open = |mode| {
            let Ok(Elsewhere::Free(Some(lease))) = rule.take("F", &path, mode, None, None, false, None) else { panic!("{mode:?}") };
            rule.hold("F", &path, mode, None, None, None, Some(lease))
        };
        // Another thread has a list of its own, as another run has.
        let elsewhere = |mode| {
            let (rule, path) = (rule.clone(), path.clone());
            std::thread::spawn(move || matches!(rule.take("G", &path, mode, None, None, false, None), Ok(Elsewhere::Free(_)))).join().unwrap()
        };
        let first = open(OpenMode::Input);
        assert!(elsewhere(OpenMode::Input) && !elsewhere(OpenMode::Both));
        let second = open(OpenMode::Both);
        assert!(!elsewhere(OpenMode::Input));
        drop(first);
        assert!(!elsewhere(OpenMode::Input));
        drop(second);
        assert!(elsewhere(OpenMode::Both));
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// FBR-204: a lock which was lost while it was changed (Windows) lets the run open the file no more, though nobody has it, until the file which was opened under it is closed: its records
    /// can be old, and another OPEN would join them.
    #[test]
    fn a_lost_lock_keeps_the_run_out() {
        let folder = std::env::temp_dir().join(format!("cobaltite-lost-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("data");
        std::fs::write(&path, b"").unwrap();
        let rule = for_one_writer();
        let take = |mode| take_for_one_writer("F", &path, mode).unwrap();
        let Elsewhere::Free(Some(lease)) = take(OpenMode::Input) else { panic!("is free") };
        lease.lock.lose();
        let held = rule.hold("F", &path, OpenMode::Input, None, None, None, Some(lease));
        for mode in MODES {
            assert!(matches!(take(mode), Elsewhere::Locked), "{mode:?}");
        }
        drop(held);
        for mode in MODES {
            assert!(matches!(take(mode), Elsewhere::Free(Some(_))), "{mode:?}");
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
