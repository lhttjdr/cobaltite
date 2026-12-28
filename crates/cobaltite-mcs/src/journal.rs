//! The messages which nobody has received yet, on disk, so that they are there
//! when a service is started again.
//!
//! The file has a line which tells what it is, and then an entry for each time
//! that something changed: the length of what follows and its checksum, a
//! checksum of these eight bytes, and the list of changes. Either all of an
//! entry counts, or nothing.

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::codec::{decoded, encoded};
use crate::engine::{Change, Engine, Spot};
use crate::message::Message;

const START: &[u8] = b"COBALTITE-MCS-JOURNAL 1\n";
/// Before what an entry has.
const HEAD: usize = 12;
/// It is written anew when so much was added, and it is twice as long as it
/// was then.
const MOST_ADDED: u64 = 16 << 20;

pub struct Journal {
    path: PathBuf,
    /// Always there, except while it is written anew.
    file: Option<File>,
    length: u64,
    /// The length when it was written anew.
    first: u64,
    /// Keeps others from using the same one. The file itself cannot be locked,
    /// as Windows would not let it be replaced.
    _lock: Lock,
}

/// Given back when it is dropped, not only by closing the file: the lock belongs to the open file, and a process
/// which another thread starts has that one too until its program is there. The lock would stay as long, and a
/// service which is started again at once would be told that another one uses the journal.
struct Lock(File);

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

impl Journal {
    /// Puts the messages in the file back into an engine, and writes it anew with
    /// only these. The second one tells if something in it was not complete.
    pub fn open(path: &Path, engine: &mut Engine) -> Result<(Journal, Option<String>), String> {
        let failed = |e: io::Error| format!("{}: {e}", path.display());
        let lock = OpenOptions::new().create(true).write(true).truncate(false).open(with(path, ".lock")).map_err(failed)?;
        match lock.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Err(format!("{}: another service uses this journal", path.display())),
            Err(TryLockError::Error(e)) => return Err(failed(e)),
        }
        // From here on, as each of the errors below gives it back too.
        let lock = Lock(lock);
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(failed(e)),
        };
        let (messages, left_out) = read(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut messages: Vec<_> = messages.into_iter().collect();
        messages.sort_by_key(|(_, (place, ..))| *place);
        for (id, (_, spot, message)) in messages {
            engine.restore(id, &spot, message).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        let mut journal = Journal { path: path.to_path_buf(), file: None, length: 0, first: 0, _lock: lock };
        journal.write_anew(engine).map_err(failed)?;
        let told = (left_out > 0).then(|| {
            format!("{}: its last entry, of {left_out} bytes, is not complete, and was left out: nobody was told that it was done", path.display())
        });
        Ok((journal, told))
    }

    /// Comes back when the changes are on the disk.
    pub fn add(&mut self, changes: &Vec<Change>, engine: &Engine) -> io::Result<()> {
        if changes.is_empty() {
            return Ok(());
        }
        let entry = entry(changes);
        let file = self.file.as_mut().ok_or_else(|| io::Error::other("it could not be written before"))?;
        file.write_all(&entry)?;
        file.sync_data()?;
        self.length += entry.len() as u64;
        if self.length > (2 * self.first).max(MOST_ADDED) {
            self.write_anew(engine)?;
        }
        Ok(())
    }

    /// What was there stays until all of it is written.
    fn write_anew(&mut self, engine: &Engine) -> io::Result<()> {
        let other = with(&self.path, ".new");
        let mut file = io::BufWriter::new(File::create(&other)?);
        file.write_all(START)?;
        for (id, spot, message) in engine.messages() {
            file.write_all(&entry(&vec![Change::Put { id, spot, message: message.clone() }]))?;
        }
        let file = file.into_inner().map_err(|e| e.into_error())?;
        file.sync_all()?;
        // Windows does not replace a file which is open.
        drop(file);
        self.file = None;
        cobaltite_runtime::run_lock::replace(&other, &self.path)?;
        let file = OpenOptions::new().append(true).open(&self.path)?;
        self.length = file.metadata()?.len();
        self.first = self.length;
        self.file = Some(file);
        Ok(())
    }
}

fn with(path: &Path, what: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(what);
    name.into()
}

fn entry(changes: &Vec<Change>) -> Vec<u8> {
    let text = encoded(changes);
    let length = u32::try_from(text.len()).expect("the limits of messages are much lower");
    let mut out = Vec::with_capacity(HEAD + text.len());
    out.extend(length.to_be_bytes());
    out.extend(checksum(&text).to_be_bytes());
    out.extend(checksum(&out).to_be_bytes());
    out.extend(text);
    out
}

/// With the place in their order. That is not the one of the numbers, as a
/// message can have waited for longer than others before it got into its queue.
type Messages = HashMap<u64, (u64, Spot, Message)>;

/// The messages, and how many bytes at the end are an entry which is not
/// complete. That is what is left if the computer or the service stopped while
/// it was written. Anything else which is wrong is an error, as messages would
/// be lost.
fn read(bytes: &[u8]) -> Result<(Messages, usize), String> {
    let mut all = Messages::new();
    let Some(mut rest) = bytes.strip_prefix(START) else {
        // It was only just made.
        return if START.starts_with(bytes) { Ok((all, 0)) } else { Err("this is not a journal of this version".into()) };
    };
    let mut place = 0;
    while !rest.is_empty() {
        let damaged = || format!("it is damaged at byte {}; messages after that would be lost", bytes.len() - rest.len());
        let Some((head, text)) = rest.split_at_checked(HEAD) else { return Ok((all, rest.len())) };
        let number = |i: usize| u32::from_be_bytes(head[i..i + 4].try_into().expect("four bytes"));
        if checksum(&head[..8]) != number(8) {
            // A file can get longer before its content is there.
            return if rest.iter().all(|b| *b == 0) { Ok((all, rest.len())) } else { Err(damaged()) };
        }
        let Some((text, after)) = text.split_at_checked(number(0) as usize) else { return Ok((all, rest.len())) };
        if checksum(text) != number(4) {
            return if after.is_empty() { Ok((all, rest.len())) } else { Err(damaged()) };
        }
        for change in decoded::<Vec<Change>>(text).map_err(|e| format!("{}: {e}", damaged()))? {
            place += 1;
            apply(&mut all, change, place).ok_or_else(damaged)?;
        }
        rest = after;
    }
    Ok((all, 0))
}

fn apply(all: &mut Messages, change: Change, place: u64) -> Option<()> {
    match change {
        Change::Put { id, spot, message } => all.insert(id, (place, spot, message)).is_none().then_some(()),
        Change::Moved { id, spot, source, arrived } => {
            let (old_place, old, message) = all.get_mut(&id)?;
            (*old_place, *old, message.source, message.arrived) = (place, spot, source, arrived);
            Some(())
        }
        Change::Gone { id } => all.remove(&id).map(|_| ()),
    }
}

/// CRC-32, as in many file formats.
fn checksum(bytes: &[u8]) -> u32 {
    const TABLE: [u32; 256] = {
        let mut table = [0; 256];
        let mut i = 0;
        while i < 256 {
            let (mut c, mut bit) = (i as u32, 0);
            while bit < 8 {
                c = if c & 1 == 1 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
                bit += 1;
            }
            table[i] = c;
            i += 1;
        }
        table
    };
    !bytes.iter().fold(!0, |c, b| TABLE[((c ^ *b as u32) & 0xFF) as usize] ^ (c >> 8))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Configuration;

    /// A process which another thread starts has the open files of this one until its program is there, and with
    /// them their locks. The journal can be opened again at once all the same.
    #[test]
    fn free_while_a_process_which_starts_has_the_lock() {
        let folder = std::env::temp_dir().join(format!("cobaltite-journal-started-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("journal");
        let configuration = Configuration::parse("format = 1", "mcs.toml", &folder).unwrap();
        let open = || Journal::open(&path, &mut Engine::new(&configuration));
        let (journal, _) = open().unwrap();
        assert!(open().err().unwrap().contains("another service uses this journal"));
        // The same open file, as such a process has it.
        let theirs = journal._lock.0.try_clone().unwrap();
        drop(journal);
        drop(open().unwrap());
        drop(theirs);
        // A journal which cannot be read: the error after the lock was taken.
        fs::write(&path, "something else").unwrap();
        for _ in 0..2 {
            assert!(open().err().unwrap().contains("this is not a journal of this version"));
        }
        fs::remove_dir_all(&folder).unwrap();
    }
}
