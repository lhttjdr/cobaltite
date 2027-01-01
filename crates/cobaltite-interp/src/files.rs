//! Files.

use std::io;
use std::ops::Range;
use std::path::{Path, PathBuf};

use cobaltite_ir::hostfd;
use cobaltite_ir::undefined::{self, Reach};
use cobaltite_ir::{externals, Advance, Argument, Closing, Condition, Declarative, End, Expression, File, FileId, Operation, Place, Program, Reading};
use cobaltite_runtime::connection::{self, Connection};
use cobaltite_runtime::files::{self, OpenMode, Organization, Page, Status};
use cobaltite_runtime::keyed::Start;
use cobaltite_runtime::record_locks::{self, ReadLocking};
use cobaltite_runtime::Decimal;

use cobaltite_runtime::sorting::Work as Sort;
use crate::{Machine, Outcome, Problem, Result1};

/// A file of a program which was called, or of several if it is EXTERNAL.
pub(crate) struct Connector<'a> {
    /// The first program which has it, and how it is described there.
    pub(crate) program: usize,
    pub(crate) file: &'a File,
    pub(crate) connection: Connection<Option<Sort>>,
    /// Some program writes it with ADVANCING.
    is_print: bool,
    /// Where it was opened last, and how; it can be closed since.
    opened_at: Option<(PathBuf, OpenMode)>,
}

/// A file which a process of the run has open.
#[derive(Clone)]
pub(crate) struct OpenFile {
    path: PathBuf,
    mode: OpenMode,
    /// `Connection::looks_at_run_units`.
    is_told: bool,
    /// The process, for messages.
    holder: String,
}

/// For messages of the runtime which name another file of the run unit.
const OF_PROCESS: &str = "a file of another process of the run (PCBL0114, (9))";

/// What the runtime says of a lock, with the process where another process of OpenTP1 has it: that is a run unit of its own (PCBL0114, (9)), and goes on
/// only when this one gives back control.
fn told_of_lock(why: String) -> String {
    if !record_locks::is_locked_elsewhere() {
        return why;
    }
    why.replace("another file of the same run unit", OF_PROCESS).replace("another file of the run unit", OF_PROCESS)
}

/// The file at a path, whatever the path looks like.
fn real(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.into())
}

impl Connector<'_> {
    /// After an OPEN at `path`. One of a file which was open changes nothing.
    fn note_opened(&mut self, was_open: bool, path: PathBuf, mode: OpenMode) {
        if !was_open && self.connection.opened.is_open() {
            self.opened_at = Some((std::path::absolute(&path).unwrap_or(path), mode));
        }
    }

    /// [MF] COMMIT and ROLLBACK.
    pub(crate) fn free_locks(&mut self) {
        self.connection.opened.free_locks();
    }

    /// As it is when a program is called anew. An EXTERNAL file stays.
    pub(crate) fn renew(&mut self, p: &cobaltite_ir::Program) {
        if self.file.external.is_none() {
            let organization = if self.is_print { Organization::Print } else { self.file.organization };
            self.connection = connected(self.file, p, organization, self.file.plain_write);
        }
    }
}

/// A file, or the work file of a SORT, while that is executed.
pub(crate) type Opened = connection::Opened<Option<Sort>>;

/// As it is when its program, `p`, is called anew.
fn connected(f: &File, p: &cobaltite_ir::Program, organization: Organization, plain_write: files::PlainRecord) -> Connection<Option<Sort>> {
    let shape = connection::Shape { organization, plain_write, ..cobaltite_ir::shape(f, p) };
    Connection::new(&shape, f.is_for_sort.then_some(None))
}

use cobaltite_runtime::outside::{os_name, shown_os_name, trimmed_name};
use files::NO_TAPE;


impl<'a> Machine<'a> {
    /// The connector for a file of a program which is called for the first
    /// time. For an EXTERNAL file there can be one already.
    pub(crate) fn connector(&mut self, program: usize, file: &'a File) -> Result1<usize> {
        let programs = self.programs;
        let p = &programs[program];
        // One of a program around it is found there.
        let is_it = |f| externals::is_same_file(p, file, f);
        if let Some(i) = self.files.iter().position(|c| is_it(c.file)) {
            let first = &self.files[i];
            let q = &programs[first.program];
            return match externals::not_same_file((q, first.file), (p, file)) {
                None => {
                    self.files[i].connection.is_shared_as(&file.name, file.shares_file, file.record_locks, file.writes_through).map_err(Problem::Text)?;
                    Ok(i)
                }
                Some(text) => Err(Problem::Text(text)),
            };
        }
        let is_print = |f: &File| f.organization == Organization::Print;
        let is_print = is_print(file) || programs.iter().flat_map(|p| &p.files).any(|f| is_it(f) && is_print(f));
        let organization = if is_print { Organization::Print } else { file.organization };
        let connection = connected(file, p, organization, externals::agreed(programs, p, file));
        self.files.push(Connector { program, file, connection, is_print, opened_at: None });
        Ok(self.files.len() - 1)
    }

    /// Of the program which a file is in.
    pub(crate) fn home(&mut self, id: FileId) -> &mut Connector<'a> {
        let i = self.home_at(id);
        &mut self.files[i]
    }

    /// Where [`Machine::home`] is among the connectors. [MF] A file of an OBJECT or CLASS-OBJECT paragraph is that of the current
    /// object: each "has its own file connector unless the EXTERNAL clause is specified" (`opclap` of Server Express 4.0 SP2).
    pub(crate) fn home_at(&self, id: FileId) -> usize {
        let (up, id) = self.programs[self.current.program].files[id].outer.unwrap_or((0, id));
        let program = self.outer(up);
        if self.is_object_data(program) {
            return self.object_files(program)[id];
        }
        self.loaded[program].as_ref().expect("it and those around it were called").files[id]
    }

    /// What a file wrote to a device, to where DISPLAY writes, or DISPLAY UPON SYSERR for the standard error.
    pub(crate) fn pass_output(&mut self, id: FileId) -> Result1<()> {
        let i = self.home_at(id);
        pass(&mut self.files[i].connection.opened, &mut *self.out, &mut *self.errors)?;
        // What no page tells about a pipe of Micro Focus, where it happened (UFI020 to UFI022), and a READ which waited too long.
        match self.files[i].connection.opened.take_refusal() {
            Some(why) => Err(Problem::Text(why)),
            None => Ok(()),
        }
    }

    /// Before an operation on a file whose process has the standard streams of the run: what was displayed before goes
    /// there first.
    pub(crate) fn pass_displayed(&mut self, id: FileId) -> Result1<()> {
        if self.file(id).is_on_pipe() {
            self.out.flush()?;
            self.errors.flush()?;
        }
        Ok(())
    }

    /// Before READ of a file on the standard input: its next record from what ACCEPT reads, or the command line for
    /// `command_line_accept` (HRRTRHRTCF0R).
    pub(crate) fn feed(&mut self, id: FileId) -> Result1<()> {
        let i = self.home_at(id);
        let line = match cobaltite_runtime::configuration::FirstInput::is_on() {
            true => Some(self.changed.line(&self.all_arguments()?)),
            false => None,
        };
        self.files[i].connection.opened.feed_first(&mut *self.input, &mut self.first_input, i, line.as_deref()).map_err(Problem::Text)
    }

    pub(crate) fn file(&mut self, id: FileId) -> &mut Opened {
        &mut self.home(id).connection.opened
    }

    /// If only another program writes an EXTERNAL file with ADVANCING, this one
    /// can do less with it than it looks like.
    pub(crate) fn check_print(&mut self, id: FileId, what: &str, is_possible: bool) -> Result1<()> {
        let c = self.home(id);
        if c.is_print && !is_possible {
            return Err(Problem::Text(files::print_only_text(what, &c.file.name)));
        }
        Ok(())
    }

    /// The number in the RELATIVE KEY of a file.
    fn record_number(&self, id: FileId) -> Result1<Option<u64>> {
        let place = self.programs[self.current.program].files[id].keyed.as_ref().and_then(|k| k.number.as_ref());
        Ok(place.map(|p| self.integer(p)).transpose()?.map(connection::record_number))
    }

    /// The RELATIVE KEY for WRITE, REWRITE and DELETE, which only use it if the access is not
    /// sequential. Otherwise it is not read, as it may have anything in it then.
    fn number_for_update(&self, id: FileId) -> Result1<Option<u64>> {
        let keyed = self.programs[self.current.program].files[id].keyed.as_ref();
        match keyed.is_some_and(|k| k.access == cobaltite_ir::Access::Sequential) {
            true => Ok(None),
            false => self.record_number(id),
        }
    }

    /// [MF] After READ NEXT or PREVIOUS found the record `number` of a relative file locked: no page tells whether the RELATIVE KEY has its number then,
    /// UFI037. That is no question where it has that number already. The item is marked, so that its next use is refused, or the READ is, if the uses
    /// of the item are not followed (`undefined::follows_number`).
    fn check_number_of_locked(&mut self, id: FileId, number: Option<u64>) -> Result1<()> {
        let programs = self.programs;
        let program = &programs[self.current.program];
        let file = &program.files[id];
        // What the item has need not be a number.
        let is_there = || matches!(self.record_number(id), Ok(n) if n == number);
        if file.keyed.as_ref().is_none_or(|k| k.number.is_none()) || is_there() {
            return Ok(());
        }
        if let Some(place) = file.keyed.as_ref().and_then(|k| k.number.as_ref()).filter(|_| undefined::follows_number(program, id, programs.iter().any(undefined::keeps_addresses))) {
            let range = self.range(place)?;
            self.undefined.locked(range, &file.name);
            return Ok(());
        }
        cobaltite_runtime::record_locks::check_number_of_locked(&file.name, &program.unspecified).map_err(|why| Problem::Text(told_of_lock(why)))
    }

    /// Sets the RELATIVE KEY.
    fn set_number(&mut self, id: FileId, number: Option<u64>) -> Result1<()> {
        let keyed = &self.programs[self.current.program].files[id].keyed;
        match (keyed.as_ref().and_then(|k| k.number.as_ref()), number) {
            // Only GnuCOBOL goes on writing if this is too large.
            (Some(place), Some(n)) => self.put(place, Decimal::new(n as i128, 0), false, false),
            _ => Ok(()),
        }
    }

    /// The name to which `file` is assigned, in ASCII: it is in the characters of the run unit (8.11.1 of prnals).
    fn assigned_bytes(&self, file: &File) -> Result1<Vec<u8>> {
        let ascii = |b: &[u8]| cobaltite_runtime::charset::to_ascii_bytes(b).to_vec();
        let name = ascii(&self.characters(&file.assigned, 1)?);
        let if_blank = file.if_blank.as_deref().map(ascii);
        Ok(cobaltite_runtime::outside::named_or(&name, if_blank.as_deref()).to_vec())
    }

    /// Where the file is, a path or a device of Micro Focus, or the status of OPEN if it cannot be found out (see
    /// `assigned_os_path`); `creating`: as OPEN OUTPUT makes it, which takes the first path of a list (`files::Search`).
    pub(crate) fn located(&self, file: &File, creating: bool) -> Result1<Result<Result<PathBuf, files::Device>, Status>> {
        let bytes = self.assigned_bytes(file)?;
        let bytes = if file.mapping == files::Mapping::AsWritten { files::name_as_written(&bytes) } else { trimmed_name(&bytes) };
        // Its characters are those of the encoding of the source, as those of a literal (T0261): bytes of no
        // character are refused.
        let name = self.name_in_source(bytes, &format!("the name to which the file {} is assigned", file.name))?;
        self.located_name(bytes, name, file.mapping, &format!("the file {}", file.name), creating)
    }

    /// The same for the bytes of a name, whose characters are `name`; `whose` is what it is the name of.
    pub(crate) fn located_name(&self, bytes: &[u8], name: String, mapping: files::Mapping, whose: &str, creating: bool) -> Result1<Result<Result<PathBuf, files::Device>, Status>> {
        let described = match &self.described {
            Some(d) => d.file(&name).map_err(Problem::Text)?,
            None => None,
        };
        if let Some(path) = described {
            return Ok(Ok(Ok(path)));
        }
        let program = &self.programs[self.current.program];
        // The value of a variable which the program has set is in that encoding too.
        let refused = std::cell::RefCell::new(None);
        let value = |n: &[u8]| {
            let decode = |bytes: &[u8]| {
                program.name_of_bytes(bytes).map_err(|why| {
                    let n = shown_os_name(n, |n| program.name_of_bytes(n));
                    format!(
                        "not supported: the value of the environment variable {n}, which gives {whose}: {why}, the \
                         encoding in which the source is read"
                    )
                })
            };
            self.changed.os_value(n, decode).unwrap_or_else(|why| {
                refused.borrow_mut().get_or_insert(why);
                None
            })
        };
        // On UNIX the names are the bytes of the program, whose characters the decoder of the encoding tells; on
        // Windows UTF-8.
        let system = if cfg!(unix) { program.source_encoding.as_deref() } else { None };
        let starts = |b: &[u8]| cobaltite_core::util::character_starts_with(b, system);
        let bytes_of = |c: char| cobaltite_core::util::encode_with(&c.to_string(), system).ok();
        let shown = |b: &[u8]| shown_os_name(b, |b| program.name_of_bytes(b));
        let names = files::SystemNames { starts: &starts, bytes_of: &bytes_of, shown: &shown, policy: &program.unspecified, whose };
        let located = files::assigned_os_path(&os_name(bytes, &name), mapping, &value, &names, creating);
        if let Some(why) = refused.into_inner() {
            return Err(Problem::Text(why));
        }
        match located {
            Ok(path) => Ok(Ok(Ok(path))),
            Err(cobaltite_runtime::files::Unlocated::Device(device)) => Ok(Ok(Err(device))),
            Err(cobaltite_runtime::files::Unlocated::Status(status)) => Ok(Err(status)),
            Err(cobaltite_runtime::files::Unlocated::Refused(why)) => Err(Problem::Text(why)),
        }
    }

    /// Where the file is, for messages: the name it is assigned to if that cannot be found out. A path of the system
    /// is shown in the characters of the encoding of the source.
    pub(crate) fn path(&self, file: &File, creating: bool) -> Result1<PathBuf> {
        match self.located(file, creating)? {
            Ok(Ok(path)) => Ok(self.shown_path(path)),
            _ => {
                let name = self.assigned_bytes(file)?;
                let cut = if file.mapping == files::Mapping::AsWritten { files::name_as_written(&name) } else { trimmed_name(&name) };
                let name = self.name_in_source(cut, &format!("the name to which the file {} is assigned", file.name))?;
                Ok(name.into())
            }
        }
    }

    #[cfg(unix)]
    fn shown_path(&self, path: PathBuf) -> PathBuf {
        use std::os::unix::ffi::OsStrExt;
        let program = &self.programs[self.current.program];
        shown_os_name(path.as_os_str().as_bytes(), |b| program.name_of_bytes(b)).into()
    }

    #[cfg(not(unix))]
    fn shown_path(&self, path: PathBuf) -> PathBuf {
        path
    }

    /// Sets the FILE STATUS, and finds the declarative which is needed, if
    /// any. An error ends the program without both of them, unless it is the
    /// end of the file, or an invalid key, and that is `handled`.
    /// UNLOCK frees the locks for records of Micro Focus (HRLHLHPDFC0A); for other dialects it only sets the status. With `open_needed` (Micro
    /// Focus) a file which is not open ends the run.
    pub(crate) fn unlock(&mut self, id: FileId, open_needed: bool) -> Result1<()> {
        if open_needed && self.home(id).connection.mode.is_none() {
            let programs = self.programs;
            let name = &programs[self.current.program].files[id].name;
            return Err(Problem::Text(files::not_known_text("unlocking", name, files::UNLOCK_NOT_OPEN)));
        }
        self.file(id).unlock();
        self.done("unlocking", id, *b"00", false)
    }

    pub(crate) fn done(&mut self, what: &str, id: FileId, status: Status, handled: bool) -> Result1<()> {
        self.memory.after();
        self.pass_output(id)?;
        let file = &self.programs[self.current.program].files[id];
        let (mode, opening) = self.home(id).connection.modes();
        let second = opening.filter(|_| self.rules().lines_of_micro_focus);
        let done = connection::done(status, handled, file.declaratives.iter().map(|d: &Declarative| (d.mode, d.outer)), mode, second);
        let done = done.map_err(|case| Problem::Text(files::not_known_text(what, &file.name, case)))?;
        if let Some(second) = done.second {
            connection::second_open(&file.name, mode, second, &self.programs[self.current.program].unspecified).map_err(Problem::Text)?;
        }
        self.note_status(id, status);
        let file = &self.programs[self.current.program].files[id];
        self.outcome = match done.ending {
            files::Ending::Succeeded => Outcome::Succeeded,
            files::Ending::Failed => Outcome::Failed,
            files::Ending::Error => Outcome::Error,
        };
        self.declared = done.declared;
        self.is_area_kept = files::leaves_record_area(status);
        if let Some(place) = &file.status {
            let range = self.range(place)?;
            // [MF] FILETYPE"21": the statuses of RM/COBOL (BKCGCGRMSCS003).
            let told = if file.rm_statuses { cobaltite_runtime::rm_statuses::told(what, &file.name, file.keyed.is_some(), status).map_err(Problem::Text)? } else { status };
            self.defines(&range);
            self.memory[range].copy_from_slice(&files::status_bytes(told));
        }
        let stops = file.status.is_none() || connection::stops_despite_status(status, file.rm_file_errors);
        if stops && done.is_open && self.declared.is_none() {
            return Err(Problem::Text(files::failed_text(what, &file.name, &self.path(file, mode == Some(OpenMode::Output))?, status, file.rm_statuses)));
        }
        Ok(())
    }

    pub(crate) fn open(&mut self, id: FileId, mode: OpenMode, no_rewind: bool, locking: Option<cobaltite_runtime::one_path::Locking>) -> Result1<()> {
        self.home(id).connection.starts_opening(mode);
        let path = self.located(&self.programs[self.current.program].files[id], mode == OpenMode::Output)?;
        self.check_print(id, "reading", matches!(mode, OpenMode::Output | OpenMode::Extend))?;
        let mut status = match path {
            Ok(Ok(path)) => {
                self.not_open_elsewhere(id, &path, mode)?;
                let programs = self.programs;
                let file = &programs[self.current.program].files[id];
                let assigned = self.assigned_bytes(file)?;
                let c = self.home(id);
                let was_open = c.connection.opened.is_open();
                let status = c.connection.open(&file.name, trimmed_name(&assigned), &path, mode, locking).map_err(Problem::Text)?;
                c.note_opened(was_open, path, mode);
                status
            }
            Ok(Err(device)) => {
                let programs = self.programs;
                self.open_device(id, &programs[self.current.program].files[id].name, device, mode)?
            }
            Err(status) => status,
        };
        // [MF] NOKEYCHECK: keys which do not match, which the page leaves to the I/O that names them (HRCDRHCDIR3Z).
        if status == *b"39" {
            let programs = self.programs;
            let name = &programs[self.current.program].files[id].name;
            if let Some(why) = self.home(id).connection.opened.refused_open(name) {
                return Err(Problem::Text(why));
            }
        }
        if status[0] == b'0' {
            if let Some(page) = self.page(id)? {
                let (started, line) = self.home(id).connection.opened.start_page(page);
                if started != files::OK {
                    status = started;
                }
                self.set_line(id, status, line)?;
            }
        }
        if no_rewind && status == files::OK {
            status = NO_TAPE;
        }
        self.done("opening", id, status, false)?;
        let has_modes = self.rules().closed_files_have_modes;
        self.home(id).connection.forget_mode(has_modes);
        // [MF] HOSTFD (HRCDRHCDIR8S): with a successful OPEN, nothing has filled the record area since it was opened.
        let opened = if status[0] == b'0' {
            let file = &self.programs[self.current.program].files[id];
            if file.area_while_open { Some((self.range(&file.record)?, file.name.clone())) } else { None }
        } else {
            None
        };
        if let Some((range, name)) = opened {
            self.undefined.opened(range, &name);
        }
        Ok(())
    }

    /// The next record of a file which the program has no statement for; false at its end.
    pub(crate) fn next_record(&mut self, id: FileId, record: &mut [u8]) -> Result1<bool> {
        self.pass_displayed(id)?;
        self.feed(id)?;
        let (status, ..) = self.file(id).read(record, Reading::Next, None);
        self.refuse_change(id, "ACCEPT")?;
        if status[0] == b'1' || status == *b"46" {
            self.pass_output(id)?;
            return Ok(false);
        }
        self.done("reading", id, status, false)?;
        Ok(true)
    }

    /// [MF] DISPLAY with OUTDD (HRCDRHCDIR4Z). The first one opens the file, to write behind what is there.
    pub(crate) fn display_in_file(&mut self, id: FileId, text: &[u8], newline: bool, width: usize) -> Result1<()> {
        if !self.file(id).is_open() {
            self.open(id, OpenMode::Extend, false, None)?;
        }
        let program = self.current.program;
        let (size, cuts) = (self.programs[program].files[id].record.size, self.programs[program].files[id].cuts_longer);
        for record in self.home(id).connection.displayed.records(program, text, newline, width, size, cuts) {
            self.pass_displayed(id)?;
            let wrote = self.file(id).write(Some(&record), false, None, None, &[], None);
            self.refuse_change(id, "DISPLAY")?;
            self.done("writing", id, wrote.status, false)?;
        }
        Ok(())
    }

    /// At the end of the run: what a DISPLAY WITH NO ADVANCING left for the files of OUTDD. The error has a line for each whose text is lost.
    fn end_displayed(&mut self) -> io::Result<()> {
        let programs = self.programs;
        let mut lost = Vec::new();
        for c in &mut self.files {
            let (displayed, opened, name) = (&mut c.connection.displayed, &mut c.connection.opened, &c.file.name);
            let ended = displayed.at_end(name, |p| &programs[p].unspecified).and_then(|records| {
                let is_written = records.iter().all(|r| opened.write(Some(r), false, None, None, &[], None).status[0] == b'0');
                if is_written { Ok(()) } else { Err(files::not_closed_text(name)) }
            });
            lost.extend(ended.err());
        }
        if lost.is_empty() { Ok(()) } else { Err(io::Error::other(lost.join("\n"))) }
    }

    /// After a failure, which is told by itself: what [`Machine::end_displayed`] could not write is told before it.
    pub(crate) fn tell_lost_text(&mut self) {
        if let Err(lost) = self.end_displayed() {
            let _ = writeln!(self.errors, "{lost}");
        }
    }

    /// For a file with LINAGE: what LINAGE has now, if a WRITE which advances so goes to the next page. Then its items must be
    /// known and not have undefined bytes ([`undefined::page_uses`]).
    fn next_page(&mut self, id: FileId, advance: Option<(files::Advance, bool)>) -> Result1<Option<Option<Page>>> {
        let file = &self.programs[self.current.program].files[id];
        let Some(linage) = &file.linage else { return Ok(None) };
        if !self.file(id).turns_page(advance) {
            return Ok(Some(None));
        }
        let lists = || [undefined::page_uses(file), cobaltite_ir::unknown::page_places(file)];
        self.memory.listed_within(self.callers.len(), linage, lists, || {
            if !self.undefined.is_empty() {
                self.check_all(&undefined::page_uses(file))?;
            }
            self.check_known(&cobaltite_ir::unknown::page_places(file))?;
            self.page(id).map(Some)
        })
    }

    /// The values which LINAGE has now, if the file has it.
    fn page(&self, id: FileId) -> Result1<Option<Page>> {
        let Some(l) = &self.programs[self.current.program].files[id].linage else { return Ok(None) };
        let number = |e: &Expression| -> Result1<Option<i128>> { Ok(self.evaluate(e)?.to_integer()) };
        let lines = number(&l.lines)?;
        let footing = l.footing.as_ref().map(number).transpose()?;
        let (top, bottom) = (number(&l.top)?, number(&l.bottom)?);
        Ok(Some(connection::page(lines, footing, top, bottom)))
    }

    /// Sets LINAGE-COUNTER after OPEN and WRITE.
    fn set_line(&mut self, id: FileId, status: Status, line: usize) -> Result1<()> {
        self.memory.after();
        let file = &self.programs[self.current.program].files[id];
        let Some(l) = &file.linage else { return Ok(()) };
        if status == files::WRONG_PAGE && !self.rules().has_gnucobol_statuses {
            return Err(Problem::Text(connection::wrong_page_text(&file.name)));
        }
        self.set_integer(&l.counter, line as i128)
    }

    /// OPEN on a device of Micro Focus, or why it cannot be.
    pub(crate) fn open_device(&mut self, id: FileId, name: &str, mut device: files::Device, mode: OpenMode) -> Result1<Status> {
        if let files::Device::Pipe(pipe) = &mut device {
            pipe.variables = self.changed.variables();
            self.out.flush()?;
            self.errors.flush()?;
        }
        let programs = self.programs;
        let policy = &programs[self.current.program].unspecified;
        let c = self.home(id);
        // A device is at no path; a file which is open stays where it is.
        if !c.connection.opened.is_open() {
            c.opened_at = None;
        }
        c.connection.open_device(name, device, mode, policy).map_err(Problem::Text)
    }

    /// OPEN of a file of USING or GIVING.
    pub(crate) fn open_file(&mut self, id: FileId, path: &Path, mode: OpenMode) -> Result1<Status> {
        self.not_open_elsewhere(id, path, mode)?;
        let programs = self.programs;
        let name = &programs[self.current.program].files[id].name;
        let c = self.home(id);
        let was_open = c.connection.opened.is_open();
        let status = c.connection.open_for_sort(name, path, mode).map_err(Problem::Text)?;
        c.note_opened(was_open, path.into(), mode);
        Ok(status)
    }

    /// The files which this process has open.
    pub(crate) fn open_files(&self) -> Vec<OpenFile> {
        let holder = match &self.group {
            Some(group) => format!("the process of the service group {group}"),
            None => "the run itself".to_string(),
        };
        let open = self.files.iter().filter(|c| c.connection.opened.is_open()).filter_map(|c| c.opened_at.as_ref().map(|at| (c, at)));
        open.map(|(c, (path, mode))| OpenFile { path: path.clone(), mode: *mode, is_told: c.connection.looks_at_run_units(), holder: holder.clone() }).collect()
    }

    /// Before OPEN: refuses a DAM file or TAM table of OpenTP1, and a file which another process of the run has open, those
    /// of the service groups of OpenTP1 (PCBL0114, (9)), unless both only read. An indexed or relative file is in the memory
    /// of the process which has it open, and written at CLOSE, and the output of a sequential one is kept back, so that
    /// one of them would lose what the other wrote. The OPEN of Micro Focus finds itself what comes of it, as between two files of one
    /// run unit: the status 9/065, or locks for records in the store which both have (HRLHLHCPRO01U019, HRLHLHPDFA07).
    fn not_open_elsewhere(&self, id: FileId, path: &Path, mode: OpenMode) -> Result1<()> {
        let c = &self.files[self.home_at(id)].connection;
        // Nothing is opened then; the status says so.
        if c.opened.is_open() || c.is_locked {
            return Ok(());
        }
        if let Some(what) = self.opentp1_file(path, real) {
            let name = &self.programs[self.current.program].files[id].name;
            return Err(Problem::Text(format!(
                "not supported: opening {name} ({}), which is {what}: such a file is one of OpenTP1, which a program uses only by CBLDCDAM or CBLDCTAM; it was not opened",
                self.shown_path(path.into()).display()
            )));
        }
        let others = self.files_of_others();
        if others.is_empty() {
            return Ok(());
        }
        let this = real(path);
        let is_told = c.looks_at_run_units();
        let conflicts = |f: &&OpenFile| !(mode == OpenMode::Input && f.mode == OpenMode::Input) && !(is_told && f.is_told) && real(&f.path) == this;
        let Some(other) = others.iter().find(conflicts) else { return Ok(()) };
        let name = &self.programs[self.current.program].files[id].name;
        Err(Problem::Text(format!(
            "not supported: opening {name} ({}), a file which {} has open: processes of the run (PCBL0114, (9)) can have the same file open only if all of them read it; it was not opened",
            self.shown_path(path.into()).display(),
            other.holder
        )))
    }

    pub(crate) fn close(&mut self, id: FileId, how: Closing) -> Result1<()> {
        let forgives_locked = self.rules().has_gnucobol_statuses;
        self.pass_displayed(id)?;
        let (status, how) = self.home(id).connection.close(how, forgives_locked);
        self.done("closing", id, status, false)?;
        let has_modes = self.rules().closed_files_have_modes;
        self.home(id).connection.closed(how, has_modes);
        // [MF] HOSTFD (HRCDRHCDIR8S): after CLOSE the record area is no longer there, and its marks are gone.
        let area_while_open = self.programs[self.current.program].files[id].area_while_open;
        let record = self.programs[self.current.program].files[id].record.clone();
        if area_while_open && !self.home(id).connection.opened.is_open() {
            let range = self.range(&record)?;
            self.undefined.defines(range);
        }
        Ok(())
    }

    /// [MF] DELETE FILE (HRLHLHPDF80C).
    pub(crate) fn delete_file(&mut self, id: FileId) -> Result1<()> {
        self.pass_displayed(id)?;
        let programs = self.programs;
        let file = &programs[self.current.program].files[id];
        let status = match self.located(file, false)? {
            Ok(Ok(path)) => self.home(id).connection.delete_file(&file.name, &path).map_err(Problem::Text)?,
            Ok(Err(_)) => return Err(Problem::Text(connection::delete_device(&file.name))),
            Err(status) => status,
        };
        self.done("deleting", id, status, false)
    }

    /// [MF] The value of WITH SIZE of a START.
    pub(crate) fn key_size(&self, id: FileId, key: usize, size: &Expression) -> Result1<usize> {
        let program = &self.programs[self.current.program];
        let file = &program.files[id];
        let length = file.keyed.as_ref().and_then(|k| k.keys.get(key)).map_or(0, |k| k.length());
        connection::key_size(self.evaluate(size)?.to_integer(), length, &file.name, &program.unspecified).map_err(Problem::Text)
    }

    pub(crate) fn read(&mut self, id: FileId, by: Reading, handled: bool, lock: ReadLocking) -> Result1<()> {
        let file = &self.programs[self.current.program].files[id];
        let range = self.range(&file.record)?;
        let mut record = self.memory.peek(range.clone()).to_vec();
        if let Reading::Key(key) = by {
            self.uses_key(id, key, None)?;
        }
        let number = match by {
            Reading::Key(_) => self.record_number(id)?,
            Reading::Next | Reading::Previous => None,
        };
        self.feed(id)?;
        let (status, length, number) = self.file(id).read_locking(&mut record, by, number, lock);
        self.memory.after();
        self.refuse_change(id, "READ")?;
        // Otherwise the record stays as it is. One which another file has locked is there too (BKFHFHSHAFS010), but as the READ failed, not the items
        // which only a successful one sets.
        let is_locked = status == files::RECORD_LOCKED;
        if is_locked && !matches!(by, Reading::Key(_)) {
            self.check_number_of_locked(id, number)?;
        }
        if status[0] == b'0' || is_locked {
            self.defines(&range);
            // What is after a shorter record, see [`cobaltite_ir::undefined`].
            if undefined::tracks(self.rules(), file) && length < range.len() {
                self.undefined.mark(range.start + length..range.end, &file.name);
            } else if undefined::rest_in_doubt(file) && length < range.len() {
                self.undefined.mark_rest(range.start + length..range.end, &file.name);
            } else if length < range.len() {
                if let Some(text) = undefined::refused_short(self.rules(), file) {
                    return Err(Problem::Text(text));
                }
            }
            self.memory[range].copy_from_slice(&record);
        }
        if status[0] == b'0' {
            if let Some(place) = &file.length {
                self.set_integer(place, length as i128)?;
            }
            if let Some(place) = &file.record_word {
                self.set_integer(place, (length + cobaltite_ir::RECORD_WORD) as i128)?;
            }
            if let Some(place) = &file.length_read {
                self.set_integer(place, length.min(file.record.size) as i128)?;
            }
            if !matches!(by, Reading::Key(_)) {
                self.set_number(id, number)?;
            }
        }
        // With GnuCOBOL this is the end of a file which is not there. INVALID KEY
        // is not for that.
        let is_end = connection::is_end_of_missing(status, by);
        self.done("reading", id, status, handled && !is_end)?;
        if is_end {
            self.outcome = Outcome::Error;
        }
        Ok(())
    }

    pub(crate) fn write(
        &mut self,
        id: FileId,
        record: &Place,
        advance: Option<&Advance>,
        before: bool,
        handled: bool,
    ) -> Result1<()> {
        let advance = match advance {
            None => None,
            Some(Advance::Page) => Some(files::Advance::Page),
            Some(Advance::Lines(e)) => {
                let n = self.evaluate(e)?.to_integer();
                let Some(lines) = n.and_then(|n| usize::try_from(n).ok()) else {
                    return Err(Problem::Text("the number of lines to advance is not valid".into()));
                };
                Some(files::Advance::Lines(lines))
            }
        };
        // For IBM the first byte could then be one which tells how to advance.
        let programs = self.programs;
        let program = &programs[self.current.program];
        // [MF] Then a page tells what is written (HRLHLHPDFC0E), and UFI052 is not asked.
        let whole = advance.is_none() && self.home(id).connection.writes_area_alone();
        let plain = if whole { externals::PlainWrite::Written } else { externals::plain_write(program, &program.files[id]) };
        match self.check_print(id, "writing without ADVANCING to", plain == externals::PlainWrite::Written) {
            Err(Problem::Text(text)) if plain == externals::PlainWrite::Point => {
                let decided = cobaltite_rules::unspecified::registry().decide(externals::PLAIN_WRITE, &program.unspecified).noted();
                decided.map_err(|r| Problem::Text(r.with(&text)))?;
            }
            checked => checked?,
        }
        let advance = advance.map(|a| (a, before));
        let page = self.next_page(id, advance)?;
        let file = &self.programs[self.current.program].files[id];
        // NOADV of IBM: that byte is for the printer.
        let has_control_byte = file.has_control_byte && file.organization == Organization::Print;
        let bytes = self.record_bytes(id, record, false, whole)?;
        let (area, number) = self.keyed_operands(id, bytes.is_some())?;
        self.pass_displayed(id)?;
        self.refuse_state(id, "WRITE", bytes.as_deref())?;
        let wrote = self.file(id).write(bytes.as_deref(), has_control_byte, advance, page, &area, number);
        self.memory.after();
        self.refuse_change(id, "WRITE")?;
        if let Some(line) = wrote.line {
            self.set_line(id, wrote.status, line)?;
        }
        if wrote.number.is_some() {
            self.set_number(id, wrote.number)?;
        }
        self.done("writing", id, wrote.status, handled)?;
        // For the phrases it is the same as another end.
        if wrote.at_end_of_page && wrote.status[0] == b'0' {
            self.outcome = Outcome::Failed;
        }
        Ok(())
    }

    /// A line of a report, after so many others.
    pub(crate) fn print(&mut self, id: FileId, lines: &Expression, text: Option<&Place>) -> Result1<()> {
        let lines = self.evaluate(lines)?.to_integer().and_then(|n| usize::try_from(n).ok()).filter(|n| *n > 0);
        let lines = lines.ok_or_else(|| Problem::Text("a line of a report would be above the one before it".into()))?;
        let text = text.map(|t| self.range(t).map(|r| self.memory[r].to_vec())).transpose()?;
        self.pass_displayed(id)?;
        let Opened::Sequential(f) = self.file(id) else { unreachable!("has reports") };
        let status = f.print(lines, text.as_deref());
        self.printed(id, status)
    }

    pub(crate) fn print_page(&mut self, id: FileId, starts: bool) -> Result1<()> {
        self.pass_displayed(id)?;
        let Opened::Sequential(f) = self.file(id) else { unreachable!("has reports") };
        let status = f.print_page(starts);
        self.printed(id, status)
    }

    /// The statements for reports have no FILE STATUS of their own, so an error
    /// ends the program.
    fn printed(&mut self, id: FileId, status: Status) -> Result1<()> {
        if status == files::OK {
            return Ok(());
        }
        // The file of a path list which OPEN OUTPUT made (`files::Search`).
        let creating = self.home(id).connection.mode == Some(OpenMode::Output);
        let file = &self.programs[self.current.program].files[id];
        Err(Problem::Text(files::failed_text("printing a report to", &file.name, &self.path(file, creating)?, status, file.rm_statuses)))
    }

    /// What is written. `None` if the length given for it is not valid. `whole`: see [`connection::record_bytes`].
    pub(crate) fn record_bytes(&self, id: FileId, record: &Place, rewrites: bool, whole: bool) -> Result1<Option<Vec<u8>>> {
        let file = &self.programs[self.current.program].files[id];
        let length = file.length.as_ref().map(|place| Ok::<_, Problem>(usize::try_from(self.integer(place)?).ok())).transpose()?;
        let shape = cobaltite_ir::shape(file, &self.programs[self.current.program]);
        let range = self.range(record)?;
        let bytes = self.memory.peek(range.clone());
        let area = self.memory.peek(self.range(&file.record)?);
        let written = connection::record_bytes(bytes, area, &shape, length, self.rules().cuts_lengths, rewrites, whole);
        // Only what is written is used.
        if let Some(w) = &written {
            self.memory.read(range.start..range.start + w.len().min(range.len()));
        }
        if let Some(w) = written.as_ref().filter(|_| undefined::is_watched(&self.programs[self.current.program], record)) {
            self.check_defined(&(range.start..range.start + w.len().min(range.len())), &record.name)?;
        }
        Ok(written)
    }

    /// The bytes of places which are used must not be undefined, see [`Machine::undefined`]. A place which cannot be found says nothing
    /// here: what uses it finds it again, and tells that.
    pub(crate) fn check_all(&self, places: &[&Place]) -> Result1<()> {
        self.check_places(places, true)
    }

    /// The same; without `passes_over` such a place ends the program ([`cobaltite_ir::checks::passes_over`]).
    pub(crate) fn check_places(&self, places: &[&Place], passes_over: bool) -> Result1<()> {
        let program = &self.programs[self.current.program];
        for p in places.iter().filter(|p| undefined::is_watched(program, p)) {
            if let Some(range) = self.range_to_look_at(p, passes_over)? {
                self.check_defined(&range, &p.name)?;
            }
        }
        Ok(())
    }

    /// Before a CALL: only the marks of what the program called can change in its arguments are
    /// forgotten ([`undefined::call_forgotten_before`]).
    pub(crate) fn forget_called(&mut self, end: &End) {
        self.forget_places(undefined::call_forgotten_before(&self.programs[self.current.program], end));
    }

    /// Only the marks of these places are forgotten. Nothing can be put into one which cannot be found: it is passed over, and all other
    /// marks stay, so that a later use of undefined bytes is still told. Whoever comes to it ends the run.
    pub(crate) fn forget_places(&mut self, places: Vec<&Place>) {
        let program = &self.programs[self.current.program];
        let watched = places.into_iter().filter(|p| undefined::is_watched(program, p));
        let ranges: Vec<Range<usize>> = watched.filter_map(|p| self.range_if_there(p).ok().flatten()).collect();
        ranges.into_iter().for_each(|r| self.undefined.defines(r));
    }

    /// Before `called` is entered: READ must not have left undefined what is after an argument, as far as the program reaches with its
    /// parameter ([`undefined::reach_behind`]). `ranges` are where the arguments are, to the ends of their records.
    pub(crate) fn check_behind(&self, called: &Program, arguments: &[Argument], ranges: &[Option<Range<usize>>]) -> Result1<()> {
        if self.undefined.is_empty() {
            return Ok(());
        }
        let caller = &self.programs[self.current.program];
        for (n, (a, range)) in arguments.iter().zip(ranges).enumerate() {
            let (Some(range), Some(reach)) = (range, undefined::reach_behind(caller, a, called, n)) else { continue };
            let end = match reach {
                Reach::Bytes(size) => range.end.min(range.start + size),
                Reach::ToEnd => range.end,
            };
            if let Some(file) = self.undefined.left_by_read(&(range.start..end)) {
                return Err(Problem::Text(cobaltite_runtime::undefined::text_behind(&a.place.name, &called.name, &called.parameters[n], file)));
            }
        }
        Ok(())
    }

    /// The same where something else than a program answers the CALL of `name` ([`undefined::reach_of_answer`]).
    pub(crate) fn check_behind_answered(&self, name: &str, arguments: &[Argument]) -> Result1<()> {
        if self.undefined.is_empty() {
            return Ok(());
        }
        let caller = &self.programs[self.current.program];
        for a in arguments.iter().filter(|a| undefined::reach_of_answer(caller, a).is_some()) {
            if let Some(file) = self.undefined.left_by_read(&self.argument_range(a)?) {
                let called = cobaltite_rules::libraries::shown(name);
                return Err(Problem::Text(cobaltite_runtime::undefined::text_answered(&a.place.name, &called, file)));
            }
        }
        Ok(())
    }

    pub(crate) fn check_defined(&self, range: &Range<usize>, name: &str) -> Result1<()> {
        self.undefined.check(range.clone(), name, &self.programs[self.current.program].unspecified).map_err(Problem::Text)
    }

    /// For a place which a statement fills: a mark of LOCAL-STORAGE without a VALUE in it is no use ([`undefined::unset_filled`]).
    pub(crate) fn check_defined_without_unset(&self, range: &Range<usize>, name: &str) -> Result1<()> {
        self.undefined.check_without_unset(range.clone(), name, &self.programs[self.current.program].unspecified).map_err(Problem::Text)
    }

    /// The bytes of these places are used, except that the `unset` bytes of those in `filled` are not.
    pub(crate) fn check_used(&self, used: &[std::borrow::Cow<'_, Place>], filled: &[&Place], passes_over: bool) -> Result1<()> {
        let program = &self.programs[self.current.program];
        for p in used.iter().filter(|p| undefined::is_watched(program, p)) {
            if let Some(range) = self.range_to_look_at(p, passes_over)? {
                if filled.iter().any(|f| std::ptr::eq(*f, &**p)) {
                    self.check_defined_without_unset(&range, &p.name)?;
                } else {
                    self.check_defined(&range, &p.name)?;
                }
            }
        }
        Ok(())
    }

    /// [MF] HOSTFD (HRCDRHCDIR8S): the files whose record area is there only while they are open,
    /// and which these places reach, must be open: UFI039.
    fn check_hostfd(&self, reached: Vec<(FileId, String)>) -> Result1<()> {
        if reached.is_empty() {
            return Ok(());
        }
        let program = &self.programs[self.current.program];
        for (file, place) in reached {
            let i = self.home_at(file);
            if self.files[i].connection.opened.is_open() {
                continue;
            }
            let name = &program.files[file].name;
            if let Err(r) = cobaltite_rules::unspecified::registry().decide("UFI039", &program.unspecified).noted() {
                return Err(Problem::Text(r.with(&hostfd::not_open_text(&place, name))));
            }
        }
        Ok(())
    }

    /// The same before an operation.
    pub(crate) fn check_hostfd_operation(&self, operation: &Operation, position: &cobaltite_ir::Position) -> Result1<()> {
        let program = &self.programs[self.current.program];
        if !hostfd::any(program) {
            return Ok(());
        }
        let reached = hostfd::operation_files(program, operation, position);
        self.check_hostfd(reached)
    }

    /// The same before the end of a block.
    pub(crate) fn check_hostfd_end(&self, end: &End) -> Result1<()> {
        let program = &self.programs[self.current.program];
        if !hostfd::any(program) {
            return Ok(());
        }
        let reached = hostfd::end_files(program, end);
        self.check_hostfd(reached)
    }

    /// The same before a leaf condition is evaluated.
    pub(crate) fn check_hostfd_condition(&self, condition: &Condition) -> Result1<()> {
        let program = &self.programs[self.current.program];
        if !hostfd::any(program) {
            return Ok(());
        }
        let reached = hostfd::condition_files(program, condition);
        self.check_hostfd(reached)
    }

    /// What is put there is not undefined any more.
    pub(crate) fn defines(&mut self, range: &Range<usize>) {
        self.undefined.defines(range.clone());
        self.unknown.knows(range.clone());
    }

    pub(crate) fn rewrite(&mut self, id: FileId, record: &Place, handled: bool) -> Result1<()> {
        let bytes = self.record_bytes(id, record, true, false)?;
        self.uses_key_for_update(id)?;
        let (area, number) = self.keyed_operands(id, bytes.is_some())?;
        self.refuse_state(id, "REWRITE", bytes.as_deref())?;
        let status = self.file(id).rewrite(bytes.as_deref(), &area, number);
        self.refuse_change(id, "REWRITE")?;
        self.done("rewriting", id, status, handled)
    }

    /// The record area and the RELATIVE KEY of a keyed file, for WRITE and REWRITE of a record
    /// which is written.
    fn keyed_operands(&self, id: FileId, is_written: bool) -> Result1<(Vec<u8>, Option<u64>)> {
        match self.programs[self.current.program].files[id].keyed.is_some() && is_written {
            true => Ok((self.area(id)?, self.number_for_update(id)?)),
            false => Ok((Vec::new(), None)),
        }
    }

    /// The record area, from which a statement uses only the key, see [`Self::uses_key`].
    fn area(&self, id: FileId) -> Result1<Vec<u8>> {
        Ok(self.memory.peek(self.range(&self.programs[self.current.program].files[id].record)?).to_vec())
    }

    /// For the recorder: the statement uses this key of an indexed file, or its first bytes.
    fn uses_key(&self, id: FileId, key: usize, length: Option<usize>) -> Result1<()> {
        let file = &self.programs[self.current.program].files[id];
        if let Some(key) = file.keyed.as_ref().and_then(|k| k.keys.get(key)) {
            let start = self.range(&file.record)?.start;
            let mut rest = length.unwrap_or(usize::MAX);
            for part in key.parts() {
                let n = part.len().min(rest);
                self.memory.read(start + part.start..start + part.start + n);
                rest -= n;
            }
        }
        Ok(())
    }

    /// The same for DELETE and REWRITE, which take the last record read if the access is sequential.
    fn uses_key_for_update(&self, id: FileId) -> Result1<()> {
        let keyed = self.programs[self.current.program].files[id].keyed.as_ref();
        match keyed.is_some_and(|k| k.access != cobaltite_ir::Access::Sequential) {
            true => self.uses_key(id, 0, None),
            false => Ok(()),
        }
    }

    pub(crate) fn delete(&mut self, id: FileId, handled: bool) -> Result1<()> {
        let area = self.area(id)?;
        self.uses_key_for_update(id)?;
        let number = self.number_for_update(id)?;
        let status = self.file(id).delete(&area, number);
        self.refuse_change(id, "DELETE")?;
        self.done("deleting from", id, status, handled)
    }

    /// The end of the run where no manual tells which of two states of the `statement` counts, UFI056.
    fn refuse_state(&mut self, id: FileId, statement: &str, bytes: Option<&[u8]>) -> Result1<()> {
        let program = &self.programs[self.current.program];
        let rules = cobaltite_ir::shape(&program.files[id], program).rules;
        self.file(id).refused_state(&program.files[id].name, statement, bytes, &rules).map_or(Ok(()), |why| Err(Problem::Text(why)))
    }

    /// The end of the run where no manual tells the status of the `statement`, UFI028, UFI030 and UFI034 to UFI036, or a READ would wait for ever.
    fn refuse_change(&mut self, id: FileId, statement: &str) -> Result1<()> {
        let programs = self.programs;
        let name = &programs[self.current.program].files[id].name;
        match self.file(id).refused_change(name, statement) {
            Some(why) => Err(Problem::Text(told_of_lock(why))),
            None => Ok(()),
        }
    }

    pub(crate) fn start_reading(&mut self, id: FileId, key: usize, length: usize, relation: Start, handled: bool) -> Result1<()> {
        let area = self.area(id)?;
        self.uses_key(id, key, Some(length))?;
        let number = self.record_number(id)?;
        let status = self.file(id).start(&area, key, length, relation, number);
        self.refuse_change(id, "START")?;
        self.done("starting", id, status, handled)
    }

    /// Closes the files of a program which it left open.
    pub(crate) fn close_files(&mut self, program: usize) -> io::Result<()> {
        let closes_externals = self.programs[program].rules.cancel_closes_externals;
        let own = self.loaded[program].iter().flat_map(|l| &l.files);
        let own = own.filter(|&&f| closes_externals || self.files[f].file.external.is_none()).copied().collect::<Vec<_>>();
        self.close_connectors(&own)
    }

    /// Closes those of these connectors which are open, as CANCEL does: without a USE procedure and without a FILE STATUS.
    pub(crate) fn close_connectors(&mut self, own: &[usize]) -> io::Result<()> {
        // A lock does not last longer than they do.
        own.iter().for_each(|&f| self.files[f].connection.forget_lock());
        let mut result: io::Result<()> = Ok(());
        {
            let (out, errors) = (&mut *self.out, &mut *self.errors);
            for &f in own {
                if let Err(e) = close(&mut self.files[f], &mut *out, &mut *errors) {
                    result = result.and(Err(e));
                }
                result = refused(&mut self.files[f], &mut *errors, result, false);
            }
        }
        // [MF] HOSTFD (HRCDRHCDIR8S): with the files closed, the marks of nothing filled since OPEN are gone.
        for &f in own {
            let c = &self.files[f];
            if !c.file.area_while_open {
                continue;
            }
            let (area, start, size, name) = (c.file.record.area, c.file.record.address, c.file.record.size, c.file.name.clone());
            let base = self.loaded[c.program].as_ref().map(|l| l.base);
            match (base, area) {
                (Some(base), cobaltite_ir::Area::Own) => self.undefined.defines(base + start..base + start + size),
                _ => self.undefined.forget_opened(&name),
            }
        }
        result
    }

    /// Closes what is still open at the end of the run. `is_failed`: after an error, which is what the run ends with.
    pub(crate) fn close_all(&mut self, is_failed: bool) -> io::Result<()> {
        let displayed = self.end_displayed();
        let (out, errors) = (&mut *self.out, &mut *self.errors);
        let is_text_lost = !is_failed && displayed.is_err();
        let mut closed = if is_failed { Err(io::Error::other("the run has failed")) } else { displayed };
        for c in &mut self.files {
            closed = closed.and(close(c, out, errors));
            closed = refused(c, errors, closed, is_text_lost);
            // No statement comes any more which would take what was accepted (UFI020).
            crate::unspecified::place(c.program, &cobaltite_ir::Position::default());
        }
        let flushed = out.flush().and(errors.flush());
        closed.and(flushed)
    }
}

/// Closes it, if it is open, and passes on what it wrote to a device.
fn close(c: &mut Connector, out: &mut dyn io::Write, errors: &mut dyn io::Write) -> io::Result<()> {
    if c.connection.opened.is_on_pipe() {
        out.flush()?;
        errors.flush()?;
    }
    let closed = match c.connection.opened.is_open() && c.connection.opened.close_left() != files::OK {
        true => Err(io::Error::other(files::not_closed_text(&c.file.name))),
        false => Ok(()),
    };
    closed.and(pass(&mut c.connection.opened, out, errors))
}

/// After the end or CANCEL closed a pipe whose command failed (UFI020): the run ends with that, as at CLOSE, or tells it before what it ends with already.
/// `is_text_lost`: that is the text of a DISPLAY which is lost ([`Machine::end_displayed`]). It comes first, and the refusal is a line after it.
fn refused(c: &mut Connector, errors: &mut dyn io::Write, closed: io::Result<()>, is_text_lost: bool) -> io::Result<()> {
    match (c.connection.opened.take_refusal(), closed) {
        (None, closed) => closed,
        (Some(why), Ok(())) => Err(io::Error::other(why)),
        (Some(why), Err(lost)) if is_text_lost => Err(io::Error::other(format!("{lost}\n{why}"))),
        (Some(why), Err(first)) => {
            let _ = writeln!(errors, "{why}").and_then(|()| errors.flush());
            Err(first)
        }
    }
}

/// See [`Machine::pass_output`].
fn pass(opened: &mut Opened, out: &mut dyn io::Write, errors: &mut dyn io::Write) -> io::Result<()> {
    let written = opened.take_output();
    written.into_iter().chain(opened.take_kept()).try_for_each(|(device, bytes)| match device {
        files::Device::Error => errors.write_all(&bytes),
        _ => out.write_all(&bytes),
    })
}

