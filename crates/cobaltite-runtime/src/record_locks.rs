//! [MF] Locks for single records, between the files of one run unit which are open at once on one path ([`crate::one_path`]).
//!
//! Who locks (HRLHLHPDFA07, HRLHLHPDFB03, HRLHLHPDF209, BKFHFHSHAFS003): only a file which is open I-O. With LOCK MODE IS AUTOMATIC each READ
//! locks its record, unless it has WITH NO LOCK; with MANUAL only a READ WITH LOCK, WITH KEPT LOCK or WITH WAIT. A file for INPUT
//! locks nothing. WRITELOCK, and FILESHARE with it, have WRITE and REWRITE lock too, in a file which locks several records (HRCDRHCDIR7C,
//! HRCDRHCDIR36).
//!
//! What frees them (BKFHFHSHAFS008, BKFHFHSHAFS011, HRLHLHPDF611): CLOSE, UNLOCK (HRLHLHPDFC0A), COMMIT (HRLHLHPDF808), ROLLBACK (HRLHLHPDFB06)
//! and DELETE of the record (HRLHLHPDF80B). In a file which locks one record, each other I/O but START does it too.
//!
//! What a record does which another file has locked (BKFHFHSHAFS010, BKFHFHSHAFS012, HRLHLHPDFB07, HRLHLHPDF80B): READ, REWRITE and DELETE have the
//! status 9/068. The READ gives the record in the record area, and the position stays at it. WITH IGNORE LOCK, and a READ which locks nothing with
//! NODETECTLOCK (HRCDRHCDIR2N), read it as any other. START does not look at locks (HRLHLHPDFC05).
//!
//! No page tells whether a lock is there in three cases. Such a lock is kept with its [`Doubt`], and the point is asked only when another file
//! reaches the record: so a program whose result does not depend on it goes on. Nor does one tell the RELATIVE KEY after a READ NEXT with 9/068:
//! [`check_number_of_locked`].

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

use cobaltite_rules::unspecified::{registry, Policy, Refusal};
use serde::{Deserialize, Serialize};

use crate::files::OpenMode;

/// What locks the records of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Locks {
    /// LOCK MODE IS MANUAL, or LOCKING IS MANUAL of MS.
    Manual,
    /// LOCK MODE IS AUTOMATIC, LOCKING IS AUTOMATIC of MS, or without a clause AUTOLOCK (HRCDRHCDIR1F) or RM (HRCDRHCDIR5R).
    Automatic,
    /// It is told by SHARING alone that others can have the file, and by nothing what a READ locks: UFI033.
    Unknown,
}

/// How a file locks its records, which is not line sequential: the records of such a file cannot be locked (BKFHFHSHAFS003).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordLocks {
    pub by: Locks,
    /// It can lock several records: LOCK ON MULTIPLE RECORDS or ROLLBACK (HRLHLHPDF209), or LOCKING IS MANUAL of MS (HRLHLHDMSO01U913).
    pub is_multiple: bool,
    /// WRITELOCK or FILESHARE.
    pub on_write: bool,
    /// DETECTLOCK, the default.
    pub detects: bool,
}

/// The phrase for locks of a READ (HRLHLHPDFB03).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReadLock {
    #[default]
    None,
    /// WITH NO LOCK
    NoLock,
    /// WITH LOCK, and WITH KEPT LOCK for a file which locks several.
    Lock,
    /// WITH WAIT
    Wait,
    /// WITH IGNORE LOCK
    Ignore,
}

/// What a READ does about locks: its phrase, and what holds at its place in the source.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReadLocking {
    pub phrase: ReadLock,
    /// RETRYLOCK has this READ repeated until the record is free (HRCDRHCDIR5P): `Settings::repeats_reads` of cobaltite-rules.
    pub retries: bool,
}

impl ReadLocking {
    /// Whether it waits for a record which is locked: `Some(true)` as WITH WAIT says so, `Some(false)` by RETRYLOCK. WITH IGNORE LOCK does not look at the
    /// locks of others (HRLHLHPDFB03), so that it has nothing to wait for.
    pub fn waits(self) -> Option<bool> {
        match self.phrase {
            ReadLock::Wait => Some(true),
            ReadLock::Ignore => None,
            ReadLock::None | ReadLock::NoLock | ReadLock::Lock => self.retries.then_some(false),
        }
    }
}

/// Why it is not known whether a record is locked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Doubt {
    /// READ WITH IGNORE LOCK of a file which locks at each READ: UFI034.
    Ignored,
    /// The file locks one record, and an I/O after that failed: UFI035.
    Failed,
    /// Another file of the run unit had UNLOCK for the same path: UFI036.
    Unlocked,
}

impl Doubt {
    const ALL: [Doubt; 3] = [Doubt::Ignored, Doubt::Failed, Doubt::Unlocked];

    /// By which another run tells a set of them, see [`crate::run_records`].
    fn bit(self) -> u8 {
        1 << self as u8
    }

    /// Without an error the record counts as not locked, which is the value of each of the three points.
    fn decide(self, policy: &Policy) -> Result<(), Refusal> {
        let decided = match self {
            Doubt::Ignored => registry().decide("UFI034", policy),
            Doubt::Failed => registry().decide("UFI035", policy),
            Doubt::Unlocked => registry().decide("UFI036", policy),
        };
        decided.noted().map(drop)
    }
}

/// Why it is not known whether a lock of another run is there which has the doubts of this set; none if one of them is accepted, so that it is not.
pub(crate) fn doubted(set: u8, policy: &Policy) -> Option<Refusal> {
    let mut why = None;
    for doubt in Doubt::ALL.into_iter().filter(|d| set & d.bit() != 0) {
        match doubt.decide(policy) {
            Ok(()) => return None,
            Err(r) => why = why.or(Some(r)),
        }
    }
    why
}

/// Whether a program whose uses of the RELATIVE KEY are not followed (`follows_number` of cobaltite-ir) goes on after a READ NEXT or PREVIOUS of the
/// relative file `name` with 9/068 whose RELATIVE KEY does not have the number of the locked record; where they are followed, `Marks::locked` keeps the
/// doubt until one of them. HRLHLHPDFB03 has it stored for the record which the READ makes available, and does not tell whether one with that status is:
/// UFI037. Its value is that the item stays. `Err`: why the READ is refused, which names who has the lock that was found last.
pub fn check_number_of_locked(name: &str, policy: &Policy) -> Result<(), String> {
    let holder = if FOUND.get() == Holder::Run { "another run" } else { "another file of the run unit" };
    let refused = |r: Refusal| r.with(&format!("not supported: READ NEXT or PREVIOUS of the file {name}, whose next record {holder} has locked, as its RELATIVE KEY has another number"));
    registry().decide("UFI037", policy).noted().map(drop).map_err(refused)
}

thread_local! {
    /// Which run unit of the run this is, see [`enter_run_unit`].
    static RUN_UNIT: Cell<usize> = const { Cell::new(0) };
    /// Who has the lock which was found last.
    static FOUND: Cell<Holder> = const { Cell::new(Holder::File) };
}

/// Who has a lock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Holder {
    /// Another file of the run unit which looks.
    File,
    /// Another run unit of the run.
    Unit,
    /// Another run.
    Run,
}

/// The lock which was found last belongs to another run.
pub(crate) fn found_in_a_run() {
    FOUND.set(Holder::Run);
}

/// A run can have several run units, the processes of the service groups of OpenTP1, of which one executes at a time. The files which are opened and
/// the records which are locked from now on are those of `unit`. Gives the one before.
pub fn enter_run_unit(unit: usize) -> usize {
    RUN_UNIT.replace(unit)
}

pub(crate) fn run_unit() -> usize {
    RUN_UNIT.get()
}

/// Whether the lock which kept the last statement from its record belongs to another run unit of the run.
pub fn is_locked_elsewhere() -> bool {
    FOUND.get() == Holder::Unit
}

/// A lock of a file on a record. One with doubts is there or not whatever becomes of another one: a file can have several of them on one record.
#[derive(Debug)]
struct Lock {
    /// The file which has it.
    owner: u64,
    /// The run unit of that file.
    unit: usize,
    /// None if it is certain.
    doubts: Vec<Doubt>,
}

/// The locks on the records of one path, by the first key or the number, or in a sequential file by where the record starts.
#[derive(Debug, Default)]
pub(crate) struct Table(BTreeMap<Vec<u8>, Vec<Lock>>);

impl Table {
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn keys(&self) -> impl Iterator<Item = &[u8]> {
        self.0.keys().map(Vec::as_slice)
    }

    /// What other runs have to know of the record: the sets of doubts of its locks, 0 for a certain one.
    pub(crate) fn sets(&self, key: &[u8]) -> BTreeSet<u8> {
        self.0.get(key).into_iter().flatten().map(|l| l.doubts.iter().fold(0, |set, d| set | d.bit())).collect()
    }

    /// Whether another file than `owner` has locked the record. A lock which is accepted as none is gone. `Err`: that is not known.
    pub(crate) fn is_locked(&mut self, key: &[u8], owner: u64, policy: &Policy) -> Result<bool, Refusal> {
        let found = |l: &Lock| FOUND.set(if l.unit == run_unit() { Holder::File } else { Holder::Unit });
        // What an earlier look found is not told of this record.
        FOUND.set(Holder::File);
        let Some(all) = self.0.get_mut(key) else { return Ok(false) };
        if let Some(l) = all.iter().find(|l| l.owner != owner && l.doubts.is_empty()) {
            found(l);
            return Ok(true);
        }
        let mut refused = None;
        all.retain(|l| {
            if l.owner == owner {
                return true;
            }
            // One of them is enough for that it is free.
            let mut why = None;
            for doubt in &l.doubts {
                match doubt.decide(policy) {
                    Ok(()) => return false,
                    Err(r) => why = why.or(Some(r)),
                }
            }
            if refused.is_none() {
                found(l);
                refused = why;
            }
            true
        });
        if all.is_empty() {
            self.0.remove(key);
        }
        refused.map_or(Ok(false), Err)
    }

    /// `owner` locks the record; with a doubt only if it has not locked it for certain, and no other file has. What it may have locked before
    /// stays beside that.
    pub(crate) fn lock(&mut self, key: &[u8], owner: u64, doubt: Option<Doubt>) {
        let all = self.0.entry(key.to_vec()).or_default();
        let doubts: Vec<Doubt> = doubt.into_iter().collect();
        if doubts.is_empty() {
            all.retain(|l| l.owner != owner);
        } else if all.iter().any(|l| l.doubts.is_empty() || l.owner == owner && l.doubts == doubts) {
            return;
        }
        all.push(Lock { owner, unit: run_unit(), doubts });
    }

    pub(crate) fn free(&mut self, key: &[u8], owner: u64) {
        let Some(all) = self.0.get_mut(key) else { return };
        all.retain(|l| l.owner != owner);
        if all.is_empty() {
            self.0.remove(key);
        }
    }

    pub(crate) fn free_all(&mut self, owner: u64) {
        self.0.retain(|_, all| {
            all.retain(|l| l.owner != owner);
            !all.is_empty()
        });
    }

    /// The locks of `owner` may be free from now on.
    pub(crate) fn doubt_own(&mut self, owner: u64, doubt: Doubt) {
        self.doubt(doubt, |l| l.owner == owner);
    }

    /// The same for those of the other files of this run unit: UNLOCK is told for the locks of the run unit (HRLHLHPDFC0A), so those of another one stay.
    pub(crate) fn doubt_others(&mut self, owner: u64, doubt: Doubt) {
        self.doubt(doubt, |l| l.owner != owner && l.unit == run_unit());
    }

    fn doubt(&mut self, doubt: Doubt, is_meant: impl Fn(&Lock) -> bool) {
        for all in self.0.values_mut() {
            for l in all.iter_mut().filter(|l| is_meant(l) && !l.doubts.contains(&doubt)) {
                l.doubts.push(doubt);
            }
            // Two with the same doubts are one, so that a loop does not add up locks.
            let mut seen: Vec<(u64, Vec<Doubt>)> = Vec::new();
            all.retain(|l| {
                let is_new = !seen.iter().any(|(owner, doubts)| *owner == l.owner && *doubts == l.doubts);
                if is_new {
                    seen.push((l.owner, l.doubts.clone()));
                }
                is_new
            });
        }
    }
}

impl RecordLocks {
    /// Whether a READ with this phrase locks the record, in a file which is open in `mode`, and with which doubt.
    pub(crate) fn by_read(&self, mode: OpenMode, phrase: ReadLock) -> Option<Option<Doubt>> {
        if mode != OpenMode::Both {
            return None;
        }
        match (self.by, phrase) {
            (Locks::Automatic, ReadLock::Ignore) => Some(Some(Doubt::Ignored)),
            (Locks::Automatic, ReadLock::None | ReadLock::Lock | ReadLock::Wait) => Some(None),
            (Locks::Manual, ReadLock::Lock | ReadLock::Wait) => Some(None),
            _ => None,
        }
    }

    /// Whether a READ with this phrase looks at the locks of others.
    pub(crate) fn looks(&self, mode: OpenMode, phrase: ReadLock) -> bool {
        phrase != ReadLock::Ignore && (self.detects || phrase == ReadLock::Wait || self.by_read(mode, phrase).is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy(levels: &[&str]) -> Policy {
        let mut policy = Policy::default();
        levels.iter().for_each(|l| policy.take(l).unwrap());
        policy
    }

    /// Which READ locks (HRLHLHPDFB03): only of a file open I-O; with AUTOMATIC all but WITH NO LOCK, with MANUAL those with LOCK, KEPT
    /// LOCK or WAIT.
    #[test]
    fn which_read_locks_hrlhlhpdfb03() {
        use ReadLock::*;
        let of = |by| RecordLocks { by, is_multiple: false, on_write: false, detects: true };
        let all = [None, NoLock, Lock, Wait, Ignore];
        let locking = |by, mode| all.into_iter().filter(|&p| of(by).by_read(mode, p).is_some()).collect::<Vec<_>>();
        assert_eq!(locking(Locks::Automatic, OpenMode::Both), [None, Lock, Wait, Ignore]);
        assert_eq!(of(Locks::Automatic).by_read(OpenMode::Both, Ignore), Some(Some(Doubt::Ignored)));
        assert_eq!(locking(Locks::Manual, OpenMode::Both), [Lock, Wait]);
        assert_eq!(locking(Locks::Unknown, OpenMode::Both), vec![]);
        for by in [Locks::Automatic, Locks::Manual] {
            assert_eq!(locking(by, OpenMode::Input), vec![]);
        }
        // NODETECTLOCK (HRCDRHCDIR2N) counts only for those which lock nothing.
        let blind = RecordLocks { detects: false, ..of(Locks::Manual) };
        let looks = |l: RecordLocks| all.into_iter().filter(|&p| l.looks(OpenMode::Both, p)).collect::<Vec<_>>();
        assert_eq!((looks(of(Locks::Manual)), looks(blind)), (vec![None, NoLock, Lock, Wait], vec![Lock, Wait]));
    }

    /// WITH WAIT waits by itself (HRLHLHPDFB03), any other READ behind RETRYLOCK (HRCDRHCDIR5P), but not WITH IGNORE LOCK, which does not look.
    #[test]
    fn which_read_waits_hrcdrhcdir5p_hrlhlhpdfb03() {
        use ReadLock::*;
        let waits = |retries| [None, NoLock, Lock, Wait, Ignore].map(|phrase| ReadLocking { phrase, retries }.waits());
        assert_eq!(waits(true), [Some(false), Some(false), Some(false), Some(true), Option::None]);
        assert_eq!(waits(false), [Option::None, Option::None, Option::None, Some(true), Option::None]);
        assert_eq!(ReadLocking::default().waits(), Option::None);
    }

    /// What another run is told: each set of doubts once, and by one doubt which is accepted the lock is not there.
    #[test]
    fn sets_of_doubts_for_other_runs_ufi034_ufi035_ufi036() {
        let mut t = Table::default();
        assert!(t.sets(b"1").is_empty());
        t.lock(b"1", 1, None);
        assert_eq!((t.sets(b"1"), t.sets(b"2").len(), t.keys().count()), (BTreeSet::from([0]), 0, 1));
        t.doubt_own(1, Doubt::Failed);
        t.lock(b"1", 1, Some(Doubt::Ignored));
        t.lock(b"1", 2, Some(Doubt::Ignored));
        assert_eq!(t.sets(b"1"), BTreeSet::from([1, 2]));
        t.doubt_others(3, Doubt::Unlocked);
        assert_eq!(t.sets(b"1"), BTreeSet::from([5, 6]));
        let told = |set, levels: &[&str]| doubted(set, &policy(levels)).map_or("free".into(), |r| r.code);
        assert_eq!([1, 2, 4].map(|set| told(set, &[])), ["UFI034", "UFI035", "UFI036"]);
        assert_eq!([told(5, &["UFI036=unguaranteed"]), told(6, &["UFI036=unguaranteed"]), told(6, &["UFI034=unguaranteed"])], ["free", "free", "UFI035"]);
        cobaltite_rules::unspecified::take_reached();
    }

    /// UNLOCK of a file raises the doubt only for locks of its own run unit (HRLHLHPDFC0A), and a lock tells whether it is one of another run unit.
    #[test]
    fn locks_of_another_run_unit_hrlhlhpdfc0a_ufi036() {
        let mut t = Table::default();
        t.lock(b"1", 1, None);
        let before = enter_run_unit(1);
        t.lock(b"2", 2, None);
        t.doubt_others(3, Doubt::Unlocked);
        assert_eq!((t.is_locked(b"1", 3, &policy(&[])), is_locked_elsewhere()), (Ok(true), true));
        assert_eq!((t.is_locked(b"2", 3, &policy(&[])).unwrap_err().code.as_str(), is_locked_elsewhere()), ("UFI036", false));
        assert_eq!(enter_run_unit(before), 1);
        assert_eq!((t.is_locked(b"2", 1, &policy(&[])).unwrap_err().code.as_str(), is_locked_elsewhere()), ("UFI036", true));
        // A look which finds nothing here forgets it, and one which finds a lock of another run names that.
        assert_eq!((t.is_locked(b"3", 1, &policy(&[])), is_locked_elsewhere()), (Ok(false), false));
        let told = || check_number_of_locked("F", &policy(&[])).unwrap_err();
        assert!(told().contains("whose next record another file of the run unit has locked"));
        found_in_a_run();
        assert!(!is_locked_elsewhere() && told().contains("whose next record another run has locked"));
        cobaltite_rules::unspecified::take_reached();
    }

    /// A certain lock keeps the others out, and not its owner; one with a doubt is a point, which is asked when another file comes. If
    /// the lock is gone by one of its doubts, it is gone.
    #[test]
    fn locks_with_doubts_ufi034_ufi035_ufi036() {
        let mut t = Table::default();
        t.lock(b"1", 1, None);
        assert_eq!((t.is_locked(b"1", 1, &policy(&[])), t.is_locked(b"1", 2, &policy(&[])), t.is_locked(b"2", 2, &policy(&[]))), (Ok(false), Ok(true), Ok(false)));
        // One who only might lock it has no lock beside a certain one.
        t.lock(b"1", 2, Some(Doubt::Ignored));
        assert_eq!(t.is_locked(b"1", 1, &policy(&[])), Ok(false));
        t.doubt_own(1, Doubt::Failed);
        assert_eq!(t.is_locked(b"1", 1, &policy(&[])), Ok(false));
        assert_eq!(t.is_locked(b"1", 2, &policy(&[])).unwrap_err().code, "UFI035");
        t.doubt_others(2, Doubt::Unlocked);
        assert_eq!(t.is_locked(b"1", 2, &policy(&["UFI034=unguaranteed"])).unwrap_err().code, "UFI035");
        assert_eq!(t.is_locked(b"1", 2, &policy(&["UFI036=unguaranteed"])), Ok(false));
        assert!(t.0.is_empty());
        t.lock(b"1", 1, Some(Doubt::Ignored));
        assert_eq!(t.is_locked(b"1", 2, &policy(&["UFI034=measured"])).unwrap_err().code, "UFI034");
        t.lock(b"1", 1, None);
        assert_eq!(t.is_locked(b"1", 2, &policy(&[])), Ok(true));
        // A lock which may be gone stays beside one which may be there: each has a point of its own.
        t.doubt_own(1, Doubt::Unlocked);
        t.lock(b"1", 1, Some(Doubt::Ignored));
        t.lock(b"1", 1, Some(Doubt::Ignored));
        assert_eq!(t.0[b"1".as_slice()].len(), 2);
        assert_eq!(t.is_locked(b"1", 2, &policy(&["UFI034=unguaranteed"])).unwrap_err().code, "UFI036");
        t.lock(b"1", 1, Some(Doubt::Ignored));
        assert_eq!(t.is_locked(b"1", 2, &policy(&["UFI036=unguaranteed"])).unwrap_err().code, "UFI034");
        for _ in 0..5 {
            t.lock(b"1", 1, Some(Doubt::Ignored));
            t.doubt_others(2, Doubt::Unlocked);
        }
        assert_eq!(t.0[b"1".as_slice()].len(), 1);
        t.lock(b"1", 1, None);
        t.lock(b"2", 1, None);
        t.free(b"1", 1);
        assert_eq!((t.is_locked(b"1", 2, &policy(&[])), t.is_locked(b"2", 2, &policy(&[]))), (Ok(false), Ok(true)));
        t.free_all(1);
        assert!(t.0.is_empty());
        cobaltite_rules::unspecified::take_reached();
    }
}
