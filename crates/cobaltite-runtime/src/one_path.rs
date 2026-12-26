//! [MF] Two files of a run unit which are open at once on one path.
//!
//! "Before access to a shared file is allowed through an OPEN statement, the sharing mode and the open mode must be allowed
//! by all other file connectors that are currently associated with the file", also those "within the same run unit", and the
//! conflict "can exist regardless of the location of the file connector" (Sharing Mode, HRLHLHCPRO01U019 of Visual COBOL 2.3
//! Update 2; lrcpro of Net Express 3.0 and Server Express 1.0 on). Which modes go together is Table 14-3 of OPEN
//! (HRLHLHPDFA07; lrpdfa). Without the SHARING and LOCK MODE clauses, which are refused before a run, INPUT is shared with
//! those who only read, and OUTPUT, I-O and EXTEND with nobody (BKFHFHSHAFS002). AUTOLOCK, and FILESHARE with it, share
//! INPUT, I-O and EXTEND with all (HRCDRHCDIR1F, HRCDRHCDIR36). So does LOCKING of the directive MS for relative and indexed
//! files, which locks records unless it is EXCLUSIVE, and is AUTOMATIC without the clause (HRLHLHDMSO01U913). The OPEN which is not allowed has the file status 9/065
//! (BKFHFHSHAFS012), and nothing happens to the file. The processes of a run, those of the service groups of OpenTP1, are on the
//! same thread and in the same list: for them the rule is the same (HRLHLHCPRO01U019).
//!
//! Between separate runs the rule is that one too. A relative or indexed file is locked for it by [`crate::run_lock`] from its
//! OPEN to its CLOSE, together with others for INPUT, else alone ([`OnePath::take`]). Here all versions agree: files opened OUTPUT,
//! I-O or EXTEND are exclusive by default in COBOL 3.2 too (its release notes, main.1), which always looked at the requests of
//! another run unit ("Detection of multiple OPENs", changes.1), and in Object COBOL 4.1, with 9/065 (6.2.1 and 6.2.2 of fhmusr).
//!
//! COBOL 3.2 and Object COBOL 4.1 do not look at the files of the same run unit on UNIX unless the run-time tunable
//! `same_proc_excl_detection` is TRUE, and no page tells what each of two such files then sees of the other: UFI024.

use std::cell::RefCell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use cobaltite_rules::unspecified::{registry, Policy};
use serde::{Deserialize, Serialize};

use crate::files::OpenMode;
use crate::run_lock::{self, RunLock};

/// Why a file is shared with those who write too, with a lock for each record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Shares {
    /// AUTOLOCK or FILESHARE.
    Directive,
    /// LOCKING IS MANUAL or AUTOMATIC of a relative or indexed file with MS.
    Records,
}

/// LOCKING of an OPEN with MS (HRLHLHDMSO01U914), in place of that of the SELECT.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locking {
    /// Also NO LOCKING.
    Exclusive,
    /// MANUAL or AUTOMATIC.
    Records,
}

/// How a file of a program is shared.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OnePath {
    /// The version is one whose pages tell that the files of the same run unit are looked at.
    pub is_told: bool,
    /// `None`: by its mode alone. More than one for an EXTERNAL file whose programs, of those which were called, differ in it.
    pub shares: Vec<Option<Shares>>,
    /// That of the program, for UFI024.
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
        _ if shares.is_some() => Sharing::AllOther,
        OpenMode::Input => Sharing::ReadOnly,
        OpenMode::Both | OpenMode::Extend => Sharing::NoOther,
    }
}

/// Table 14-3: whether an OPEN is normal while another one has the file.
fn is_normal(new: (OpenMode, Sharing), other: (OpenMode, Sharing)) -> bool {
    match (new.1, other.1) {
        (Sharing::NoOther, _) | (_, Sharing::NoOther) => false,
        (Sharing::ReadOnly, _) => other.0 == OpenMode::Input,
        (_, Sharing::ReadOnly) => new.0 == OpenMode::Input,
        (Sharing::AllOther, Sharing::AllOther) => true,
    }
}

/// What keeps other runs from a relative or indexed file. Files of this run which are open on one path have it together.
#[derive(Debug)]
pub(crate) struct Lease {
    lock: RunLock,
    /// Beside the lock while the file is shared with those who write too: it tells another run which is shared in that way,
    /// and finds the lock taken, that both could have the file open.
    _shared: Option<RunLock>,
}

/// What [`OnePath::take`] gives.
pub(crate) enum Elsewhere {
    /// The OPEN goes on, and other runs are kept from the file while this is there. None for a file of which nothing is in memory.
    Free(Option<Rc<Lease>>),
    /// The OPEN goes on, but no lock can be had, for the reason of the second at the place of the first: see [`warn_unlocked`].
    Unlocked(PathBuf, std::io::Error),
    /// Another run has it so that the status is 9/065.
    Locked,
}

/// What the names of the files with the locks have after that of the data.
const LOCK: &str = ".cobaltite-lock";
const SHARED: &str = ".cobaltite-shared";

struct Holder {
    id: u64,
    name: String,
    path: PathBuf,
    mode: OpenMode,
    shares: Vec<Option<Shares>>,
    is_keyed: bool,
    is_told: bool,
    lease: Option<Rc<Lease>>,
}

impl Holder {
    /// Whether the table allows an OPEN of `mode` which shares the file as `own` tells, if this one does as `theirs` tells.
    fn allows(&self, (mode, own, is_keyed): (OpenMode, Option<Shares>, bool), theirs: Option<Shares>) -> bool {
        is_normal((mode, sharing(mode, own, is_keyed)), (self.mode, sharing(self.mode, theirs, self.is_keyed)))
    }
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
pub(crate) struct Held(u64);

impl Drop for Held {
    fn drop(&mut self) {
        // At the end of the thread the list can be gone before the files.
        let _ = OPEN.try_with(|open| open.borrow_mut().all.retain(|h| h.id != self.0));
    }
}

/// Whether two paths are of one file which is there, whatever they look like.
fn is_same(a: &Path, b: &Path) -> bool {
    if matches!((std::fs::canonicalize(a), std::fs::canonicalize(b)), (Ok(a), Ok(b)) if a == b) {
        return true;
    }
    #[cfg(unix)]
    if let (Ok(a), Ok(b)) = (std::fs::metadata(a), std::fs::metadata(b)) {
        use std::os::unix::fs::MetadataExt;
        return (a.dev(), a.ino()) == (b.dev(), b.ino());
    }
    false
}

fn shown(mode: OpenMode) -> &'static str {
    match mode {
        OpenMode::Input => "INPUT",
        OpenMode::Output => "OUTPUT",
        OpenMode::Both => "I-O",
        OpenMode::Extend => "EXTEND",
    }
}

impl OnePath {
    /// Another program which was called describes the file, an EXTERNAL one, too.
    pub(crate) fn also(&mut self, shares: Option<Shares>) {
        if !self.shares.contains(&shares) {
            self.shares.push(shares);
        }
    }

    /// Whether the modes alone tell who shares the file, without locks for its records.
    pub(crate) fn is_by_mode(&self) -> bool {
        self.is_told && self.shares.iter().all(Option::is_none)
    }

    /// How an OPEN with `locking`, or without it, can share the file.
    fn ways(&self, locking: Option<Locking>) -> Vec<Option<Shares>> {
        match locking {
            None => self.shares.clone(),
            Some(Locking::Exclusive) => vec![None],
            Some(Locking::Records) => vec![Some(Shares::Records)],
        }
    }

    /// Before OPEN of the file `name`: `true` if another one has it so that the status is 9/065. `Err`: why the run is
    /// refused. A path of no regular file, as `/dev/null`, holds no records which one could lose.
    pub(crate) fn is_locked(&self, name: &str, path: &Path, mode: OpenMode, locking: Option<Locking>, is_keyed: bool) -> Result<bool, String> {
        if !path.is_file() {
            return Ok(false);
        }
        let ours = self.ways(locking);
        OPEN.with_borrow(|open| {
            let same = |h: &&Holder| !(mode == OpenMode::Input && h.mode == OpenMode::Input) && is_same(&h.path, path);
            let others: Vec<&Holder> = open.all.iter().filter(same).collect();
            let is_told = |h: &Holder| h.is_told && self.is_told;
            let refuses = |h: &Holder, own| is_told(h) && h.shares.iter().all(|&theirs| !h.allows((mode, own, is_keyed), theirs));
            if ours.iter().all(|&own| others.iter().any(|h| refuses(h, own))) {
                return Ok(true);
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
                    // Whether it is 9/065 depends on the program which counts.
                    if ours.iter().any(|&own| h.shares.iter().any(|&theirs| !h.allows((mode, own, is_keyed), theirs))) {
                        let external = if ours.len() > 1 { name } else { h.name.as_str() };
                        return Err(format!(
                            "{place}: AUTOLOCK, FILESHARE, MS or the LOCKING clause is not the same in the programs which have the EXTERNAL file {external}, \
                             and no page tells which program counts; by one of them the status is 9/065, by another one both can have it open \
                             (HRCDRHCDIR1F, HRLHLHDMSO01U913; HRLHLHPDFA07)"
                        ));
                    }
                    let why = match h.shares.iter().chain(&ours).any(|s| *s == Some(Shares::Records)) {
                        true => "with MS a relative or indexed file has LOCKING IS AUTOMATIC or MANUAL unless it is EXCLUSIVE, so that both can have it open (HRLHLHDMSO01U913; HRLHLHPDFA07)",
                        false => "with AUTOLOCK or FILESHARE both can have it open (HRCDRHCDIR1F, HRCDRHCDIR36; HRLHLHPDFA07)",
                    };
                    return Err(format!("{place}: {why}, with locks for each record, which are not done here"));
                }
                registry().decide("UFI024", &self.policy).noted().map_err(|r| r.with(&place))?;
            }
            Ok(false)
        })
    }

    /// Before OPEN of the file `name`, after [`OnePath::is_locked`]: takes the file for this run, if it is a relative or indexed one, or
    /// tells that another run has it, or that no lock can be had. `Err`: why the run is refused.
    pub(crate) fn take(&self, name: &str, path: &Path, mode: OpenMode, locking: Option<Locking>, is_keyed: bool) -> Result<Elsewhere, String> {
        // Looked at once: between two looks another run can make the file or put a new one in its place.
        let is_other = path.as_os_str().is_empty() || std::fs::metadata(path).is_ok_and(|m| !m.is_file());
        if !is_keyed || is_other {
            return Ok(Elsewhere::Free(None));
        }
        let place = run_lock::beside(path, LOCK);
        let is_exclusive = mode != OpenMode::Input;
        // Those of this run were looked at before.
        let own = OPEN.with_borrow(|open| open.all.iter().filter_map(|h| h.lease.as_ref()).find(|l| l.lock.path() == place).cloned());
        if let Some(lease) = own {
            let is_ours = match is_exclusive {
                true => lease.lock.strengthen(),
                false => Ok(lease.lock.is_held()),
            };
            match is_ours {
                Ok(true) => return Ok(Elsewhere::Free(Some(lease))),
                Ok(false) => {}
                Err(e) => return Ok(Elsewhere::Unlocked(place, e)),
            }
        }
        let is_shared = self.ways(locking).into_iter().any(|own| sharing(mode, own, is_keyed) == Sharing::AllOther);
        let place_of_shared = run_lock::beside(path, SHARED);
        // Before the lock itself, so that who finds that one taken finds this one too. Without it the lock still keeps others away.
        let shared = match is_shared {
            true => match run_lock::take(&place_of_shared, false, run_lock::TRIES) {
                Ok(run_lock::Taken::Lock(lock)) => Some(lock),
                _ => None,
            },
            false => None,
        };
        let tries = if UNAVAILABLE.with_borrow(|places| places.contains(&place)) { 1 } else { run_lock::TRIES };
        match run_lock::take(&place, is_exclusive, tries) {
            Ok(run_lock::Taken::Lock(lock)) => return Ok(Elsewhere::Free(Some(Rc::new(Lease { lock, _shared: shared })))),
            Ok(run_lock::Taken::Busy) => drop(shared),
            Err(e) => {
                UNAVAILABLE.with_borrow_mut(|places| places.insert(place.clone()));
                return Ok(Elsewhere::Unlocked(place, e));
            }
        }
        // By Table 14-3 one who shares with no other never has it with another one, and one who shares with readers only finds the
        // lock taken only by one who writes. One who shares with all is kept out by those who do not. Others who come at the same
        // time have the second lock for a moment too, until they find the first one taken. Where the second one cannot be had it is not
        // known how the other run shares the file, so 9/065 is not told.
        if !is_shared || run_lock::is_free(&place_of_shared).unwrap_or(false) {
            return Ok(Elsewhere::Locked);
        }
        Err(format!(
            "not supported: OPEN {} of the file {name} ({}), which another run has open: with AUTOLOCK, FILESHARE or MS both can have it open \
             (HRCDRHCDIR1F, HRCDRHCDIR36, HRLHLHDMSO01U913; HRLHLHPDFA07), with locks for each record, which are not done here; the file was not opened",
            shown(mode),
            path.display()
        ))
    }

    /// After OPEN of the file `name`, which stays open as long as what this gives is there, and with it `lease`.
    pub(crate) fn hold(&self, name: &str, path: &Path, mode: OpenMode, locking: Option<Locking>, is_keyed: bool, lease: Option<Rc<Lease>>) -> Option<Held> {
        if !path.is_file() {
            return None;
        }
        let path = std::fs::canonicalize(path).unwrap_or_else(|_| path.into());
        OPEN.with_borrow_mut(|open| {
            open.last += 1;
            open.all.push(Holder { id: open.last, name: name.into(), path, mode, shares: self.ways(locking), is_keyed, is_told: self.is_told, lease });
            Some(Held(open.last))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODES: [OpenMode; 4] = [OpenMode::Input, OpenMode::Output, OpenMode::Both, OpenMode::Extend];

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

    /// Two runs with an indexed file, by each sharing and mode: what the table does not allow is 9/065, and what it does is
    /// refused unless both only read, as there are no locks for records. The locks belong to the open files, so those of one
    /// process which does not note them in its list are as those of two runs. Sequential files have none.
    #[test]
    fn two_runs_by_the_table_hrlhlhpdfa07_hrcdrhcdir1f_bkfhfhshafs012() {
        let folder = std::env::temp_dir().join(format!("cobaltite-one-path-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("data");
        std::fs::write(&path, b"").unwrap();
        let by = |shares: &[Option<Shares>]| OnePath { is_told: true, shares: shares.to_vec(), policy: Policy::default() };
        let all = [None, Some(Shares::Directive), Some(Shares::Records)];
        for theirs in all {
            for other in MODES {
                let Ok(Elsewhere::Free(Some(lease))) = by(&[theirs]).take("F", &path, other, None, true) else { panic!("{other:?} alone") };
                for own in all {
                    for new in MODES {
                        let what = format!("{new:?} with {own:?} over {other:?} with {theirs:?}");
                        let is_allowed = is_normal((new, sharing(new, own, true)), (other, sharing(other, theirs, true)));
                        let both_read = new == OpenMode::Input && other == OpenMode::Input;
                        match by(&[own]).take("G", &path, new, None, true) {
                            Ok(Elsewhere::Free(second)) => assert!(both_read && is_allowed && second.is_some(), "{what}"),
                            Ok(Elsewhere::Locked) => assert!(!is_allowed, "{what}"),
                            Ok(Elsewhere::Unlocked(place, e)) => panic!("{what}: {}: {e}", place.display()),
                            Err(text) => assert!(is_allowed && !both_read && text.contains("which another run has open"), "{what}: {text}"),
                        }
                    }
                }
                // An EXTERNAL file whose programs differ: where one of them could share it, the run is refused.
                if theirs.is_some() && other == OpenMode::Both {
                    assert!(by(&[None, Some(Shares::Directive)]).take("G", &path, OpenMode::Both, None, true).is_err());
                }
                assert!(matches!(by(&[None]).take("G", &path, OpenMode::Both, None, false), Ok(Elsewhere::Free(None))));
                drop(lease);
                assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "{other:?} with {theirs:?}");
            }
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
        let by = |shares| OnePath { is_told: true, shares: vec![shares], policy: Policy::default() };
        let Ok(Elsewhere::Free(Some(_lease))) = by(None).take("F", &path, OpenMode::Both, None, true) else { panic!("alone") };
        let place = run_lock::beside(&path, SHARED);
        let Ok(run_lock::Taken::Lock(moment)) = run_lock::take(&place, false, 1) else { panic!("{}", place.display()) };
        std::thread::scope(|scope| {
            scope.spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(40));
                drop(moment);
            });
            assert!(matches!(by(Some(Shares::Directive)).take("G", &path, OpenMode::Both, None, true), Ok(Elsewhere::Locked)));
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
        let rule = OnePath { is_told: false, shares: vec![None], policy: Policy::default() };
        let open = |mode| {
            let Ok(Elsewhere::Free(Some(lease))) = rule.take("F", &path, mode, None, true) else { panic!("{mode:?}") };
            rule.hold("F", &path, mode, None, true, Some(lease))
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
