//! A lock of the operating system by which separate runs keep a file apart that each has in its memory while it is open.
//!
//! An indexed or relative file is read at OPEN and written at CLOSE ([`crate::keyed`]), so that of two runs which update it the
//! later CLOSE would undo what the other one wrote. Who may open it is told by [`crate::one_path`]; this is only the lock.
//!
//! The lock is on a file of its own beside the data, `<name>.cobaltite-lock`, not on the data: CLOSE puts a new file in the place of
//! the old one, whose lock would then be on a file without a name, and on Windows a locked file can neither be read by others nor
//! replaced. The system frees the lock when the process ends, however it ends. What a killed run leaves is an empty file
//! without a lock, which hinders nobody, and which the next run removes.
//!
//! The runtime of Java (`RunLock` in `CobolFile.java`) takes the same lock on the same file. On UNIX it can only have one of
//! `fcntl`, which does not see those of `flock`, and [`File::try_lock`] is `flock` there: so it is `fcntl` here too, with locks which
//! belong to the open file and not to the process, as those of Java are seen by them. On Windows both are `LockFileEx`.
//!
//! Who removes the file has it alone, and writes a byte into it after that. One who had opened it before finds that byte when
//! it gets the lock, and starts again with the file which has the name now.

use std::cell::Cell;
use std::fs::{File, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// How often something is tried again which another run is about to finish, and how long is waited before.
pub const TRIES: usize = 20;
pub(crate) const PAUSE: Duration = Duration::from_millis(10);

/// How long [`replace`] waits for others to close the file.
const REPLACING: Duration = Duration::from_secs(5);

/// The lock, while this is there.
#[derive(Debug)]
pub struct RunLock {
    file: File,
    path: PathBuf,
    held: Cell<Held>,
    /// How many files of this run need it for this run alone, see [`Alone`].
    alone: Cell<usize>,
}

/// What [`take`] gives.
#[derive(Debug)]
pub enum Taken {
    Lock(RunLock),
    /// Another one has it.
    Busy,
}

/// Which lock a [`RunLock`] has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Held {
    Alone,
    WithReaders,
    /// None any more: another run came between while it was changed, see [`RunLock::strengthen`].
    Lost,
}

/// The file beside the data at `path` which `suffix` tells. It is the same one for each way to write that path, also by a symbolic link,
/// whether the data is there yet or not; not for hard links, for which runs find each other by the number of the file (`apart_by_names` of [`crate::one_path`]).
pub fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = resolved(path).into_os_string();
    name.push(suffix);
    name.into()
}

/// The path without symbolic links, of a file which is there or not yet. CLOSE puts the new file there, so that a link stays one, and
/// the names of the locks are made from it.
pub fn resolved(path: &Path) -> PathBuf {
    let mut path = path.to_path_buf();
    // A link to a link has an end; one to itself has not.
    for _ in 0..40 {
        if let Ok(real) = std::fs::canonicalize(&path) {
            path = real;
            break;
        }
        // A link to a file which OPEN is going to make.
        if let Ok(to) = std::fs::read_link(&path) {
            path = path.parent().unwrap_or(Path::new("")).join(to);
            continue;
        }
        let folder = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        if let (Ok(folder), Some(name)) = (std::fs::canonicalize(folder), path.file_name()) {
            path = folder.join(name);
        }
        break;
    }
    path
}

/// The lock on the file `path`, for this run alone or together with others which only read. It does not wait for one who has it.
/// What is in the way for a moment only is tried `tries` times. `Err`: no lock can be had there, whoever has the data.
pub fn take(path: &Path, is_exclusive: bool, tries: usize) -> io::Result<Taken> {
    let mut tried = 0;
    loop {
        tried += 1;
        let is_last = tried >= tries;
        let file = match opened(path) {
            Ok(file) => file,
            Err((_, true)) if !is_last => {
                std::thread::sleep(PAUSE);
                continue;
            }
            Err((e, _)) => return Err(e),
        };
        if !lock(&file, is_exclusive)? {
            // One who only reads has it alone for a moment while it removes the file, see `drop`.
            if is_exclusive || is_last {
                return Ok(Taken::Busy);
            }
        } else if file.metadata()?.len() == 0 {
            let held = if is_exclusive { Held::Alone } else { Held::WithReaders };
            return Ok(Taken::Lock(RunLock { file, path: path.into(), held: Cell::new(held), alone: Cell::new(0) }));
        } else if is_last {
            return Err(io::Error::other("the file is not empty, so it is not one of these locks"));
        }
        // It was removed after it was opened here.
        drop(file);
        std::thread::sleep(PAUSE);
    }
}

/// The lock on the file `path` for this run alone. Another one who has it is waited for, up to `tries` times; `None` if it still has it then.
pub fn wait(path: &Path, tries: usize) -> io::Result<Option<RunLock>> {
    for tried in 1..=tries {
        if let Taken::Lock(lock) = take(path, true, TRIES)? {
            return Ok(Some(lock));
        }
        if tried < tries {
            std::thread::sleep(PAUSE);
        }
    }
    Ok(None)
}

/// Puts the file `new` in the place of the one at `path`, so that there is always the old one or the new one. After an error both are as they were.
///
/// Windows refuses it while something has one of them open without letting others delete it, as a virus scanner does for a moment. It gives
/// no other sign when that is over, so it is tried again until [`REPLACING`] has passed. To Java (`replace` in `KeyedFile.java`) it is
/// refused whoever has the file open, also another run which looks at it at OPEN before it finds the lock. UNIX has no such refusal.
pub fn replace(new: &Path, path: &Path) -> io::Result<()> {
    replace_within(new, path, REPLACING)
}

fn replace_within(new: &Path, path: &Path, limit: Duration) -> io::Result<()> {
    let start = Instant::now();
    loop {
        // Before the try, so that there is always one after the limit, also in a process which had to wait for the processor.
        let is_last = start.elapsed() >= limit;
        match std::fs::rename(new, path) {
            Err(e) if is_open_elsewhere(&e) && !is_read_only(path) && !is_last => std::thread::sleep(PAUSE),
            done => return done,
        }
    }
}

/// ERROR_ACCESS_DENIED, for the old file, and ERROR_SHARING_VIOLATION, for the new one.
fn is_open_elsewhere(e: &io::Error) -> bool {
    cfg!(windows) && matches!(e.raw_os_error(), Some(5 | 32))
}

/// Windows gives ERROR_ACCESS_DENIED for such a file too, and that does not pass.
fn is_read_only(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.permissions().readonly())
}

/// Whether nobody has the lock on the file `path`. One who has it only for a moment, as it finds then that it cannot have the data, is
/// waited for, up to `tries` times.
pub fn is_free(path: &Path, tries: usize) -> io::Result<bool> {
    Ok(wait(path, tries)?.is_some())
}

/// The file, made if it is not there. With an error, whether it can be another one in a moment.
pub(crate) fn opened(path: &Path) -> Result<File, (io::Error, bool)> {
    match OpenOptions::new().read(true).write(true).open(path) {
        Ok(file) => return Ok(file),
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        // Its maker has not let others use it yet, or Windows still keeps the name of one which was removed.
        Err(e) => {
            let is_passing = e.kind() == ErrorKind::PermissionDenied;
            return Err((e, is_passing));
        }
    }
    match OpenOptions::new().read(true).write(true).create_new(true).open(path) {
        Ok(file) => {
            // The other users of the data have to lock it too, and there is nothing in it.
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = file.set_permissions(std::fs::Permissions::from_mode(0o666));
            }
            Ok(file)
        }
        // Another run was faster; or the name is a link to nothing, and stays so.
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Err((e, true)),
        // On UNIX the folder is closed to this run; on Windows it can also be the name of one which was removed.
        Err(e) => {
            let is_passing = cfg!(windows) && e.kind() == ErrorKind::PermissionDenied;
            Err((e, is_passing))
        }
    }
}

/// Locks the file, or changes the lock which it has; `false` if another one has a lock which does not go with it.
#[cfg(any(target_os = "linux", target_os = "android", target_vendor = "apple"))]
fn lock(file: &File, is_exclusive: bool) -> io::Result<bool> {
    set(file, if is_exclusive { libc::F_WRLCK as _ } else { libc::F_RDLCK as _ })
}

/// Gives the lock back, whoever has the open file too.
#[cfg(any(target_os = "linux", target_os = "android", target_vendor = "apple"))]
fn unlock(file: &File) -> io::Result<()> {
    set(file, libc::F_UNLCK as _).map(drop)
}

#[cfg(any(target_os = "linux", target_os = "android", target_vendor = "apple"))]
fn set(file: &File, kind: libc::c_short) -> io::Result<bool> {
    use std::os::fd::AsRawFd;
    // SAFETY: a structure of numbers, for which 0 is valid; `l_pid` has to be 0.
    let mut whole: libc::flock = unsafe { std::mem::zeroed() };
    // From the start, and to the end wherever that is, as the length is 0.
    whole.l_type = kind;
    whole.l_whence = libc::SEEK_SET as _;
    loop {
        // SAFETY: the descriptor is open as long as the file, and the structure is only read.
        if unsafe { libc::fcntl(file.as_raw_fd(), libc::F_OFD_SETLK, &whole) } != -1 {
            return Ok(true);
        }
        let e = io::Error::last_os_error();
        match e.raw_os_error() {
            Some(libc::EINTR) => {}
            Some(libc::EAGAIN | libc::EACCES) => return Ok(false),
            _ => return Err(e),
        }
    }
}

/// The same with what the standard library has. A lock which is there is given back first, as it would be in the way.
#[cfg(not(any(target_os = "linux", target_os = "android", target_vendor = "apple")))]
fn lock(file: &File, is_exclusive: bool) -> io::Result<bool> {
    let _ = unlock(file);
    match if is_exclusive { file.try_lock() } else { file.try_lock_shared() } {
        Ok(()) => Ok(true),
        Err(std::fs::TryLockError::WouldBlock) => Ok(false),
        Err(std::fs::TryLockError::Error(e)) => Err(e),
    }
}

#[cfg(not(any(target_os = "linux", target_os = "android", target_vendor = "apple")))]
fn unlock(file: &File) -> io::Result<()> {
    file.unlock()
}

impl RunLock {
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Whether it still has a lock.
    pub fn is_held(&self) -> bool {
        self.held.get() != Held::Lost
    }

    /// Whether it is one for this run alone.
    pub fn is_alone(&self) -> bool {
        self.held.get() == Held::Alone
    }

    /// Makes it one for this run alone, if no other one has it. Where the system has to give the lock back for that, another run can
    /// come between, and even remove the file, whose lock is worth nothing then: so the byte is looked for again.
    ///
    /// One which was lost is not had again: the run which came between can have changed the file, and what this run read under the lock is old. So who wants to write is
    /// kept out until the files which were opened under it are closed.
    pub fn strengthen(&self) -> io::Result<bool> {
        match self.held.get() {
            Held::Alone => return Ok(true),
            Held::Lost => return Ok(false),
            Held::WithReaders => {}
        }
        self.held.set(Held::Lost);
        let has = |is_exclusive| -> io::Result<bool> { Ok(lock(&self.file, is_exclusive)? && self.file.metadata()?.len() == 0) };
        if has(true)? {
            self.held.set(Held::Alone);
        } else if has(false)? {
            self.held.set(Held::WithReaders);
        }
        Ok(self.held.get() == Held::Alone)
    }

    /// Lets others have it too again, who only read, as before [`RunLock::strengthen`]. Where the system has to give the lock back for that, as Windows, another run
    /// can come between and keep it; then this one is lost. Who only reads goes on with the records which it has in memory, and the run does not open the file again before that one is
    /// closed (see [`RunLock::strengthen`]), so nothing is written from them.
    fn weaken(&self) {
        if self.held.get() != Held::Alone {
            return;
        }
        self.held.set(Held::Lost);
        for _ in 0..TRIES {
            match lock(&self.file, false) {
                Ok(true) => {
                    if self.file.metadata().is_ok_and(|m| m.len() == 0) {
                        self.held.set(Held::WithReaders);
                    }
                    return;
                }
                // One who only looks whether it is free has it for a moment.
                Ok(false) => std::thread::sleep(PAUSE),
                Err(_) => return,
            }
        }
    }

    /// Whether another run has this lock too, one together with others: that this run has it does not tell it. To be asked with the gate, as the others do not look then: where the system
    /// has to give a lock back to change it, it is free for a moment. A run has one lock on a file, whatever has it: two would be in the way of each other here.
    pub(crate) fn is_with_others(&self, tries: usize) -> bool {
        if self.held.get() == Held::Alone {
            return false;
        }
        // One which is lost or cannot be asked for: another one can have it.
        let is_ours = self.wait_to_strengthen(tries).unwrap_or(false);
        if is_ours {
            self.weaken();
        }
        !is_ours
    }

    /// As where another run came between while the lock was changed, which Linux does not let happen.
    #[cfg(test)]
    pub(crate) fn lose(&self) {
        unlock(&self.file).unwrap();
        self.held.set(Held::Lost);
    }

    /// [`RunLock::strengthen`], tried up to `tries` times, as others can have the lock for a moment only.
    pub fn wait_to_strengthen(&self, tries: usize) -> io::Result<bool> {
        for tried in 1..=tries {
            if self.strengthen()? {
                return Ok(true);
            }
            if !self.is_held() {
                break;
            }
            if tried < tries {
                std::thread::sleep(PAUSE);
            }
        }
        Ok(false)
    }
}

/// While this is there, a file of this run needs the lock for this run alone. With the last one the others of the run, which only read, let readers of other runs in again:
/// after an OPEN which failed behind [`RunLock::strengthen`], and after the CLOSE of the one which writes.
#[derive(Debug)]
pub(crate) struct Alone(Rc<RunLock>, Cell<bool>);

impl Alone {
    pub(crate) fn of(lock: &Rc<RunLock>) -> Alone {
        lock.alone.set(lock.alone.get() + 1);
        Alone(lock.clone(), Cell::new(false))
    }

    /// The run keeps the lock alone until its last file is closed, whichever that is (UFI024 of [`crate::one_path`]). So it is too for the last file which has it: the lock goes with it.
    pub(crate) fn stays(&self) {
        self.1.set(true);
    }
}

impl Drop for Alone {
    fn drop(&mut self) {
        if self.1.get() {
            return;
        }
        self.0.alone.set(self.0.alone.get() - 1);
        if self.0.alone.get() == 0 {
            self.0.weaken();
        }
    }
}

impl Drop for RunLock {
    fn drop(&mut self) {
        // The last one removes the file. If two find each other here, it stays, empty and without a lock.
        let is_alone = self.held.get() == Held::Alone || lock(&self.file, true).unwrap_or(false);
        if is_alone && self.file.metadata().is_ok_and(|m| m.len() == 0) && std::fs::remove_file(&self.path).is_ok() {
            let _ = self.file.write_all(b"x");
        }
        // Not only by closing the file: the lock belongs to the open file, and a process which another thread starts has that one too until its
        // program is there, as one has which C code forks. The lock would stay as long, and the next one to close would not be the last.
        let _ = unlock(&self.file);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("cobaltite-run-lock-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn taken(path: &Path, is_exclusive: bool) -> Option<RunLock> {
        match take(path, is_exclusive, TRIES).unwrap() {
            Taken::Lock(lock) => Some(lock),
            Taken::Busy => None,
        }
    }

    /// One who has it alone goes with nobody, those who only read go together, and the last one removes the file. The locks
    /// belong to the open file, so two of one process are as those of two runs.
    #[test]
    fn alone_or_with_readers() {
        let folder = folder("kinds");
        let path = folder.join("lock");
        let alone = taken(&path, true).unwrap();
        assert!(taken(&path, true).is_none() && taken(&path, false).is_none());
        drop(alone);
        assert!(!path.exists());
        let (one, two) = (taken(&path, false).unwrap(), taken(&path, false).unwrap());
        assert!(taken(&path, true).is_none());
        // It stays as it was when it cannot be made stronger.
        assert!(!one.strengthen().unwrap() && taken(&path, true).is_none() && taken(&path, false).is_some());
        drop(two);
        assert!(path.exists() && one.strengthen().unwrap() && one.strengthen().unwrap());
        assert!(taken(&path, false).is_none());
        drop(one);
        assert!(!path.exists());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// So long that no test comes to it.
    const NEVER: Duration = Duration::from_secs(600);

    /// An error which does not pass is told at once, and the old file stays.
    #[test]
    fn replaced_or_as_it_was() {
        let folder = folder("replaced");
        let (new, old) = (folder.join("new"), folder.join("old"));
        std::fs::write(&old, b"old").unwrap();
        let start = Instant::now();
        assert_eq!(replace_within(&new, &old, NEVER).unwrap_err().kind(), ErrorKind::NotFound);
        assert!(start.elapsed() < NEVER);
        assert_eq!(std::fs::read(&old).unwrap(), b"old");
        std::fs::write(&new, b"new").unwrap();
        replace(&new, &old).unwrap();
        assert!(!new.exists() && std::fs::read(&old).unwrap() == b"new");
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// A file which is read only is not waited for, whether the system replaces it or not.
    #[test]
    fn read_only_is_not_waited_for() {
        let folder = folder("read-only");
        let (new, old) = (folder.join("new"), folder.join("old"));
        std::fs::write(&old, b"old").unwrap();
        std::fs::write(&new, b"new").unwrap();
        let before = std::fs::metadata(&old).unwrap().permissions();
        let mut closed = before.clone();
        closed.set_readonly(true);
        std::fs::set_permissions(&old, closed).unwrap();
        let start = Instant::now();
        let done = replace_within(&new, &old, NEVER);
        assert!(start.elapsed() < NEVER);
        assert_eq!(std::fs::read(&old).unwrap(), if done.is_ok() { b"new" } else { b"old" });
        // Windows does not remove it otherwise.
        std::fs::set_permissions(&old, before).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// One of them is open for a moment, without FILE_SHARE_DELETE: it is waited for.
    #[cfg(windows)]
    #[test]
    fn replaced_when_it_is_closed() {
        use std::os::windows::fs::OpenOptionsExt;
        let folder = folder("open");
        let (new, old) = (folder.join("new"), folder.join("old"));
        std::fs::write(&old, b"old").unwrap();
        for open in [&old, &new] {
            std::fs::write(&new, b"new").unwrap();
            let looks = OpenOptions::new().read(true).share_mode(3).open(open).unwrap();
            assert!(is_open_elsewhere(&std::fs::rename(&new, &old).unwrap_err()));
            let closes = std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(200));
                drop(looks);
            });
            replace_within(&new, &old, NEVER).unwrap();
            closes.join().unwrap();
            assert!(!new.exists() && std::fs::read(&old).unwrap() == b"new");
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// What a killed run leaves is an empty file without a lock.
    #[test]
    fn left_by_a_killed_run() {
        let folder = folder("left");
        let path = folder.join("lock");
        std::fs::write(&path, b"").unwrap();
        drop(taken(&path, true).unwrap());
        assert!(!path.exists());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// One which was lost is not had again, though nobody has it any more and the file is as it was: what was read under it can be old.
    #[test]
    fn a_lost_lock_is_not_had_again() {
        let folder = folder("lost-again");
        let path = folder.join("lock");
        let one = taken(&path, false).unwrap();
        one.lose();
        assert_eq!(std::fs::read(&path).unwrap(), b"");
        assert!(!one.strengthen().unwrap() && !one.wait_to_strengthen(2).unwrap() && !one.is_held() && one.is_with_others(1));
        drop(one);
        assert!(taken(&path, true).is_some());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Whether another one has a lock which this one has too, and it is as it was after the question.
    #[test]
    fn asked_whether_another_one_has_it_too() {
        let folder = folder("others");
        let path = folder.join("lock");
        let one = taken(&path, false).unwrap();
        assert!(!one.is_with_others(1) && !one.is_alone());
        let two = taken(&path, false).unwrap();
        assert!(one.is_with_others(1) && two.is_with_others(1) && one.is_held() && two.is_held());
        drop(two);
        assert!(!one.is_with_others(1) && taken(&path, true).is_none());
        drop(one);
        let alone = taken(&path, true).unwrap();
        assert!(!alone.is_with_others(1) && alone.is_alone());
        drop(alone);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Many who take it and give it back, each time removing the file: no two have it at once.
    #[test]
    fn removed_while_others_take_it() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let folder = folder("race");
        let path = folder.join("lock");
        let (inside, had) = (AtomicUsize::new(0), AtomicUsize::new(0));
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    for _ in 0..200 {
                        if let Some(lock) = taken(&path, true) {
                            assert_eq!(inside.fetch_add(1, Ordering::SeqCst), 0);
                            had.fetch_add(1, Ordering::SeqCst);
                            inside.fetch_sub(1, Ordering::SeqCst);
                            drop(lock);
                        }
                    }
                });
            }
        });
        assert!(had.load(Ordering::SeqCst) > 0 && !path.exists());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Where no lock can be had, that is told and not waited for without end, and what is there stays.
    #[test]
    fn no_lock_can_be_made() {
        let folder = folder("none");
        let fails = |name: &str| take(&folder.join(name), true, TRIES).unwrap_err();
        assert_eq!(fails("no/lock").kind(), ErrorKind::NotFound);
        std::fs::write(folder.join("file"), b"text").unwrap();
        assert!(fails("file").to_string().contains("is not empty"));
        fails("file/lock");
        assert_eq!(std::fs::read(folder.join("file")).unwrap(), b"text");
        std::fs::create_dir(folder.join("folder")).unwrap();
        fails("folder");
        fails(&"n".repeat(300));
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("nothing/there", folder.join("link")).unwrap();
            fails("link");
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// One whose file was removed by another run while the lock was changed has none any more, so there are no two who write. On Windows
    /// the byte cannot be written while the test has the lock.
    #[cfg(unix)]
    #[test]
    fn a_lock_on_a_removed_file_is_lost() {
        let folder = folder("lost");
        let path = folder.join("lock");
        let lost = taken(&path, false).unwrap();
        assert!(lost.is_held());
        // As `drop` does it.
        let mut other = OpenOptions::new().write(true).open(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        other.write_all(b"x").unwrap();
        assert!(!lost.strengthen().unwrap() && !lost.is_held());
        let next = taken(&path, true).unwrap();
        assert!(!lost.strengthen().unwrap());
        drop(lost);
        assert!(path.exists());
        drop(next);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// A process which another thread starts has the open files of this one until its program is there, and with them their locks, which belong to
    /// the open file. What is closed here is free all the same: the last one still removes the file, and the lock can be had at once.
    #[test]
    fn free_while_a_process_which_starts_has_the_file() {
        let folder = folder("started");
        let path = folder.join("lock");
        let (one, two) = (taken(&path, false).unwrap(), taken(&path, false).unwrap());
        // The same open file, as such a process has it.
        let theirs = [one.file.try_clone().unwrap(), two.file.try_clone().unwrap()];
        drop(one);
        drop(two);
        assert!(!path.exists());
        drop(theirs);
        // One whose file stays, as another one has it too.
        let (one, two) = (taken(&path, false).unwrap(), taken(&path, false).unwrap());
        let theirs = one.file.try_clone().unwrap();
        drop(one);
        assert!(path.exists() && two.strengthen().unwrap());
        drop(two);
        drop(theirs);
        assert!(!path.exists());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Who has it for a moment only does not count, who keeps it does.
    #[test]
    fn free_after_a_moment() {
        let folder = folder("moment");
        let path = folder.join("lock");
        let lock = taken(&path, false).unwrap();
        std::thread::scope(|scope| {
            scope.spawn(move || {
                std::thread::sleep(PAUSE * 3);
                drop(lock);
            });
            assert!(is_free(&path, TRIES).unwrap());
        });
        let _lock = taken(&path, false).unwrap();
        assert!(!is_free(&path, TRIES).unwrap());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Every way to write the path of the data gives one lock, before the data is there and after.
    #[test]
    fn one_place_for_one_file() {
        let folder = folder("place");
        std::fs::create_dir(folder.join("sub")).unwrap();
        for _ in 0..2 {
            let place = beside(&folder.join("data"), ".l");
            assert_eq!(place, beside(&folder.join("sub/../data"), ".l"));
            assert!(place.ends_with("data.l"));
            #[cfg(unix)]
            {
                let _ = std::os::unix::fs::symlink("data", folder.join("link"));
                let _ = std::os::unix::fs::symlink("../link", folder.join("sub/link"));
                assert_eq!(place, beside(&folder.join("sub/link"), ".l"));
            }
            std::fs::write(folder.join("data"), b"").unwrap();
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("round", folder.join("round")).unwrap();
            beside(&folder.join("round"), ".l");
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
