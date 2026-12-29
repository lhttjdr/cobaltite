//! [MF] The routines for files, folders and names of files: CBL_CHECK_FILE_EXIST, CBL_COPY_FILE, CBL_DELETE_FILE,
//! CBL_RENAME_FILE, CBL_CREATE_DIR, CBL_DELETE_DIR, CBL_CHANGE_DIR, CBL_READ_DIR, CBL_GET_CURRENT_DIR, CBL_SPLIT_FILENAME,
//! CBL_JOIN_FILENAME and CBL_LOCATE_FILE (HRCLRHCALL0A and the pages of each; design/mf-library-files.md). The CALL comes by
//! [`crate::byte_files::execute`], whose [`Caller`] and [`Done`] they share. `CobolWholeFiles.java` has the same rules.

use std::cell::RefCell;
use std::fs::{File, OpenOptions};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use cobaltite_rules::libraries::Does;

use crate::byte_files::{self, is_in_library, name_of, names_a_folder, Call, Done, Located, Status, UntoldBuffer, IS_FOLDER, NOT_FOUND, NO_FOLDER, NO_NAME, NO_RIGHTS};
use crate::current_folder;
use crate::library::{place, Changed, End};
use crate::one_path::{self, is_same, Apart, LOCK};
use crate::run_lock::{self, RunLock, Taken, TRIES};

/// Disk space exhausted (HRERRHRERR0A), of UCA057.
const DISK_FULL: u16 = byte_files::nine(7);
/// Of UCA058, whose number no level tells: only that it is not 0.
const NOT_KNOWN: u16 = byte_files::nine(0);

/// What a point of the registry says after the name of the routine; Java has the same texts.
pub const FAILED: &str = byte_files::FAILED;
pub const DETAILS: &str = "of a file which does not exist, whose file-details are used after it";
pub const ROOT: &str = "of a file in the root, whose path is only the separator";
pub const OF_WINDOWS: &str = "of a name with a backslash or a colon, which are characters of a name on this system";
pub const DRIVE: &str = "with a path of one letter, on a system without drives";
pub const SHORT_GROUP: &str = "with a group of 23 bytes";
pub const FOLDER_NOT_NAMED: &str = "which makes, removes or changes a folder: `files` in the description of the input (--input) names none, and other-files = \"environment\" lets it be one of the system";
/// Where the name is no path of this system: only on Windows, as every name of bytes is one of UNIX.
pub const FOLDER_NOT_UTF_8: &str = "not supported: the name of a folder which a routine gets is not UTF-8, which Windows needs";
const URL: &str = "of a datastore URL, which is not done yet";
const LIBRARY: &str = "of a file in a library (.lbr), which is not done yet";
const ELSEWHERE: &str = "of a file which another run has open, which is not done here: nothing was changed";

const ON_WINDOWS: bool = cfg!(windows);

/// The path-flag and the name which the last CBL_LOCATE_FILE with user-mode 1 or 2 gave back and got.
type Next = Option<(u8, Vec<u8>)>;

thread_local! {
    /// A run is on one thread.
    static LOCATED: RefCell<Next> = const { RefCell::new(None) };
}

/// At the end of the run.
pub(crate) fn forget() {
    LOCATED.set(None);
}

/// `values`: the numbers which are passed BY VALUE.
pub(crate) fn execute(call: &Call, values: &[i128]) -> Result<Done, String> {
    match call.e.does {
        Does::CheckFile => call.check(),
        Does::CopyFile => call.copy(),
        Does::DeleteFile => call.delete(),
        Does::RenameFile => call.rename(),
        Does::CreateDir => call.create_folder(),
        Does::DeleteDir => call.delete_folder(),
        Does::ChangeDir => call.change_folder(),
        Does::ReadDir => call.read_folder(),
        Does::CurrentDir => call.current_folder(values),
        Does::SplitName => call.split(),
        Does::JoinName => call.join(),
        Does::LocateFile => call.locate(),
        _ => unreachable!("no routine for whole files"),
    }
}

fn number(n: u16) -> Done {
    Done { changed: Vec::new(), untold_buffer: None, status: Status::Number(n) }
}

fn changed(all: Vec<Changed>) -> Done {
    Done { changed: all, ..number(0) }
}

/// What the file of a name is.
enum Found {
    There(std::fs::Metadata),
    Missing,
    /// The status of a failure.
    Fails(Done),
}

impl Call<'_> {
    /// A failure whose number is the point UCA057, or UCA058 for [`NOT_KNOWN`].
    fn fails(&self, n: u16) -> Done {
        let code = if n == NOT_KNOWN { "UCA058" } else { "UCA057" };
        Done { status: Status::Failed(n, code, place(self.e, FAILED)), ..number(0) }
    }

    fn refuse<T>(&self, what: &str) -> Result<T, String> {
        Err(place(self.e, what))
    }

    /// A point which no level accepts.
    fn never<T>(&self, code: &str, what: &str) -> Result<T, String> {
        self.decide(code, what)?;
        unreachable!("a point without a value is accepted at no level")
    }

    /// The status for an error of the system.
    fn of_error(&self, why: &io::Error) -> Result<Done, String> {
        Ok(match why.kind() {
            ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => self.fails(NO_RIGHTS),
            ErrorKind::NotFound | ErrorKind::NotADirectory => self.fails(NO_FOLDER),
            ErrorKind::IsADirectory => self.fails(IS_FOLDER),
            ErrorKind::StorageFull => self.fails(DISK_FULL),
            _ => return Err(self.system(why)),
        })
    }

    /// The name of a file or folder in a parameter, as it is written; None without any (UCA057).
    fn name(&self, which: usize) -> Result<Option<Vec<u8>>, String> {
        let name = name_of(&self.caller.read_text(which, 0, self.at[which].size, End::Name)?, &|b| self.caller.starts(b));
        if name.windows(3).any(|w| w == b"://") {
            return self.refuse(URL);
        }
        Ok(Some(name).filter(|n| !n.is_empty()))
    }

    /// The pages of files exclude them, and those of folders say nothing.
    fn without_wildcard(&self, name: &[u8]) -> Result<(), String> {
        match name.iter().zip(self.caller.starts(name)).any(|(b, starts)| starts && matches!(b, b'*' | b'?')) {
            true => self.never("UCA060", "of a name with a wildcard"),
            false => Ok(()),
        }
    }

    /// The place of the file with this name; `creating` as OPEN OUTPUT.
    fn file(&self, name: &[u8], creating: bool) -> Result<PathBuf, String> {
        self.without_wildcard(name)?;
        let path = match self.caller.locate(name, creating)? {
            Located::Path(path) => path,
            Located::Not(what) => return self.refuse(&format!("of {what}, which is no file")),
        };
        if is_in_library(&path) {
            return self.refuse(LIBRARY);
        }
        Ok(path)
    }

    /// `of_link`: a symbolic link is what is looked at, not the file it names.
    fn found(&self, path: &Path, of_link: bool) -> Result<Found, String> {
        let metadata = if of_link { std::fs::symlink_metadata(path) } else { std::fs::metadata(path) };
        Ok(match metadata {
            Ok(m) => Found::There(m),
            Err(e) if e.kind() == ErrorKind::NotFound && has_folder(path) => Found::Missing,
            Err(e) => Found::Fails(self.of_error(&e)?),
        })
    }

    /// The file which is to be made: a name which can only be that of a folder is one in a folder which is missing.
    fn found_target(&self, path: &Path, of_link: bool) -> Result<Found, String> {
        Ok(match self.found(path, of_link)? {
            Found::Missing if names_a_folder(path) => Found::Fails(self.fails(NO_FOLDER)),
            found => found,
        })
    }

    fn not_open_here(&self, path: &Path) -> Result<(), String> {
        match one_path::is_open(path) || byte_files::has_open(path) {
            true => self.never("UCA060", "of a file which the run has open"),
            false => Ok(()),
        }
    }

    /// Changes of a run which was ended are not lost, nor is the file taken without them.
    fn without_changes(&self, path: &Path, is_alone: bool) -> Result<(), String> {
        one_path::left_beside(path, is_alone).map_or(Ok(()), |what| self.refuse(&what))
    }

    /// The file is not open in this run, and no other run has it: that is kept so as long as the lock is held.
    fn free(&self, path: &Path) -> Result<Option<RunLock>, String> {
        self.not_open_here(path)?;
        let is_file = path.is_file();
        let lock = match is_file.then(|| run_lock::take(&run_lock::beside(path, LOCK), true, TRIES)) {
            Some(Ok(Taken::Lock(lock))) => Some(lock),
            Some(Ok(Taken::Busy)) => return self.never("UCA060", ELSEWHERE),
            // As for OPEN, where no lock can be had, as in a folder without the right to write.
            Some(Err(_)) | None => None,
        };
        self.without_changes(path, lock.is_some())?;
        Ok(lock)
    }

    /// The same for one which is only read: other runs which only read it can have it too.
    fn read_free(&self, path: &Path) -> Result<Option<Apart>, String> {
        self.not_open_here(path)?;
        let lock = match path.is_file().then(|| Apart::take(path, false)) {
            Some(Ok(Some(lock))) => Some(lock),
            Some(Ok(None)) => return self.never("UCA060", ELSEWHERE),
            Some(Err(_)) | None => None,
        };
        self.without_changes(path, false)?;
        Ok(lock)
    }

    fn check(&self) -> Result<Done, String> {
        let Some(name) = self.name(0)? else { return Ok(self.fails(NO_NAME)) };
        let path = self.file(&name, false)?;
        let untold = |done: Done| Done { untold_buffer: Some(UntoldBuffer { which: 1, code: "UCA059", place: place(self.e, DETAILS) }), ..done };
        match self.found(&path, false)? {
            Found::There(m) if m.is_dir() => self.never("UCA060", "of a folder"),
            Found::There(m) => {
                self.without_changes(&path, false)?;
                let time = m.modified().map_err(|e| self.system(&e))?;
                Ok(changed(vec![Changed { which: 1, start: 0, bytes: details(m.len(), &time.into()) }]))
            }
            Found::Missing => Ok(untold(number(NOT_FOUND))),
            Found::Fails(done) => Ok(untold(done)),
        }
    }

    fn copy(&self) -> Result<Done, String> {
        let (Some(from), Some(to)) = (self.name(0)?, self.name(1)?) else { return Ok(self.fails(NO_NAME)) };
        let (from, to) = (self.file(&from, false)?, self.file(&to, true)?);
        match self.found(&from, false)? {
            Found::There(m) if m.is_dir() => return Ok(self.fails(IS_FOLDER)),
            Found::There(_) => {}
            Found::Missing => return Ok(number(NOT_FOUND)),
            Found::Fails(done) => return Ok(done),
        }
        let is_there = match self.found_target(&to, false)? {
            Found::There(m) if m.is_dir() => return Ok(self.fails(IS_FOLDER)),
            Found::There(_) if is_same(&from, &to) != Some(false) => return self.never("UCA060", "of a file onto itself"),
            Found::There(_) => true,
            Found::Missing => false,
            Found::Fails(done) => return Ok(done),
        };
        let _locks = (self.read_free(&from)?, self.free(&to)?);
        let mut source = match File::open(&from) {
            Ok(file) => file,
            Err(e) => return self.of_error(&e),
        };
        let mut target = match OpenOptions::new().write(true).create(true).truncate(true).open(&to) {
            Ok(file) => file,
            // "exists as a read-only file" (mgcblr of Server Express 4.0 SP2).
            Err(e) if is_there && e.kind() == ErrorKind::PermissionDenied => return Ok(number(NO_RIGHTS)),
            Err(e) => return self.of_error(&e),
        };
        match io::copy(&mut source, &mut target) {
            Ok(_) => Ok(number(0)),
            // The target is empty or has a part of the source then: the system has no copy which is done whole or not at all.
            Err(e) => self.of_error(&e),
        }
    }

    fn delete(&self) -> Result<Done, String> {
        let Some(name) = self.name(0)? else { return Ok(self.fails(NO_NAME)) };
        let path = self.file(&name, false)?;
        match self.found(&path, true)? {
            Found::There(m) if m.is_dir() => return Ok(self.fails(IS_FOLDER)),
            Found::There(_) => {}
            Found::Missing => return Ok(number(NOT_FOUND)),
            Found::Fails(done) => return Ok(done),
        }
        let _lock = self.free(&path)?;
        std::fs::remove_file(&path).map_or_else(|e| self.of_error(&e), |()| Ok(number(0)))
    }

    fn rename(&self) -> Result<Done, String> {
        let (Some(old), Some(new)) = (self.name(0)?, self.name(1)?) else { return Ok(self.fails(NO_NAME)) };
        // "If old-filename contains a pathname ..., this must contain the same pathname"; without one the current directory is assumed
        // (HRCLRHCALL3R).
        let folder = |name: &[u8]| self.last_separator(name).map(|i| name[..=i].to_vec());
        if folder(&old) != folder(&new) {
            return self.never("UCA060", "with another folder in the new name");
        }
        let (old, new) = (self.file(&old, false)?, self.file(&new, true)?);
        match self.found(&old, true)? {
            Found::There(m) if m.is_dir() => return Ok(self.fails(IS_FOLDER)),
            Found::There(_) => {}
            Found::Missing => return Ok(number(NOT_FOUND)),
            Found::Fails(done) => return Ok(done),
        }
        match self.found_target(&new, true)? {
            Found::There(_) => return self.never("UCA060", "to a name which exists"),
            Found::Missing => {}
            Found::Fails(done) => return Ok(done),
        }
        let _locks = (self.free(&old)?, self.free(&new)?);
        std::fs::rename(&old, &new).map_or_else(|e| self.of_error(&e), |()| Ok(number(0)))
    }

    // -- folders --------------------------------------------------------------

    /// The place of the folder in the parameter, for the routines which make, remove or change one; None without a name.
    fn folder(&self) -> Result<Option<PathBuf>, String> {
        let Some(name) = self.name(0)? else { return Ok(None) };
        self.without_wildcard(&name)?;
        match self.caller.folder(&name)? {
            Some(path) => Ok(Some(current_folder::at(&path))),
            None => self.refuse(FOLDER_NOT_NAMED),
        }
    }

    fn create_folder(&self) -> Result<Done, String> {
        let Some(path) = self.folder()? else { return Ok(self.fails(NO_NAME)) };
        match std::fs::create_dir(&path) {
            Ok(()) => Ok(number(0)),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(self.fails(NOT_KNOWN)),
            Err(e) => self.of_error(&e),
        }
    }

    fn delete_folder(&self) -> Result<Done, String> {
        let Some(path) = self.folder()? else { return Ok(self.fails(NO_NAME)) };
        match std::fs::symlink_metadata(&path) {
            Ok(m) if !m.is_dir() => return Ok(self.fails(NOT_KNOWN)),
            Ok(_) => {}
            Err(e) => return self.of_error(&e),
        }
        let current = current_folder::current().map_err(|e| self.system(&e))?;
        if is_same(&path, &current) != Some(false) {
            return self.never("UCA060", "of the current folder");
        }
        match std::fs::read_dir(&path).map(|mut all| all.next().is_some()) {
            // "The directory is deleted only if it is empty" (HRCLRHCALL1R).
            Ok(true) => Ok(self.fails(NOT_KNOWN)),
            Ok(false) => std::fs::remove_dir(&path).map_or_else(|e| self.of_error(&e), |()| Ok(number(0))),
            Err(e) => self.of_error(&e),
        }
    }

    fn change_folder(&self) -> Result<Done, String> {
        let Some(path) = self.folder()? else { return Ok(self.fails(NO_NAME)) };
        // Who may not enter a folder may not look at "." in it.
        match std::fs::metadata(&path).and_then(|m| if m.is_dir() { std::fs::metadata(path.join(".")) } else { Ok(m) }) {
            Ok(m) if !m.is_dir() => return Ok(self.fails(NOT_KNOWN)),
            Ok(_) => {}
            Err(e) => return self.of_error(&e),
        }
        let whole = std::fs::canonicalize(&path).map_err(|e| self.system(&e))?;
        current_folder::change(whole);
        Ok(number(0))
    }

    fn name_of_current(&self) -> Result<Vec<u8>, String> {
        let path = current_folder::current().map_err(|e| self.system(&e))?;
        Ok(path.as_os_str().as_encoded_bytes().to_vec())
    }

    fn read_folder(&self) -> Result<Done, String> {
        let length = usize::from(self.byte(1)?);
        if length > self.at[0].size {
            return self.never("UCA061", &format!("with path-name-length {length}, more than the {} bytes of path-name", self.at[0].size));
        }
        let folder = self.name_of_current()?;
        if folder.len() > length {
            return Ok(self.fails(NOT_KNOWN));
        }
        Ok(changed(vec![Changed { which: 0, start: 0, bytes: filled(folder, length, b' ') }]))
    }

    fn current_folder(&self, values: &[i128]) -> Result<Done, String> {
        let &[flags, length] = values else { unreachable!("two parameters are BY VALUE") };
        if flags != 0 {
            return Ok(number(129));
        }
        let size = self.at[0].size;
        let Some(length) = usize::try_from(length).ok().filter(|n| *n <= size) else {
            return self.refuse(&format!("with name-length {length}, and directory-name has {size} bytes"));
        };
        let mut folder = self.name_of_current()?;
        if folder.contains(&b' ') {
            folder.insert(0, b'"');
            folder.push(b'"');
        }
        if folder.len() > length {
            return Ok(number(128));
        }
        Ok(changed(vec![Changed { which: 0, start: 0, bytes: filled(folder, length, b' ') }]))
    }

    // -- names ----------------------------------------------------------------

    /// Where the separators of folders are, which are characters of their own; `windows`: with those of Windows.
    fn separators(&self, name: &[u8], windows: bool) -> Vec<usize> {
        let starts = self.caller.starts(name);
        let is_separator = |i: &usize| starts[*i] && (name[*i] == b'/' || windows && matches!(name[*i], b'\\' | b':'));
        (0..name.len()).filter(is_separator).collect()
    }

    fn last_separator(&self, name: &[u8]) -> Option<usize> {
        self.separators(name, ON_WINDOWS).pop()
    }

    /// In capitals: the letters of ASCII which are characters of their own.
    fn folded(&self, mut name: Vec<u8>) -> Vec<u8> {
        let starts = self.caller.starts(&name);
        for i in 0..name.len() {
            if starts[i] && starts.get(i + 1).copied().unwrap_or(true) {
                name[i].make_ascii_uppercase();
            }
        }
        name
    }

    /// A number of the group of split and join, X(2) COMP-X.
    fn word(&self, at: usize) -> Result<usize, String> {
        let bytes = self.caller.read(0, at, 2)?;
        Ok(usize::from(u16::from_be_bytes([bytes[0], bytes[1]])))
    }

    /// The first fields of the group of split and join: that it is one of these, and its flag1.
    fn flag_of_group(&self) -> Result<u8, String> {
        let length = self.word(0)?;
        if length != 24 {
            return self.never("UCA061", &format!("with cblte-sj-param-length {length}"));
        }
        if self.at[0].size < 24 {
            self.decide("UCA065", SHORT_GROUP)?;
        }
        Ok(self.caller.read(0, 2, 1)?[0])
    }

    fn illegal<T>(&self, why: &str) -> Result<T, String> {
        self.never("UCA061", &format!("of {why}, for which it is not told whether it is illegal"))
    }

    /// The name in `bytes`, ended by a space or by x"00".
    fn text(&self, bytes: &[u8], by_null: bool) -> Result<Vec<u8>, String> {
        let end = |b: u8| bytes.iter().position(|x| *x == b).unwrap_or(bytes.len());
        let name = if by_null {
            let name = bytes[..end(0)].to_vec();
            if name.contains(&b'"') {
                return self.illegal("a name which x\"00\" ends with a quotation mark in it");
            }
            name
        } else {
            let name = name_of(bytes, &|b| self.caller.starts(b));
            // What comes behind the name in the item does not count, but x"00" is no end here.
            if bytes.get(end(0)..).is_some_and(|rest| !rest.is_empty()) && end(0) <= end(b' ') {
                return self.illegal("a name with x\"00\" in it");
            }
            name
        };
        if name.is_empty() {
            return self.illegal("an empty name");
        }
        Ok(name)
    }

    fn split(&self) -> Result<Done, String> {
        let flag = self.flag_of_group()?;
        let length = self.word(18)?;
        if length > self.at[1].size {
            return self.never("UCA061", &format!("with cblte-sj-split-buf-len {length}, more than the {} bytes of split-buffer", self.at[1].size));
        }
        let by_null = flag & 2 != 0;
        let buffer = self.caller.read_text(1, 0, length, end_of_name(by_null))?;
        let mut name = self.text(&buffer, by_null)?;
        let separators = self.separators(&name, true);
        if !ON_WINDOWS && separators.iter().any(|i| name[*i] != b'/') {
            self.decide("UCA063", OF_WINDOWS)?;
        }
        let is_quoted = !by_null && !buffer.starts_with(&name);
        let end_of_path = separators.last().map_or(0, |i| i + 1);
        let path = match end_of_path {
            0 => 0,
            1 if name[0] != b':' => {
                self.decide("UCA062", ROOT)?;
                1
            }
            // "This includes any following colon".
            n if name[n - 1] == b':' => n,
            n => n - 1,
        };
        let starts = self.caller.starts(&name);
        let period = (end_of_path..name.len()).rev().find(|&i| starts[i] && name[i] == b'.');
        let has = |range: std::ops::Range<usize>, wanted: &[u8]| range.into_iter().any(|i| starts[i] && wanted.contains(&name[i]));
        let flags = u8::from(has(end_of_path..name.len(), b"*?")) | u8::from(has(0..end_of_path, b"*?")) << 1 | u8::from(has(0..name.len(), b" ")) << 2;
        let end = period.unwrap_or(name.len());
        let extension = match period {
            // "if the extension is spaces": its length is 1, and it is the period.
            Some(i) if i + 1 == name.len() => (i + 1, 1),
            Some(i) => (i + 2, name.len() - i - 1),
            None => (name.len() + 1, 0),
        };
        // The fields of "On Exit": 3 to 17, and first-path-component-length at 22, of which a group of 23 bytes has one byte (UCA065).
        let mut fields = vec![flags];
        let first = separators.first().map_or(path, |i| i + 1);
        for n in [1, path, end_of_path + 1, end - end_of_path, extension.0, extension.1, name.len()] {
            fields.extend(word_of(n));
        }
        let last = if self.at[0].size < 24 { vec![first as u8] } else { word_of(first).to_vec() };
        let mut all = vec![Changed { which: 0, start: 3, bytes: fields }, Changed { which: 0, start: 22, bytes: last }];
        if flag & 1 != 0 {
            name = self.folded(name);
        }
        if is_quoted {
            name = filled(name, length, b' ');
        }
        all.push(Changed { which: 1, start: 0, bytes: name });
        Ok(changed(all))
    }

    /// A part of the name to join: `which` is the buffer, `at` the place of its offset in the group, which is only read for a part
    /// with a length. `end`: what ends it before that.
    fn part(&self, which: usize, at: usize, length: usize, end: Option<End>, what: &str) -> Result<Vec<u8>, String> {
        if length == 0 {
            return Ok(Vec::new());
        }
        let offset = self.word(at)?;
        let size = self.at[which].size;
        if offset == 0 || offset - 1 + length > size {
            return self.never("UCA061", &format!("with offset {offset} and length {length} of the {what}, whose buffer has {size} bytes"));
        }
        let mut bytes = match end {
            Some(end) => self.caller.read_text(which, offset - 1, length, end)?,
            None => self.caller.read(which, offset - 1, length)?,
        };
        if let Some(end) = end {
            let end = if end == End::Null { 0 } else { b' ' };
            bytes.truncate(bytes.iter().position(|b| *b == end).unwrap_or(length));
        }
        if bytes.contains(&0) || bytes.contains(&b'"') {
            return self.illegal(&format!("a {what} with x\"00\" or a quotation mark in it"));
        }
        Ok(bytes)
    }

    fn join(&self) -> Result<Done, String> {
        let flag = self.flag_of_group()?;
        let length = self.word(20)?;
        if length > self.at[1].size {
            return self.never("UCA061", &format!("with cblte-sj-join-buf-len {length}, more than the {} bytes of join-buffer", self.at[1].size));
        }
        let (of_path, of_base, of_extension) = (self.word(6)?, self.word(10)?, self.word(14)?);
        let by_null = flag & 2 != 0;
        // flag2 "is ignored" with bit 1 of flag1 (HRCLRHCALL2S).
        let end = match by_null {
            true => Some(End::Null),
            false => (self.caller.read(0, 3, 1)?[0] & 4 == 0).then_some(End::Space),
        };
        let mut name = self.part(2, 4, of_path, end, "path")?;
        let base = self.part(3, 8, of_base, end, "basename")?;
        let extension = self.part(4, 12, of_extension, end, "extension")?;
        if let [letter] = name[..] {
            if letter.is_ascii_alphabetic() {
                if ON_WINDOWS {
                    name.push(b':');
                } else {
                    self.decide("UCA064", DRIVE)?;
                }
            }
        }
        let ends = self.separators(&name, true).last().is_some_and(|i| i + 1 == name.len());
        if !name.is_empty() && !ends && !base.is_empty() {
            // The page says a backslash, its example for UNIX a slash (HRCLRHCALL0B).
            name.push(if ON_WINDOWS { b'\\' } else { b'/' });
        }
        name.extend(base);
        if !extension.is_empty() {
            name.push(b'.');
        }
        if extension != b"." {
            name.extend(extension);
        }
        if name.is_empty() {
            return self.illegal("an empty name");
        }
        if name.len() > length {
            return Ok(number(1));
        }
        if flag & 1 != 0 {
            name = self.folded(name);
        }
        let total = word_of(name.len()).to_vec();
        let fill = if by_null { 0 } else { b' ' };
        Ok(changed(vec![Changed { which: 0, start: 16, bytes: total }, Changed { which: 1, start: 0, bytes: filled(name, length, fill) }]))
    }

    fn locate(&self) -> Result<Done, String> {
        let mode = self.byte(1)?;
        if mode & 0x7C != 0 || mode & 3 == 3 {
            return self.never("UCA061", &format!("with user-mode {mode}"));
        }
        let by_null = mode & 0x80 != 0;
        let name = self.text(&self.caller.read_text(0, 0, self.at[0].size, end_of_name(by_null))?, by_null)?;
        let head = self.caller.read(2, 0, 2)?;
        let length = usize::from(u16::from_be_bytes([head[0], head[1]]));
        if length + 2 > self.at[2].size {
            return self.never("UCA061", &format!("with buffer-len {length}, more than the {} bytes of buffer", self.at[2].size - 2));
        }
        let next = mode & 3;
        // path-flag tells only with user-mode 2 which path comes next.
        let given = if next == 2 { self.byte(4)? } else { 0 };
        let flag = |which: usize, n: u8| Changed { which, start: 0, bytes: vec![n] };
        if next == 2 && LOCATED.with_borrow(|l| l.as_ref().is_none_or(|(n, of)| *n != given || *of != name)) {
            return self.never("UCA061", &format!("with user-mode {mode} and path-flag {given}, which no call before it gave for this name"));
        }
        let Some(all) = self.expanded(&name)? else {
            LOCATED.set(None);
            return Ok(Done { changed: vec![flag(3, 0)], ..number(1) });
        };
        let has_variable = name[0] == b'$';
        let (index, is_there) = match next {
            0 => {
                let mut there = None;
                for (i, candidate) in all.iter().enumerate() {
                    let path = self.file(candidate, false)?;
                    if matches!(self.found(&path, false)?, Found::There(m) if !m.is_dir()) {
                        there = Some(i);
                        break;
                    }
                }
                (there.unwrap_or(0), there.is_some())
            }
            1 => (0, false),
            // The path-flag counts the paths from 1, and is 0 without a variable.
            _ if usize::from(given) >= all.len() || !has_variable => return Ok(Done { changed: vec![flag(3, 0)], ..number(2) }),
            _ => (usize::from(given), false),
        };
        let mut found = all[index].clone();
        if !by_null && found.contains(&b' ') {
            found.insert(0, b'"');
            found.push(b'"');
        }
        if found.len() > length {
            return Ok(Done { changed: vec![flag(3, 0)], ..number(3) });
        }
        let path_flag = if has_variable { index as u8 + 1 } else { 0 };
        if next != 0 {
            LOCATED.set(Some((path_flag, name)));
        }
        let buffer = filled(found, length, if by_null { 0 } else { b' ' });
        Ok(changed(vec![Changed { which: 2, start: 2, bytes: buffer }, flag(3, if is_there { 3 } else { 0 }), flag(4, path_flag)]))
    }

    /// The names which "$DATA/a.dat" stands for, one for each path in the variable; the name itself without a variable. None if
    /// the variable does not exist.
    fn expanded(&self, name: &[u8]) -> Result<Option<Vec<Vec<u8>>>, String> {
        let Some(at) = name.iter().position(|b| *b == b'$') else { return Ok(Some(vec![name.to_vec()])) };
        if at != 0 || name[1..].contains(&b'$') {
            return self.never("UCA061", "of a name with a $ which does not begin it");
        }
        let end = self.separators(name, ON_WINDOWS).first().copied().unwrap_or(name.len());
        let Some(value) = self.caller.variable(&name[1..end])? else { return Ok(None) };
        let list = if ON_WINDOWS { b';' } else { b':' };
        let paths: Vec<&[u8]> = value.split(|b| *b == list).collect();
        if paths.len() > 255 || paths.iter().any(|p| p.is_empty()) {
            return self.never("UCA061", "of a variable with an empty path, or with more than 255 of them");
        }
        let rest = &name[(end + 1).min(name.len())..];
        let joined = |path: &[u8]| {
            let mut out = path.to_vec();
            if !rest.is_empty() {
                if self.last_separator(path).is_none_or(|i| i + 1 != path.len()) {
                    out.push(if ON_WINDOWS { b'\\' } else { b'/' });
                }
                out.extend(rest);
            }
            out
        };
        Ok(Some(paths.into_iter().map(joined).collect()))
    }
}

/// A number of the group of split and join, X(2) COMP-X.
fn word_of(n: usize) -> [u8; 2] {
    (n as u16).to_be_bytes()
}

/// What ends the name of split and locate.
fn end_of_name(by_null: bool) -> End {
    if by_null { End::Null } else { End::Name }
}

fn filled(mut bytes: Vec<u8>, length: usize, with: u8) -> Vec<u8> {
    bytes.resize(length.max(bytes.len()), with);
    bytes
}

/// Whether the folder which a path names is there.
fn has_folder(path: &Path) -> bool {
    path.parent().filter(|p| !p.as_os_str().is_empty()).is_none_or(Path::is_dir)
}

/// The size and the time of the last change, as ACCEPT FROM TIME has the time zone: COMP-X, 16 bytes (HRCLRHCALL1I).
fn details(size: u64, time: &chrono::DateTime<chrono::Local>) -> Vec<u8> {
    use chrono::{Datelike, Timelike};
    let mut out = size.to_be_bytes().to_vec();
    out.extend([time.day() as u8, time.month() as u8]);
    out.extend((time.year() as u16).to_be_bytes());
    out.extend([time.hour() as u8, time.minute() as u8, time.second() as u8, (time.nanosecond().min(999_999_999) / 10_000_000) as u8]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    /// HRCLRHCALL1I: 16 bytes, with the numbers of X(8) and X(2) from their high byte on; hundredths are cut.
    #[test]
    fn details_of_a_file() {
        let time = chrono::Local.with_ymd_and_hms(2026, 7, 5, 13, 4, 59).unwrap() + chrono::Duration::milliseconds(999);
        assert_eq!(details(0x0102_0304_0506, &time), [0, 0, 1, 2, 3, 4, 5, 6, 5, 7, 0x07, 0xEA, 13, 4, 59, 99]);
    }
}
