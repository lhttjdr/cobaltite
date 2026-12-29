//! Writing a relative or indexed file where it is, at CLOSE: one which has several names (hard links), as a new file in its place would be that of one name
//! only, or one in a folder where this run can make nothing. A run which is broken off in that moment leaves parts of both contents. So all of the new
//! content is on the disk in a copy before the first old byte is changed, and OPEN refuses the file while such a copy is there and is another one.
//!
//! The copy is `<name>.<process>.whole` beside the file; it gets this name only when it is complete. Where the folder is closed it is
//! `cobaltite-<device>-<number>-<process>.whole` in [`OF_NAMES`]. The file `cobaltite-<device>-<number>-unfinished` there has its path, as the other names
//! of the file can be in other folders. `KeyedFile.java` does the same with the same names.

use std::fs::{File, OpenOptions};
use std::io::{self, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::one_path::OF_NAMES;
use crate::run_lock::PAUSE;

const WHOLE: &str = ".whole";
/// How long OPEN waits for a run which is writing the file now.
const WRITING: Duration = Duration::from_secs(5);
/// No path is longer.
#[cfg(unix)]
const LONGEST_NOTE: u64 = 8192;

/// Why the file could not be written, and where all of its new content is if it has parts of both now.
pub(crate) struct Broken {
    pub why: io::Error,
    pub copy: Option<PathBuf>,
}

/// The copy which a run left that was broken off.
pub(crate) struct Left {
    copy: PathBuf,
    /// Who made the copy or the note of it, and that note, if this is neither the user of this run, root nor the owner of the file.
    stranger: Option<(String, PathBuf)>,
}

impl From<io::Error> for Broken {
    fn from(why: io::Error) -> Broken {
        Broken { why, copy: None }
    }
}

/// How the files in [`OF_NAMES`] for the file at `path` begin. None on Windows, where Java does not tell the number.
#[cfg(unix)]
fn begin_of_names(path: &Path) -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(path).ok().map(|m| format!("cobaltite-{:x}-{:x}-", m.dev(), m.ino()))
}

#[cfg(not(unix))]
fn begin_of_names(_: &Path) -> Option<String> {
    None
}

fn note_of(path: &Path) -> Option<PathBuf> {
    begin_of_names(path).map(|begin| Path::new(OF_NAMES).join(format!("{begin}unfinished")))
}

/// A new file which only this user can read, as the data can be closed to others. In [`OF_NAMES`] everybody can make files, and the name can be guessed: what
/// is there is not written, nor what a link there leads to.
fn made(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true);
    if path.parent() == Some(Path::new(OF_NAMES)) {
        // One of another user stays, and then no file is made.
        let _ = std::fs::remove_file(path);
        options.create_new(true);
    } else {
        options.create(true).truncate(true);
    }
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}

/// Writes the content into `new`, and gives it the name `whole` when it is on the disk.
fn copied(new: &Path, whole: &Path, content: &[u8]) -> io::Result<()> {
    let written = made(new).and_then(|mut file| file.write_all(content).and_then(|_| file.sync_all())).and_then(|_| std::fs::rename(new, whole));
    if written.is_err() {
        let _ = std::fs::remove_file(new);
    }
    written
}

/// Tells the other names of the file where the copy is.
fn noted(note: &Path, copy: &Path) -> io::Result<()> {
    // One of another user cannot be written there, whoever may write it.
    let _ = std::fs::remove_file(note);
    let mut file = OpenOptions::new().write(true).create_new(true).open(note)?;
    file.write_all(copy.as_os_str().as_encoded_bytes())?;
    file.sync_all()
}

/// Writes the file at `path`, which has no symbolic links. `new` is the name for a new file beside it, and `name` that in the program.
pub(crate) fn write(name: &str, path: &Path, new: &Path, content: &[u8]) -> Result<(), Broken> {
    // One which cannot be written needs no copy.
    let file = OpenOptions::new().write(true).open(path)?;
    let note = note_of(path);
    let whole = new.with_extension(&WHOLE[1..]);
    let copy = match copied(new, &whole, content) {
        Ok(()) => Ok(whole),
        Err(e) if matches!(e.kind(), ErrorKind::PermissionDenied | ErrorKind::AlreadyExists) => match begin_of_names(path) {
            None => Err(e),
            Some(begin) => {
                let place = |end: &str| Path::new(OF_NAMES).join(format!("{begin}{}{end}", std::process::id()));
                copied(&place(".new"), &place(WHOLE), content).map(|_| place(WHOLE))
            }
        },
        Err(e) => return Err(e.into()),
    };
    let told = match (&copy, &note) {
        (Ok(copy), Some(note)) => noted(note, copy).map_err(|e| format!("{} cannot be written: {e}", note.display())),
        (Err(e), _) => Err(format!("no copy of it can be made: {e}")),
        (Ok(_), None) => Ok(()),
    };
    if let Err(why) = told {
        let text = format!("warning: the file {name} ({}) is written where it is; if that is broken off, it has parts of its old and its new content, and the next OPEN may not tell it: ", path.display());
        if crate::keyed::is_told_first(&text) {
            eprintln!("{text}{why}");
        }
    }
    let mut is_touched = false;
    let written = over(file, content, &mut is_touched);
    match (written, copy) {
        (Err(why), Ok(copy)) if is_touched => Err(Broken { why, copy: Some(copy) }),
        (written, copy) => {
            // The copy first: a note without one tells nothing.
            if let Ok(copy) = &copy {
                let _ = std::fs::remove_file(copy);
                let _ = note.map(std::fs::remove_file);
            }
            Ok(written?)
        }
    }
}

/// What is longer than the old content comes first, so that on a full disk the file stays as it was.
fn over(mut file: File, content: &[u8], is_touched: &mut bool) -> io::Result<()> {
    let old = file.metadata()?.len();
    let (begin, longer) = content.split_at(content.len().min(old as usize));
    if !longer.is_empty() {
        let written = file.seek(SeekFrom::Start(old)).and_then(|_| file.write_all(longer)).and_then(|_| file.sync_all());
        if let Err(e) = written {
            // If it cannot be cut back it is not as it was.
            *is_touched = file.set_len(old).is_err();
            return Err(e);
        }
    }
    file.seek(SeekFrom::Start(0))?;
    *is_touched = true;
    file.write_all(begin)?;
    file.set_len(content.len() as u64)?;
    file.sync_all()
}

/// The copy which a run left that was broken off while it wrote the file at `path`. One which is writing it now is waited for.
pub(crate) fn left(path: &Path) -> Option<Left> {
    let start = Instant::now();
    loop {
        let left = found(path)?;
        if start.elapsed() >= WRITING || !is_of_another_run(&left.copy) {
            return Some(left);
        }
        std::thread::sleep(PAUSE);
    }
}

/// Whether the process in the name of the copy is there, and is not this one.
#[cfg(unix)]
fn is_of_another_run(copy: &Path) -> bool {
    let process = copy.file_stem().and_then(|stem| stem.to_string_lossy().rsplit(['.', '-']).next().and_then(|p| p.parse::<libc::pid_t>().ok()));
    process.filter(|&p| p > 0 && p as u32 != std::process::id()).is_some_and(|p| {
        // SAFETY: the signal 0 is not sent, it only tells whether the process is there.
        unsafe { libc::kill(p, 0) == 0 || io::Error::last_os_error().raw_os_error() == Some(libc::EPERM) }
    })
}

#[cfg(not(unix))]
fn is_of_another_run(_: &Path) -> bool {
    false
}

/// All of the file. Of one with several names a run which shares it can begin to write while it is read, where it is: then it is read again.
pub(crate) fn read(path: &Path) -> io::Result<Vec<u8>> {
    if crate::one_path::number_of_linked(path).is_none() {
        return std::fs::read(path);
    }
    let changed = || std::fs::metadata(path).and_then(|m| Ok((m.len(), m.modified()?)));
    let start = Instant::now();
    loop {
        let before = changed()?;
        let content = std::fs::read(path)?;
        if left(path).is_none() && changed()? == before {
            return Ok(content);
        }
        if start.elapsed() >= WRITING {
            return Err(io::Error::other("another run is writing the file, or was broken off while it did"));
        }
    }
}

/// The copy for the file at `path`, if there is one with other content. One which is as the file goes: it was written to its end, or someone has put the
/// copy over it.
fn found(path: &Path) -> Option<Left> {
    let note = note_of(path)?;
    let noted = noted_copy(&note);
    // The folder of temporary files can be another one for the run which wrote it.
    let beside = if crate::one_path::number_of_linked(path).is_some() { beside(path) } else { Vec::new() };
    let mut copies: Vec<PathBuf> = noted.iter().map(|(copy, _)| copy).chain(&beside).cloned().collect();
    copies.sort();
    copies.dedup();
    let copy = copies.into_iter().find(|copy| {
        // Never the file itself, whatever the note says.
        let Some(theirs) = std::fs::symlink_metadata(copy).ok().filter(|m| m.is_file() && begin_of_names(copy) != begin_of_names(path)) else { return false };
        let is_same = || Some(theirs.len() == std::fs::metadata(path).ok()?.len() && std::fs::read(copy).ok()? == std::fs::read(path).ok()?);
        if is_same() != Some(true) {
            return true;
        }
        let is_gone = std::fs::remove_file(copy).map_or_else(|e| e.kind() == ErrorKind::NotFound, |_| true);
        if is_gone && noted_copy(&note).is_some_and(|(noted, _)| &noted == copy) {
            let _ = std::fs::remove_file(&note);
        }
        !is_gone
    })?;
    // One beside the file is from someone who can write in its folder.
    let by_note = noted.filter(|_| !beside.contains(&copy));
    let stranger = by_note.and_then(|(_, owner)| stranger(path, [Some(owner), std::fs::symlink_metadata(&copy).ok().map(|m| owner_of(&m))])).map(|user| (user, note));
    Some(Left { copy, stranger })
}

/// The first of `owners` who is neither the user of this run, root nor the owner of the file at `path`: everybody can make files in [`OF_NAMES`].
#[cfg(unix)]
fn stranger(path: &Path, owners: [Option<u32>; 2]) -> Option<String> {
    // SAFETY: it has no arguments and cannot fail.
    let own = unsafe { libc::geteuid() };
    let of_file = std::fs::metadata(path).ok().map(|m| owner_of(&m));
    owners.into_iter().flatten().find(|&owner| owner != own && owner != 0 && Some(owner) != of_file).map(user_name)
}

#[cfg(not(unix))]
fn stranger(_: &Path, _: [Option<u32>; 2]) -> Option<String> {
    None
}

#[cfg(unix)]
fn owner_of(m: &std::fs::Metadata) -> u32 {
    std::os::unix::fs::MetadataExt::uid(m)
}

#[cfg(not(unix))]
fn owner_of(_: &std::fs::Metadata) -> u32 {
    0
}

/// The name of a user, or the number if it has none.
#[cfg(unix)]
fn user_name(number: u32) -> String {
    let mut buffer = vec![0; 16 * 1024];
    let mut entry = std::mem::MaybeUninit::<libc::passwd>::uninit();
    let mut found = std::ptr::null_mut();
    // SAFETY: the buffer has the length which is told, and `found` is null unless the entry and its texts, which are in the buffer, were filled in.
    unsafe {
        match libc::getpwuid_r(number, entry.as_mut_ptr(), buffer.as_mut_ptr(), buffer.len(), &mut found) {
            0 if !found.is_null() => std::ffi::CStr::from_ptr((*found).pw_name).to_string_lossy().into_owned(),
            _ => number.to_string(),
        }
    }
}

/// The path in the note, and the owner of the note. It can be of anybody: no link is followed, and nothing but a file is read, as a pipe would not end.
#[cfg(unix)]
fn noted_copy(note: &Path) -> Option<(PathBuf, u32)> {
    use std::os::unix::{ffi::OsStringExt, fs::OpenOptionsExt};
    let file = OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(note).ok()?;
    let is = file.metadata().ok().filter(|m| m.is_file())?;
    let mut text = Vec::new();
    file.take(LONGEST_NOTE).read_to_end(&mut text).ok()?;
    let path = PathBuf::from(std::ffi::OsString::from_vec(text));
    (path.is_absolute() && path.extension().is_some_and(|e| e == &WHOLE[1..])).then(|| (path, owner_of(&is)))
}

#[cfg(not(unix))]
fn noted_copy(_: &Path) -> Option<(PathBuf, u32)> {
    None
}

fn beside(path: &Path) -> Vec<PathBuf> {
    let (Some(folder), Some(name)) = (path.parent(), path.file_name()) else { return Vec::new() };
    let mut begin = name.as_encoded_bytes().to_vec();
    begin.push(b'.');
    let is_copy = |other: &std::ffi::OsStr| {
        let process = other.as_encoded_bytes().strip_prefix(&begin[..]).and_then(|rest| rest.strip_suffix(WHOLE.as_bytes()));
        process.is_some_and(|p| !p.is_empty() && p.iter().all(u8::is_ascii_digit))
    };
    std::fs::read_dir(folder).into_iter().flatten().flatten().filter(|e| is_copy(&e.file_name())).map(|e| e.path()).collect()
}

/// Why OPEN of such a file is refused.
pub(crate) fn left_text(show: &str, name: &str, path: &Path, left: &Left) -> String {
    let copy = &left.copy;
    if let Some((user, note)) = &left.stranger {
        return format!(
            "not supported: OPEN {show} of the file {name} ({}): by {note} a run was broken off while it wrote the file where it is, or is writing it now, so it can have \
             parts of its old and its new content; the file was not opened. But this is from the user {user}, not from that of this run, root or the owner of the file, and \
             everybody can make files in {OF_NAMES}. Only if {user} says that {} is from a run of theirs, copy that over the file; else delete {note}, or have {user} or \
             root delete it",
            path.display(),
            copy.display(),
            note = note.display()
        );
    }
    format!(
        "not supported: OPEN {show} of the file {name} ({0}): a run was broken off while it wrote the file where it is, or is writing it now, so it can have parts of \
         its old and its new content; the file was not opened. All of the new content is in {1}. Copy that over the file (cp {1} {0}, which keeps \
         other names of the file), or delete {1} to go on with the file as it is",
        path.display(),
        copy.display()
    )
}
