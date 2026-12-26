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
//! COBOL 3.2 and Object COBOL 4.1 do not look at the files of the same run unit on UNIX unless the run-time tunable
//! `same_proc_excl_detection` is TRUE, and no page tells what each of two such files then sees of the other: UFI024.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use cobaltite_rules::unspecified::{registry, Policy};
use serde::{Deserialize, Serialize};

use crate::files::OpenMode;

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

struct Holder {
    id: u64,
    name: String,
    path: PathBuf,
    mode: OpenMode,
    shares: Vec<Option<Shares>>,
    is_keyed: bool,
    is_told: bool,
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

    /// After OPEN of the file `name`, which stays open as long as what this gives is there.
    pub(crate) fn hold(&self, name: &str, path: &Path, mode: OpenMode, locking: Option<Locking>, is_keyed: bool) -> Option<Held> {
        if !path.is_file() {
            return None;
        }
        let path = std::fs::canonicalize(path).unwrap_or_else(|_| path.into());
        OPEN.with_borrow_mut(|open| {
            open.last += 1;
            open.all.push(Holder { id: open.last, name: name.into(), path, mode, shares: self.ways(locking), is_keyed, is_told: self.is_told });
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
}
