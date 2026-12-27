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
//! files, which locks records unless it is EXCLUSIVE, and is AUTOMATIC without the clause (HRLHLHDMSO01U913). The OPEN which is not allowed has the file status 9/065
//! (BKFHFHSHAFS012), and nothing happens to the file. The processes of a run, those of the service groups of OpenTP1, are on the
//! same thread and in the same list: for them the rule is the same (HRLHLHCPRO01U019).
//!
//! Two sequential files need locks for records only where one of them is a record sequential file open I-O: "Record sequential files opened for
//! INPUT can be shared between run units but records cannot be locked", EXTEND with AUTOLOCK has "No lock", and in a line sequential file "records
//! cannot be locked" in any mode (10.1.6.5.3, 10.1.6.5.4 and Tables 10-5 and 10-6 of lrpdf6, Server Express 2.0; HRLHLHPDF611, BKFHFHSHAFS003). What
//! they have together is [`Together`].
//!
//! Between separate runs the rule is that one too. A file is locked for it by [`crate::run_lock`] from its
//! OPEN to its CLOSE, together with others for INPUT, else alone ([`OnePath::take`]); sequential files which need no locks for records are open
//! together. Here all versions agree: files opened OUTPUT,
//! I-O or EXTEND are exclusive by default in COBOL 3.2 too (its release notes, main.1), which always looked at the requests of
//! another run unit ("Detection of multiple OPENs", changes.1), and in Object COBOL 4.1, with 9/065 (6.2.1 and 6.2.2 of fhmusr).
//!
//! A file which is open OUTPUT, or a relative or indexed one which is open EXTEND, is always exclusive by a general rule of OPEN, while
//! the table lets others have it with SHARING WITH ALL OTHER or READ ONLY (HRLHLHPDFA07): where the two differ it is the point UFI025.
//!
//! COBOL 3.2 and Object COBOL 4.1 do not look at the files of the same run unit on UNIX unless the run-time tunable
//! `same_proc_excl_detection` is TRUE, and no page tells what each of two such files then sees of the other: UFI024.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

use cobaltite_rules::unspecified::{registry, Decision, Policy};
use serde::{Deserialize, Serialize};

use crate::files::{OpenMode, Organization};
use crate::keyed::Records;
use crate::record_locks::{Locks, RecordLocks, Table};
use crate::run_lock::{self, RunLock};

/// How a file is shared other than by its mode alone. Who shares it with those who write too needs a lock for each record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Shares {
    /// AUTOLOCK or FILESHARE.
    Directive,
    /// LOCKING IS MANUAL or AUTOMATIC of a relative or indexed file with MS.
    Records,
    /// LOCK MODE IS MANUAL or AUTOMATIC (HRLHLHPDF209), or the directive RM, which sets it (HRCDRHCDIR5R).
    LockMode,
    /// LOCK MODE IS EXCLUSIVE, OPEN WITH LOCK or SHARING WITH NO OTHER.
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
    /// Also NO LOCKING.
    Exclusive,
    /// MANUAL or AUTOMATIC.
    Records { is_manual: bool },
    /// SHARING WITH NO OTHER, or WITH LOCK.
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
}

/// What the sequential files have together which are open on one path in this run.
#[derive(Debug, Default)]
pub(crate) struct Together {
    /// The locks for their records, by where these start in the file.
    pub(crate) locks: RefCell<Table>,
    /// How many records were replaced. Who reads can have the old ones in its buffer.
    pub(crate) replaced: Cell<u64>,
}

/// What keeps other runs from a file. Files of this run which are open on one path have it together.
#[derive(Debug)]
pub(crate) struct Lease {
    lock: Rc<RunLock>,
    /// Beside the lock while the file can be open together with one which writes ([`can_be_shared`]): it tells another run which is shared in that way,
    /// and finds the lock taken, that both could have the file open.
    shared: Option<Rc<RunLock>>,
    /// Of this file alone: what tells the other group of sequential files that it is open, see [`marked`].
    mark: Option<RunLock>,
}

/// What [`OnePath::take`] gives.
pub(crate) enum Elsewhere {
    /// The OPEN goes on, and other runs are kept from the file while this is there. None for what is no regular file.
    Free(Option<Rc<Lease>>),
    /// The OPEN goes on, but no lock can be had, for the reason of the second at the place of the first: see [`warn_unlocked`].
    Unlocked(PathBuf, std::io::Error),
    /// Another run has it so that the status is 9/065.
    Locked,
}

/// What the names of the files with the locks have after that of the data.
const LOCK: &str = ".cobaltite-lock";
const SHARED: &str = ".cobaltite-shared";
/// Sequential files which write and which others can have open too.
const WRITES: &str = ".cobaltite-writes";
/// Sequential files for INPUT beside which nobody can write.
const READS: &str = ".cobaltite-reads";
/// Who has the lock on this one makes one of the other two and then looks for the other one.
const GATE: &str = ".cobaltite-gate";
/// How often it is waited for. It is given back at once, unless the system stops the run which has it; then the others go on without it.
const TRIES_OF_GATE: usize = 100;

struct Holder {
    id: u64,
    name: String,
    path: PathBuf,
    mode: OpenMode,
    shares: Vec<Option<Shares>>,
    locks: Vec<RecordLocks>,
    is_told: bool,
    /// Where a relative or indexed file has its records, and the locks for them. None for a sequential one.
    records: Option<Records>,
    /// None for a relative or indexed one.
    layout: Option<Layout>,
    together: Rc<Together>,
    lease: Option<Rc<Lease>>,
}

impl Holder {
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

/// Why it is not known what a file locks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unsettled {
    /// The programs which have an EXTERNAL file differ in it.
    Programs,
    /// UFI033.
    NoLockMode,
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

/// While this is there the file is open.
#[derive(Debug)]
pub(crate) struct Held(u64, Rc<Together>);

impl Held {
    /// Who has the locks for records.
    pub(crate) fn id(&self) -> u64 {
        self.0
    }

    /// What a sequential file has with the others on its path.
    pub(crate) fn together(&self) -> &Together {
        &self.1
    }

    /// Another program which was called has the open file `name`, an EXTERNAL one, too, so that these are its locks now. `Err`: another file has
    /// the path open too, and it is not known any more what each of them locks.
    pub(crate) fn has_locks(&self, name: &str, locks: &[RecordLocks]) -> Result<(), String> {
        OPEN.with_borrow_mut(|open| {
            let Some(own) = open.all.iter_mut().find(|h| h.id == self.0) else { return Ok(()) };
            own.locks = locks.to_vec();
            let (mode, path) = (own.mode, own.path.clone());
            // Records are locked only by one which is open I-O.
            let is_other = |h: &&Holder| h.id != self.0 && (mode == OpenMode::Both || h.mode == OpenMode::Both) && is_same(&h.path, &path) == Some(true);
            match open.all.iter().find(is_other).filter(|_| locks.len() > 1) {
                Some(h) => Err(format!(
                    "not supported: the file {name} ({}) is open {}, and the file {} of the same run unit has it open {}: {}",
                    path.display(),
                    shown(mode),
                    h.name,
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
        // CLOSE frees them (BKFHFHSHAFS008).
        self.1.locks.borrow_mut().free_all(self.0);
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
    // Without a right to read or write, which is enough for this, and possible whoever has the file open.
    let file = match std::fs::OpenOptions::new().access_mode(0).open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        Err(_) => return Some(Identity { number: None, made: None }),
    };
    let number = winapi_util::file::information(&file).ok().map(|i| (i.volume_serial_number(), i.file_index()));
    // An index of only zeros or only ones is none.
    Some(Identity { number: number.filter(|n| !matches!(n.1, 0 | u64::MAX)), made: file.metadata().and_then(|m| m.created()).ok() })
}

#[cfg(not(any(unix, windows)))]
fn identity(path: &Path) -> Option<Identity> {
    path.exists().then_some(Identity { number: None, made: None })
}

/// Whether two files are one: `None` if that is not known.
fn are_one(a: Identity, b: Identity) -> Option<bool> {
    if matches!((a.made, b.made), (Some(a), Some(b)) if a != b) {
        return Some(false);
    }
    Some(a.number? == b.number?)
}

/// Whether two paths are of one file which is there, whatever they look like: also two hard links. `None` if that is not known.
fn is_same(a: &Path, b: &Path) -> Option<bool> {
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

fn shown(mode: OpenMode) -> &'static str {
    match mode {
        OpenMode::Input => "INPUT",
        OpenMode::Output => "OUTPUT",
        OpenMode::Both => "I-O",
        OpenMode::Extend => "EXTEND",
    }
}

/// Two sequential files which have the lock on `path` together although Table 14-3 does not let both be open (HRLHLHPDFA07): one which writes and is
/// shared with all, and one for INPUT which is shared only with those who read. Each makes a mark, `ours`, for its own group and then looks for
/// one of the other group in another run; if that is there it takes its own off again. Only one run does that at a time ([`GATE`]): so of two which come
/// at once one has the file, and nobody finds the mark of one which fails. Where the gate stays busy it goes on without it. As the mark comes before the
/// look, runs of both groups never have the file together then either; two which come in the same moment can both fail. Gives the mark, none where it cannot be had. `Err`:
/// another run is there.
fn marked(path: &Path, ours: &str, theirs: &str) -> Result<Option<RunLock>, ()> {
    // Where this file cannot be made the marks cannot either.
    let gate = run_lock::wait(&run_lock::beside(path, GATE), TRIES_OF_GATE).unwrap_or(None);
    // Others who look have the lock for a moment. With the gate there are none.
    let tries = if gate.is_some() { 1 } else { run_lock::TRIES };
    // Dropped before the gate if the other group is there.
    let mark = match run_lock::take(&run_lock::beside(path, ours), false, run_lock::TRIES) {
        Ok(run_lock::Taken::Lock(mark)) => Some(mark),
        _ => None,
    };
    let theirs = run_lock::beside(path, theirs);
    // Those of this run were looked at before.
    let is_own = || OPEN.with_borrow(|open| open.all.iter().filter_map(|h| h.lease.as_ref()?.mark.as_ref()).any(|m| m.path() == theirs));
    if theirs.exists() && !is_own() && !run_lock::is_free(&theirs, tries).unwrap_or(true) {
        return Err(());
    }
    drop(gate);
    Ok(mark)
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

    /// Whether the modes alone tell who shares the file, without locks for its records.
    pub(crate) fn is_by_mode(&self) -> bool {
        self.is_told && self.shares.iter().all(|s| matches!(s, None | Some(Shares::NoOther)))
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

    /// Whether others can write a sequential file too while this OPEN has it, as neither needs locks for records: EXTEND, and I-O of a line
    /// sequential one, where they are shared with all. "Records that are appended to the file are in unspecified order" then (lrpdfb of Server
    /// Express 2.0; HRLHLHPDFB03).
    pub(crate) fn writes_with_others(&self, mode: OpenMode, locking: Option<Locking>, is_keyed: bool) -> bool {
        let is_without_locks = mode == OpenMode::Extend || mode == OpenMode::Both && self.is_lines;
        !is_keyed && is_without_locks && self.ways(locking).iter().all(|&own| sharing(mode, own, false) == Sharing::AllOther)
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
                    "not supported: OPEN {} of the file {name} ({}), as the file {} of the same run unit has {} open {}, and the system does not tell whether \
                     these are two names, hard links, of one file, which the two could not have open together (HRLHLHCPRO01U019)",
                    shown(mode),
                    path.display(),
                    h.name,
                    h.path.display(),
                    shown(h.mode)
                ));
            }
            for h in others {
                let place = format!(
                    "not supported: OPEN {} of the file {name} ({}), which the file {} of the same run unit has open {}",
                    shown(mode),
                    path.display(),
                    h.name,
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
                        registry().decide("UFI025", &self.policy).noted().map_err(|r| r.with(&place))?;
                        return Ok(true);
                    }
                    let unsettled = || match h.unsettled_locks(mode, &locks) {
                        None => Ok(()),
                        Some(Unsettled::Programs) => Err(format!("{place}: {}", programs_differ(if locks.len() > 1 { name } else { &h.name }))),
                        // The value is that it locks nothing.
                        Some(Unsettled::NoLockMode) => registry().decide("UFI033", &self.policy).noted().map(drop).map_err(|r| r.with(&place)),
                    };
                    let has_locks = !locks.is_empty() && !h.locks.is_empty();
                    if let (Some(own), Some(theirs)) = (layout, h.layout) {
                        let needs_locks = !self.is_lines && (mode == OpenMode::Both || h.mode == OpenMode::Both);
                        if !own.is_as(theirs) {
                            return Err(format!(
                                "{place}, and the two do not describe its records in the same way, in the ORGANIZATION, in whether their length varies, or in the length which all \
                                 have: both can have it open (HRLHLHPDFA07), which is not done here then"
                            ));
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
                registry().decide("UFI024", &self.policy).noted().map_err(|r| r.with(&place))?;
            }
            Ok(false)
        })
    }

    /// Before OPEN of the file `name`, after [`OnePath::is_locked`]: takes the file for this run, or tells that another run has it, or that no lock
    /// can be had. `Err`: why the run is refused. Who reads has the lock together with others, and so have sequential files which write where others
    /// can do it too ([`OnePath::writes_with_others`]); those of the two who do not go together find the mark of the other one ([`marked`]).
    pub(crate) fn take(&self, name: &str, path: &Path, mode: OpenMode, locking: Option<Locking>, is_keyed: bool) -> Result<Elsewhere, String> {
        // Looked at once: between two looks another run can make the file or put a new one in its place.
        let is_other = path.as_os_str().is_empty() || std::fs::metadata(path).is_ok_and(|m| !m.is_file());
        if is_other {
            return Ok(Elsewhere::Free(None));
        }
        let place = run_lock::beside(path, LOCK);
        let ways = self.ways(locking);
        // The programs of an EXTERNAL file agree in whether it is shared with no other (`externals` of cobaltite-ir).
        let is_alone = ways.contains(&Some(Shares::NoOther));
        let is_exclusive = is_alone || mode != OpenMode::Input && !self.writes_with_others(mode, locking, is_keyed);
        // Those who have the lock together, but not alone, and do not all go together.
        let mark = || match () {
            _ if is_keyed || is_exclusive => Ok(None),
            _ if mode != OpenMode::Input => marked(path, WRITES, READS),
            _ if ways.iter().any(|&own| sharing(mode, own, false) != Sharing::AllOther) => marked(path, READS, WRITES),
            _ => Ok(None),
        };
        // Those of this run were looked at before.
        let own = OPEN.with_borrow(|open| open.all.iter().filter_map(|h| h.lease.as_ref()).find(|l| l.lock.path() == place).cloned());
        let has_own = own.is_some();
        if let Some(lease) = own {
            let is_ours = match is_exclusive {
                true => lease.lock.strengthen(),
                false => Ok(lease.lock.is_held()),
            };
            match is_ours {
                Ok(true) => {
                    if let Ok(mark) = mark() {
                        return Ok(Elsewhere::Free(Some(Rc::new(Lease { lock: lease.lock.clone(), shared: lease.shared.clone(), mark }))));
                    }
                }
                Ok(false) => {}
                Err(e) => return Ok(Elsewhere::Unlocked(place, e)),
            }
        }
        let can_be = |is_settled| ways.iter().any(|&own| can_be_shared((mode, own, is_keyed), is_settled));
        let is_shared = can_be(matches!(registry().decide("UFI025", &self.policy), Decision::Accept { .. }));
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
            Ok(run_lock::Taken::Lock(lock)) => {
                if let Ok(mark) = mark() {
                    return Ok(Elsewhere::Free(Some(Rc::new(Lease { lock: Rc::new(lock), shared, mark }))));
                }
                drop((lock, shared));
            }
            Ok(run_lock::Taken::Busy) => drop(shared),
            Err(e) => {
                UNAVAILABLE.with_borrow_mut(|places| places.insert(place.clone()));
                return Ok(Elsewhere::Unlocked(place, e));
            }
        }
        // By Table 14-3 one who shares with no other never has it with another one, one who comes with OUTPUT neither, and one who reads
        // and shares with readers only finds the lock taken only by one who writes or has it alone. One who can share it with one
        // who writes is kept out by those who cannot. Others who come at the same
        // time have the second lock for a moment too, until they find the first one taken. Where the second one cannot be had it is not
        // known how the other run shares the file, so 9/065 is not told.
        if mode == OpenMode::Output || !can_be(false) {
            return Ok(Elsewhere::Locked);
        }
        // One who shares only with readers finds by the lock whether the others only read.
        let is_for_readers = ways.iter().all(|&own| written(mode, own, is_keyed) == Sharing::ReadOnly);
        if is_for_readers && !has_own && matches!(run_lock::take(&place, false, run_lock::TRIES), Ok(run_lock::Taken::Busy)) {
            return Ok(Elsewhere::Locked);
        }
        if run_lock::is_free(&place_of_shared, run_lock::TRIES).unwrap_or(false) {
            return Ok(Elsewhere::Locked);
        }
        let refused = format!("not supported: OPEN {} of the file {name} ({}), which another run has open", shown(mode), path.display());
        if !can_be(true) {
            // Its only value is 9/065.
            registry().decide("UFI025", &self.policy).noted().map_err(|r| r.with(&refused))?;
            return Ok(Elsewhere::Locked);
        }
        Err(format!(
            "{refused}: with AUTOLOCK, FILESHARE, MS, RM, LOCK MODE or SHARING both may have it open \
             (HRCDRHCDIR1F, HRCDRHCDIR36, HRLHLHDMSO01U913, HRCDRHCDIR5R, HRLHLHPDF209, HRLHLHCPRO01U019; HRLHLHPDFA07), with locks for each record, which are not done here; the file was not opened"
        ))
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
        OPEN.with_borrow_mut(|open| {
            open.last += 1;
            let other = open.all.iter().find(|h| layout.is_some() && h.layout.is_some() && is_same(&h.path, &path) == Some(true));
            let together = other.map(|h| h.together.clone()).unwrap_or_default();
            let held = Held(open.last, together.clone());
            open.all.push(Holder {
                id: open.last,
                name: name.into(),
                path,
                mode,
                shares: self.ways(locking),
                locks: self.locks(locking),
                is_told: self.is_told,
                records,
                layout,
                together,
                lease,
            });
            Some(held)
        })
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

    /// Two runs with an indexed file, by each sharing and mode: what the table does not allow is 9/065, and what it does is
    /// refused unless both only read, as there are no locks for records. Where both can share the file with one
    /// who writes, the second run does not know how the first has it, so it is refused where the table has 9/065 too. The locks belong to the open files, so those of one
    /// process which does not note them in its list are as those of two runs. With UFI025 at `unguaranteed` the general rule counts, so
    /// what it leaves open is 9/065.
    #[test]
    fn two_runs_by_the_table_hrlhlhpdfa07_hrcdrhcdir1f_bkfhfhshafs012() {
        // LOCKING with MS and LOCK MODE are here as AUTOLOCK, see `sharing`.
        let all = [None, Some(Shares::Directive), Some(Shares::NoOther), Some(Shares::ReadOnly), Some(Shares::AllOther)];
        // Each at the same time in a folder of its own, as an OPEN waits before it finds that it cannot have the file.
        let beside = |i: usize, theirs: Option<Shares>, is_settled: bool| {
            let mut policy = Policy::default();
            if is_settled {
                policy.take("UFI025=unguaranteed").unwrap();
            }
            let by = |shares: &[Option<Shares>]| OnePath { is_told: true, shares: shares.to_vec(), locks: Vec::new(), is_lines: false, policy: policy.clone() };
            let folder = std::env::temp_dir().join(format!("cobaltite-one-path-{}-{i}-{is_settled}", std::process::id()));
            std::fs::create_dir_all(&folder).unwrap();
            let path = folder.join("data");
            std::fs::write(&path, b"").unwrap();
            for other in MODES {
                let Ok(Elsewhere::Free(Some(lease))) = by(&[theirs]).take("F", &path, other, None, true) else { panic!("{other:?} alone") };
                for own in all {
                    for new in MODES {
                        let what = format!("{new:?} with {own:?} over {other:?} with {theirs:?}");
                        let told = verdict((new, own, true), (other, theirs, true));
                        // One who shares with readers only knows that the other one writes.
                        let is_known = new == OpenMode::Output || own == Some(Shares::ReadOnly) && (other != OpenMode::Input || theirs == Some(Shares::NoOther));
                        let is_unknown = !is_known && can_be_shared((new, own, true), is_settled) && can_be_shared((other, theirs, true), is_settled);
                        let names_point = !can_be_shared((new, own, true), true);
                        let both_read = new == OpenMode::Input && other == OpenMode::Input;
                        match by(&[own]).take("G", &path, new, None, true) {
                            Ok(Elsewhere::Free(second)) => assert!(both_read && told == Verdict::Normal && second.is_some(), "{what}"),
                            Ok(Elsewhere::Locked) => assert!((told == Verdict::Locked || is_settled && told == Verdict::Unsettled) && !is_unknown, "{what}"),
                            Ok(Elsewhere::Unlocked(place, e)) => panic!("{what}: {}: {e}", place.display()),
                            Err(text) => assert!(is_unknown && !both_read && text.contains("which another run has open") && text.contains("UFI025") == names_point, "{what}: {text}"),
                        }
                    }
                }
                // An EXTERNAL file whose programs differ: where one of them could share it, the run is refused.
                if theirs == Some(Shares::Directive) && other == OpenMode::Both {
                    assert!(by(&[None, Some(Shares::Directive)]).take("G", &path, OpenMode::Both, None, true).is_err());
                }
                // A program which has the path as a sequential file is kept out as well.
                assert!(matches!(by(&[None]).take("G", &path, OpenMode::Both, None, false), Ok(Elsewhere::Locked)), "{other:?} with {theirs:?}");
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
            let Ok(Elsewhere::Free(Some(lease))) = by(Some(Shares::NoOther)).take("F", &path, mode, None, false) else { panic!("{mode:?} alone") };
            for own in [None, Some(Shares::NoOther), Some(Shares::LockMode), Some(Shares::AllOther), Some(Shares::ReadOnly)] {
                for new in MODES {
                    assert!(matches!(by(own).take("G", &path, new, None, false), Ok(Elsewhere::Locked)), "{new:?} with {own:?} over {mode:?}");
                }
            }
            drop(lease);
            let Ok(Elsewhere::Free(Some(lease))) = by(None).take("F", &path, mode, None, false) else { panic!("{mode:?} without a clause") };
            for new in MODES {
                assert!(matches!(by(Some(Shares::NoOther)).take("G", &path, new, None, false), Ok(Elsewhere::Locked)), "{new:?} over {mode:?}");
            }
            drop(lease);
            assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "{mode:?}");
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Two runs with a sequential file. By the table they go together or the second one has 9/065 (HRLHLHPDFA07): so without a clause only two for
    /// INPUT do, and with AUTOLOCK, LOCK MODE IS MANUAL or AUTOMATIC or SHARING WITH ALL OTHER all but OUTPUT. Where that needs locks for records,
    /// which is beside I-O of a record sequential file and not of a line sequential one (HRLHLHPDF611), it is refused, as there are none between runs.
    #[test]
    fn sequential_file_of_two_runs_hrlhlhpdf209_hrlhlhpdfa07_hrlhlhpdf611() {
        use OpenMode::{Both, Output};
        let beside = |theirs: Option<Shares>, other: OpenMode, is_lines: bool| {
            let by = |shares| OnePath { is_told: true, shares: vec![shares], locks: Vec::new(), is_lines, policy: Policy::default() };
            let folder = std::env::temp_dir().join(format!("cobaltite-sequential-two-{theirs:?}-{other:?}-{is_lines}-{}", std::process::id()).replace(['(', ')'], "-"));
            std::fs::create_dir_all(&folder).unwrap();
            let path = folder.join("data");
            std::fs::write(&path, b"").unwrap();
            let Ok(Elsewhere::Free(Some(lease))) = by(theirs).take("F", &path, other, None, false) else { panic!("{other:?} with {theirs:?}") };
            for own in [None, Some(Shares::Directive), Some(Shares::LockMode), Some(Shares::AllOther)] {
                for new in MODES {
                    let what = format!("{new:?} with {own:?} over {other:?} with {theirs:?}, lines: {is_lines}");
                    let is_free = verdict((new, own, false), (other, theirs, false)) == Verdict::Normal && (is_lines || new != Both && other != Both);
                    let can_be = can_be_shared((new, own, false), false) && can_be_shared((other, theirs, false), false);
                    match by(own).take("G", &path, new, None, false) {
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
                let Ok(Elsewhere::Free(Some(lease))) = by(first.0).take("F", &path, first.1, None, false) else { panic!("{first:?} alone") };
                assert!(matches!(by(second.0).take("G", &path, second.1, None, false), Ok(Elsewhere::Locked)), "{what}");
                let held = by(first.0).hold("F", &path, first.1, None, None, LAYOUT, Some(lease));
                assert!(held.is_some());
                let Ok(Elsewhere::Free(Some(lease))) = by(second.0).take("G", &path, second.1, None, false) else { panic!("{what}, in one run") };
                // The mark of the second stays when the first is closed. What the first told of AUTOLOCK does too, so a third is not opened either way.
                drop(held);
                let third = by(first.0).take("H", &path, first.1, None, false);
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
        let read = || by(Some(Shares::ReadOnly)).take("R", &path, OpenMode::Input, None, false);
        let write = || by(Some(Shares::Directive)).take("W", &path, OpenMode::Extend, None, false);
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
        let Ok(Elsewhere::Free(Some(first))) = by(extend).take("F", &path, OpenMode::Extend, None, false) else { panic!("the first") };
        let Ok(Elsewhere::Free(Some(second))) = by(extend).take("G", &path, OpenMode::Extend, None, false) else { panic!("the second") };
        assert!(matches!(by(Some(Shares::ReadOnly)).take("H", &path, OpenMode::Input, None, false), Ok(Elsewhere::Locked)));
        drop((first, second));
        let Ok(Elsewhere::Free(Some(reader))) = by(Some(Shares::ReadOnly)).take("H", &path, OpenMode::Input, None, false) else { panic!("the reader") };
        assert!(matches!(by(extend).take("F", &path, OpenMode::Extend, None, false), Ok(Elsewhere::Locked)));
        drop(reader);
        // Each thread is as a run of its own, and keeps what it has until the other one has tried.
        let (start, tried) = (std::sync::Barrier::new(2), std::sync::Barrier::new(2));
        let had = |shares, mode| -> Vec<bool> {
            let once = |_| {
                start.wait();
                let is = by(shares).take("F", &path, mode, None, false);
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
            assert!(matches!(by(shares).take("F", &path, mode, None, false), Ok(Elsewhere::Free(Some(_)))), "{mode:?}");
        }
        let left: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(left, ["data"]);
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
            assert!(matches!(by(shares).take("F", &path, OpenMode::Both, None, false), Ok(Elsewhere::Unlocked(..))), "{shares:?}");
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
        let Ok(Elsewhere::Free(Some(_lease))) = by(None).take("F", &path, OpenMode::Both, None, true) else { panic!("alone") };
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
                if matches!(by(Some(Shares::Directive)).take("G", &path, OpenMode::Both, None, true), Ok(Elsewhere::Locked)) {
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
            let Ok(Elsewhere::Free(Some(lease))) = rule.take("F", &path, mode, None, true) else { panic!("{mode:?}") };
            rule.hold("F", &path, mode, None, None, None, Some(lease))
        };
        // Another thread has a list of its own, as another run has.
        let elsewhere = |mode| {
            let (rule, path) = (rule.clone(), path.clone());
            std::thread::spawn(move || matches!(rule.take("G", &path, mode, None, true), Ok(Elsewhere::Free(_)))).join().unwrap()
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
}
