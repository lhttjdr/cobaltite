//! Sequential files.

use std::borrow::Cow;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use cobaltite_rules::device_names::{is_below_dev, is_detected, is_printer_on_unix, starts_process};

use crate::charset;
use crate::current_folder;
use crate::headed::{Headed, FILE_HEADER};
use crate::keyed::Stopped;
use crate::one_path::LockedBy;
use crate::pipes::{Pipe, Process, Way};
use crate::record_locks::{Doubt, ReadLock, RecordLocks, Table};
use crate::run_records::{Area, Pause, RunRecords, Turn};

/// How records are kept in a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Organization {
    /// Records of the same length, one right after the other.
    Fixed,
    /// Records with a length before each, as IBM has them outside of blocks:
    /// two bytes, of which the value includes these and the two after them,
    /// which are zero.
    Varying,
    /// The same for GnuCOBOL: the length is that of the record alone.
    Counted,
    /// As Micro Focus has them: with a header for the file and for each
    /// record, and spaces after those which do not end at a multiple of four.
    Headed,
    /// LINE SEQUENTIAL: lines, without the spaces at their end. Written with
    /// a line feed; a carriage return before one is ignored when read.
    Lines,
    /// What WRITE ... ADVANCING makes: lines and pages for a printer.
    Print,
    /// A line advancing file of Micro Focus, for a printer (LINE ADVANCING FILE in HRLHLHPDF209; the format in fhorgs of
    /// Net Express 3.1): it starts with a carriage return, and each record ends with one, without the spaces at its
    /// end. ADVANCING puts line feeds or a form feed before or after it, by default one line feed before.
    LineAdvancing,
}

/// What a WRITE without ADVANCING puts into a file which also has WRITEs with it ([`Organization::Print`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PlainRecord {
    /// The record on a new line, as with AFTER ADVANCING 1 LINE.
    #[default]
    NextLine,
    /// The record alone, whatever is open: GnuCOBOL.
    Alone,
    /// [MF] The whole record area alone, if a file on disk is open, see [`SequentialFile::writes_area_alone`]; else as `NextLine`. The
    /// records are without doubt of fixed format: "the entire record area is written to the file" (HRLHLHPDFC0E), and "No additional control
    /// characters are written to the file unless you use WRITE BEFORE or WRITE AFTER ADVANCING statements" (system-reference-2-54 of
    /// COBOL for UNIX 5.0).
    WholeArea,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenMode {
    Input,
    Output,
    Both,
    Extend,
}

/// Where a line goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Advance {
    Lines(usize),
    Page,
}

/// LINAGE: a logical page, with the lines which can be written on it between
/// its margins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Page {
    pub lines: usize,
    /// Where the footing starts.
    pub footing: Option<usize>,
    pub top: usize,
    pub bottom: usize,
}

impl Page {
    pub fn is_valid(&self) -> bool {
        self.lines > 0 && self.footing.is_none_or(|f| (1..=self.lines).contains(&f))
    }

    /// The line to which a WRITE advances from `line`, or `None` if that is on the next page.
    fn line_after(&self, line: usize, advance: Advance) -> Option<usize> {
        match advance {
            Advance::Lines(n) => Some(line.saturating_add(n)).filter(|n| *n <= self.lines),
            Advance::Page => None,
        }
    }
}

/// What WRITE did to a file with LINAGE.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Written {
    pub status: Status,
    /// The line is in the footing, or there was no room for it on the page.
    pub at_end_of_page: bool,
}

/// FILE STATUS.
pub type Status = [u8; 2];

pub const OK: Status = *b"00";
pub const AT_END: Status = *b"10";
/// An OPTIONAL file was not there when it was opened.
pub(crate) const WAS_MISSING: Status = *b"05";
const TOO_LONG: Status = *b"06";
const WRONG_LENGTH: Status = *b"04";
const DOES_NOT_FIT: Status = *b"39";
const FAILED: Status = *b"30";
/// [MF] The extended file status 9/042, whose second byte is that number: "Attempt to write on broken pipe", a record for a
/// process which was not created properly or has ended (HRERRHRERR18; 042 of fhscod, Server Express 2.0).
pub const BROKEN_PIPE: Status = [b'9', 42];
/// [MF] The extended file status 9/041 of an OPEN: "Corrupt index file" (RT041, emfsta of Server Express 4.0 SP2; fhscod of Object COBOL 4.1).
pub const BROKEN_INDEX: Status = [b'9', 41];
/// [MF] The extended file status 9/065 of an OPEN: another one has the file (BKFHFHSHAFS012), see [`crate::one_path`].
pub const FILE_LOCKED: Status = [b'9', 65];
/// [MF] The extended file status 9/068 of a READ, REWRITE or DELETE: another file has locked the record (BKFHFHSHAFS012), see
/// [`crate::record_locks`].
pub const RECORD_LOCKED: Status = [b'9', 68];

/// [MF] The extended file status 9/007: the disk is full, for every organization (BKFHFHFSTAS008 of
/// Visual COBOL 2.3 Update 2 to 11.0; hfq1742952287070 of 12.0). 34 and 24 are for boundaries defined outside (HRFLRHFSTA01).
pub const DISK_FULL: Status = [b'9', 7];
/// [MF] The extended file status 9/021, "File is a directory": what is to be written is a folder (emrunt, COBRT021). A
/// book calls it fatal or recoverable; with a FILE STATUS an I/O error of either kind gives 9 and its number (4.2.2 of emrunt).
pub const IS_FOLDER: Status = [b'9', 21];

/// [MF] The extended file status 9/009 of an OPEN which makes the file: "No room in directory or directory does not exist" (RT009,
/// HRERRHRERR0B; emrunt, fhscod and fhfsta of Server Express 2.0).
pub const NO_FOLDER: Status = [b'9', 9];
/// [MF] The extended file status 9/018 of a READ: a part record at the end of the file (RT018; emrunt, fhscod and fhfsta of Server
/// Express 2.0).
pub const PART_RECORD: Status = [b'9', 18];
/// [MF] The extended file status 9/029, "Attempt to delete open file" (HRERRHRERR0V; fhscod of Server Express 2.0).
pub const DELETES_OPEN: Status = [b'9', 29];
/// [MF] The extended file status 9/129, "Attempt to access record zero of relative file": "The value specified in the RELATIVE KEY data item contains
/// the value zero" (emrunt of Server Express 2.0).
pub(crate) const RECORD_ZERO: Status = [b'9', 129];

/// [MF] Whether a WRITE with this status leaves the record area as it is: "the contents of the record area are unaffected"
/// at an invalid key and at an attempt to write beyond the boundaries of the file (HRLHLHPDFC0E),
/// which is 34 for a sequential file. That it does not after the others, such as 48 and 9/007, is our reading: no page names them.
pub fn leaves_record_area(status: Status) -> bool {
    status[0] == b'2' || status == *b"34"
}

/// Whether it is an extended file status, whose second byte is a number.
pub(crate) fn is_extended(status: Status) -> bool {
    matches!(status, BROKEN_PIPE | BROKEN_INDEX | FILE_LOCKED | RECORD_LOCKED | DISK_FULL | NO_FOLDER | IS_FOLDER | PART_RECORD | DELETES_OPEN | RECORD_ZERO)
}

/// A status as FILE STATUS has it, in the characters of the run; the number of an extended one is no character.
pub fn status_bytes(status: Status) -> Status {
    let [first, second] = status;
    [charset::local(first), if is_extended(status) { second } else { charset::local(second) }]
}

/// A status for a message.
pub fn status_text(status: Status) -> String {
    match status {
        _ if is_extended(status) => format!("9/{:03}", status[1]),
        _ => status.map(char::from).iter().collect(),
    }
}

/// Why a file cannot be opened. 35 is for one which has to be there. If it is to be
/// created, its directory is missing.
fn not_opened(e: &std::io::Error, is_created: bool, rules: &FileRules) -> Status {
    match e.kind() {
        ErrorKind::NotFound if !is_created => *b"35",
        ErrorKind::NotFound if rules.has_micro_focus_statuses => NO_FOLDER,
        _ if is_protection(e) => *b"37",
        _ => FAILED,
    }
}

impl FileRules {
    /// Why OPEN in the `mode` fails; `is_missing`: the file is not there, and would have been made.
    pub(crate) fn not_opened(&self, e: &std::io::Error, mode: OpenMode, is_missing: bool) -> Status {
        not_opened(e, is_missing || mode == OpenMode::Output, self)
    }

    /// The status of OPEN in the `mode` of a folder, where it is not opened.
    pub(crate) fn is_folder(&self, mode: OpenMode) -> Status {
        if mode == OpenMode::Output && self.has_micro_focus_statuses { IS_FOLDER } else { *b"37" }
    }
}

/// OPEN with its mode, for a message.
pub(crate) fn statement_of(mode: OpenMode) -> &'static str {
    match mode {
        OpenMode::Input => "OPEN INPUT",
        OpenMode::Output => "OPEN OUTPUT",
        OpenMode::Both => "OPEN I-O",
        OpenMode::Extend => "OPEN EXTEND",
    }
}

/// Whether what may not be changed is in the way: the file, its folder, or a file system which is mounted to be read only.
fn is_protection(e: &std::io::Error) -> bool {
    matches!(e.kind(), ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem)
}

/// Whether the file at `path` is there and may only be read.
pub(crate) fn is_write_protected(path: &Path) -> bool {
    path.is_file() && OpenOptions::new().write(true).open(path).is_err_and(|e| is_protection(&e))
}

/// [MF] OPEN of a file `name` which it does not make, in a folder which is not there. HRLHLPDF613U907 has 35 for a file which is
/// not present, and HRERRHRERR0B 9/009 for a folder: the point UFI055, `Err` with the refusal. Where it is accepted, OPEN goes on
/// and gives 35.
pub(crate) fn decide_folder(name: &str, path: &Path, statement: &str, policy: &cobaltite_rules::unspecified::Policy) -> Result<(), String> {
    let folder = path.parent().filter(|f| !f.as_os_str().is_empty());
    if folder.is_none_or(|f| !matches!(f.try_exists(), Ok(false))) {
        return Ok(());
    }
    let decided = crate::running::decide("UFI055", policy).noted();
    decided.map(drop).map_err(|r| r.with(&format!("not supported: {statement} of the file {name}, whose folder is not there")))
}

/// The values for LINAGE are not possible.
pub const WRONG_PAGE: Status = *b"57";
/// GnuCOBOL does not write control characters as lines.
const NOT_TEXT: Status = *b"71";
/// And tells when it reads one.
const HAS_CONTROL: Status = *b"09";
/// Not statuses, but what it is not known what Micro Focus does for, in LINE SEQUENTIAL files.
const LONGER_LINE: Status = *b"!L";
const LONE_CONTROL: Status = *b"!C";
/// Nor is this: a line of Micro Focus read or written where the rules do not tell the platform, which its end
/// depends on (BKFHFHORGSS005).
const NO_PLATFORM: Status = *b"!P";
/// Not a status either: OPEN of a file whose name is only spaces, where the statuses are not
/// those of GnuCOBOL. cobc 3.2 gives 31 then, for any file and mode.
const NO_NAME: Status = *b"!N";
/// Not a status either: OPEN of a file whose name as written is empty, which ends at the first
/// space or X'00' (3021-3-602-50, p. 124).
const EMPTY_NAME: Status = *b"!A";

/// What OPEN gives for a file whose name is only spaces, or whose name as written is empty, before it looks at
/// anything else.
pub fn without_name(rules: &FileRules) -> Status {
    if rules.names_as_written {
        EMPTY_NAME
    } else if rules.has_gnucobol_statuses {
        *b"31"
    } else {
        NO_NAME
    }
}

/// What the compiler does is not known for that "status", which is none: the program has to end.
/// Gives why.
pub fn not_known(status: Status) -> Option<&'static str> {
    match status {
        LONGER_LINE => Some("as it is not known what Micro Focus does with a line which is longer than the record"),
        LONE_CONTROL => Some("as it is not known what Micro Focus does with a control character without a NUL before it"),
        // The end is Platform::HOW_TO_SET of cobaltite-rules, which a test checks.
        NO_PLATFORM => Some(
            "as Micro Focus ends lines with x\"0D0A\" on Windows and with x\"0A\" on UNIX (BKFHFHORGSS005), and the rules do \
             not tell the platform: set `platform = 'windows'` or `'unix'` in a rule file, given by `--rules` or by \
             `rules = [...]` in cobaltite.toml",
        ),
        NO_NAME => Some("as its name is only spaces, and it is not known what the compiler does then"),
        EMPTY_NAME => Some("as its name is empty: it ends at the first space or X'00' (3021-3-602-50, p. 124)"),
        _ => None,
    }
}

/// Why UNLOCK of a file which is not open ends the run with Micro Focus.
pub const UNLOCK_NOT_OPEN: &str = "as it is not open, and the page of UNLOCK of Micro Focus (HRLHLHPDFC0A) only says that it has to be";

/// Why the program ends after such a "status".
pub fn not_known_text(what: &str, name: &str, why: &str) -> String {
    format!("not supported: {what} {name}, {why}")
}

enum Stream {
    Reader(BufReader<Handle>),
    Writer(BufWriter<Handle>),
    Both(File),
    /// For an OPTIONAL file which is not there: it has no records.
    Missing,
    /// For an OPTIONAL file opened I-O whose directory is missing, as GnuCOBOL does it: it has no
    /// records, and none can be written or replaced.
    Uncreated,
    /// A directory opened for input, as GnuCOBOL does it: reading it fails.
    Directory,
    /// Lines opened I-O, as GnuCOBOL and Micro Focus have it: they are read, and replaced
    /// where they are.
    Lines(BufReader<Handle>),
    /// A two-way pipe of Micro Focus: read as a file, and written at once.
    TwoWay(BufReader<Handle>),
}

/// A device of Micro Focus which a file can be assigned to, with `device_name_detection` on (HRRTRHRTCF1S): see
/// [`micro_focus_device`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Device {
    /// The standard input, which ACCEPT reads too.
    Input,
    /// The standard output, which DISPLAY writes too.
    Output,
    /// The standard error, which DISPLAY UPON SYSERR writes too.
    Error,
    /// CON, the console: "コンソール キーボードまたは画面" (BKFHFHNAMES011), "Input or output depending on context"
    /// (Table 14-1 of prdevc, Object COBOL 4.1): the standard input for INPUT, the standard output for OUTPUT and
    /// EXTEND.
    Console,
    /// NUL and :BB: "Output discarded" (Table 14-1 of prdevc, Object COBOL 4.1).
    Null,
    /// The standard input or output, or both, of a process which the name of the file starts: see [`crate::pipes`].
    Pipe(Pipe),
}

/// What a sequential file is open on: a file, or a device, whose bytes the run gives before each READ
/// ([`SequentialFile::feed`]) and takes after each operation ([`SequentialFile::take_output`]), so that they are in
/// order with what ACCEPT reads and DISPLAY writes.
enum Handle {
    File(File),
    /// [MF] A file which others can extend too: a record goes to the disk whole, by one call of the system, so that those of two files do not mix. Other
    /// runs do not read meanwhile, as the system can show them the first part of what is being written.
    Whole {
        file: File,
        record: Vec<u8>,
        runs: Option<Rc<RunRecords>>,
    },
    /// [MF] A file which other runs can write while this one reads it, or lines which it replaces.
    Shared {
        file: File,
        runs: Rc<RunRecords>,
    },
    Process(Process),
    Device {
        given: std::collections::VecDeque<u8>,
        /// How many bytes were read, for the position.
        read: u64,
        written: Vec<u8>,
        discards: bool,
    },
}

impl Handle {
    fn device(discards: bool) -> Handle {
        Handle::Device { given: Default::default(), read: 0, written: Vec::new(), discards }
    }
}

impl Read for Handle {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            Handle::File(f) | Handle::Whole { file: f, .. } => f.read(buf),
            Handle::Shared { file, runs } => {
                let _turn = runs.turn(false)?;
                file.read(buf)
            }
            Handle::Process(p) => p.read(buf),
            Handle::Device { given, read, .. } => {
                let n = Read::read(given, buf)?;
                *read += n as u64;
                Ok(n)
            }
        }
    }
}

impl Write for Handle {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Handle::File(f) => f.write(buf),
            Handle::Whole { record, .. } => record.write(buf),
            Handle::Shared { file, runs } => {
                let _turn = runs.turn(true)?;
                file.write(buf)
            }
            Handle::Process(p) => p.write(buf),
            Handle::Device { discards: true, .. } => Ok(buf.len()),
            Handle::Device { written, .. } => written.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Handle::File(f) => f.flush(),
            Handle::Shared { file, .. } => file.flush(),
            Handle::Whole { file, record, runs } => {
                // One which failed is told, and not written later.
                let all = std::mem::take(record);
                if all.is_empty() {
                    return Ok(());
                }
                let _turn = runs.as_ref().map(|r| r.turn(true)).transpose()?;
                file.write_all(&all)
            }
            Handle::Process(p) => p.flush(),
            Handle::Device { .. } => Ok(()),
        }
    }
}

impl Seek for Handle {
    /// A device or a pipe only tells where it is: what was read, or written.
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        match (self, to) {
            (Handle::File(f) | Handle::Whole { file: f, .. } | Handle::Shared { file: f, .. }, to) => f.seek(to),
            (Handle::Device { read, written, .. }, SeekFrom::Current(0)) => Ok(*read + written.len() as u64),
            (Handle::Process(p), SeekFrom::Current(0)) => Ok(p.position()),
            (Handle::Device { .. } | Handle::Process(_), _) => Err(io::Error::new(ErrorKind::Unsupported, "a device cannot be positioned")),
        }
    }
}

struct Open {
    stream: Stream,
    /// After the last record, and whether one was asked for since.
    at_end: bool,
    /// The length of the record which was read last, for REWRITE.
    last_read: Option<usize>,
    /// [MF] Opened REVERSED: how many bytes of the file are before the record which was read last, at first all which it had at the OPEN.
    reversed: Option<u64>,
    /// [MF] Where it starts, if it can be locked.
    record_at: Option<u64>,
    /// [MF] How many records others had replaced at the last READ, see [`crate::one_path::Together`].
    replaced: u64,
    /// [MF] What [`RunRecords::changes`] gave when no other run was there which can replace records: as long as it stays, the buffer is not old. None: one is
    /// there, or it was not looked at.
    quiet: Option<u64>,
    /// For Micro Focus: where the line which was read last starts, and its length on disk
    /// without its end.
    line_at: Option<(u64, usize)>,
    /// For [`Organization::Headed`].
    headed: Headed,
    /// For a printer: whether there is text on the line.
    in_line: bool,
    /// [MF] See [`SequentialFile::writes_area_alone`].
    area_alone: bool,
    /// For LINAGE, if the values for it were valid.
    page: Option<Page>,
    /// LINAGE-COUNTER. It is 0 if they were not.
    line: usize,
    /// The margin above the first page is still to be written.
    is_above: bool,
    /// For reports: nothing was printed yet, and nothing on this page.
    is_new: bool,
    is_at_top: bool,
    /// [MF] That it is open, for the others on its path.
    held: Option<crate::one_path::Held>,
}

/// Of an [`Open`]: `in_line`, `page`, `line`, `is_above`, `is_new` and `is_at_top`.
type Printer = (bool, Option<Page>, usize, bool, bool, bool);

impl Open {
    fn new(stream: Stream) -> Open {
        let (last_read, page) = (None, None);
        Open { stream, at_end: false, last_read, reversed: None, record_at: None, replaced: 0, quiet: None, line_at: None, headed: Headed::of(0), in_line: false, area_alone: false, page, line: 0, is_above: false, is_new: true, is_at_top: true, held: None }
    }

    /// The process which it is open on, if it is on one.
    fn process(&mut self) -> Option<&mut Process> {
        let handle = match &mut self.stream {
            Stream::Reader(r) | Stream::Lines(r) | Stream::TwoWay(r) => r.get_mut(),
            Stream::Writer(w) => w.get_mut(),
            Stream::Both(_) | Stream::Missing | Stream::Uncreated | Stream::Directory => return None,
        };
        match handle {
            Handle::Process(p) => Some(p),
            Handle::File(_) | Handle::Whole { .. } | Handle::Shared { .. } | Handle::Device { .. } => None,
        }
    }
}

/// Where compilers differ. The default is as IBM.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct FileRules {
    /// The rest of the area stays as it is when a record is shorter.
    pub keeps_rest_of_area: bool,
    /// The status codes are those of GnuCOBOL.
    pub has_gnucobol_statuses: bool,
    /// The status codes are those of Micro Focus, with extended ones: a full disk is [`DISK_FULL`].
    #[serde(default)]
    pub has_micro_focus_statuses: bool,
    /// [MF] What does not fit into a record is dropped, when it is read and by DISPLAY: the files of INDD and OUTDD in Object COBOL 4.1.
    #[serde(default)]
    pub cuts_longer: bool,
    /// With LINAGE each record is a whole line, also with AFTER ADVANCING.
    pub pages_have_whole_lines: bool,
    /// The pages of reports are only empty lines, and nothing for the printer.
    pub report_pages_are_lines: bool,
    /// LINE SEQUENTIAL files are as Micro Focus has them, see
    /// `cobaltite_rules::RunRules::lines_of_micro_focus`.
    pub lines_of_micro_focus: bool,
    /// For LINE SEQUENTIAL files of Micro Focus: whether the platform of the rules is Windows, where lines end
    /// with x"0D0A", or UNIX, where they end with x"0A" (BKFHFHORGSS005). `None`: the rules do not tell it, and
    /// such lines are neither read nor written: the program ends, as not known.
    #[serde(default)]
    pub windows: Option<bool>,
    /// The name as written, cut at the first space or X'00' (`Mapping::AsWritten`, 3021-3-602-50, pp. 124 and 129).
    #[serde(default)]
    pub names_as_written: bool,
}

/// A file of a program.
pub struct SequentialFile {
    organization: Organization,
    plain_write: PlainRecord,
    largest: usize,
    smallest: usize,
    rules: FileRules,
    is_optional: bool,
    is_optional_for_update: bool,
    is_not_optional: bool,
    open: Option<Open>,
    /// See [`SequentialFile::with_fits`].
    fits: Option<(usize, usize)>,
    /// The device it was opened on last, as [`SequentialFile::open_device`] has it.
    device: Option<Device>,
    /// What was written to the device and not taken yet when it was closed.
    left: Vec<u8>,
    /// How many times it was opened on a device, which tells one opening from another.
    openings: u64,
    /// Why the last operation is refused, see [`SequentialFile::take_refusal`].
    refusal: Option<String>,
    /// See [`SequentialFile::take_kept`].
    kept: Vec<(Device, Vec<u8>)>,
    /// What it is called in the program, and the path of the last OPEN, for [`SequentialFile::take_unsaved`].
    called: Option<(String, PathBuf)>,
    unsaved: Option<String>,
    /// [MF] See [`SequentialFile::put_through`].
    puts_through: bool,
    /// How long the file was after the last change which was put on the disk so. None: something before could not be written.
    length_on_disk: Option<u64>,
    /// See [`SequentialFile::with_others`].
    writes_with_others: bool,
    /// The same, with other runs: none if they cannot write it, or replace its records, while it is open.
    runs: Option<Rc<RunRecords>>,
    locks: Option<RecordLocks>,
    policy: cobaltite_rules::unspecified::Policy,
    /// See [`SequentialFile::with_phrase`].
    phrase: ReadLock,
    /// [MF] See [`SequentialFile::reversed`].
    opens_reversed: bool,
    /// See [`SequentialFile::refused_change`].
    stopped: Option<Stopped>,
    /// The READ found a record which another run has locked, and is tried again.
    is_waiting: bool,
}

/// What was written is on the disk when this has ended. A device, as /dev/null, has nothing of the kind.
pub(crate) fn synced(file: &File) -> io::Result<()> {
    match file.sync_data() {
        Err(e) if e.kind() == ErrorKind::InvalidInput => Ok(()),
        done => done,
    }
}

impl SequentialFile {
    /// `largest`: the length of the longest record. A file which is
    /// [`Organization::Counted`] and starts with a longer one does not fit the
    /// program.
    pub fn new(organization: Organization, largest: usize, rules: FileRules) -> SequentialFile {
        SequentialFile {
            organization,
            plain_write: PlainRecord::NextLine,
            largest,
            smallest: 0,
            rules,
            is_optional: false,
            is_optional_for_update: false,
            is_not_optional: false,
            open: None,
            fits: None,
            device: None,
            left: Vec::new(),
            openings: 0,
            refusal: None,
            kept: Vec::new(),
            called: None,
            unsaved: None,
            writes_with_others: false,
            runs: None,
            locks: None,
            policy: Default::default(),
            phrase: ReadLock::None,
            opens_reversed: false,
            stopped: None,
            is_waiting: false,
            puts_through: false,
            length_on_disk: None,
        }
    }

    /// [MF] With WRITETHROUGH (HRCDRHCDIR7D) or WRITETHRU=ON (HRFLRHEXFH26): OPEN, WRITE and REWRITE put what they changed on the disk before
    /// they have ended, "Ensure that all modifications are flushed to disk before the completion of each operation that updates the file"
    /// (fhcnfg of Server Express 2.0), so they have the status if it cannot be.
    pub(crate) fn put_through(&mut self, through: bool) {
        self.puts_through = through;
        self.length_on_disk = None;
        if let (true, Some(Open { stream: Stream::Writer(w), .. })) = (through, &mut self.open) {
            // What was written before belongs to other statements. If it cannot be written, CLOSE tells it.
            let is_flushed = w.flush().is_ok();
            if let Handle::File(f) = w.get_ref() {
                self.length_on_disk = f.metadata().ok().filter(|_| is_flushed).map(|m| m.len());
            }
        }
    }

    /// After a statement with this status.
    fn through(&mut self, done: Status) -> Status {
        let is_failed = matches!(done, DISK_FULL | FAILED);
        if !self.puts_through || !(is_failed || done[0] == b'0') {
            return done;
        }
        let Some(open) = self.open.as_mut() else { return done };
        let flushed = match &mut open.stream {
            Stream::Writer(w) if !is_failed => w.flush(),
            _ => Ok(()),
        };
        let handle = match &open.stream {
            Stream::Writer(w) => Some(w.get_ref()),
            Stream::Lines(r) => Some(r.get_ref()),
            _ => None,
        };
        let file = match (&open.stream, handle) {
            (Stream::Both(f), _) | (_, Some(Handle::File(f) | Handle::Whole { file: f, .. } | Handle::Shared { file: f, .. })) => f,
            _ => return done,
        };
        let put = if is_failed { Ok(()) } else { flushed.and_then(|_| synced(file)).and_then(|_| file.metadata()).map(|m| self.length_on_disk = Some(m.len())) };
        let status = if is_failed { done } else { self.rules.status(put) };
        if status == OK {
            return done;
        }
        // The record is not in the file then: nothing of it stays, neither in the buffer nor on the disk.
        if let (Stream::Writer(_), Some(length)) = (&open.stream, self.length_on_disk) {
            let Stream::Writer(w) = std::mem::replace(&mut open.stream, Stream::Missing) else { unreachable!("was looked at") };
            let (handle, _) = w.into_parts();
            if let Handle::File(f) = &handle {
                let mut f = f;
                // A device cannot be cut, and what others write too ([`Handle::Whole`]) must not be.
                let _ = f.set_len(length).and_then(|_| f.seek(SeekFrom::Start(length)));
            }
            open.stream = Stream::Writer(BufWriter::new(handle));
        }
        status
    }

    /// With a policy for UFI055 and UFI009, which counts where no run gave any.
    #[cfg(test)]
    fn under(self, policy: cobaltite_rules::unspecified::Policy) -> SequentialFile {
        SequentialFile { policy, ..self }
    }

    /// [MF] Before an OPEN: why it is refused, if it is, at UFI055.
    pub(crate) fn refused_before(&self, name: &str, path: &Path, mode: OpenMode) -> Result<(), String> {
        let makes = self.makes(mode);
        match (mode, makes || !self.rules.has_micro_focus_statuses) {
            (OpenMode::Output, _) | (_, true) => Ok(()),
            _ => decide_folder(name, path, statement_of(mode), &self.policy),
        }
    }

    /// For OPTIONAL: one which is not there is opened as if it had no records,
    /// or made.
    pub fn optional(self, is_optional: bool) -> SequentialFile {
        SequentialFile { is_optional, ..self }
    }

    /// For OPTIONAL only when it is opened I-O or EXTEND, as OPTIONAL-FILE of Micro Focus has it.
    pub fn optional_for_update(self, is_optional_for_update: bool) -> SequentialFile {
        SequentialFile { is_optional_for_update, ..self }
    }

    /// [MF] NOT OPTIONAL, which "has effect only when the file is opened input-output" (HRLHLHPDF209).
    pub fn not_optional(self, is_not_optional: bool) -> SequentialFile {
        SequentialFile { is_not_optional, ..self }
    }

    /// Whether an OPEN in this mode takes the file as OPTIONAL.
    fn makes(&self, mode: OpenMode) -> bool {
        self.is_optional || self.is_optional_for_update && is_made_for_update(mode, self.is_not_optional)
    }

    /// The length of the shortest record, which is only told in the header of
    /// a file which is [`Organization::Headed`].
    pub fn with_shortest(self, smallest: usize) -> SequentialFile {
        SequentialFile { smallest, ..self }
    }

    /// What a WRITE without ADVANCING does if the file also has WRITEs with it.
    pub fn with_plain_write(self, plain_write: PlainRecord) -> SequentialFile {
        SequentialFile { plain_write, ..self }
    }

    /// [MF] After an OPEN of the file at `path`, to which it is assigned by the name `assigned`: whether it is a file on disk, for
    /// [`SequentialFile::writes_area_alone`]. A name below /dev/ is a device, whatever is behind it, as the redirected standard output; LPT1 and
    /// LPT2 are printers which are files on UNIX (15.2.3 of prdevc, Server Express 4.0 SP2), by the one name or the other, as one can be mapped
    /// to the other. No page tells whether these are list devices.
    pub(crate) fn opened_at(&mut self, assigned: &[u8], path: &Path) {
        let is_whole = self.plain_write == PlainRecord::WholeArea;
        let Some(Open { stream: Stream::Writer(w), area_alone, .. }) = &mut self.open else { return };
        let is_regular = match w.get_ref() {
            Handle::File(file) | Handle::Whole { file, .. } => file.metadata().is_ok_and(|m| m.is_file()),
            Handle::Shared { .. } | Handle::Device { .. } | Handle::Process(_) => false,
        };
        let is_printer = is_printer_on_unix(assigned) || path.file_name().is_some_and(|n| is_printer_on_unix(n.as_encoded_bytes()));
        let whole = std::path::absolute(path).unwrap_or_else(|_| path.into());
        *area_alone = is_whole && is_regular && !is_printer && !is_below_dev(whole.as_os_str().as_encoded_bytes());
    }

    /// [MF] Whether a WRITE without ADVANCING writes the whole record area and nothing else now: [`PlainRecord::WholeArea`], and a file on disk is
    /// open. No page tells what it does on another place, nor to a closed file which another program writes with ADVANCING.
    pub fn writes_area_alone(&self) -> bool {
        self.open.as_ref().is_some_and(|o| o.area_alone)
    }

    /// For records with their length in front: READ takes those with a length from
    /// `.0` to `.1` without telling that it is wrong, as VLR of IBM has it. Without
    /// this, those which are longer than the area are wrong.
    pub fn with_fits(self, fits: Option<(usize, usize)>) -> SequentialFile {
        SequentialFile { fits, ..self }
    }

    /// [MF] After an OPEN: until CLOSE others find that it is open, see [`crate::one_path`].
    pub(crate) fn hold(&mut self, held: Option<crate::one_path::Held>) {
        if let Some(open) = &mut self.open {
            open.replaced = held.as_ref().map_or(0, |h| h.together().replaced.get());
            open.held = held;
        }
    }

    /// How its records are on the disk.
    pub(crate) fn layout(&self) -> crate::one_path::Layout {
        crate::one_path::Layout { organization: self.organization, largest: self.largest }
    }

    /// [MF] Before OPEN: whether others can write the file while it is open and writes ([`OnePath::writes_with_others`](crate::one_path::OnePath)), how
    /// it locks its records, none if it does not, what is decided at the points of locks, and what it has with other runs which can write it too.
    pub(crate) fn with_others(&mut self, writes_with_others: bool, locks: Option<RecordLocks>, policy: cobaltite_rules::unspecified::Policy, runs: Option<Rc<RunRecords>>) {
        (self.writes_with_others, self.locks, self.policy, self.runs) = (writes_with_others, locks, policy, runs);
    }

    /// [MF] See [`Held::has_locks`](crate::one_path::Held::has_locks).
    pub(crate) fn has_locks(&self, name: &str, locks: &[RecordLocks]) -> Result<(), String> {
        self.open.as_ref().and_then(|o| o.held.as_ref()).map_or(Ok(()), |held| held.has_locks(name, locks))
    }

    // -- locks for records ---------------------------------------------------

    /// [MF] The next READs have this phrase for locks.
    pub(crate) fn with_phrase(&mut self, phrase: ReadLock) {
        self.phrase = phrase;
    }

    /// [MF] Whether the next OPEN has REVERSED: "the file is positioned at its end", and READ gives the last record first (HRLHLHPDFA07).
    pub(crate) fn reversed(&mut self, is_reversed: bool) {
        self.opens_reversed = is_reversed;
    }

    /// Whether the OPEN which is under way has it.
    pub(crate) fn opens_reversed(&self) -> bool {
        self.opens_reversed
    }

    /// [MF] Before a READ of a file opened REVERSED: goes to the record before the one which was read last. A part of a record at the end has no place
    /// in the pages: UFI066.
    fn step_back(&mut self) -> io::Result<()> {
        let size = self.largest as u64;
        let Some(open) = self.open.as_mut().filter(|o| !o.at_end) else { return Ok(()) };
        let (Some(before), Stream::Reader(r)) = (open.reversed.filter(|n| *n > 0), &mut open.stream) else { return Ok(()) };
        if before % size != 0 {
            let decided = crate::running::decide("UFI066", &self.policy).noted();
            self.stopped = decided.err().map(|r| Stopped::Unknown(r, "which was opened REVERSED and ends with a part of a record"));
            return Ok(());
        }
        r.seek(SeekFrom::Start(before - size)).map(drop)
    }

    /// After a READ or REWRITE: why it is refused, whatever status it gave: it is not known whether another file has locked the record, UFI035 and
    /// UFI036, or the READ would wait for ever. Nothing was changed.
    pub(crate) fn refused_change(&mut self, name: &str, statement: &str) -> Option<String> {
        self.stopped.take().map(|why| why.told(name, statement))
    }

    /// [MF] After an I/O: where it failed, no page tells whether the lock of a file which locks one record is still there.
    pub(crate) fn ended(&mut self, status: Status) {
        if status[0] != b'0' && self.locks.is_some_and(|l| !l.is_multiple) {
            self.on_locks(|table, id| table.doubt_own(id, Doubt::Failed));
            // If it cannot be told the other runs find the record locked, as before.
            let _ = self.publish(None);
        }
    }

    /// [MF] COMMIT and ROLLBACK: it has no record locked any more (HRLHLHPDF808, HRLHLHPDFB06).
    pub(crate) fn free_locks(&mut self) {
        self.on_locks(|table, id| table.free_all(id));
        let _ = self.publish(None);
    }

    /// [MF] UNLOCK, as [`KeyedFile::unlock`](crate::keyed::KeyedFile::unlock).
    pub(crate) fn unlock(&mut self) {
        self.on_locks(|table, id| {
            table.free_all(id);
            table.doubt_others(id, Doubt::Unlocked);
        });
        let _ = self.publish(None);
    }

    /// Tells other runs which records this run has locked now, see [`Held::publish`](crate::one_path::Held::publish).
    fn publish(&self, at: Option<u64>) -> io::Result<()> {
        self.open.as_ref().and_then(|o| o.held.as_ref()).filter(|_| self.locks.is_some()).map_or(Ok(()), |held| held.publish(at))
    }

    fn on_locks(&self, work: impl FnOnce(&mut Table, u64)) {
        if let Some(held) = self.open.as_ref().and_then(|o| o.held.as_ref()).filter(|_| self.locks.is_some()) {
            work(&mut held.together().locks.borrow_mut(), held.id());
        }
    }

    /// The mode of a file which can be read.
    fn mode_of_reading(&self) -> OpenMode {
        match self.open {
            Some(Open { stream: Stream::Both(_), .. }) => OpenMode::Both,
            _ => OpenMode::Input,
        }
    }

    /// Who else has locked the record which starts there. Where that is not known the statement is refused.
    fn locked_by(&mut self, at: u64) -> io::Result<LockedBy> {
        let Some(held) = self.open.as_ref().and_then(|o| o.held.as_ref()).filter(|_| self.locks.is_some()) else { return Ok(LockedBy::Nobody) };
        crate::running::with_policy(&self.policy, |p| held.is_locked(at, p))
    }

    /// Before a READ of a file which other runs can write: while this is there none of them does, or, where the record can be locked, looks at it.
    fn turn_to_read(&self) -> io::Result<Option<Vec<Turn>>> {
        let (Some(runs), Some(open)) = (&self.runs, self.open.as_ref().filter(|o| !o.at_end)) else { return Ok(None) };
        match &open.stream {
            Stream::Both(_) => self.turns(runs, true).map(Some),
            Stream::Reader(r) | Stream::Lines(r) => {
                // What is in the buffer is whole, and as good as on the disk while no run is there which replaces records. A character of a line can take two bytes.
                let is_in_buffer = open.reversed.is_none() && r.buffer().len() > 2 * self.largest + FILE_HEADER;
                if is_in_buffer && open.quiet.is_some() && open.quiet == Some(runs.changes()?) { Ok(None) } else { self.turns(runs, false).map(Some) }
            }
            _ => Ok(None),
        }
    }

    /// The gate for `runs`, and those of the other names by which this run has the file, see [`Held::turns`](crate::one_path::Held::turns).
    fn turns(&self, runs: &Rc<RunRecords>, is_alone: bool) -> io::Result<Vec<Turn>> {
        match self.open.as_ref().and_then(|o| o.held.as_ref()) {
            Some(held) => held.turns(is_alone),
            None => Ok(vec![runs.turn(is_alone)?]),
        }
    }

    /// Before a READ: records which others have replaced are read anew, not from the buffer. Gives where the record starts if it can be locked.
    /// `has_turn`: what [`SequentialFile::turn_to_read`] gave is there; without it the buffer was good and is read.
    fn before_reading(&mut self, has_turn: bool) -> io::Result<Option<u64>> {
        let Some(open) = self.open.as_mut().filter(|o| !o.at_end) else { return Ok(None) };
        let Some(together) = open.held.as_ref().map(|h| h.together()) else { return Ok(None) };
        let replaced = together.replaced.get();
        let mut is_old = open.replaced != replaced;
        open.replaced = replaced;
        if let Stream::Reader(r) | Stream::Lines(r) = &mut open.stream {
            if let Some(runs) = self.runs.as_ref().filter(|_| has_turn) {
                let changes = runs.changes()?;
                if open.quiet != Some(changes) {
                    is_old = true;
                    open.quiet = (!runs.others(Area::Replaces)?).then_some(changes);
                }
            }
            if is_old {
                let at = r.stream_position()?;
                r.seek(SeekFrom::Start(at))?;
            }
        }
        match &mut open.stream {
            Stream::Both(f) if self.locks.is_some() => f.stream_position().map(Some),
            // It locks nothing itself.
            Stream::Reader(r) if self.locks.is_some() && (!together.locks.borrow().is_empty() || self.runs.is_some() && open.quiet.is_none()) => r.stream_position().map(Some),
            _ => Ok(None),
        }
    }

    /// After a READ of the record which starts at `at`: whether it has the status 9/068 instead of its own. Then the position stays at it ("the file
    /// position indicator is left unchanged", lrpdfb of Server Express 2.0; HRLHLHPDFB03), and the area has it (BKFHFHSHAFS010).
    fn after_reading(&mut self, at: Option<u64>, status: Status) -> Status {
        let Some(locks) = self.locks else { return status };
        if status[0] != b'0' {
            self.ended(status);
            return status;
        }
        let Some(at) = at else { return status };
        let (mode, phrase) = (self.mode_of_reading(), self.phrase);
        let by = if locks.looks(mode, phrase) { self.locked_by(at) } else { Ok(LockedBy::Nobody) };
        let Ok(by) = by else {
            self.ended(FAILED);
            return FAILED;
        };
        if !matches!(by, LockedBy::Nobody) {
            let open = self.open.as_mut().expect("is open");
            open.last_read = None;
            let back = match &mut open.stream {
                Stream::Both(f) => f.seek(SeekFrom::Start(at)),
                Stream::Reader(r) => r.seek(SeekFrom::Start(at)),
                _ => Ok(at),
            };
            let waits = match phrase {
                ReadLock::Wait => Some(true),
                _ => locks.retries.then_some(false),
            };
            match by {
                LockedBy::Unknown(r, is_other_run) => self.stopped = Some(Stopped::Lock(r, is_other_run)),
                // "until no lock is found" (HRFLRHEXFH1T): the other run can free it.
                LockedBy::Run if waits.is_some() && back.is_ok() => {
                    self.is_waiting = true;
                    return RECORD_LOCKED;
                }
                _ => self.stopped = waits.map(Stopped::Waits),
            }
            self.ended(RECORD_LOCKED);
            return if back.is_ok() { RECORD_LOCKED } else { FAILED };
        }
        self.open.as_mut().expect("is open").record_at = Some(at);
        if mode != OpenMode::Both {
            return status;
        }
        let lock = locks.by_read(mode, phrase);
        self.on_locks(|table, id| {
            if !locks.is_multiple {
                table.free_all(id);
            }
            if let Some(doubt) = lock {
                table.lock(&at.to_be_bytes(), id, doubt);
            }
        });
        if self.publish(if locks.is_multiple { Some(at) } else { None }).is_ok() {
            return status;
        }
        self.ended(FAILED);
        FAILED
    }

    /// After a REWRITE: a file which locks one record has none any more, and WRITELOCK locks it in one which locks several.
    fn after_rewriting(&mut self, status: Status) -> Status {
        self.ended(status);
        let Some(open) = self.open.as_ref().filter(|_| status[0] == b'0') else { return status };
        let Some(held) = &open.held else { return status };
        let together = held.together();
        together.replaced.set(together.replaced.get() + 1);
        let published = match (self.locks, open.record_at) {
            (Some(locks), _) if !locks.is_multiple => {
                together.locks.borrow_mut().free_all(held.id());
                held.publish(None)
            }
            (Some(locks), Some(at)) if locks.on_write => {
                together.locks.borrow_mut().lock(&at.to_be_bytes(), held.id(), None);
                held.publish(Some(at))
            }
            _ => Ok(()),
        };
        if published.is_err() { FAILED } else { status }
    }

    /// It is open, but not there.
    pub fn is_missing(&self) -> bool {
        matches!(self.open, Some(Open { stream: Stream::Missing | Stream::Uncreated, .. }))
    }

    pub fn organization(&self) -> Organization {
        self.organization
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// OPEN on a device of Micro Focus, which [`device_refused`] allows for this file and mode: CON is the standard
    /// input or output by the mode.
    pub fn open_device(&mut self, device: Device, mode: OpenMode) -> Status {
        if self.open.is_some() {
            return *b"41";
        }
        let device = match (device, mode) {
            (Device::Pipe(_), _) => unreachable!("a pipe is opened by open_pipe"),
            (Device::Console, OpenMode::Input) => Device::Input,
            (Device::Console, _) => Device::Output,
            (device, _) => device,
        };
        let mut stream = match device {
            Device::Input => Stream::Reader(BufReader::new(Handle::device(false))),
            _ => Stream::Writer(BufWriter::new(Handle::device(device == Device::Null))),
        };
        if let (Organization::LineAdvancing, Stream::Writer(w)) = (self.organization, &mut stream) {
            if w.write_all(b"\r").is_err() {
                return FAILED;
            }
        }
        self.device = Some(device);
        self.open = Some(Open { is_new: mode != OpenMode::Extend, ..Open::new(stream) });
        self.openings += 1;
        OK
    }

    /// OPEN of the file `name` on a pipe of Micro Focus, in a mode which [`Pipe::refused_mode`] and [`device_refused`] allow
    /// for it; or why the process cannot be started.
    pub fn open_pipe(&mut self, name: &str, pipe: &Pipe, policy: &cobaltite_rules::unspecified::Policy) -> Result<Status, String> {
        self.forget_broken();
        if self.open.is_some() {
            return Ok(*b"41");
        }
        // As a file of a printer, which OPEN I-O is not for.
        if pipe.way == Way::Both && !matches!(self.organization, Organization::Lines | Organization::Fixed) {
            return Ok(*b"37");
        }
        let handle = Handle::Process(Process::start(name, pipe, policy)?);
        let mut stream = match pipe.way {
            Way::Input => Stream::Reader(BufReader::new(handle)),
            Way::Output => Stream::Writer(BufWriter::new(handle)),
            Way::Both => Stream::TwoWay(BufReader::new(handle)),
        };
        if let (Organization::LineAdvancing, Stream::Writer(w)) = (self.organization, &mut stream) {
            // It stays in the buffer until the first record.
            if w.write_all(b"\r").is_err() {
                return Ok(FAILED);
            }
        }
        self.device = None;
        self.open = Some(Open::new(stream));
        Ok(OK)
    }

    /// Whether it is open on a pipe of Micro Focus.
    pub fn is_on_pipe(&mut self) -> bool {
        self.open.as_mut().is_some_and(|o| o.process().is_some())
    }

    /// The program whose OPEN started the command of the pipe on which it is open.
    pub(crate) fn opener(&mut self) -> Option<usize> {
        self.open.as_mut().and_then(Open::process).map(|p| p.opener)
    }

    /// After an operation: why the run is refused at it, which no status tells.
    pub fn take_refusal(&mut self) -> Option<String> {
        self.refusal.take().or_else(|| self.open.as_mut().and_then(Open::process).and_then(Process::take_refusal))
    }

    /// After CLOSE: what the command of a pipe wrote to the standard output and the standard error, where the run keeps it
    /// ([`crate::pipes::keep_output`]).
    pub fn take_kept(&mut self) -> Vec<(Device, Vec<u8>)> {
        std::mem::take(&mut self.kept)
    }

    /// Before OPEN: what the messages about it name.
    pub fn named(&mut self, name: &str, path: &Path) {
        if self.open.is_none() {
            self.called = Some((name.into(), path.into()));
        }
    }

    /// After CLOSE: the warning that it could not write what WRITE had left in the buffer ("the modifications may be buffered internally",
    /// WRITETHRU, fhcnfg of Server Express 2.0; HRFLRHEXFH26 says the same), once in the run for each file and path. The WRITE of those records had 00, and which of them are in the
    /// file is not known. `warnUnwritten` in `CobolFile.java` has the same text. See also [`KeyedFile::take_unsaved`](crate::keyed::KeyedFile::take_unsaved).
    pub fn take_unsaved(&mut self) -> Option<String> {
        self.unsaved.take()
    }

    fn not_written(&mut self, why: &io::Error) {
        let Some((name, path)) = &self.called else { return };
        let text = format!("warning: the end of the file {name} ({}) could not be written, so records may be missing in it although their WRITE was successful: ", path.display());
        if crate::keyed::is_told_first(&text) {
            self.unsaved = Some(format!("{text}{why}\n"));
        }
    }

    /// Before OPEN: a file whose process has ended too early, as a WRITE told by 9/042, is not open any more: "trap the
    /// error status of the write, then open the file again" (HRERRHRERR18).
    pub fn forget_broken(&mut self) {
        if self.open.as_mut().and_then(Open::process).is_some_and(|p| p.is_broken) {
            let _ = self.close();
        }
    }

    /// After something was written: a pipe has it at once, and a broken one is told by its status.
    /// `printer`: where that was before it.
    fn after_writing(&mut self, done: Status, printer: Option<Printer>) -> Status {
        let Some(open) = self.open.as_mut() else { return done };
        if open.process().is_none() {
            // Those who extend the file too do not get their records into this one.
            let done = match &mut open.stream {
                Stream::Writer(w) if self.writes_with_others && done == OK => self.rules.status(w.flush()),
                _ => done,
            };
            let status = self.through(done);
            // Of what was taken back nothing was printed.
            if let (true, DISK_FULL | FAILED, Some(_), Some(open), Some(printer)) = (self.puts_through, status, self.length_on_disk, &mut self.open, printer) {
                (open.in_line, open.page, open.line, open.is_above, open.is_new, open.is_at_top) = printer;
            }
            self.ended(status);
            return status;
        }
        let done = match &mut open.stream {
            Stream::Writer(w) if done == OK => self.rules.status(w.flush()),
            _ => done,
        };
        if open.process().is_some_and(|p| p.is_broken) { BROKEN_PIPE } else { done }
    }

    /// Where the printer is now.
    fn printer(&self) -> Option<Printer> {
        self.open.as_ref().map(|o| (o.in_line, o.page, o.line, o.is_above, o.is_new, o.is_at_top))
    }

    /// WRITE to a two-way pipe.
    fn write_two_way(&mut self, record: &[u8], advance: Option<(Advance, bool)>) -> Status {
        let record = self.as_written(record).into_owned();
        let (is_lines, of_micro_focus) = (self.organization == Organization::Lines, self.rules.lines_of_micro_focus);
        let Some(Open { stream: Stream::TwoWay(r), .. }) = &mut self.open else { return *b"48" };
        let end = record.iter().rposition(|b| *b != b' ').map_or(0, |i| i + 1);
        if is_lines && record[..end] == [0x1A] {
            if let Handle::Process(p) = r.get_mut() {
                self.refusal = p.end_input().err();
            }
            return OK;
        }
        let bytes = match (is_lines, of_micro_focus, self.rules.windows) {
            (false, ..) => record,
            (true, true, None) => return NO_PLATFORM,
            (true, true, Some(windows)) => {
                if let Err(why) = check_advance(self.called.as_ref(), advance, windows, &self.policy) {
                    self.refusal = Some(why);
                    return OK;
                }
                advanced_line(&record, windows, advance)
            }
            (true, false, _) => [&record[..end], b"\n"].concat(),
        };
        self.rules.status(r.get_mut().write_all(&bytes))
    }

    /// CLOSE of a file on a pipe.
    fn end_process(&mut self, mut open: Open) -> Status {
        let broken = open.process().is_some_and(|p| p.is_broken);
        let mut ended = Ok(());
        if let Stream::Writer(w) = &mut open.stream {
            if !broken {
                let line = if open.in_line { w.write_all(b"\n") } else { Ok(()) };
                ended = line.and_then(|_| w.flush());
            }
        }
        // Only the end of a line was left, which a command that has ended does not need.
        let ended = match ended {
            Err(e) if e.kind() == ErrorKind::BrokenPipe => Ok(()),
            other => other,
        };
        let handle = match open.stream {
            // What a broken pipe did not take is not written any more.
            Stream::Writer(w) => w.into_parts().0,
            Stream::Reader(r) | Stream::Lines(r) | Stream::TwoWay(r) => r.into_inner(),
            Stream::Both(_) | Stream::Missing | Stream::Uncreated | Stream::Directory => unreachable!("is not on a pipe"),
        };
        let Handle::Process(process) = handle else { unreachable!("is on a pipe") };
        match process.end(open.at_end) {
            Ok(done) => {
                self.refusal = done.refusal;
                let [output, errors] = done.written;
                self.kept.extend([(Device::Output, output), (Device::Error, errors)].into_iter().filter(|(_, bytes)| !bytes.is_empty()));
                self.rules.status(ended)
            }
            Err(_) => FAILED,
        }
    }

    /// Before READ: whether the file is open on the standard input and has nothing of it left to read, with which of
    /// its openings this is and whether it is line sequential (or a printer), whose records are lines.
    pub fn waits_for_input(&self) -> Option<(u64, bool)> {
        let lines = matches!(self.organization, Organization::Lines | Organization::Print | Organization::LineAdvancing);
        match &self.open {
            Some(Open { stream: Stream::Reader(r), at_end: false, .. }) if self.device == Some(Device::Input) && r.buffer().is_empty() => Some((self.openings, lines)),
            _ => None,
        }
    }

    /// What the next READ of a file on the standard input takes in place of what the input has: for
    /// `command_line_accept` (HRRTRHRTCF0R), the command line.
    pub fn give(&mut self, bytes: &[u8]) {
        if let Some(Open { stream: Stream::Reader(r), .. }) = &mut self.open {
            if let Handle::Device { given, .. } = r.get_mut() {
                given.extend(bytes.iter().copied());
            }
        }
    }

    /// Before READ of a file on the standard input: the next record from `input`, as it comes, which is a line for
    /// line sequential files and printers, and so many bytes as the longest record has for others.
    pub fn feed(&mut self, input: &mut dyn BufRead) -> io::Result<()> {
        let lines = matches!(self.organization, Organization::Lines | Organization::Print | Organization::LineAdvancing);
        let Some(Open { stream: Stream::Reader(r), at_end: false, .. }) = &mut self.open else { return Ok(()) };
        if self.device != Some(Device::Input) || !r.buffer().is_empty() {
            return Ok(());
        }
        let mut bytes = Vec::new();
        if lines {
            input.read_until(b'\n', &mut bytes)?;
        } else {
            input.take(self.largest as u64).read_to_end(&mut bytes)?;
        }
        if let Handle::Device { given, .. } = r.get_mut() {
            given.extend(bytes);
        }
        Ok(())
    }

    /// After an operation on a file which was opened on a device: the device, and what was written to it since.
    pub fn take_output(&mut self) -> Option<(Device, Vec<u8>)> {
        let device = self.device.clone()?;
        let mut bytes = std::mem::take(&mut self.left);
        if let Some(Open { stream: Stream::Writer(w), .. }) = &mut self.open {
            // It only moves the bytes to the device.
            let _ = w.flush();
            if let Handle::Device { written, .. } = w.get_mut() {
                bytes.append(written);
            }
        }
        Some((device, bytes))
    }

    pub fn open(&mut self, path: &Path, mode: OpenMode) -> Status {
        let was_open = self.is_open();
        if !was_open {
            self.length_on_disk = None;
        }
        let done = self.open_here(path, mode);
        let put = if was_open || mode == OpenMode::Input { done } else { self.through(done) };
        if put != done {
            self.open = None;
        }
        if !self.is_open() || self.is_missing() {
            self.runs = None;
        }
        put
    }

    fn open_here(&mut self, path: &Path, mode: OpenMode) -> Status {
        self.forget_broken();
        if self.open.is_some() {
            return *b"41";
        }
        self.device = None;
        let is_reversed = std::mem::take(&mut self.opens_reversed);
        if path.as_os_str().is_empty() {
            return without_name(&self.rules);
        }
        let is_optional = self.makes(mode);
        let mut is_missing = is_optional && matches!(path.try_exists(), Ok(false));
        if is_missing && mode == OpenMode::Input {
            self.open = Some(Open::new(Stream::Missing));
            return WAS_MISSING;
        }
        if path.is_dir() {
            if mode == OpenMode::Input && self.rules.has_gnucobol_statuses {
                self.open = Some(Open::new(Stream::Directory));
                return OK;
            }
            return self.rules.is_folder(mode);
        }
        let rewrites_lines = mode == OpenMode::Both
            && self.organization == Organization::Lines
            && (self.rules.has_gnucobol_statuses || self.rules.lines_of_micro_focus);
        // GnuCOBOL does not create it.
        if is_missing && rewrites_lines && self.rules.has_gnucobol_statuses {
            self.open = Some(Open::new(Stream::Uncreated));
            return WAS_MISSING;
        }
        let mut options = OpenOptions::new();
        let file = match mode {
            OpenMode::Input => options.read(true),
            OpenMode::Output => options.write(true).create(true).truncate(true),
            OpenMode::Both => options.read(true).write(true).create(is_missing),
            // Of several runs only one makes it, and writes the header.
            OpenMode::Extend if self.writes_with_others => options.append(true).create_new(is_missing),
            OpenMode::Extend => options.append(true).create(is_missing),
        };
        let opened = match file.open(path) {
            Err(e) if is_missing && self.writes_with_others && mode == OpenMode::Extend && e.kind() == ErrorKind::AlreadyExists => {
                is_missing = false;
                OpenOptions::new().append(true).open(path)
            }
            opened => opened,
        };
        let mut file = match opened {
            Ok(f) => f,
            Err(e) if is_missing && mode == OpenMode::Both && self.rules.has_gnucobol_statuses && e.kind() == ErrorKind::NotFound => {
                self.open = Some(Open::new(Stream::Uncreated));
                return WAS_MISSING;
            }
            Err(e) => return self.rules.not_opened(&e, mode, is_missing),
        };
        if self.organization == Organization::Counted {
            // Only the first record tells whether it is a file of this kind.
            let mut header = [0; 2];
            let first = match mode {
                OpenMode::Output => None,
                _ => File::open(path).ok().filter(|f| matches!(fill(&mut &*f, &mut header), Ok(2))),
            };
            if first.is_some() && u16::from_be_bytes(header) as usize > self.largest {
                return DOES_NOT_FIT;
            }
        }
        let reversed = match is_reversed.then(|| file.metadata()) {
            None => None,
            Some(Ok(m)) => Some(m.len()),
            Some(Err(_)) => return FAILED,
        };
        let mut headed = Headed::of(self.largest);
        if self.organization == Organization::Headed {
            if mode == OpenMode::Output || is_missing {
                let header = headed.file_header(self.largest, self.smallest);
                if let Err(e) = file.write_all(&header) {
                    return self.rules.status(Err(e));
                }
            } else {
                let mut header = [0; FILE_HEADER];
                let read = match mode {
                    // That one is only for writing. Another run which has just made it may be about to write the header.
                    OpenMode::Extend => {
                        let mut tries = if self.writes_with_others { crate::run_lock::TRIES } else { 1 };
                        loop {
                            tries -= 1;
                            match File::open(path).and_then(|mut f| fill(&mut f, &mut header)) {
                                Ok(n) if n < FILE_HEADER && tries > 0 => std::thread::sleep(crate::run_lock::PAUSE),
                                read => break read,
                            }
                        }
                    }
                    _ => fill(&mut file, &mut header),
                };
                let fits = |longest: usize| match mode {
                    OpenMode::Extend => longest == self.largest,
                    _ => longest <= self.largest,
                };
                match (read, Headed::from_file_header(&header)) {
                    (Err(_), _) => return FAILED,
                    (Ok(FILE_HEADER), Some((h, longest))) if fits(longest) => headed = h,
                    _ => return DOES_NOT_FIT,
                }
            }
        }
        let to_read = |file| match self.runs.clone() {
            Some(runs) => BufReader::new(Handle::Shared { file, runs }),
            None => BufReader::new(Handle::File(file)),
        };
        let mut stream = match mode {
            OpenMode::Input => Stream::Reader(to_read(file)),
            OpenMode::Extend if self.writes_with_others => Stream::Writer(BufWriter::new(Handle::Whole { file, record: Vec::new(), runs: self.runs.clone() })),
            OpenMode::Output | OpenMode::Extend => Stream::Writer(BufWriter::new(Handle::File(file))),
            OpenMode::Both if rewrites_lines => Stream::Lines(to_read(file)),
            // Records are replaced in place, which lines cannot be but by GnuCOBOL and Micro Focus.
            OpenMode::Both if matches!(self.organization, Organization::Lines | Organization::Print | Organization::LineAdvancing) => return *b"37",
            OpenMode::Both => Stream::Both(file),
        };
        if let (Organization::LineAdvancing, Stream::Writer(w)) = (self.organization, &mut stream) {
            if w.write_all(b"\r").is_err() {
                return FAILED;
            }
        }
        // Reports go on with a page of their own.
        self.open = Some(Open { is_new: mode != OpenMode::Extend, headed, reversed, ..Open::new(stream) });
        // GnuCOBOL says it for new files with lines as well.
        let tells = mode != OpenMode::Output || self.organization == Organization::Lines && self.rules.has_gnucobol_statuses;
        if is_missing && tells { WAS_MISSING } else { OK }
    }

    pub fn close(&mut self) -> Status {
        let Some(mut open) = self.open.take() else { return *b"42" };
        self.runs = None;
        if open.process().is_some() {
            return self.end_process(open);
        }
        let Stream::Writer(w) = &mut open.stream else { return OK };
        let ended = if open.in_line { w.write_all(b"\n") } else { Ok(()) };
        let flushed = ended.and_then(|_| w.flush());
        if let Handle::Device { written, .. } = w.get_mut() {
            self.left.append(written);
        } else if let Err(why) = &flushed {
            self.not_written(why);
        }
        self.rules.status(flushed)
    }

    /// Reads the next record into `record`, with spaces after it. Also gives
    /// the length it has in the file. [MF] A READ which waits for a lock of another run (WITH WAIT, HRLHLHPDFB03; RETRYLOCK, HRCDRHCDIR5P) reads the record
    /// anew when it is free, and lets the others work between.
    pub fn read(&mut self, record: &mut [u8]) -> (Status, usize) {
        let mut pause = Pause::new();
        loop {
            let done = self.read_once(record);
            if !std::mem::take(&mut self.is_waiting) {
                return done;
            }
            pause.wait();
        }
    }

    fn read_once(&mut self, record: &mut [u8]) -> (Status, usize) {
        let Ok(turn) = self.turn_to_read() else { return (FAILED, 0) };
        if self.step_back().is_err() || self.stopped.is_some() {
            return (FAILED, 0);
        }
        let Ok(at) = self.before_reading(turn.is_some()) else { return (FAILED, 0) };
        let (status, length) = self.read_converted(record);
        let status = self.after_reading(at, status);
        if let Some(before) = self.open.as_mut().and_then(|o| o.reversed.as_mut()).filter(|_| status[0] == b'0') {
            *before = before.saturating_sub(self.largest as u64);
        }
        (status, length)
    }

    fn read_converted(&mut self, record: &mut [u8]) -> (Status, usize) {
        let mut length = 0;
        // Text is read as ASCII, and converted after (8.11.1 of prnals). The bytes which are not
        // read come back as they were, as the tables are the inverse of each other.
        if self.is_converted() {
            let mut ascii = charset::to_ascii_bytes(record);
            let status = self.read_record(&mut ascii, &mut length);
            record.copy_from_slice(&charset::from_ascii_bytes(&ascii));
            return (status, length);
        }
        let status = self.read_record(record, &mut length);
        (status, length)
    }

    fn read_record(&mut self, record: &mut [u8], length: &mut usize) -> Status {
        let Some(open) = &mut self.open else { return *b"47" };
        open.last_read = None;
        open.record_at = None;
        open.line_at = None;
        let reader: &mut dyn Read = match &mut open.stream {
            Stream::Writer(_) => return *b"47",
            _ if open.at_end => return *b"46",
            _ if open.reversed == Some(0) => {
                open.at_end = true;
                return AT_END;
            }
            Stream::Missing | Stream::Uncreated => {
                open.at_end = true;
                return AT_END;
            }
            // Lines end at once.
            Stream::Directory if matches!(self.organization, Organization::Lines | Organization::Print | Organization::LineAdvancing) => {
                open.at_end = true;
                return AT_END;
            }
            Stream::Directory => return FAILED,
            Stream::Lines(r) | Stream::Reader(r) | Stream::TwoWay(r) if self.rules.lines_of_micro_focus && self.organization == Organization::Lines => {
                let Ok(start) = r.stream_position() else { return FAILED };
                let Some(windows) = self.rules.windows else { return NO_PLATFORM };
                return match line_of_micro_focus(r, record, length, windows, self.rules.cuts_longer) {
                    Ok(None) => {
                        open.at_end = true;
                        AT_END
                    }
                    Ok(Some(Ok(on_disk))) => {
                        open.line_at = Some((start, on_disk));
                        OK
                    }
                    Ok(Some(Err(not_known))) => not_known,
                    Err(_) => FAILED,
                };
            }
            Stream::Lines(r) => {
                // What REWRITE can replace.
                let before = r.stream_position();
                let status = match line(r, record, length) {
                    Ok(Some(OK)) if record.iter().any(|b| is_control(*b)) => HAS_CONTROL,
                    Ok(Some(s)) => s,
                    Ok(None) => {
                        open.at_end = true;
                        return AT_END;
                    }
                    Err(_) => return FAILED,
                };
                match (before, r.stream_position()) {
                    (Ok(before), Ok(after)) => open.last_read = Some((after - before) as usize),
                    _ => return FAILED,
                }
                return status;
            }
            Stream::Reader(r) | Stream::TwoWay(r) if matches!(self.organization, Organization::Lines | Organization::Print | Organization::LineAdvancing) => {
                return match line(r, record, length) {
                    Ok(Some(OK)) if self.rules.has_gnucobol_statuses && record.iter().any(|b| is_control(*b)) => HAS_CONTROL,
                    Ok(Some(s)) => s,
                    Ok(None) => {
                        open.at_end = true;
                        AT_END
                    }
                    Err(_) => FAILED,
                }
            }
            Stream::Reader(r) | Stream::TwoWay(r) => r,
            Stream::Both(f) => f,
        };
        if matches!(self.organization, Organization::Varying | Organization::Counted) {
            let more = if self.organization == Organization::Varying { 4 } else { 0 };
            let mut header = [0; 4];
            let size = match fill(reader, &mut header) {
                Ok(0) => {
                    open.at_end = true;
                    return AT_END;
                }
                Ok(4) if header[2..] == [0, 0] => (u16::from_be_bytes([header[0], header[1]]) as usize).checked_sub(more),
                _ => None,
            };
            let Some(size) = size else { return if self.rules.has_gnucobol_statuses { DOES_NOT_FIT } else { FAILED } };
            let mut all = vec![0; size];
            if !matches!(fill(reader, &mut all), Ok(n) if n == size) {
                return FAILED;
            }
            let n = size.min(record.len());
            record[..n].copy_from_slice(&all[..n]);
            if !self.rules.keeps_rest_of_area {
                record[n..].fill(charset::local(b' '));
            }
            open.last_read = Some(size);
            *length = size;
            let is_wrong = match self.fits {
                Some((from, to)) => size < from || size > to,
                None => n < size,
            };
            return if is_wrong { WRONG_LENGTH } else { OK };
        }
        if self.organization == Organization::Headed {
            let mut header = vec![0; open.headed.header_size()];
            let size = match fill(reader, &mut header) {
                Ok(0) => {
                    open.at_end = true;
                    return AT_END;
                }
                Ok(n) if n == header.len() => open.headed.length(&header),
                _ => None,
            };
            let Some(size) = size.filter(|n| *n <= record.len()) else { return FAILED };
            let mut padding = [0; 8];
            let padding = &mut padding[..open.headed.padding(size)];
            let is_whole = matches!(fill(reader, &mut record[..size]), Ok(n) if n == size)
                && matches!(fill(reader, padding), Ok(n) if n == padding.len());
            if !is_whole {
                return FAILED;
            }
            if !self.rules.keeps_rest_of_area {
                record[size..].fill(charset::local(b' '));
            }
            open.last_read = Some(size);
            *length = size;
            return OK;
        }
        let Ok(n) = fill(reader, record) else { return FAILED };
        *length = n;
        if n == 0 {
            open.at_end = true;
            return AT_END;
        }
        open.last_read = Some(n);
        if n < record.len() && !self.rules.keeps_rest_of_area {
            record[n..].fill(charset::local(b' '));
        }
        if n < record.len() && self.rules.has_micro_focus_statuses {
            // The READ was unsuccessful, but not an end of the file: the next one is 46 (HRLHLPDF613U908).
            open.last_read = None;
            open.at_end = true;
            return PART_RECORD;
        }
        if n < record.len() && !self.rules.has_gnucobol_statuses { WRONG_LENGTH } else { OK }
    }

    /// With `CHARSET"EBCDIC"`, records of text files and printers are written in ASCII (8.11.1
    /// of prnals), and read in it.
    fn is_converted(&self) -> bool {
        charset::ebcdic() && matches!(self.organization, Organization::Lines | Organization::Print | Organization::LineAdvancing)
    }

    /// A record as it is written, see [`SequentialFile::is_converted`].
    fn as_written<'a>(&self, record: &'a [u8]) -> Cow<'a, [u8]> {
        if self.is_converted() { Cow::Owned(charset::to_ascii_bytes(record)) } else { Cow::Borrowed(record) }
    }

    /// `before`: the line is written before advancing, not after.
    pub fn write(&mut self, record: &[u8], advance: Option<(Advance, bool)>) -> Status {
        let printer = self.printer();
        let done = match self.open {
            Some(Open { stream: Stream::TwoWay(_), .. }) => self.write_two_way(record, advance),
            _ => self.write_record(record, advance),
        };
        self.after_writing(done, printer)
    }

    fn write_record(&mut self, record: &[u8], advance: Option<(Advance, bool)>) -> Status {
        let converted = self.as_written(record);
        let record = &*converted;
        let Some(Open { stream: Stream::Writer(w), in_line, area_alone, headed, .. }) = &mut self.open else { return *b"48" };
        let more = if self.organization == Organization::Varying { 4 } else { 0 };
        match self.organization {
            Organization::Fixed => self.rules.status(w.write_all(record)),
            Organization::Varying | Organization::Counted => match u16::try_from(record.len() + more) {
                Ok(n) => self.rules.status(w.write_all(&[n.to_be_bytes(), [0, 0]].concat()).and_then(|_| w.write_all(record))),
                Err(_) => *b"44",
            },
            Organization::Headed if record.len() > self.largest => *b"44",
            Organization::Headed => {
                let mut all = headed.record_header(record.len());
                all.extend(record);
                all.resize(all.len() + headed.padding(record.len()), b' ');
                self.rules.status(w.write_all(&all))
            }
            Organization::Lines if self.rules.has_gnucobol_statuses && record.iter().any(|b| *b < b' ') => NOT_TEXT,
            Organization::Lines if self.rules.lines_of_micro_focus => {
                let Some(windows) = self.rules.windows else { return NO_PLATFORM };
                if let Err(why) = check_advance(self.called.as_ref(), advance, windows, &self.policy) {
                    self.refusal = Some(why);
                    return OK;
                }
                self.rules.status(w.write_all(&advanced_line(record, windows, advance)))
            }
            Organization::Lines => {
                let end = record.iter().rposition(|b| *b != b' ').map_or(0, |i| i + 1);
                self.rules.status(w.write_all(&record[..end]).and_then(|_| w.write_all(b"\n")))
            }
            Organization::Print if advance.is_none() && (self.plain_write == PlainRecord::Alone || *area_alone) => self.rules.status(w.write_all(record)),
            Organization::Print => {
                let (advance, before) = advance.unwrap_or((Advance::Lines(1), false));
                let moved = |w: &mut BufWriter<Handle>| match advance {
                    // Over what is on the line.
                    Advance::Lines(0) => w.write_all(b"\r"),
                    Advance::Lines(n) => (0..n).try_for_each(|_| w.write_all(b"\n")),
                    Advance::Page => w.write_all(b"\x0C"),
                };
                let done = if before {
                    w.write_all(record).and_then(|_| moved(w))
                } else {
                    moved(w).and_then(|_| w.write_all(record))
                };
                *in_line = !before || advance == Advance::Lines(0);
                self.rules.status(done)
            }
            Organization::LineAdvancing => {
                let (advance, before) = advance.unwrap_or((Advance::Lines(1), false));
                let moved = match advance {
                    Advance::Lines(n) => vec![b'\n'; n],
                    Advance::Page => vec![0x0C],
                };
                let end = record.iter().rposition(|b| *b != b' ').map_or(0, |i| i + 1);
                let text = [&record[..end], b"\r"].concat();
                self.rules.status(w.write_all(&if before { [text, moved].concat() } else { [moved, text].concat() }))
            }
        }
    }

    /// For LINAGE, after the file was opened: goes to the first line of a page.
    pub fn start_page(&mut self, page: Page) -> Status {
        let Some(open) = self.open.as_mut().filter(|o| matches!(o.stream, Stream::Writer(_))) else { return *b"48" };
        if !page.is_valid() {
            return WRONG_PAGE;
        }
        (open.page, open.line, open.is_above) = (Some(page), 1, true);
        OK
    }

    /// LINAGE-COUNTER
    pub fn line(&self) -> usize {
        self.open.as_ref().map_or(0, |o| o.line)
    }

    /// Whether a WRITE which advances so goes to the next page of a file with LINAGE. Only then are the values of LINAGE used, for
    /// that page ("LINAGE clause", p. 190 of the Language Reference of 6.4; HRLHLHPDF40E): with ADVANCING PAGE, and where the lines
    /// left on the page are too few.
    pub fn turns_page(&self, advance: Option<(Advance, bool)>) -> bool {
        let Some(Open { stream: Stream::Writer(_), page: Some(page), line, .. }) = &self.open else { return false };
        let (advance, _) = advance.unwrap_or((Advance::Lines(1), false));
        *line > 0 && page.line_after(*line, advance).is_none()
    }

    /// WRITE for a file with LINAGE. `next` is for the page after this one, which is needed if it [`turns_page`](Self::turns_page). If
    /// that is not valid nothing more can be written, or only by some rules.
    pub fn write_on_page(&mut self, record: &[u8], advance: Option<(Advance, bool)>, next: Option<Page>) -> Written {
        let printer = self.printer();
        let written = self.write_line_on_page(record, advance, next);
        Written { status: self.after_writing(written.status, printer), ..written }
    }

    fn write_line_on_page(&mut self, record: &[u8], advance: Option<(Advance, bool)>, next: Option<Page>) -> Written {
        let converted = self.as_written(record);
        let record = &*converted;
        let done = |status| Written { status, at_end_of_page: false };
        let whole = self.rules.pages_have_whole_lines;
        let Some(Open { stream: Stream::Writer(w), in_line, page, line, is_above, .. }) = &mut self.open else {
            return done(*b"48");
        };
        let Some(current) = *page else { return done(FAILED) };
        let (advance, before) = advance.unwrap_or((Advance::Lines(1), whole));
        let is_text = !whole || record.iter().all(|b| *b >= b' ');
        if !is_text && before {
            return done(NOT_TEXT);
        }
        let record = match record.iter().rposition(|b| *b != b' ') {
            _ if !whole => record,
            last => &record[..last.map_or(0, |i| i + 1)],
        };
        let text = |w: &mut BufWriter<Handle>| {
            w.write_all(record)?;
            if whole { w.write_all(b"\n") } else { Ok(()) }
        };
        if std::mem::take(is_above) {
            if let Err(e) = lines(w, current.top) {
                return done(self.rules.status(Err(e)));
            }
        }
        // It was found before that there is no next page.
        if *line == 0 {
            return done(match if before { text(w) } else { Ok(()) } {
                Ok(()) => WRONG_PAGE,
                failed => self.rules.status(failed),
            });
        }
        let to = current.line_after(*line, advance);
        let next = next.filter(|_| to.is_none());
        let mut is_wrong = false;
        // Where a record ends its line itself there is one less to go.
        let mut moved = |w: &mut BufWriter<Handle>| match (to, advance) {
            (Some(to), _) if whole => lines(w, (to - *line).saturating_sub(1)),
            // Over what is on the line.
            (Some(to), _) if to == *line => w.write_all(b"\r"),
            (Some(to), _) => lines(w, to - *line),
            (None, _) => {
                let next = next.expect("the page turns");
                is_wrong = !next.is_valid();
                let rest = current.lines - *line + current.bottom + usize::from(!whole);
                lines(w, rest + if is_wrong { 0 } else { next.top })
            }
        };
        let written = if before {
            text(w).and_then(|_| moved(w))
        } else {
            match moved(w) {
                Ok(()) if is_wrong || !is_text => Ok(()),
                Ok(()) => text(w),
                failed => failed,
            }
        };
        *in_line = !whole && (!before || advance == Advance::Lines(0));
        if is_wrong {
            *line = 0;
            return done(WRONG_PAGE);
        }
        if next.is_some() {
            *page = next;
        }
        *line = to.unwrap_or(1);
        if !is_text {
            return done(NOT_TEXT);
        }
        let is_in_footing = current.footing.is_some_and(|f| *line >= f);
        let at_end_of_page = advance != Advance::Page && (to.is_none() || is_in_footing);
        Written { status: self.rules.status(written), at_end_of_page }
    }

    /// A line of a report: so many after the one before it on the page. Without a
    /// text these are only empty lines. Spaces at the end are left out.
    pub fn print(&mut self, n: usize, text: Option<&[u8]>) -> Status {
        let printer = self.printer();
        let done = self.print_line(n, text);
        self.after_writing(done, printer)
    }

    fn print_line(&mut self, n: usize, text: Option<&[u8]>) -> Status {
        let converted = text.map(|t| self.as_written(t));
        let text = converted.as_deref();
        let whole = self.rules.report_pages_are_lines;
        let Some(Open { stream: Stream::Writer(w), in_line, is_new, is_at_top, .. }) = &mut self.open else { return *b"48" };
        let text = text.map(|t| &t[..t.iter().rposition(|b| *b != b' ').map_or(0, |i| i + 1)]);
        let done = match (whole, text) {
            (true, None) => lines(w, n),
            (true, Some(text)) => lines(w, n.saturating_sub(1)).and_then(|_| w.write_all(text)).and_then(|_| w.write_all(b"\n")),
            (false, text) => {
                // The first line of a page is where the printer is already.
                let moved = lines(w, n.saturating_sub(usize::from(*is_at_top)));
                *in_line = true;
                moved.and_then(|_| w.write_all(text.unwrap_or_default()))
            }
        };
        (*is_new, *is_at_top) = (false, false);
        self.rules.status(done)
    }

    /// The next page for a report. `starts`: only if something was printed yet.
    pub fn print_page(&mut self, starts: bool) -> Status {
        let printer = self.printer();
        let Some(Open { stream: Stream::Writer(w), in_line, is_new, is_at_top, .. }) = &mut self.open else { return *b"48" };
        if starts && *is_new {
            return OK;
        }
        (*in_line, *is_new, *is_at_top) = (false, false, true);
        let done = self.rules.status(w.write_all(b"\x0C"));
        self.after_writing(done, printer)
    }

    /// Whether it is open so that WRITE can add records.
    pub(crate) fn can_write(&self) -> bool {
        matches!(self.open, Some(Open { stream: Stream::Writer(_) | Stream::TwoWay(_), .. }))
    }

    /// The status of a REWRITE for which there is no record, whatever its own length is: the file is not open for it, or
    /// none was read before it.
    pub(crate) fn cannot_rewrite(&self) -> Option<Status> {
        let was_read = match &self.open {
            Some(Open { stream: Stream::TwoWay(_), .. }) => true,
            Some(Open { stream: Stream::Lines(_), line_at, .. }) if self.rules.lines_of_micro_focus => line_at.is_some(),
            Some(Open { stream: Stream::Lines(_) | Stream::Both(_), last_read, .. }) => last_read.is_some(),
            Some(Open { stream: Stream::Uncreated, .. }) => false,
            _ => return Some(*b"49"),
        };
        (!was_read).then_some(*b"43")
    }

    /// Replaces the record which was read last.
    pub fn rewrite(&mut self, record: &[u8]) -> Status {
        let is_both = matches!(self.open, Some(Open { stream: Stream::Both(_), .. }));
        // No other run reads, replaces or locks the record between the look at its lock and the end.
        let turn = self.runs.as_ref().filter(|_| is_both).map(|runs| self.turns(runs, true)).transpose();
        let Ok(_turn) = turn else {
            self.ended(FAILED);
            return FAILED;
        };
        let done = self.rewrite_here(record);
        let done = self.through(done);
        self.after_rewriting(done)
    }

    fn rewrite_here(&mut self, record: &[u8]) -> Status {
        if matches!(self.open, Some(Open { stream: Stream::Uncreated, .. })) {
            return *b"43";
        }
        if let Some(Open { stream: Stream::TwoWay(r), .. }) = &mut self.open {
            if let Handle::Process(p) = r.get_mut() {
                self.refusal = Some(p.refused_rewrite());
            }
            return OK;
        }
        let converted = self.as_written(record);
        let record = &*converted;
        if let Some(Open { stream: Stream::Lines(r), last_read, line_at, .. }) = &mut self.open {
            if self.rules.lines_of_micro_focus {
                return match rewrite_line_of_micro_focus(r, line_at.take(), record, self.rules, &self.policy) {
                    Ok(status) => status,
                    Err(refusal) => {
                        self.stopped = Some(Stopped::ShorterLine(refusal));
                        FAILED
                    }
                };
            }
            return rewrite_line(r, last_read.take(), record, self.rules);
        }
        let Some(Open { stream: Stream::Both(_), last_read, record_at, .. }) = &mut self.open else { return *b"49" };
        let (read, at) = (last_read.take(), *record_at);
        // One which READ did not lock can have been locked by another file since.
        if let Some(at) = at.filter(|_| read == Some(record.len())) {
            match self.locked_by(at) {
                Ok(LockedBy::Nobody) => {}
                Ok(LockedBy::Unknown(r, is_other_run)) => {
                    self.stopped = Some(Stopped::Lock(r, is_other_run));
                    return RECORD_LOCKED;
                }
                Ok(LockedBy::File | LockedBy::Run) => return RECORD_LOCKED,
                Err(_) => return FAILED,
            }
        }
        let Some(Open { stream: Stream::Both(f), headed, .. }) = &mut self.open else { return *b"49" };
        match read {
            None => *b"43",
            Some(n) if n != record.len() => {
                // [MF] 45 by HRLHLPDF613U908 (xvg1742953048987 of 12.0), 44 by gse1742952093956 of 12.0 and fhscod: UFI067.
                if self.rules.has_micro_focus_statuses {
                    let decided = crate::running::decide("UFI067", &self.policy).noted();
                    self.stopped = decided.err().map(|r| Stopped::Unknown(r, "whose length is not that of the record which was read"));
                }
                *b"44"
            }
            Some(n) => {
                let after = match self.organization {
                    Organization::Headed => headed.padding(n) as i64,
                    _ => 0,
                };
                let written = f.seek(SeekFrom::Current(-(n as i64) - after)).and_then(|_| f.write_all(record));
                self.rules.status(written.and_then(|_| f.seek(SeekFrom::Current(after))).map(|_| ()))
            }
        }
    }
}

/// Whether OPTIONAL-FILE makes a file which is not there for an OPEN in this mode: for I-O not one with NOT OPTIONAL.
pub(crate) fn is_made_for_update(mode: OpenMode, is_not_optional: bool) -> bool {
    mode == OpenMode::Extend || mode == OpenMode::Both && !is_not_optional
}

/// As GnuCOBOL does it: the record, without the spaces at its end, replaces the line which was
/// read last, which took `read` bytes with its end; spaces fill the rest of the line. GnuCOBOL
/// takes one of the bytes for the end even if the line was cut, or the last one has no end.
fn rewrite_line(r: &mut BufReader<Handle>, read: Option<usize>, record: &[u8], rules: FileRules) -> Status {
    let Some(read) = read else { return *b"43" };
    let room = read.saturating_sub(1);
    let end = record.iter().rposition(|b| *b != b' ').map_or(0, |i| i + 1);
    if end > room {
        return *b"44";
    }
    if record.iter().any(|b| *b < b' ') {
        // GnuCOBOL goes back to the line, so that it is read again.
        return match r.stream_position().and_then(|after| r.seek(SeekFrom::Start(after - read as u64))) {
            Ok(_) => NOT_TEXT,
            Err(_) => FAILED,
        };
    }
    let mut text = record[..end].to_vec();
    text.resize(room, b' ');
    let mut replaced = || -> io::Result<()> {
        let after = r.stream_position()?;
        r.seek(SeekFrom::Start(after - read as u64))?;
        r.get_mut().write_all(&text)?;
        r.seek(SeekFrom::Start(after)).map(|_| ())
    };
    rules.status(replaced())
}

/// How Micro Focus ends lines: with x"0D0A" on Windows, with x"0A" on UNIX (BKFHFHORGSS005), by the platform of the
/// rules, not by the machine which runs the program. Where the rules do not tell it, lines are not read or written
/// ([`NO_PLATFORM`]).
fn line_end(windows: bool) -> &'static [u8] {
    if windows { b"\r\n" } else { b"\n" }
}

/// How Micro Focus writes a line with its run-time switches N on and T off: without the spaces
/// at its end, and with a NUL before each control character.
fn on_disk(record: &[u8]) -> Vec<u8> {
    let end = record.iter().rposition(|b| *b != b' ').map_or(0, |i| i + 1);
    let mut line = Vec::with_capacity(end);
    for b in &record[..end] {
        if *b < b' ' {
            line.push(0);
        }
        line.push(*b);
    }
    line
}

/// [MF] Whether no page tells the bytes of WRITE BEFORE ADVANCING so many lines to a file which is LINE SEQUENTIAL: for 0 lines, and on
/// Windows for the empty lines of 2 and more. A line ends with x"0D0A" there; the control characters "in addition to the delimiter"
/// (system-reference-2-54 of COBOL for UNIX 5.0) can be x"0D0A" or x"0A", which a file for a printer has (fhorgs).
pub fn is_untold_advance(lines: usize, windows: bool) -> bool {
    lines == 0 || windows && lines > 1
}

/// [MF] BEFORE ADVANCING of a file which is LINE SEQUENTIAL is asked for at the point UFI042 when it happens, as the number of lines
/// can be an item. The other phrases of that point are asked for when the program is lowered.
fn check_advance(called: Option<&(String, PathBuf)>, advance: Option<(Advance, bool)>, windows: bool, policy: &cobaltite_rules::unspecified::Policy) -> Result<(), String> {
    let Some((Advance::Lines(n), true)) = advance else { return Ok(()) };
    if !is_untold_advance(n, windows) {
        return Ok(());
    }
    let name = called.map_or(String::new(), |(name, _)| format!(" {name}"));
    let place = format!("not supported: WRITE BEFORE ADVANCING {n} LINES for the file{name}, which is LINE SEQUENTIAL");
    cobaltite_rules::unspecified::registry().decide("UFI042", policy).noted().map(drop).map_err(|r| r.with(&place))
}

/// [MF] What WRITE writes to a file which is LINE SEQUENTIAL. Without ADVANCING it is as BEFORE ADVANCING 1 LINE, and BEFORE
/// ADVANCING n LINES ends the line and leaves n - 1 empty ones (HRLHLHPDFC0E), for which UFI042 is asked on Windows. The rest, which
/// UFI042 accepted, has the
/// end of a line after every record, and control characters in addition (system-reference-2-54 of COBOL for UNIX 5.0): x"0A" for each
/// line of AFTER, x"0C" for a page, as in a file for a printer (BKFHFHORGS), and none for 0 lines.
fn advanced_line(record: &[u8], windows: bool, advance: Option<(Advance, bool)>) -> Vec<u8> {
    let text = on_disk(record);
    let (advance, before) = advance.unwrap_or((Advance::Lines(1), true));
    let end = line_end(windows);
    let moved = match advance {
        Advance::Lines(n @ 1..) if before => return [text, end.repeat(n)].concat(),
        Advance::Lines(n) => vec![b'\n'; n],
        Advance::Page => vec![0x0C],
    };
    let text = [&text[..], &end[..]].concat();
    if before { [text, moved].concat() } else { [moved, text].concat() }
}

/// How Micro Focus reads a line with its run-time switch N on: the NUL before a control
/// character is taken away, and a tab without one becomes spaces up to the next column after
/// a multiple of 8. Spaces fill the rest of the record. Gives the length of the line on disk,
/// without its end; or what is not known, which is a line longer than the record, but for `cuts_longer`, and any other
/// control character without a NUL.
fn line_of_micro_focus(r: &mut BufReader<Handle>, record: &mut [u8], length: &mut usize, windows: bool, cuts_longer: bool) -> io::Result<Option<Result<usize, Status>>> {
    let (mut n, mut on_disk) = (0, 0);
    let mut put = |b: u8, n: &mut usize| match record.get_mut(*n) {
        Some(at) => {
            *at = b;
            *n += 1;
            Ok(())
        }
        None if cuts_longer => Ok(()),
        None => Err(LONGER_LINE),
    };
    let Some(mut b) = next_byte(r)? else { return Ok(None) };
    loop {
        let done = match b {
            b'\n' => break,
            b'\r' if windows && r.fill_buf()?.first() == Some(&b'\n') => Ok(()),
            0 => match next_byte(r)? {
                Some(c) if c < b' ' => {
                    on_disk += 2;
                    put(c, &mut n)
                }
                _ => Err(LONE_CONTROL),
            },
            b'\t' => {
                on_disk += 1;
                (0..8 - n % 8).try_for_each(|_| put(b' ', &mut n))
            }
            b if b < b' ' => Err(LONE_CONTROL),
            b => {
                on_disk += 1;
                put(b, &mut n)
            }
        };
        if let Err(not_known) = done {
            return Ok(Some(Err(not_known)));
        }
        match next_byte(r)? {
            Some(next) => b = next,
            None => break,
        }
    }
    *length = n;
    record[n..].fill(b' ');
    Ok(Some(Ok(on_disk)))
}

/// As Micro Focus does it: the record replaces the line which was read last; 44 if it is longer on disk
/// (HRLHLPDF613U908). A shorter one is successful too (HRLHLHPDFB05), but what is left of the old line is not told: the point
/// UFI009, `Err` with the refusal. Where it is accepted, spaces are.
fn rewrite_line_of_micro_focus(
    r: &mut BufReader<Handle>,
    at: Option<(u64, usize)>,
    record: &[u8],
    rules: FileRules,
    policy: &cobaltite_rules::unspecified::Policy,
) -> Result<Status, cobaltite_rules::unspecified::Refusal> {
    let Some((start, old)) = at else { return Ok(*b"43") };
    let mut line = on_disk(record);
    if line.len() > old {
        return Ok(*b"44");
    }
    if line.len() < old {
        let _spaces = crate::running::decide("UFI009", policy).noted()?;
        line.resize(old, b' ');
    }
    let mut replaced = || -> io::Result<()> {
        let after = r.stream_position()?;
        r.seek(SeekFrom::Start(start))?;
        r.get_mut().write_all(&line)?;
        r.seek(SeekFrom::Start(after)).map(|_| ())
    };
    Ok(rules.status(replaced()))
}

fn lines(w: &mut BufWriter<Handle>, n: usize) -> io::Result<()> {
    (0..n).try_for_each(|_| w.write_all(b"\n"))
}

impl FileRules {
    /// The status after something was written.
    pub(crate) fn status(self, done: io::Result<()>) -> Status {
        match done {
            Ok(()) => OK,
            Err(e) if e.kind() == ErrorKind::StorageFull => if self.has_micro_focus_statuses { DISK_FULL } else { *b"34" },
            Err(_) => FAILED,
        }
    }
}

/// Reads until `bytes` is full, or nothing more is there. Gives how many.
fn fill(r: &mut dyn Read, bytes: &mut [u8]) -> io::Result<usize> {
    let mut n = 0;
    while n < bytes.len() {
        match r.read(&mut bytes[n..]) {
            Ok(0) => break,
            Ok(more) => n += more,
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(n)
}

/// Reads a line. If it is longer than the record the next one gets the rest.
fn line(r: &mut BufReader<Handle>, record: &mut [u8], length: &mut usize) -> io::Result<Option<Status>> {
    let mut n = 0;
    let mut any = false;
    loop {
        *length = n;
        let Some(b) = next_byte(r)? else {
            if !any {
                return Ok(None);
            }
            break;
        };
        any = true;
        match b {
            b'\n' => break,
            b'\r' if r.fill_buf()?.first() == Some(&b'\n') => {}
            b if n < record.len() => {
                record[n] = b;
                n += 1;
            }
            _ => {
                r.seek_relative(-1)?;
                return Ok(Some(TOO_LONG));
            }
        }
    }
    record[n..].fill(b' ');
    Ok(Some(OK))
}

/// Not those which GnuCOBOL takes for text when it reads, such as tabs.
fn is_control(b: u8) -> bool {
    b < b' ' && !matches!(b, 0x08 | b'\t' | 0x0C | 0x0F | 0x1B)
}

fn next_byte(r: &mut BufReader<Handle>) -> io::Result<Option<u8>> {
    let b = r.fill_buf()?.first().copied();
    r.consume(b.is_some() as usize);
    Ok(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_file(name: &str, test: impl FnOnce(&Path)) {
        let path = std::env::temp_dir().join(format!("cobaltite-{}-{name}", std::process::id()));
        test(&path);
        let _ = std::fs::remove_file(&path);
    }

    /// Statuses and records, until the end.
    fn read_all(organization: Organization, path: &Path, size: usize) -> Vec<String> {
        let mut f = SequentialFile::new(organization, size, FileRules::default());
        assert_eq!(f.open(path, OpenMode::Input), OK);
        let mut out = Vec::new();
        loop {
            let mut record = vec![b'#'; size];
            let (s, _) = f.read(&mut record);
            if s == AT_END {
                assert_eq!(f.read(&mut record).0, *b"46");
                return out;
            }
            out.push(format!("{} {}", String::from_utf8_lossy(&s), String::from_utf8_lossy(&record)));
        }
    }

    #[test]
    fn lines() {
        with_file("lines", |path| {
            std::fs::write(path, "ABCDEFGH\r\nM\n\nABCDE\nN").unwrap();
            let expected = ["06 ABCDE", "00 FGH  ", "00 M    ", "00      ", "00 ABCDE", "00 N    "];
            assert_eq!(read_all(Organization::Lines, path, 5), expected);
            let mut f = SequentialFile::new(Organization::Lines, 5, FileRules::default());
            f.open(path, OpenMode::Output);
            assert_eq!(f.write(b" A B ", None), OK);
            f.write(b"     ", None);
            f.close();
            assert_eq!(std::fs::read(path).unwrap(), b" A B\n\n");
        });
    }

    #[test]
    fn missing_directories() {
        let directory = std::env::temp_dir();
        let inside = directory.join(format!("cobaltite-missing-{}", std::process::id())).join("x");
        let opened = |path: &Path, mode, is_optional| SequentialFile::new(Organization::Fixed, 2, FileRules::default()).optional(is_optional).open(path, mode);
        assert_eq!(opened(&inside, OpenMode::Output, false), *b"30");
        assert_eq!(opened(&inside, OpenMode::Extend, true), *b"30");
        assert_eq!(opened(&inside, OpenMode::Extend, false), *b"35");
        assert_eq!(opened(&inside, OpenMode::Input, false), *b"35");
        assert_eq!(opened(&directory, OpenMode::Output, false), *b"37");
    }

    #[test]
    fn fixed() {
        with_file("fixed", |path| {
            let mut f = SequentialFile::new(Organization::Fixed, 2, FileRules::default());
            assert_eq!(f.open(path, OpenMode::Input), *b"35");
            assert_eq!(f.read(&mut [0; 2]).0, *b"47");
            assert_eq!(f.open(path, OpenMode::Output), OK);
            assert_eq!(f.open(path, OpenMode::Output), *b"41");
            for r in [b"AA", b"BB"] {
                assert_eq!(f.write(r, None), OK);
            }
            assert_eq!((f.close(), f.close()), (OK, *b"42"));
            f.open(path, OpenMode::Extend);
            f.write(b"C", None);
            f.close();
            f.open(path, OpenMode::Both);
            assert_eq!(f.rewrite(b"XX"), *b"43");
            f.read(&mut [0; 2]);
            assert_eq!((f.rewrite(b"X"), f.rewrite(b"XX")), (*b"44", *b"43"));
            f.read(&mut [0; 2]);
            assert_eq!(f.rewrite(b"YY"), OK);
            f.close();
            assert_eq!(read_all(Organization::Fixed, path, 2), ["00 AA", "00 YY", "04 C "]);
        });
    }

    #[test]
    fn varying() {
        with_file("varying", |path| {
            let mut f = SequentialFile::new(Organization::Varying, 4, FileRules::default());
            f.open(path, OpenMode::Output);
            f.write(b"AB", None);
            f.write(b"CDEF", None);
            f.close();
            assert_eq!(std::fs::read(path).unwrap(), b"\0\x06\0\0AB\0\x08\0\0CDEF");
            f.open(path, OpenMode::Both);
            let mut record = [0; 3];
            assert_eq!((f.read(&mut record), &record), ((OK, 2), b"AB "));
            assert_eq!((f.rewrite(b"XYZ"), f.read(&mut record), &record), (*b"44", (WRONG_LENGTH, 4), b"CDE"));
            assert_eq!(f.rewrite(b"WXYZ"), OK);
            assert_eq!(f.read(&mut record), (AT_END, 0));
            f.close();
            assert_eq!(std::fs::read(path).unwrap(), b"\0\x06\0\0AB\0\x08\0\0WXYZ");
            std::fs::write(path, "plain text").unwrap();
            f.open(path, OpenMode::Input);
            assert_eq!(f.read(&mut record).0, FAILED);
        });
    }

    #[test]
    fn headed() {
        with_file("headed", |path| {
            let file = || SequentialFile::new(Organization::Headed, 7, FileRules::default()).with_shortest(3);
            let mut f = file();
            f.open(path, OpenMode::Output);
            f.write(b"ABC", None);
            assert_eq!((f.write(b"CDEFGHIJ", None), f.write(b"CDEFGHI", None)), (*b"44", OK));
            f.close();
            f.open(path, OpenMode::Extend);
            f.write(b"123456", None);
            f.close();
            let content = std::fs::read(path).unwrap();
            assert_eq!((&content[54..62], content.len()), (&[0, 0, 0, 7, 0, 0, 0, 3][..], 128 + 8 + 12 + 8));
            assert_eq!(&content[128..], b"\x40\x03ABC   \x40\x07CDEFGHI   \x40\x06123456");

            f.open(path, OpenMode::Both);
            let mut record = [0; 7];
            assert_eq!((f.read(&mut record), &record), ((OK, 3), b"ABC    "));
            assert_eq!((f.rewrite(b"ABCD"), f.read(&mut record).1), (*b"44", 7));
            assert_eq!((f.rewrite(b"tuvwxyz"), f.read(&mut record), &record), (OK, (OK, 6), b"123456 "));
            assert_eq!(f.read(&mut record), (AT_END, 0));
            f.close();
            assert_eq!(read_all(Organization::Headed, path, 8), ["00 ABC     ", "00 tuvwxyz ", "00 123456  "]);

            // Neither fits: the records are longer, or it would have longer ones.
            let of_size = |n| SequentialFile::new(Organization::Headed, n, FileRules::default());
            assert_eq!((of_size(6).open(path, OpenMode::Input), of_size(8).open(path, OpenMode::Extend)), (DOES_NOT_FIT, DOES_NOT_FIT));
            std::fs::write(path, "plain text").unwrap();
            assert_eq!(file().open(path, OpenMode::Input), DOES_NOT_FIT);
        });
        with_file("headed-missing", |path| {
            let mut f = SequentialFile::new(Organization::Headed, 7, FileRules::default()).optional(true);
            assert_eq!((f.open(path, OpenMode::Both), f.read(&mut [0; 7]).0), (WAS_MISSING, AT_END));
            f.close();
            assert_eq!(std::fs::read(path).unwrap().len(), 128);
        });
    }

    /// A directory opened for input, and an OPTIONAL file opened I-O in a directory which is
    /// not there, as cobc 3.2 does it.
    #[test]
    fn directories() {
        let directory = std::env::temp_dir();
        let gnucobol = FileRules { has_gnucobol_statuses: true, ..FileRules::default() };
        let mut record = [0; 4];
        for organization in [Organization::Fixed, Organization::Varying, Organization::Lines] {
            assert_eq!(SequentialFile::new(organization, 4, FileRules::default()).open(&directory, OpenMode::Input), *b"37");
            for mode in [OpenMode::Output, OpenMode::Both, OpenMode::Extend] {
                assert_eq!(SequentialFile::new(organization, 4, gnucobol).open(&directory, mode), *b"37", "{mode:?}");
            }
            let mut f = SequentialFile::new(organization, 4, gnucobol);
            assert_eq!(f.open(&directory, OpenMode::Input), OK);
            let read = [f.read(&mut record).0, f.read(&mut record).0];
            assert_eq!(read, if organization == Organization::Lines { [AT_END, *b"46"] } else { [FAILED, FAILED] }, "{organization:?}");
            assert_eq!(f.close(), OK);

            let path = directory.join(format!("cobaltite-{}-uncreated", std::process::id())).join("file");
            let optional = |rules| SequentialFile::new(organization, 4, rules).optional(true);
            assert_eq!(optional(FileRules::default()).open(&path, OpenMode::Both), FAILED);
            let mut f = optional(gnucobol);
            assert_eq!(f.open(&path, OpenMode::Both), WAS_MISSING);
            assert!(f.is_missing());
            assert_eq!(f.read(&mut record).0, AT_END);
            assert_eq!([f.write(b"ABCD", None), f.rewrite(b"ABCD")], [*b"48", *b"43"]);
            assert_eq!(f.close(), OK);
            assert!(!path.parent().unwrap().exists());
            assert_eq!(optional(gnucobol).open(&path, OpenMode::Extend), FAILED);
        }
    }

    /// Lines as Micro Focus has them, with its run-time switches N on and T off, on Windows and on UNIX,
    /// whichever machine runs the test: lines end with x"0D0A" on Windows and with x"0A" on UNIX
    /// (BKFHFHORGSS005), by the platform of the rules.
    #[test]
    fn lines_of_micro_focus() {
        lines_of_micro_focus_on(true);
        lines_of_micro_focus_on(false);
    }

    /// A line which ends with x"0D0A" is a line on Windows; on UNIX the x"0D" is a control character
    /// without a NUL before it, which is not known (BKFHFHORGSS005, HRRTRHRTSW0N).
    #[test]
    fn line_ends_by_the_platform() {
        let rules = |windows| FileRules { lines_of_micro_focus: true, windows, ..FileRules::default() };
        with_file("mf-crlf", |path| {
            std::fs::write(path, b"AB\r\nC\n").unwrap();
            let mut record = [0; 4];
            let mut windows = SequentialFile::new(Organization::Lines, 4, rules(Some(true)));
            assert_eq!(windows.open(path, OpenMode::Input), OK);
            assert_eq!(windows.read(&mut record), (OK, 2));
            assert_eq!(&record, b"AB  ");
            assert_eq!(windows.read(&mut record), (OK, 1));
            assert_eq!(windows.close(), OK);
            let mut unix = SequentialFile::new(Organization::Lines, 4, rules(Some(false)));
            assert_eq!(unix.open(path, OpenMode::Input), OK);
            assert_eq!(unix.read(&mut record).0, LONE_CONTROL);
            assert_eq!(unix.close(), OK);
        });
        assert_eq!((line_end(true), line_end(false)), (&b"\r\n"[..], &b"\n"[..]));
    }

    /// Where the rules do not tell the platform, a line of Micro Focus is neither read nor written, whichever
    /// machine runs the program: its end depends on the platform (BKFHFHORGSS005), and the program ends with a
    /// text which tells how to set it.
    #[test]
    fn lines_without_platform_are_refused() {
        let unknown = FileRules { lines_of_micro_focus: true, windows: None, ..FileRules::default() };
        with_file("mf-no-platform", |path| {
            let mut f = SequentialFile::new(Organization::Lines, 4, unknown);
            assert_eq!(f.open(path, OpenMode::Output), OK);
            assert_eq!(f.write(b"AB  ", None), NO_PLATFORM);
            assert_eq!(f.close(), OK);
            std::fs::write(path, b"AB\n").unwrap();
            let mut f = SequentialFile::new(Organization::Lines, 4, unknown);
            assert_eq!(f.open(path, OpenMode::Input), OK);
            assert_eq!(f.read(&mut [0; 4]).0, NO_PLATFORM);
            assert_eq!(f.close(), OK);
        });
        let why = not_known(NO_PLATFORM).unwrap();
        assert!(why.contains("BKFHFHORGSS005") && why.ends_with(cobaltite_rules::Platform::HOW_TO_SET), "{why}");
        // Lines of other compilers do not depend on it.
        with_file("as-bytes-no-platform", |path| {
            let mut f = SequentialFile::new(Organization::Lines, 4, FileRules::default());
            assert_eq!(f.open(path, OpenMode::Output), OK);
            assert_eq!(f.write(b"AB  ", None), OK);
            assert_eq!(f.close(), OK);
            assert_eq!(std::fs::read(path).unwrap(), b"AB\n");
        });
    }

    /// HRLHLHPDFC0E: format 1 of WRITE is for LINE SEQUENTIAL files too, and without ADVANCING it is as BEFORE ADVANCING 1 LINE; the
    /// lines end as the platform has it (BKFHFHORGSS005). For 0 lines, and on Windows for 3, the point UFI042, nothing is written; with
    /// `unguaranteed` each line has the end of the platform.
    #[test]
    fn advanced_lines_of_micro_focus() {
        for windows in [false, true] {
            let mf = FileRules { lines_of_micro_focus: true, windows: Some(windows), ..FileRules::default() };
            with_file("mf-advancing", |path| {
                let mut f = SequentialFile::new(Organization::Lines, 4, mf);
                f.named("F", path);
                assert_eq!(f.open(path, OpenMode::Output), OK);
                assert_eq!(f.write(b"AB  ", Some((Advance::Lines(3), true))), OK);
                let asked = f.take_refusal();
                assert_eq!(asked.is_some(), windows, "{asked:?}");
                assert!(asked.is_none_or(|why| why.starts_with("not supported: WRITE BEFORE ADVANCING 3 LINES for the file F, which is LINE SEQUENTIAL (UFI042 ")));
                assert_eq!((f.write(b"CD  ", None), f.write(b"EF  ", Some((Advance::Lines(1), true)))), (OK, OK));
                // Accepted at UFI042: the end of the line is there after every record (system-reference-2-54 of COBOL for UNIX 5.0).
                assert_eq!((f.write(b"A2  ", Some((Advance::Lines(2), false))), f.write(b"P1  ", Some((Advance::Page, false))), f.write(b"P2  ", Some((Advance::Page, true)))), (OK, OK, OK));
                f.write(b"GH  ", Some((Advance::Lines(0), true)));
                assert!(f.take_refusal().is_some_and(|why| why.starts_with("not supported: WRITE BEFORE ADVANCING 0 LINES for the file F, which is LINE SEQUENTIAL (UFI042 ")));
                assert_eq!(f.close(), OK);
                let end = if windows { "\r\n" } else { "\n" };
                let first = if windows { "" } else { "AB|||" };
                let expected = format!("{first}CD|EF|\n\nA2|\x0CP1|P2|\x0C").replace('|', end);
                assert_eq!(String::from_utf8(std::fs::read(path).unwrap()).unwrap(), expected);
                assert_eq!(advanced_line(b"AB  ", windows, Some((Advance::Lines(3), true))), "AB|||".replace('|', end).as_bytes());
            });
        }
    }

    fn lines_of_micro_focus_on(windows: bool) {
        let mf = FileRules { lines_of_micro_focus: true, windows: Some(windows), ..FileRules::default() };
        let end = if windows { "\r\n" } else { "\n" };
        with_file("mf-lines", |path| {
            let mut f = SequentialFile::new(Organization::Lines, 6, mf);
            assert_eq!(f.open(path, OpenMode::Output), OK);
            for record in [&b"AB\x01C  "[..], b"      ", b"\tX \nY "] {
                assert_eq!(f.write(record, None), OK);
            }
            assert_eq!(f.close(), OK);
            let written = std::fs::read(path).unwrap();
            assert_eq!(written, format!("AB\0\x01C{end}{end}\0\tX \0\nY{end}").into_bytes());
            let mut f = SequentialFile::new(Organization::Lines, 6, mf);
            assert_eq!(f.open(path, OpenMode::Input), OK);
            let mut record = [0; 6];
            for expected in [&b"AB\x01C  "[..], b"      ", b"\tX \nY "] {
                assert_eq!(f.read(&mut record).0, OK);
                assert_eq!(&record[..], expected);
            }
            assert_eq!(f.read(&mut record).0, AT_END);
        });
        with_file("mf-tabs", |path| {
            std::fs::write(path, format!("A\tB{end}\tC{end}ABCDEFGHIJK{end}A\x01{end}")).unwrap();
            let mut f = SequentialFile::new(Organization::Lines, 10, mf);
            assert_eq!(f.open(path, OpenMode::Input), OK);
            let mut record = [0; 10];
            assert_eq!(f.read(&mut record), (OK, 9));
            assert_eq!(&record, b"A       B ");
            assert_eq!(f.read(&mut record).0, OK);
            assert_eq!(&record, b"        C ");
            // As these are not known, they end the program.
            assert_eq!(f.read(&mut record).0, LONGER_LINE);
            assert!(not_known(LONGER_LINE).is_some());
            let mut f = SequentialFile::new(Organization::Lines, 11, mf);
            assert_eq!(f.open(path, OpenMode::Input), OK);
            (0..3).for_each(|_| assert_eq!(f.read(&mut [0; 11]).0, OK));
            assert_eq!(f.read(&mut [0; 11]).0, LONE_CONTROL);
        });
        with_file("mf-rewrite", |path| {
            std::fs::write(path, format!("abcd{end}e\0\x02{end}xy")).unwrap();
            let mut f = SequentialFile::new(Organization::Lines, 4, mf);
            assert_eq!(f.open(path, OpenMode::Both), OK);
            let mut record = [0; 4];
            assert_eq!(f.rewrite(b"A   "), *b"43");
            assert_eq!(f.read(&mut record).0, OK);
            assert_eq!([f.rewrite(b"WXYZ "), f.rewrite(b"A   ")], [OK, *b"43"]);
            assert_eq!(f.read(&mut record).0, OK);
            assert_eq!(&record, b"e\x02  ");
            assert_eq!(f.rewrite(b"ABCD"), *b"44");
            assert_eq!(f.read(&mut record).0, OK);
            // Spaces at the end do not count.
            assert_eq!(f.rewrite(b"Q   "), FAILED);
            let refused = f.refused_change("F", "REWRITE").unwrap();
            assert!(refused.starts_with("not supported: REWRITE by a shorter one of the line of the file F which was read last (UFI009 "), "{refused}");
            assert_eq!(f.close(), OK);
            assert_eq!(std::fs::read(path).unwrap(), format!("WXYZ{end}e\0\x02{end}xy").into_bytes());
            // Not as GnuCOBOL does it: the file is made.
            std::fs::remove_file(path).unwrap();
            let mut f = SequentialFile::new(Organization::Lines, 4, mf).optional(true);
            assert_eq!(f.open(path, OpenMode::Both), WAS_MISSING);
            assert!(path.exists());
        });
    }

    /// Lines opened I-O, as cobc 3.2 does it. They are replaced where they are, and one byte
    /// of what was read is always taken for the end of the line.
    #[test]
    fn rewritten_lines() {
        with_file("rewritten", |path| {
            let gnucobol = FileRules { has_gnucobol_statuses: true, ..FileRules::default() };
            std::fs::write(path, b"abcd\nef\r\nghijklm\nst\nno").unwrap();
            assert_eq!(SequentialFile::new(Organization::Lines, 4, FileRules::default()).open(path, OpenMode::Both), *b"37");
            let mut f = SequentialFile::new(Organization::Lines, 4, gnucobol);
            assert_eq!(f.open(path, OpenMode::Both), OK);
            let mut record = [0; 4];
            let mut read = |f: &mut SequentialFile| {
                let status = f.read(&mut record).0;
                format!("{} {}", String::from_utf8_lossy(&status), String::from_utf8_lossy(&record))
            };
            assert_eq!(f.rewrite(b"A   "), *b"43");
            assert_eq!(read(&mut f), "00 abcd");
            assert_eq!([f.rewrite(b"XY  "), f.rewrite(b"A   ")], [OK, *b"43"]);
            // The carriage return is replaced as well.
            assert_eq!(read(&mut f), "00 ef  ");
            assert_eq!([f.rewrite(b"LONG"), f.rewrite(b"A   ")], [*b"44", *b"43"]);
            assert_eq!(read(&mut f), "06 ghij");
            assert_eq!(f.rewrite(b"Z   "), OK);
            assert_eq!(read(&mut f), "00 klm ");
            // The line is read again.
            assert_eq!([f.rewrite(b"Q\x01  "), f.rewrite(b"Q   ")], [NOT_TEXT, *b"43"]);
            assert_eq!(read(&mut f), "00 klm ");
            assert_eq!(f.rewrite(b"Q   "), OK);
            assert_eq!(read(&mut f), "00 st  ");
            assert_eq!(f.rewrite(b"NO  "), OK);
            // The last line has no end, but a byte of it is taken for one.
            assert_eq!(read(&mut f), "00 no  ");
            assert_eq!(f.rewrite(b"NO  "), *b"44");
            assert_eq!(read(&mut f), "10 no  ");
            assert_eq!([f.rewrite(b"A   "), f.write(b"A   ", None)], [*b"43", *b"48"]);
            assert_eq!(f.close(), OK);
            assert_eq!(std::fs::read(path).unwrap(), b"XY  \nef\r\nZ  jQ  \nNO\nno");

            // Nor is an OPTIONAL one created.
            std::fs::remove_file(path).unwrap();
            let mut f = SequentialFile::new(Organization::Lines, 4, gnucobol).optional(true);
            assert_eq!(f.open(path, OpenMode::Both), WAS_MISSING);
            assert_eq!([read(&mut f), read(&mut f)], ["10 no  ", "46 no  "]);
            assert_eq!([f.rewrite(b"A   "), f.write(b"A   ", None), f.close()], [*b"43", *b"48", OK]);
            assert!(!path.exists());
        });
    }

    #[test]
    fn pages() {
        let page = Page { lines: 3, footing: Some(3), top: 1, bottom: 1 };
        let write = |path: &Path, whole: bool, next: Page| {
            let rules = FileRules { pages_have_whole_lines: whole, has_gnucobol_statuses: whole, ..FileRules::default() };
            let mut f = SequentialFile::new(Organization::Print, 2, rules);
            f.open(path, OpenMode::Output);
            assert_eq!((f.start_page(Page { lines: 0, ..page }), f.line()), (WRONG_PAGE, 0));
            assert_eq!((f.start_page(page), f.line()), (OK, 1));
            let advances = [Some((Advance::Lines(1), true)), Some((Advance::Lines(1), false)), None, Some((Advance::Page, false))];
            let written = advances.iter().zip([b"a ", b"b ", b"c ", b"d "]).map(|(a, r)| {
                // The values of LINAGE are only there where the page turns (Language Reference of 6.4, p. 190; HRLHLHPDF40E).
                let next = f.turns_page(*a).then_some(next);
                let turned = if next.is_some() { " turned" } else { "" };
                let w = f.write_on_page(r, *a, next);
                turned.to_string() + &format!("{} {}{}", String::from_utf8_lossy(&w.status), f.line(), if w.at_end_of_page { " end" } else { "" })
            });
            let written = written.collect::<Vec<_>>().join(", ");
            f.close();
            assert!(!f.turns_page(Some((Advance::Page, false))));
            (written, String::from_utf8(std::fs::read(path).unwrap()).unwrap().replace('\n', "/"))
        };
        with_file("pages", |path| {
            let same = "00 2, 00 3 end,  turned00 1 end,  turned00 1".to_string();
            assert_eq!(write(path, false, page), (same.clone(), "/a //b ///c /////d /".into()));
            assert_eq!(write(path, true, page), (same, "/a/b/c///////d/".into()));
            let wrong = "00 2, 00 3 end,  turned57 0, 57 0".to_string();
            assert_eq!(write(path, true, Page { lines: 0, ..page }), (wrong, "/a/b/c//".into()));
        });
    }

    #[test]
    fn printing() {
        with_file("print", |path| {
            let mut f = SequentialFile::new(Organization::Print, 2, FileRules::default());
            f.open(path, OpenMode::Output);
            f.write(b"a ", Some((Advance::Lines(2), false)));
            f.write(b"b ", Some((Advance::Page, false)));
            f.write(b"c ", None);
            f.close();
            assert_eq!(std::fs::read(path).unwrap(), b"\n\na \x0Cb \nc \n");
        });
    }

    /// A WRITE without ADVANCING beside one with it: on a new line, the record alone (GnuCOBOL), or [MF] alone only where a file on disk is
    /// open (HRLHLHPDFC0E; system-reference-2-54 of COBOL for UNIX 5.0). After CLOSE nothing is told of the place any more.
    #[test]
    fn a_record_without_advancing_hrlhlhpdfc0e() {
        let written = |path: &Path, plain: PlainRecord, assigned: Option<&[u8]>| {
            let mut f = SequentialFile::new(Organization::Print, 2, FileRules::default()).with_plain_write(plain);
            f.open(path, OpenMode::Output);
            if let Some(assigned) = assigned {
                f.opened_at(assigned, path);
            }
            let is_alone = f.writes_area_alone();
            f.write(b"a ", None);
            f.write(b"b ", Some((Advance::Lines(1), false)));
            f.write(b"c ", None);
            f.close();
            assert!(!f.writes_area_alone());
            (is_alone, String::from_utf8(std::fs::read(path).unwrap()).unwrap())
        };
        with_file("plain", |path| {
            let (lines, alone) = ("\na \nb \nc \n".to_string(), "a \nb c \n".to_string());
            assert_eq!(written(path, PlainRecord::NextLine, Some(b"plain")), (false, lines.clone()));
            assert_eq!(written(path, PlainRecord::Alone, Some(b"plain")), (false, alone.clone()));
            assert_eq!(written(path, PlainRecord::WholeArea, Some(b"plain")), (true, alone));
            assert_eq!(written(path, PlainRecord::WholeArea, Some(b"lpt1")), (false, lines.clone()));
            assert_eq!(written(path, PlainRecord::WholeArea, None), (false, lines));
        });
    }

    /// What is behind the name of a file is looked at too: a link to a device is no file on disk.
    #[cfg(unix)]
    #[test]
    fn a_link_to_a_device_is_no_file_on_disk() {
        with_file("plain-link", |path| {
            std::os::unix::fs::symlink("/dev/null", path).unwrap();
            let mut f = SequentialFile::new(Organization::Print, 2, FileRules::default()).with_plain_write(PlainRecord::WholeArea);
            assert_eq!(f.open(path, OpenMode::Output), OK);
            f.opened_at(b"plain-link", path);
            assert!(!f.writes_area_alone());
        });
    }

    #[test]
    fn printing_reports() {
        let print = |path: &Path, whole: bool| {
            let rules = FileRules { report_pages_are_lines: whole, ..FileRules::default() };
            let mut f = SequentialFile::new(Organization::Print, 4, rules);
            assert_eq!(f.print(1, Some(b"a")), *b"48");
            f.open(path, OpenMode::Output);
            assert_eq!(f.print_page(true), OK);
            assert_eq!([f.print(2, Some(b"a   ")), f.print(1, Some(b" b  ")), f.print(2, None)], [OK; 3]);
            if !whole {
                f.print_page(true);
            }
            f.print(1, Some(b"c   "));
            f.close();
            std::fs::read(path).unwrap()
        };
        with_file("reports", |path| {
            assert_eq!(print(path, false), b"\na\n b\n\n\x0Cc\n");
            assert_eq!(print(path, true), b"\na\n b\n\n\nc\n");
        });
    }

    /// The options of "Environment variable contents for a QSAM file", "for a line-sequential file" and "for a
    /// VSAM file" (pp. 144-145 of SC27-8713-03).
    #[test]
    fn allocations_of_ibm() {
        use Allocated::*;
        let path = |p: &str| Some(Allocation::Path(p.to_string()));
        let set = |d: &str| Some(Allocation::DataSet(d.to_string()));
        assert_eq!(allocation("PATH(/u/a.txt)", Qsam), path("/u/a.txt"));
        assert_eq!(allocation("  PATH(/u/a.txt) ", LineSequential), path("/u/a.txt"));
        // An absolute path name, which begins with a slash; VSAM files have DSN only.
        assert_eq!(allocation("PATH(u/a.txt)", Qsam), None);
        assert_eq!(allocation("PATH(/u/a.txt)", Vsam), None);
        assert_eq!(allocation("PATH (/u/a.txt)", Qsam), None);
        assert_eq!(allocation("DSN(A.B.C)", Qsam), set("A.B.C"));
        assert_eq!(allocation("DSN(A.B.C(M1)),NEW,TRACKS,SPACE(10,5),VOL(V1),UNIT(SYSDA),KEEP", Qsam), set("A.B.C"));
        assert_eq!(allocation("DSN(A.B.C) SHR STORCLAS(S1) MGMTCLAS(M1) DATACLAS(D1)", Qsam), set("A.B.C"));
        // Each option once, a disposition only once; no temporary data set; SPACE with two numbers.
        assert_eq!(allocation("DSN(A.B.C),NEW,OLD", Qsam), None);
        assert_eq!(allocation("DSN(&TEMP)", Qsam), None);
        assert_eq!(allocation("DSN(A.B.C),SPACE(10)", Qsam), None);
        assert_eq!(allocation("DSN(A.B.C),WHATEVER", Qsam), None);
        // Line-sequential files have PATH only; VSAM files DSN with OLD or SHR, and no member.
        assert_eq!(allocation("DSN(A.B.C)", LineSequential), None);
        assert_eq!(allocation("DSN(A.B.C),SHR", Vsam), set("A.B.C"));
        assert_eq!(allocation("DSN(A.B.C),NEW", Vsam), None);
        assert_eq!(allocation("DSN(A.B.C(M1))", Vsam), None);
    }

    /// `DD_` and the name has the path; the name alone the options, for IBM, or the path (p. 143 of SC27-8713-03).
    #[test]
    fn assigned_paths() {
        let values = |name: &str| match name {
            "DD_A" => Some("/dd/a".into()),
            "A" | "B" => Some("PATH(/b)".into()),
            "C" => Some("DSN(C.D)".into()),
            _ => None,
        };
        let qsam = Mapping::Allocated(Allocated::Qsam);
        assert_eq!(assigned_path("A", qsam, values), Ok("/dd/a".into()));
        assert_eq!(assigned_path("B", qsam, values), Ok("/b".into()));
        assert_eq!(assigned_path("B", Mapping::ByName, values), Ok("PATH(/b)".into()));
        assert_eq!(assigned_path("C", qsam, values), Err(Unlocated::Status(NOT_ALLOCATED)));
        assert_eq!(assigned_path("E", qsam, values), Ok("E".into()));
        assert_eq!(assigned_path("/x/y", qsam, values), Ok("/x/y".into()));
    }

    /// The examples of ファイル名マッピング (BKFHFHNAMEU002 of Enterprise Developer 11.0, the same as Filename
    /// Mapping, xyn1742952235418 of Visual COBOL 11.0), on UNIX and on Windows; `dd_` before `DD_` before the
    /// name, which is only for ASSIGN TO EXTERNAL and `$` ("Filename Mapping" of mgfile, Server Express 4.0
    /// SP2, Examples 1 and 2); `$file1` alone as it is (HHFLCHNAME06).
    #[test]
    fn filename_mapping_of_micro_focus() {
        let values = |name: &str| match name {
            "dd_dir" => Some("d2".into()),
            "dir" => Some("d2/d4".into()),
            "dd_dir1" => Some("d4".into()),
            "dd_file2" => Some("d2".into()),
            "dir2" => Some("d3".into()),
            "dd_F" => Some("small".into()),
            "DD_F" | "DD_G" => Some("large".into()),
            "G" | "H" => Some("bare".into()),
            "dd_many" => Some("a;b".into()),
            "dd_pipe" => Some("> lp".into()),
            _ => None,
        };
        let unix = Mapping::MicroFocus { external: false, windows: Some(false), item: false, version: MappingVersion::EveryElement, subpaths: false };
        let on = |name: &str, mapping| assigned_path(name, mapping, values);
        assert_eq!(on("dir/file1", unix), Ok("d2/file1".into()));
        assert_eq!(on("$dir/file1", unix), Ok("d2/file1".into()));
        assert_eq!(on("dir1/dir2/file1", unix), Ok("d4/dir2/file1".into()));
        assert_eq!(on("$dir1/$dir2/file1", unix), Ok("d4/d3/file1".into()));
        assert_eq!(on("file2", unix), Ok("d2".into()));
        // Each element is mapped, the last too ("続いて、この処理はファイル名の次の要素にも行われ", BKFHFHNAMEU002).
        assert_eq!(on("dir/file2", unix), Ok("d2/d2".into()));
        // Not mapped: as it is, but an element with $ and its separator are left out.
        assert_eq!(on("/tmp/x", unix), Ok("/tmp/x".into()));
        assert_eq!(on("$none/x", unix), Ok("x".into()));
        assert_eq!(on("$file9", unix), Ok("$file9".into()));
        // The last element has no separator after it, so it stays as $file1 alone does (BKFHFHNAMEU002, HHFLCHNAME06).
        assert_eq!(on("x/$none", unix), Ok("x/$none".into()));
        // dd_, then DD_, then the name only for EXTERNAL.
        assert_eq!(on("F", unix), Ok("small".into()));
        assert_eq!(on("G", unix), Ok("large".into()));
        assert_eq!(on("H", unix), Ok("H".into()));
        assert_eq!(on("H", Mapping::MicroFocus { external: true, windows: Some(false), item: false, version: MappingVersion::EveryElement, subpaths: false }), Ok("bare".into()));
        // On Windows the separator is \.
        let windows = Mapping::MicroFocus { external: false, windows: Some(true), item: false, version: MappingVersion::EveryElement, subpaths: false };
        assert_eq!(on("dir\\file1", windows), Ok("d2\\file1".into()));
        assert_eq!(on("dir/file1", windows), Ok("dir/file1".into()));
        // Without the platform, only where both give the same.
        let unknown = Mapping::MicroFocus { external: false, windows: None, item: false, version: MappingVersion::EveryElement, subpaths: false };
        assert_eq!(on("file2", unknown), Ok("d2".into()));
        assert_eq!(on("x/y", unknown), Ok("x/y".into()));
        assert!(matches!(on("dir/file1", unknown), Err(Unlocated::Refused(r)) if r.contains("platform is not known") && r.ends_with(cobaltite_rules::Platform::HOW_TO_SET)));
        // Fileshare is not there; of several paths, the first, where the file is in none (BKFHFHNAMES009).
        assert!(matches!(on("$$server/x", unix), Err(Unlocated::Refused(r)) if r.contains("Fileshare")));
        assert_eq!(on("many", unix), Ok("a".into()));
        // A pipe, by an environment variable or by the name itself, which is a command whole (BKFHFHNAMES012 to
        // BKFHFHNAMES015); not for a name of several elements, nor with $ (2.3.6.1 of fhname, Object COBOL 4.1).
        let pipe = |way, command: &str| Err(Unlocated::Device(Device::Pipe(Pipe { way, command: command.into(), variables: Vec::new() })));
        assert_eq!(on("pipe", unix), pipe(Way::Output, " lp"));
        assert_eq!(on("<ls dir/$dir", unix), pipe(Way::Input, "ls dir/$dir"));
        assert_eq!(on("| cat", unix), pipe(Way::Both, " cat"));
        let on_platform = |windows| Mapping::MicroFocus { external: false, windows, item: false, version: MappingVersion::EveryElement, subpaths: false };
        for (name, mapping, why) in [("pipe/x", unix, "2.3.6.1"), ("$pipe", unix, "2.3.6.1"), ("> ", unix, "without a command"), (">sort", on_platform(Some(true)), "Windows"), ("pipe", on_platform(Some(true)), "Windows"), (">sort", on_platform(None), cobaltite_rules::Platform::HOW_TO_SET)] {
            assert!(matches!(on(name, mapping), Err(Unlocated::Refused(r)) if r.contains(why)), "{name}");
        }
        // A name in quotes is what is in them, two of them being one (filename_quote_char, HRRTRHRTCF11, which names
        // no platform; Example 2 of BKFHFHNAMES005).
        assert_eq!(on("\"spacey  filename.dat\"", windows), Ok("spacey  filename.dat".into()));
        assert_eq!(on("\"dir\\x y\"", windows), Ok("d2\\x y".into()));
        assert!(matches!(on("\"open", windows), Err(Unlocated::Refused(r)) if r.contains("do not enclose")));
        assert!(matches!(on("\"a\"b\"", windows), Err(Unlocated::Refused(r)) if r.contains("do not enclose")));
        assert_eq!(on("\"a b\"", unix), Ok("a b".into()));
        assert_eq!(on("\"a \"\"b\"\"\"", unix), Ok("a \"b\"".into()));
        assert_eq!(on("\"a b\"", unknown), Ok("a b".into()));
        // Spaces: a literal keeps them (BKFHFHNAMES004); the value of a data item with them, not in quotes, is
        // refused, as it has to be in them and no page tells what it is otherwise (HRRTRHRTCF11, HRCLRHCALL0A).
        let item = |windows| Mapping::MicroFocus { external: false, windows, item: true, version: MappingVersion::EveryElement, subpaths: false };
        assert_eq!(on("a b", unix), Ok("a b".into()));
        assert!(matches!(on("a b", item(Some(false))), Err(Unlocated::Refused(r)) if r.contains("BKFHFHNAMES004") && r.contains("HRRTRHRTCF11")));
        assert!(matches!(on("a b", item(Some(true))), Err(Unlocated::Refused(r)) if r.contains("BKFHFHNAMES004")));
        assert_eq!(on("\"a b\"", item(Some(true))), Ok("a b".into()));
    }

    /// filename_quote_char (HRRTRHRTCF11) and filename_escape_char (HRRTRHRTCF12) of the run-time configuration.
    #[test]
    fn quotes_and_escapes_of_the_configuration() {
        let c = crate::configuration::Configuration { quote: '\'', escape: Some('^'), ..Default::default() };
        assert_eq!(literal_name("'a b'", true, &c), Ok("a b".into()));
        assert_eq!(literal_name("'it''s'", true, &c), Ok("it's".into()));
        assert_eq!(literal_name("\"a\"", false, &c), Ok("\"a\"".into()));
        // The escape is not part of the name, and what follows it is taken as it is, a space too.
        assert_eq!(literal_name("a^ b", true, &c), Ok("a b".into()));
        assert_eq!(literal_name("a^^b", false, &c), Ok("a^b".into()));
        assert!(matches!(literal_name("a^", false, &c), Err(r) if r.contains("HRRTRHRTCF12")));
        assert!(matches!(literal_name("^$x", false, &c), Err(r) if r.contains("BKFHFHNAMEU002")));
        assert!(matches!(literal_name("a b", true, &c), Err(r) if r.contains("HRRTRHRTCF11")));
        // Without one, ^ is a character as others.
        assert_eq!(literal_name("a^b", false, &crate::configuration::Configuration::default()), Ok("a^b".into()));
    }

    /// COBDATA (HRENRHENVV01 of Visual COBOL 11.0; what it leaves open from cyaenv of Server Express 4.0 SP2): the
    /// name, if it has no \ or /, in each location in turn, the first which can be read, else in the first; an
    /// empty location is the current directory.
    #[test]
    fn cobdata() {
        let with = |cobdata: &'static str| move |name: &str| (name == "COBDATA").then(|| cobdata.into());
        let readable = |p: &std::path::Path| p == std::path::Path::new("/b/f") || p == std::path::Path::new("g");
        let on = |name: &str, cobdata: &'static str, windows| with_cobdata(name, name.into(), windows, false, &with(cobdata), &readable);
        let acu = |name: &str, cobdata: &'static str, windows| with_cobdata(name, name.into(), windows, true, &with(cobdata), &readable);
        let unix = Some(false);
        assert_eq!(on("f", "/a:/b", unix), Ok("/b/f".into()));
        assert_eq!(on("h", "/a:/b", unix), Ok("/a/h".into()));
        assert_eq!(on("g", "/a::/b", unix), Ok("g".into()));
        assert_eq!(on("g", ":/a", unix), Ok("g".into()));
        assert_eq!(on("d/f", "/a:/b", unix), Ok("d/f".into()));
        assert_eq!(on("f", "/a/", unix), Ok("/a/f".into()));
        assert_eq!(on("f", "c:\\a;c:\\b", Some(true)), Ok("c:\\a\\f".into()));
        assert!(matches!(on("-f", "/a", unix), Err(Unlocated::Refused(r)) if r.contains("cyaenv")));
        assert!(matches!(on("f", "/a", None), Err(Unlocated::Refused(r)) if r.ends_with(cobaltite_rules::Platform::HOW_TO_SET)));
        let unset = |_: &str| None;
        assert_eq!(with_cobdata("f", "f".into(), None, false, &unset, &readable), Ok("f".into()));
        // DIALECT"ACU": a sub-path in the locations too (HRENRHENVV01); one from the root is refused.
        assert_eq!(acu("d/f", "/a:/b", unix), Ok("/a/d/f".into()));
        assert_eq!(acu("e/f", "/b", unix), Ok("/b/e/f".into()));
        assert_eq!(acu("d\\f", "c:\\a", Some(true)), Ok("c:\\a\\d\\f".into()));
        assert_eq!(acu("f", "/a", unix), Ok("/a/f".into()));
        assert!(matches!(acu("/d/f", "/a", unix), Err(Unlocated::Refused(r)) if r.contains("root")));
        assert!(matches!(acu("c:\\f", "c:\\a", Some(true)), Err(Unlocated::Refused(r)) if r.contains("root")));
        assert!(acu("d/f", "/a", None).is_err());
        assert_eq!(with_cobdata("d/f", "d/f".into(), unix, true, &unset, &readable), Ok("d/f".into()));
    }

    /// A name of only spaces, which comes here as an empty one, or `""`, stays empty in every version and on every platform,
    /// also with COBDATA (HRENRHENVV01) and a variable `dd_` (BKFHFHNAMEU002), so that OPEN tells that the file has no name
    /// (BKFHFHNAMES005) and does not open a folder of COBDATA.
    #[test]
    fn no_name_with_cobdata_hrenrhenvv01_bkfhfhnames005() {
        let c = crate::configuration::Configuration::default();
        let nothing = |_: &std::path::Path| None;
        let never = |_: &std::path::Path| false;
        let set = |name: &str| -> Option<std::ffi::OsString> { ["COBDATA", "dd_", "DD_"].contains(&name).then(|| "/a".into()) };
        let unset = |_: &str| None;
        let versions = [MappingVersion::EveryElement, MappingVersion::ReservedCobdata, MappingVersion::Cobol32, MappingVersion::ObjectCobol, MappingVersion::Level10];
        for (version, windows, name) in versions.into_iter().flat_map(|v| [None, Some(false), Some(true)].into_iter().flat_map(move |w| ["", "\"\""].map(|n| (v, w, n)))) {
            for found in [&set as &dyn Fn(&str) -> Option<std::ffi::OsString>, &unset] {
                let at = micro_focus_path_on(name, false, windows, true, version, false, &c, &|ch: char| ch.to_string(), found, &nothing, &never, &Search { searched: true, present: &never });
                assert_eq!(at, Ok("".into()), "{name} {windows:?}");
            }
        }
    }

    /// The external file mapper (BKFHFHNAMEU003, BKFHFHNAMES016 to 018, HHFLCHNAME04), which environment_mapper TRUE
    /// turns on (HRRTRHRTCF06; FALSE: BKFHFHNAMES019): its entries are looked up as environment variables
    /// (BKFHFHNAMEU002); without its file the environment alone counts (BKFHFHNAMES017).
    #[test]
    fn external_file_mapper() {
        let files = |p: &std::path::Path| match p.to_str()? {
            "mfextmap.dat" => Some("bigdata c:\\big\\bigdata.dat\ndd_spaced  \"c:\\my file.dat\"\n".into()),
            "m/mfextmap.dat" | "m\\mfextmap.dat" => Some("printed \"my file(printer)\"\n".into()),
            "n/mfextmap.dat" | "n\\mfextmap.dat" => Some("second c:\\second.dat\n".into()),
            _ => None,
        };
        let readable = |p: &std::path::Path| files(p).is_some();
        let env = |more: &'static [(&'static str, &'static str)]| move |name: &str| more.iter().find(|(n, _)| *n == name).map(|(_, v)| (*v).into());
        let windows = Some(true);
        let mapper = crate::configuration::Configuration { mapper: true, ..Default::default() };
        let at = |name: &str, external, c: &crate::configuration::Configuration, found: &dyn Fn(&str) -> Option<std::ffi::OsString>| {
            micro_focus_path_on(name, external, windows, false, MappingVersion::EveryElement, false, c, &|ch: char| ch.to_string(), found, &files, &readable, &Search { searched: true, present: &|_: &std::path::Path| false })
        };
        let none = env(&[]);
        assert_eq!(at("bigdata", true, &mapper, &none), Ok("c:\\big\\bigdata.dat".into()));
        // As an environment variable: the name alone only for EXTERNAL; dd_ for all.
        assert_eq!(at("bigdata", false, &mapper, &none), Ok("bigdata".into()));
        assert_eq!(at("spaced", false, &mapper, &none), Ok("c:\\my file.dat".into()));
        // environment_mapper FALSE: no mapper (BKFHFHNAMES019).
        assert_eq!(at("bigdata", true, &Default::default(), &none), Ok("bigdata".into()));
        // The same name in the environment, with another value; in other letters.
        assert!(matches!(at("bigdata", true, &mapper, &env(&[("bigdata", "elsewhere")])), Err(Unlocated::Refused(r)) if r.contains("which counts")));
        assert!(matches!(at("BIGDATA", true, &mapper, &none), Err(Unlocated::Refused(r)) if r.contains("case")));
        // Options of the file handler.
        assert!(matches!(at("printed", true, &mapper, &env(&[("MFEXTMAP", "m")])), Err(Unlocated::Refused(r)) if r.contains("options")));
        // MFEXTMAP without the file there: the environment alone.
        assert_eq!(at("x", true, &mapper, &env(&[("MFEXTMAP", "none"), ("x", "y")])), Ok("y".into()));
        // MFEXTMAP with several paths, apart by `;` (BKFHFHNAMES017; 1.12 of prwrit, Object COBOL 4.1): the first
        // one with mfextmap.dat is used; a leading `;` is the current directory; in none, the environment alone.
        assert!(matches!(at("printed", true, &mapper, &env(&[("MFEXTMAP", "none;m")])), Err(Unlocated::Refused(r))
            if r.contains("options") && (r.contains("m/mfextmap.dat") || r.contains("m\\mfextmap.dat"))));
        assert!(matches!(at("printed", true, &mapper, &env(&[("MFEXTMAP", "m;none")])), Err(Unlocated::Refused(r)) if r.contains("options")));
        assert_eq!(at("second", true, &mapper, &env(&[("MFEXTMAP", "none;n")])), Ok("c:\\second.dat".into()));
        assert_eq!(at("second", true, &mapper, &env(&[("MFEXTMAP", "n;none")])), Ok("c:\\second.dat".into()));
        assert_eq!(at("bigdata", true, &mapper, &env(&[("MFEXTMAP", "none;n")])), Ok("bigdata".into()));
        assert_eq!(at("bigdata", true, &mapper, &env(&[("MFEXTMAP", ";none")])), Ok("c:\\big\\bigdata.dat".into()));
        // The current directory, before a leading `;`, is the first path.
        assert_eq!(at("second", true, &mapper, &env(&[("MFEXTMAP", ";n")])), Ok("second".into()));
        assert_eq!(at("x", true, &mapper, &env(&[("MFEXTMAP", "none;none2"), ("x", "y")])), Ok("y".into()));
        // COBDIR with several paths, after the current directory, which has no mfextmap.dat here.
        let files2 = |p: &std::path::Path| match p.to_str()? {
            "c1/mfextmap.dat" | "c1\\mfextmap.dat" => Some("one c:\\one.dat\n".into()),
            "c2/mfextmap.dat" | "c2\\mfextmap.dat" => Some("two c:\\two.dat\n".into()),
            _ => None,
        };
        let readable2 = |p: &std::path::Path| files2(p).is_some();
        let at2 = |name: &str, found: &dyn Fn(&str) -> Option<std::ffi::OsString>| {
            micro_focus_path_on(name, true, windows, false, MappingVersion::EveryElement, false, &mapper, &|ch: char| ch.to_string(), found, &files2, &readable2, &Search { searched: true, present: &|_: &std::path::Path| false })
        };
        // The first mfextmap.dat along the paths is the one used.
        assert_eq!(at2("one", &env(&[("COBDIR", "c1;c2")])), Ok("c:\\one.dat".into()));
        assert_eq!(at2("two", &env(&[("COBDIR", "c1;c2")])), Ok("two".into()));
        assert_eq!(at2("one", &env(&[("COBDIR", "c2;c1")])), Ok("one".into()));
        assert_eq!(at2("two", &env(&[("COBDIR", "none;c2;c1")])), Ok("c:\\two.dat".into()));
        assert_eq!(at2("two", &env(&[("COBDIR", "none;c2"), ("MFEXTMAP", "none;c1")])), Ok("two".into()));
    }

    /// After CBL_CHANGE_DIR (HRCLRHCALL1H) the folder of MFEXTMAP (BKFHFHNAMES017) is where it was, and what the program names is not.
    #[test]
    fn a_mapping_file_of_a_variable_counts_from_the_first_folder() {
        current_folder::change("/changed".into());
        let at = ["maps/mfextmap.dat", "mfextmap.dat", "data/a.dat"].map(|p| mapper_at(std::path::Path::new(p)));
        current_folder::forget();
        assert_eq!(at.map(|p| p.to_string_lossy().replace('\\', "/")), ["maps/mfextmap.dat", "/changed/mfextmap.dat", "/changed/data/a.dat"]);
    }

    /// The mapping in the bytes of the system (`assigned_os_path`), as UNIX has names, with a source in Shift_JIS: a
    /// variable `dd_日本` whose name is Shift_JIS (BKFHFHNAMEU002); COBDATA with two folders, of which only the second,
    /// named in Shift_JIS, has the file (HRENRHENVV01), also for 表.dat, whose 表 X'955C' has `\` as its second byte
    /// and so has no sub-path; MFEXTMAP in that folder with a mfextmap.dat in Shift_JIS (BKFHFHNAMES016,
    /// BKFHFHNAMES017), where 帳票 has X'A0', no space, and `[`, and ア X'8341' and ヂ X'8361' are other names, not
    /// the same "in other letters"; `filename_escape_char` ^ (HRRTRHRTCF12) beside データ, whose タ is X'835E', and
    /// `filename_quote_char` | (HRRTRHRTCF11) around ポ X'837C'. The paths are probed and read on the disk.
    #[cfg(unix)]
    #[test]
    fn mapping_in_bytes_of_the_system_bkfhfhnameu002() {
        use std::os::unix::ffi::OsStrExt;
        let sjis = |text: &str| cobaltite_core::util::encode_with(text, Some("Shift_JIS")).unwrap();
        let (japan, ledger, data, table) = (sjis("日本"), sjis("帳票"), sjis("データ.txt"), sjis("表.dat"));
        let dir = std::env::temp_dir().join(format!("cobaltite-os-names-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let os = |b: &[u8]| std::ffi::OsStr::from_bytes(b).to_os_string();
        let japan_dir = dir.join(os(&japan));
        std::fs::create_dir_all(&japan_dir).unwrap();
        let path_bytes = |p: &std::path::Path| p.as_os_str().as_bytes().to_vec();
        let join = |parts: &[&[u8]]| parts.concat();
        let mapping = Mapping::MicroFocus { external: true, windows: Some(false), item: false, version: MappingVersion::EveryElement, subpaths: false };
        let starts = |b: &[u8]| cobaltite_core::util::character_starts_with(b, Some("Shift_JIS"));
        let bytes_of = |c: char| cobaltite_core::util::encode_with(&c.to_string(), Some("Shift_JIS")).ok();
        let shown = |b: &[u8]| cobaltite_core::util::decode_strict_with(b, Some("Shift_JIS")).unwrap_or_else(|_| format!("{b:X?}"));
        let policy = cobaltite_rules::unspecified::Policy::default();
        let names = SystemNames { starts: &starts, bytes_of: &bytes_of, shown: &shown, policy: &policy, whose: "the file F" };
        let plain = crate::configuration::Configuration::default();
        let mapper = crate::configuration::Configuration { mapper: true, ..Default::default() };
        let values = |all: Vec<(Vec<u8>, Vec<u8>)>| move |n: &[u8]| all.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone());
        // dd_日本.
        let dd = values(vec![(join(&[b"dd_", &japan]), path_bytes(&japan_dir))]);
        let name = join(&[&japan, b"/", &data]);
        assert_eq!(assigned_os_path_on(&name, mapping, &dd, &names, &plain, true), Ok(japan_dir.join(os(&data))));
        // COBDATA: the first folder does not have the file, the second does.
        std::fs::write(japan_dir.join(os(&data)), b"x").unwrap();
        std::fs::write(japan_dir.join(os(&table)), b"x").unwrap();
        let cobdata = values(vec![(b"COBDATA".to_vec(), join(&[&path_bytes(&dir.join("a")), b":", &path_bytes(&japan_dir)]))]);
        assert_eq!(assigned_os_path_on(&data, mapping, &cobdata, &names, &plain, true), Ok(japan_dir.join(os(&data))));
        assert_eq!(assigned_os_path_on(&table, mapping, &cobdata, &names, &plain, true), Ok(japan_dir.join(os(&table))));
        // MFEXTMAP in the folder 日本, whose mfextmap.dat maps 帳票 to a path of Shift_JIS bytes; the same value in the
        // environment is no conflict, another one is, and the message has the name in its characters.
        let target = join(&[&path_bytes(&japan_dir), b"/", &data]);
        let (a, di) = (sjis("ア"), sjis("ヂ"));
        std::fs::write(japan_dir.join("mfextmap.dat"), join(&[&ledger, b" ", &target, b"\n", &a, b" /a\n"])).unwrap();
        let mfextmap = values(vec![(b"MFEXTMAP".to_vec(), path_bytes(&japan_dir))]);
        assert_eq!(assigned_os_path_on(&ledger, mapping, &mfextmap, &names, &mapper, true), Ok(os(&target).into()));
        let same = values(vec![(b"MFEXTMAP".to_vec(), path_bytes(&japan_dir)), (ledger.clone(), target.clone())]);
        assert_eq!(assigned_os_path_on(&ledger, mapping, &same, &names, &mapper, true), Ok(os(&target).into()));
        let other = values(vec![(b"MFEXTMAP".to_vec(), path_bytes(&japan_dir)), (ledger.clone(), b"/elsewhere".to_vec())]);
        let refused = assigned_os_path_on(&ledger, mapping, &other, &names, &mapper, true);
        assert!(matches!(&refused, Err(Unlocated::Refused(r)) if r.contains("as 帳票 is ") && r.contains("/日本/データ.txt in mfextmap.dat")), "{refused:?}");
        // ア is mapped, ヂ is another name, which is not in mfextmap.dat in other letters.
        assert_eq!(assigned_os_path_on(&a, mapping, &mfextmap, &names, &mapper, true), Ok("/a".into()));
        assert_eq!(assigned_os_path_on(&di, mapping, &mfextmap, &names, &mapper, true), Ok(os(&di).into()));
        // ^ escapes the space after データ, but the ^ of its タ is no escape; | quotes ポ, whose second byte is |.
        let escaping = crate::configuration::Configuration { escape: Some('^'), ..Default::default() };
        let by_name = Mapping::MicroFocus { external: false, windows: Some(false), item: true, version: MappingVersion::EveryElement, subpaths: false };
        let named = join(&[&sjis("データ"), b"^ x"]);
        assert_eq!(assigned_os_path_on(&named, by_name, &values(vec![]), &names, &escaping, true), Ok(os(&join(&[&sjis("データ"), b" x"])).into()));
        let quoting = crate::configuration::Configuration { quote: '|', ..Default::default() };
        let quoted = join(&[b"|", &sjis("ポ"), b" x|"]);
        assert_eq!(assigned_os_path_on(&quoted, by_name, &values(vec![]), &names, &quoting, true), Ok(os(&join(&[&sjis("ポ"), b" x"])).into()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The mapping in the bytes of the system (`assigned_os_path`) with a source in ISO-2022-JP, whose kanji are two
    /// bytes of ASCII after ESC $ B (WHATWG Encoding Standard 12.2.1 "ISO-2022-JP decoder"), as for Shift_JIS: a
    /// variable `dd_日` whose name is those bytes gives the folder of 日/日本.dat (BKFHFHNAMEU002); `filename_quote_char` |
    /// (HRRTRHRTCF11) quotes 日, ESC $ B F| ESC ( B, whose | is a byte of the kanji and ends no quote.
    #[cfg(unix)]
    #[test]
    fn mapping_in_bytes_of_the_system_iso_2022_jp_whatwg_12_2_1() {
        use std::os::unix::ffi::OsStrExt;
        let iso = |text: &str| cobaltite_core::util::encode_with(text, Some("ISO-2022-JP")).unwrap();
        let (japan, sun) = (iso("日本.dat"), iso("日"));
        assert_eq!((japan.as_slice(), sun.as_slice()), (&b"\x1B$BF|K\\\x1B(B.dat"[..], &b"\x1B$BF|\x1B(B"[..]));
        let os = |b: &[u8]| std::ffi::OsStr::from_bytes(b).to_os_string();
        let join = |parts: &[&[u8]]| parts.concat();
        let starts = |b: &[u8]| cobaltite_core::util::character_starts_with(b, Some("ISO-2022-JP"));
        let bytes_of = |c: char| cobaltite_core::util::encode_with(&c.to_string(), Some("ISO-2022-JP")).ok();
        let shown = |b: &[u8]| cobaltite_core::util::decode_strict_with(b, Some("ISO-2022-JP")).unwrap_or_else(|_| format!("{b:X?}"));
        let policy = cobaltite_rules::unspecified::Policy::default();
        let names = SystemNames { starts: &starts, bytes_of: &bytes_of, shown: &shown, policy: &policy, whose: "the file F" };
        let values = |all: Vec<(Vec<u8>, Vec<u8>)>| move |n: &[u8]| all.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone());
        let mapping = Mapping::MicroFocus { external: true, windows: Some(false), item: false, version: MappingVersion::EveryElement, subpaths: false };
        let plain = crate::configuration::Configuration::default();
        let dd = values(vec![(join(&[b"dd_", &sun]), b"/data".to_vec())]);
        assert_eq!(assigned_os_path_on(&join(&[&sun, b"/", &japan]), mapping, &dd, &names, &plain, true), Ok(std::path::Path::new("/data").join(os(&japan))));
        let by_name = Mapping::MicroFocus { external: false, windows: Some(false), item: true, version: MappingVersion::EveryElement, subpaths: false };
        let quoting = crate::configuration::Configuration { quote: '|', ..Default::default() };
        let quoted = join(&[b"|", &sun, b" x|"]);
        assert_eq!(assigned_os_path_on(&quoted, by_name, &values(vec![]), &names, &quoting, true), Ok(os(&join(&[&sun, b" x"])).into()));
        // 渥 is ESC $ B 0/ ESC ( B: its byte X'2F' is the separator of UNIX, so a path which keeps it is refused,
        // naming the file in characters; one whose element 渥 a variable dd_渥 replaces (BKFHFHNAMEU002) is not.
        let atsui = iso("渥");
        assert_eq!(atsui, b"\x1B$B0/\x1B(B");
        // No page tells how such a name is given to UNIX: the point UFI015, which no level accepts.
        let refused = assigned_os_path_on(&join(&[b"/data/", &atsui, b".dat"]), mapping, &values(vec![]), &names, &plain, true);
        let why = match refused {
            Err(Unlocated::Refused(why)) => why,
            other => panic!("{other:?}"),
        };
        let expected = "not supported: the file /data/渥.dat, a character of whose name has the byte X'2F' among its bytes, which UNIX takes as the \
                        separator of folders (UFI015 unspecified.files.";
        assert!(why.starts_with(expected) && why.contains("; no level accepts it)"), "{why}");
        let dd = values(vec![(join(&[b"dd_", &atsui]), b"/data".to_vec())]);
        assert_eq!(assigned_os_path_on(&join(&[&atsui, b"/x.dat"]), mapping, &dd, &names, &plain, true), Ok("/data/x.dat".into()));
    }

    /// The procedure of filename mapping by the version (see [`MappingVersion`]): every element in BKFHFHNAMEU002 of
    /// Enterprise Developer 3.0 to 11.0 and fhname of Server Express 4.0 SP2 and Net Express 5.0; the first element only
    /// in fhname of Server Express 2.0, Net Express 3.1 and 4.0; `.` written `_` in fhname of Server Express 2.0; the
    /// mapping of Object COBOL 4.1 in 2.3 of its fhname. Where the pages of a level do not tell, a name is refused
    /// if the procedures it can have give different files.
    #[test]
    fn mapping_by_version() {
        use MappingVersion as V;
        assert_eq!(V::of(None), V::EveryElement);
        assert_eq!(V::of(Some("OC-4.1")), V::ObjectCobol);
        assert_eq!(V::of(Some("NE-3.1")), V::NetExpress);
        assert_eq!(V::of(Some("NE-4.0")), V::NetExpress);
        assert_eq!(V::of(Some("SX-2.0")), V::ServerExpress);
        assert_eq!(V::of(Some("SX-4.0-SP1")), V::ServerExpress40Sp1);
        assert_eq!(V::of(Some("SX-4.0-SP2")), V::EveryElement);
        assert_eq!(V::of(Some("NE-5.0")), V::EveryElement);
        assert_eq!(V::of(Some("LEVEL-11")), V::Level11);
        assert_eq!(V::of(Some("LEVEL-12")), V::Level12);
        assert_eq!(V::of(Some("LEVEL-10")), V::Level10);
        assert_eq!(V::of(Some("COBOL-3.2")), V::Cobol32);
        assert_eq!(V::of(Some("LEVEL-5")), V::Older);
        assert_eq!(V::of(Some("LEVEL-24")), V::EveryElement);
        let env = |more: &'static [(&'static str, &'static str)]| move |name: &str| more.iter().find(|(n, _)| *n == name).map(|(_, v)| (*v).into());
        let at = |name: &str, windows, external, version, found: &dyn Fn(&str) -> Option<std::ffi::OsString>| {
            micro_focus_mapped_path(name, external, Some(windows), version, found).map(|m| std::path::PathBuf::from(m.shown()))
        };
        let both = env(&[("dd_A", "x"), ("dd_B", "y")]);
        // Every element, or the first only.
        assert_eq!(at("A/B/f", false, false, V::EveryElement, &both), Ok("x/y/f".into()));
        assert_eq!(at("A/B/f", false, false, V::ServerExpress, &both), Ok("x/B/f".into()));
        assert_eq!(at("A\\B\\f", true, false, V::NetExpress, &both), Ok("x\\B\\f".into()));
        // `.` written `_` in Server Express 2.0, not in Net Express nor in the last version.
        let dotted = env(&[("dd_F_DAT", "u"), ("dd_F.DAT", "d")]);
        assert_eq!(at("F.DAT", false, false, V::ServerExpress, &dotted), Ok("u".into()));
        assert_eq!(at("F.DAT", true, false, V::NetExpress, &dotted), Ok("d".into()));
        assert_eq!(at("F.DAT", false, false, V::EveryElement, &dotted), Ok("d".into()));
        // DD_ only where the pages have it: Net Express 3.1 has only dd_, and of level 11 the product is not known.
        let upper = env(&[("DD_G", "g")]);
        assert_eq!(at("G", false, false, V::EveryElement, &upper), Ok("g".into()));
        assert!(matches!(at("G", true, false, V::Level11, &upper), Err(Unlocated::Refused(r)) if r.contains("level 11")));
        assert_eq!(at("H", true, false, V::Level11, &upper), Ok("H".into()));
        // Level 12: the first element in Net Express 4.0, every element from Server Express 4.0 SP2 on.
        assert!(matches!(at("A/B/f", false, false, V::Level12, &both), Err(Unlocated::Refused(r)) if r.contains("every element")));
        assert_eq!(at("A/f", false, false, V::Level12, &both), Ok("x/f".into()));
        // Object COBOL 4.1 (2.3 of fhname): the first element, dd_ or DD_ with `.` written `_`; not a name starting
        // with a digit; $ refused.
        let oc = env(&[("DD_F_DAT", "o"), ("dd_A", "x"), ("dd_1A", "n")]);
        assert_eq!(at("F.DAT", false, false, V::ObjectCobol, &oc), Ok("o".into()));
        assert_eq!(at("A/B", false, false, V::ObjectCobol, &oc), Ok("x/B".into()));
        assert_eq!(at("1A", false, false, V::ObjectCobol, &oc), Ok("1A".into()));
        // Object COBOL 4.1 `$` (2.3.5) and lists (2.3.1), rows MFN-006 to MFN-013.
        let dollar = env(&[("dd_file1", "x"), ("$file2", "y"), ("file3", "z"), ("$file_PNT", "s"), ("dd_file_PNT", "d")]);
        assert_eq!(at("$file1", false, false, V::ObjectCobol, &dollar), Ok("x".into())); // MFN-006
        assert_eq!(at("$file2", false, false, V::ObjectCobol, &dollar), Ok("y".into())); // MFN-010: the variable $file2
        assert_eq!(at("$file.PNT", false, false, V::ObjectCobol, &dollar), Ok("d".into())); // period written _; dd_ first
        assert_eq!(at("$file.PNT", false, false, V::ObjectCobol, &env(&[("$file_PNT", "s")])), Ok("s".into()));
        assert_eq!(at("$none", false, false, V::ObjectCobol, &dollar), Err(Unlocated::Status(*b"35"))); // MFN-007
        assert!(matches!(at("$file3", false, false, V::ObjectCobol, &dollar), Err(Unlocated::Refused(r)) if r.contains("does not search for file3"))); // MFN-026
        for name in ["$", "$d/f"] {
            assert!(matches!(at(name, false, false, V::ObjectCobol, &dollar), Err(Unlocated::Refused(r)) if r.contains("no page tells what $ before")), "{name}"); // MFN-027
        }
        let forced = env(&[("dd_file1", "a;b")]);
        assert!(matches!(at("$file1", false, false, V::ObjectCobol, &forced), Err(Unlocated::Refused(r)) if r.contains("directory path list, pipes or to split index and data-names") && r.contains("2.3.5 of fhname")));
        let forced = env(&[("dd_file1", "<ls")]);
        assert!(matches!(at("$file1", false, false, V::ObjectCobol, &forced), Err(Unlocated::Refused(r)) if r.contains("pipes or to split index and data-names") && r.contains("2.3.5 of fhname")));
        let forced = env(&[("dd_file1", "&/a&/b")]);
        assert!(matches!(at("$file1", false, false, V::ObjectCobol, &forced), Err(Unlocated::Refused(r)) if r.contains("split index and data-names") && r.contains("2.3.5 of fhname"))); // MFN-008
        assert!(matches!(at("$V", false, false, V::ObjectCobol, &env(&[("dd_V", "a"), ("DD_V", "b")])), Err(Unlocated::Refused(r)) if r.contains("both set"))); // MFN-025
        assert_eq!(at("$V", false, false, V::ObjectCobol, &env(&[("dd_V", "a"), ("DD_V", "a")])), Ok("a".into()));
        // Only a leading $ is special: x/$y maps x alone, x$y is one element (MFN-009).
        let xy = env(&[("dd_x", "/a")]);
        assert_eq!(at("x/$y", false, false, V::ObjectCobol, &xy), Ok("/a/$y".into()));
        assert_eq!(at("x/$y", false, false, V::ObjectCobol, &env(&[])), Ok("x/$y".into()));
        assert_eq!(at("x$y", false, false, V::ObjectCobol, &xy), Ok("x$y".into()));
        assert_eq!(at("x$y", false, false, V::ObjectCobol, &env(&[("dd_x$y", "/d")])), Ok("/d".into()));
        // EXTERNAL: $Z before Z, dd_Z before $Z (MFN-011); by what follows the final hyphen (2.3.2 of fhname).
        assert_eq!(at("UT-S-A", false, true, V::ObjectCobol, &oc), Ok("x".into()));
        assert_eq!(at("UT-Z", false, true, V::ObjectCobol, &env(&[("$Z", "/z")])), Ok("/z".into()));
        assert_eq!(at("UT-Z", false, true, V::ObjectCobol, &env(&[("$Z", "/z"), ("Z", "/f")])), Ok("/z".into()));
        assert_eq!(at("UT-Z", false, true, V::ObjectCobol, &env(&[("dd_Z", "/d"), ("$Z", "/z")])), Ok("/d".into()));
        assert!(matches!(at("UT-B", false, true, V::ObjectCobol, &oc), Err(Unlocated::Refused(r)) if r.contains("final")));
        // Lists of paths (2.3.1): shown with `;`; the choice is in mapping_of_cobol_3_2_bb243390044_15145_51.
        let list = env(&[("dd_dir", "/a;/b;")]);
        assert_eq!(at("dir/f", false, false, V::ObjectCobol, &list), Ok("/a/f;/b/f".into())); // MFN-012
        assert_eq!(at("dir/f", false, false, V::ObjectCobol, &env(&[("dd_dir", "/a;/b")])), Ok("/a/f;/b/f".into()));
        // On Windows the separator is `\` and the list is apart by `;` (2.3.1 of fhname, Object COBOL 4.1).
        assert_eq!(at("D\\f", true, false, V::ObjectCobol, &env(&[("dd_D", "c:\\a;c:\\b;")])), Ok("c:\\a\\f;c:\\b\\f".into()));
        assert_eq!(at("D\\f", true, false, V::ObjectCobol, &env(&[("dd_D", "c:\\a;c:\\b")])), Ok("c:\\a\\f;c:\\b\\f".into()));
        assert_eq!(at("D", true, false, V::ObjectCobol, &env(&[("dd_D", "c:\\a")])), Ok("c:\\a".into()));
        assert!(matches!(at("dir/f", false, false, V::ObjectCobol, &env(&[("dd_dir", "/a;;/b")])), Err(Unlocated::Refused(r)) if r.contains("Object COBOL 4.1 gives the current folder there")));
        assert!(matches!(at("dir/f", false, false, V::ObjectCobol, &env(&[("dd_dir", "<ls")])), Err(Unlocated::Refused(r)) if r.contains("sets up a pipe")));
        let clash = env(&[("dd_K", "a"), ("DD_K", "b")]);
        assert!(matches!(at("K", false, false, V::ObjectCobol, &clash), Err(Unlocated::Refused(r)) if r.contains("both")));
        // Levels 1 to 9 keep the previous rules (MFN-050 to MFN-053): $ refused, no list, external Z not $Z.
        let older = |name: &str, ext: bool, e: &dyn Fn(&str) -> Option<std::ffi::OsString>| at(name, false, ext, V::Older, e);
        for name in ["$A", "x/$y"] {
            assert!(matches!(older(name, false, &oc), Err(Unlocated::Refused(r)) if r.contains("tells nothing (2.3 of fhname)")), "{name}");
        }
        assert!(matches!(older("dir/f", false, &env(&[("dd_dir", "/a;/b;")])), Err(Unlocated::Refused(r)) if r.contains("has several paths, /a;/b; (BKFHFHNAMES009)")));
        assert!(matches!(older("dir/f", false, &env(&[("dd_dir", "<ls")])), Err(Unlocated::Refused(r)) if r.contains("sets up a pipe")));
        assert_eq!(older("Z", true, &env(&[("$Z", "/z")])), Ok("Z".into()));
        assert_eq!(older("Z", true, &env(&[("$Z", "/z"), ("Z", "/f")])), Ok("/f".into()));
    }

    /// Levels 16 to 18, Enterprise Developer and Visual COBOL 2.1 to 2.3 Update 2, map every element (BKFHFHNAMEU002 of
    /// Visual COBOL 2.3 Update 2), `dd_` before `DD_` (HRENRHENVV01 of 2.3 Update 2; mgfile of Server Express 4.0 SP2),
    /// and keep an unmapped last `$x` (HHFLCHNAME06). Several paths apart by `;`, on UNIX too (複数パス, BKFHFHNAMES009):
    /// the first where the file is, else the first; OPEN OUTPUT the first, unless SEARCHONCREATE is ON (HRFLRHEXFH29);
    /// `:` is no separator then. COBDATA is reserved on Windows before 2.3 (HRENRHENVV01 of 2.1 to 2.2 Update 2).
    #[test]
    fn mapping_of_2_x_bkfhfhnameu002_bkfhfhnames009() {
        use MappingVersion as V;
        for v in ["VC-2.3", "VC-2.3-U1", "VC-2.3-U2"] {
            assert_eq!(V::of(Some(v)), V::EveryElement, "{v}");
        }
        for v in ["VC-2.1", "VC-2.2", "VC-2.2-U1", "VC-2.2-U2", "LEVEL-16", "LEVEL-17", "LEVEL-18"] {
            assert_eq!(V::of(Some(v)), V::ReservedCobdata, "{v}");
        }
        for v in [V::EveryElement, V::ReservedCobdata] {
            assert_eq!(procedures(v, true), &[Procedure::EVERY]);
            assert_eq!(procedures(v, false), &[Procedure::EVERY]);
        }
        let env = |more: &'static [(&'static str, &'static str)]| move |name: &str| more.iter().find(|(n, _)| *n == name).map(|(_, v)| (*v).into());
        let there = |p: &std::path::Path| matches!(p.to_str(), Some("/b/f" | "c:\\b\\f" | "f"));
        let c = crate::configuration::Configuration::default();
        let none = |_: &std::path::Path| None;
        let mapped = |name: &str, windows: bool, version, subpaths, searched, found: &dyn Fn(&str) -> Option<std::ffi::OsString>| {
            micro_focus_path_on(name, false, Some(windows), false, version, subpaths, &c, &|ch: char| ch.to_string(), found, &none, &there, &Search { searched, present: &there })
        };
        let at = |name: &str, windows: bool, version, found: &dyn Fn(&str) -> Option<std::ffi::OsString>| mapped(name, windows, version, false, true, found);
        let refused = |r: Result<std::path::PathBuf, Unlocated>, part: &str| {
            assert!(matches!(&r, Err(Unlocated::Refused(why)) if why.starts_with("not supported: the file ") && why.contains(part)), "{part}: {r:?}");
        };
        // A path list: the first path with the file; the first in none; the first for OPEN OUTPUT.
        let list = env(&[("dd_D", "/a;/b;")]);
        assert_eq!(at("D/f", false, V::EveryElement, &list), Ok("/b/f".into()));
        assert_eq!(at("D/g", false, V::EveryElement, &list), Ok("/a/g".into()));
        assert_eq!(mapped("D/f", false, V::EveryElement, false, false, &list), Ok("/a/f".into()));
        assert_eq!(at("D/f", false, V::ReservedCobdata, &list), Ok("/b/f".into()));
        // On Windows, with \; by the first element too (Net Express).
        let on_windows = env(&[("dd_D", "c:\\a;c:\\b;")]);
        assert_eq!(at("D\\f", true, V::EveryElement, &on_windows), Ok("c:\\b\\f".into()));
        assert_eq!(at("D\\f", true, V::NetExpress, &on_windows), Ok("c:\\b\\f".into()));
        assert_eq!(mapped("D\\f", true, V::EveryElement, false, false, &on_windows), Ok("c:\\a\\f".into()));
        // `:` is a character of the path at 16 to 18 (only COBOL 3.2 has it for lists).
        assert_eq!(at("C/f", false, V::ReservedCobdata, &env(&[("dd_C", "d:x")])), Ok("d:x/f".into()));
        // dd_ before DD_; DD_ alone.
        assert_eq!(at("E", false, V::EveryElement, &env(&[("dd_E", "/l"), ("DD_E", "/u")])), Ok("/l".into()));
        assert_eq!(at("E", false, V::EveryElement, &env(&[("DD_E", "/u")])), Ok("/u".into()));
        // An unmapped last $x stays.
        assert_eq!(at("A/$X", false, V::EveryElement, &env(&[])), Ok("A/$X".into()));
        // Refused: lists in two elements; an empty entry before the last; a trailing empty entry where the file is only
        // at the name without the list; a library; COBDATA with a path without a separator, or with DIALECT"ACU".
        refused(at("D/E/f", false, V::EveryElement, &env(&[("dd_D", "/a;/b"), ("dd_E", "x;y")])), "both have several paths");
        refused(at("D/f", false, V::EveryElement, &env(&[("dd_D", "/a;;/b")])), "with an empty one before the last");
        refused(at("D/f", false, V::EveryElement, &env(&[("dd_D", "/a;/c;")])), "the list ends with an empty entry");
        assert_eq!(at("D/f", false, V::EveryElement, &env(&[("dd_D", "/a;/c")])), Ok("/a/f".into()));
        refused(at("D/f", false, V::EveryElement, &env(&[("dd_D", "/a;/x/l.lbr")])), "BKFHFHNAMES010");
        refused(at("F", false, V::EveryElement, &env(&[("dd_F", "a;b"), ("COBDATA", "/c")])), "of which a has no separator");
        assert_eq!(at("D/f", false, V::EveryElement, &env(&[("dd_D", "/a;/b"), ("COBDATA", "/c")])), Ok("/b/f".into()));
        refused(mapped("D/f", false, V::EveryElement, true, true, &env(&[("dd_D", "/a;/b"), ("COBDATA", "/c")])), "DIALECT\"ACU\"");
        // COBDATA on Windows: reserved in 2.1 to 2.2 Update 2 and levels 16 to 18; used from 2.3 and on UNIX.
        let cobdata = env(&[("COBDATA", "c:\\d")]);
        refused(at("g", true, V::ReservedCobdata, &cobdata), "HRENRHENVV01 of 2.1, 2.2, 2.2 Update 1 and 2.2 Update 2");
        assert_eq!(at("g", true, V::EveryElement, &cobdata), Ok("c:\\d\\g".into()));
        assert_eq!(at("g", false, V::ReservedCobdata, &env(&[("COBDATA", "/d")])), Ok("/d/g".into()));
        let unknown = reserved_cobdata("g", V::ReservedCobdata, None, &cobdata);
        assert!(matches!(&unknown, Err(Unlocated::Refused(r)) if r.ends_with(cobaltite_rules::Platform::HOW_TO_SET)), "{unknown:?}");
    }

    /// OPEN OUTPUT of a file of a path list before Server Express 4.0 SP2 and Net Express 5.0: "For files opened I/O,
    /// OUTPUT or EXTEND, if the file is not found on any part of the path, it will be created in the first directory in
    /// the search sequence" (3.3.1 of fhname of Net Express 3.0, 3.1, 4.0, Server Express 1.0 and 2.0, Server Express 2.2
    /// in Japanese), so it is looked for; from 4.0 SP2 the first path (fhname of Server Express 4.0 SP2). Refused where
    /// the version may be either.
    #[test]
    fn output_of_lists_before_4_0_sp2_fhname() {
        use MappingVersion as V;
        let found = |name: &str| (name == "dd_D").then(|| std::ffi::OsString::from("/a;/b;"));
        let there = |p: &std::path::Path| p.to_str() == Some("/b/f");
        let c = crate::configuration::Configuration::default();
        let output = |name: &str, version| {
            micro_focus_path_on(name, false, Some(false), false, version, false, &c, &|ch: char| ch.to_string(), &found, &|_: &std::path::Path| None, &there, &Search { searched: false, present: &there })
        };
        for v in ["NE-3.0", "NE-3.1", "NE-4.0", "SX-2.0", "SX-2.2", "LEVEL-11"] {
            assert_eq!(output("D/f", V::of(Some(v))), Ok("/b/f".into()), "{v}");
            assert_eq!(output("D/g", V::of(Some(v))), Ok("/a/g".into()), "{v}");
        }
        for v in ["SX-4.0-SP2", "NE-5.0", "SX-5.0", "NE-5.1", "VC-2.3-U2"] {
            assert_eq!(output("D/f", V::of(Some(v))), Ok("/a/f".into()), "{v}");
        }
        for v in ["LEVEL-12", "SX-4.0-SP1"] {
            let r = output("D/f", V::of(Some(v)));
            assert!(matches!(&r, Err(Unlocated::Refused(why)) if why.contains("is opened OUTPUT and is in /b/f") && why.contains("3.3.1 of fhname")), "{v}: {r:?}");
            assert_eq!(output("D/g", V::of(Some(v))), Ok("/a/g".into()), "{v}");
        }
    }

    /// The file-name mapping of COBOL 3.2, its own and not that of Object COBOL 4.1 (ch 11, p. 51 of the System
    /// Reference Vol 1, B2433-90044, Issue 2 April 1994: BB243390044.15145/51; COBDATA also App L, p. 72 of Vol 2,
    /// B2433-90046: BB243390046.15153/72; EXTERNAL also ch 13, p. 59: BB243390044.15145/59). Level 10 alone is 3.2 or
    /// Object COBOL 4.1, refused where the two differ.
    #[test]
    fn mapping_of_cobol_3_2_bb243390044_15145_51() {
        use std::ffi::OsString;
        use std::path::{Path, PathBuf};
        use MappingVersion as V;
        assert_eq!(V::of(Some("COBOL-3.2")), V::Cobol32);
        assert_eq!(V::of(Some("LEVEL-10")), V::Level10);
        assert_eq!(V::of(Some("OC-4.1")), V::ObjectCobol);
        let c = crate::configuration::Configuration::default();
        type Env = &'static [(&'static str, &'static str)];
        let in_env = |env: Env| move |name: &str| env.iter().find(|(n, _)| *n == name).map(|(_, v)| OsString::from(*v));
        let readable_of = |files: &'static [&'static str]| move |p: &Path| files.iter().any(|f| Path::new(f) == p);
        let on = |name: &str, external: bool, version: MappingVersion, env: Env, files: &'static [&'static str], c: &crate::configuration::Configuration| {
            let mapping = Mapping::MicroFocus { external, windows: Some(false), item: false, version, subpaths: false };
            assigned_path_in(name, mapping, &in_env(env), c, &|ch: char| ch.to_string(), &|_: &Path| None, &readable_of(files), &Search { searched: true, present: &readable_of(files) }, "the file F")
        };
        let at = |name: &str, env: Env| on(name, false, V::Cobol32, env, &[], &c);
        let ok = |p: &str| -> Result<PathBuf, Unlocated> { Ok(p.into()) };
        let refused = |r: Result<PathBuf, Unlocated>, part: &str| {
            assert!(matches!(&r, Err(Unlocated::Refused(why)) if why.contains(part)), "{r:?} has no {part:?}");
        };
        // The first element only, by dd_ or DD_, with the rest after it; `.` written `_`.
        assert_eq!(at("dir/file1", &[("dd_dir", "d2/d4")]), ok("d2/d4/file1"));
        assert_eq!(at("dir1/dir2/file1", &[("dd_dir1", "d2"), ("dd_dir2", "x")]), ok("d2/dir2/file1"));
        assert_eq!(at("file1", &[("dd_file1", "d2")]), ok("d2"));
        assert_eq!(at("file.PNT", &[("dd_file_PNT", "/usr/qa/myfile_pnt")]), ok("/usr/qa/myfile_pnt"));
        assert_eq!(at("G", &[("DD_G", "g")]), ok("g"));
        refused(at("K", &[("dd_K", "a"), ("DD_K", "b")]), "both set");
        // Not mapped: /, - or a digit first; a variable which is empty.
        for name in ["/abs/f", "-f", "1A"] {
            assert_eq!(at(name, &[("dd_", "x"), ("dd_1A", "n"), ("dd_-f", "m")]), ok(name));
        }
        assert_eq!(at("E", &[("dd_E", "")]), ok("E"));
        // Several paths apart by `:`, looked for in turn; a file in none is made in the first.
        let list: Env = &[("dd_dir1", "d1:d2"), ("dd_file1", "f1:f2"), ("dd_cur", ":d1/d2"), ("dd_one", ":f")];
        assert_eq!(on("dir1/file1", false, V::Cobol32, list, &["d2/file1"], &c), ok("d2/file1"));
        assert_eq!(on("dir1/file1", false, V::Cobol32, list, &[], &c), ok("d1/file1"));
        assert_eq!(on("file1", false, V::Cobol32, list, &["f2"], &c), ok("f2"));
        assert_eq!(on("cur/file1", false, V::Cobol32, list, &["d1/d2/file1"], &c), ok("d1/d2/file1"));
        assert_eq!(on("cur/file1", false, V::Cobol32, list, &[], &c), ok("file1"));
        refused(at("one", list), "empty path");
        // EXTERNAL: what follows the final hyphen, by dd_, then the variable alone; $ and it refused; a hyphenated
        // name which nothing maps refused.
        let ext = |name: &str, env: Env| on(name, true, V::Cobol32, env, &[], &c);
        assert_eq!(ext("a-b-c-defg", &[("dd_defg", "x")]), ok("x"));
        assert_eq!(ext("a-b-c-defg", &[("defg", "y")]), ok("y"));
        assert_eq!(ext("masterfile", &[("masterfile", "myfile.cbl")]), ok("myfile.cbl"));
        assert_eq!(at("masterfile", &[("masterfile", "myfile.cbl")]), ok("masterfile"));
        assert_eq!(ext("a-defg", &[("$defg", "z")]), ok("z")); // MFN-011: $Z before Z
        assert_eq!(ext("a-defg", &[("$defg", "z"), ("defg", "f")]), ok("z"));
        assert_eq!(ext("a-defg", &[("dd_defg", "d"), ("$defg", "z")]), ok("d"));
        refused(ext("a-b-c-defg", &[]), "final hyphen");
        assert_eq!(ext("plain", &[]), ok("plain"));
        // $ forces the mapping: dd_, DD_ or $file1; without them status 35 (MFN-006, MFN-007, MFN-010).
        assert_eq!(at("$file1", &[("dd_file1", "x")]), ok("x"));
        assert_eq!(at("$file1", &[("dd_file1", "x"), ("$file1", "y")]), ok("x"));
        assert_eq!(at("$file1", &[("$file1", "y")]), ok("y"));
        assert_eq!(at("$file1", &[("$file1", "a;b")]), ok("a;b"));
        assert_eq!(at("$file1", &[]), Err(Unlocated::Status(*b"35")));
        refused(at("$file1", &[("file1", "y")]), "does not search for file1"); // MFN-026
        refused(at("$file1", &[("dd_file1", "a:b")]), "directory path list");
        refused(at("$file1", &[("$file1", "a:b")]), "directory path list");
        refused(at("$file1", &[("dd_file1", "<ls")]), "It is not supported to a directory path list, pipes or to split index and data-names"); // MFN-008
        refused(at("$file1", &[("dd_file1", "&/a&/b")]), "It is not supported to a directory path list, pipes or to split index and data-names");
        refused(at("$d/f", &[]), "no file-name"); // MFN-027
        // Not done here: %NLS%, & and pipes; a backslash before them names such a file.
        refused(at("%NLS%file1", &[]), "National Language Support");
        refused(at("f", &[("dd_f", "%NLS%file3")]), "National Language Support");
        refused(at("f", &[("dd_f", "&/disk1/data.dat&/disk2/data.idx")]), "index and the data");
        refused(at("f", &[("dd_f", "<ls -l")]), "pipe");
        refused(at("f", &[("dd_f", ">pr -h Title")]), "pipe");
        refused(at("f", &[("dd_f", "|proc")]), "pipe");
        assert_eq!(at("f", &[("dd_f", "\\&x")]), ok("&x"));
        // COBDATA: after each directory, from the current one; it begins with a colon; not for - or /.
        let data: Env = &[("COBDATA", ":demo:user"), ("dd_m", "g")];
        assert_eq!(on("f", false, V::Cobol32, data, &["user/f"], &c), ok("user/f"));
        assert_eq!(on("f", false, V::Cobol32, data, &[], &c), ok("f"));
        assert_eq!(on("1A", false, V::Cobol32, data, &["demo/1A"], &c), ok("demo/1A"));
        assert_eq!(on("-f", false, V::Cobol32, data, &["demo/-f"], &c), ok("-f"));
        assert_eq!(on("m", false, V::Cobol32, data, &["g"], &c), ok("g"));
        refused(on("m", false, V::Cobol32, data, &["demo/g"], &c), "does not tell whether COBDATA also applies");
        refused(on("f", false, V::Cobol32, &[("COBDATA", "demo")], &[], &c), "must begin with a colon");
        refused(on("dir1/f", false, V::Cobol32, &[("COBDATA", ":demo"), ("dd_dir1", "a:b")], &[], &c), "whether COBDATA applies");
        // A variable which setenv gave another value than the environment had.
        let set = crate::configuration::Configuration { environment: vec![("dd_O".into(), "v".into())], overridden: vec!["dd_O".into()], ..Default::default() };
        refused(on("O", false, V::Cobol32, &[("dd_O", "v")], &[], &set), "override values already set");
        // UNIX only.
        let elsewhere = |windows| {
            let mapping = Mapping::MicroFocus { external: false, windows, item: false, version: V::Cobol32, subpaths: false };
            assigned_path_in("f", mapping, &in_env(&[]), &c, &|ch: char| ch.to_string(), &|_: &Path| None, &|_: &Path| false, &Search { searched: true, present: &|_: &Path| false }, "the file F")
        };
        refused(elsewhere(Some(true)), "that of UNIX");
        refused(elsewhere(None), cobaltite_rules::Platform::HOW_TO_SET);
        // The external file mapper, which only Windows has and no page of 3.2 tells of (HRRTRHRTCF06).
        let mapper = crate::configuration::Configuration { mapper: true, ..Default::default() };
        refused(on("f", false, V::Cobol32, &[], &[], &mapper), "external file mapper");
        refused(on("f", false, V::Level10, &[], &[], &mapper), "name the product, as MF:COBOL-3.2 or MF:OC-4.1");
        // Level 10 alone: the same file by both, or refused (MFN-010, MFN-011).
        let ten = |name: &str, env: Env| on(name, false, V::Level10, env, &[], &c);
        assert_eq!(ten("F", &[]), ok("F"));
        assert_eq!(ten("dir/f", &[("dd_dir", "d")]), ok("d/f"));
        assert_eq!(ten("$file1", &[("dd_file1", "/a")]), ok("/a"));
        assert_eq!(ten("$file1", &[("$file1", "/a")]), ok("/a"));
        assert_eq!(ten("$x", &[]), Err(Unlocated::Status(*b"35")));
        assert_eq!(on("UT-Z", true, V::Level10, &[("$Z", "/z")], &[], &c), ok("/z"));
        refused(ten("dir/f", &[("dd_dir", "a:b")]), "name the product, as MF:COBOL-3.2 or MF:OC-4.1");
        refused(ten("$file1", &[("dd_file1", "a;b")]), "name the product, as MF:COBOL-3.2 or MF:OC-4.1");
        // Object COBOL 4.1 lists (2.3.1): the path with the file, else the first, also for OPEN OUTPUT (MFN-012, MFN-013).
        let output = |name: &str, env: Env, files: &'static [&'static str]| {
            let mapping = Mapping::MicroFocus { external: false, windows: Some(false), item: false, version: V::ObjectCobol, subpaths: false };
            assigned_path_in(name, mapping, &in_env(env), &c, &|ch: char| ch.to_string(), &|_: &Path| None, &readable_of(files), &Search { searched: false, present: &readable_of(files) }, "the file F")
        };
        let list: Env = &[("dd_dir", "/a;/b;")];
        assert_eq!(on("dir/f", false, V::ObjectCobol, list, &["/b/f"], &c), ok("/b/f"));
        assert_eq!(on("dir/f", false, V::ObjectCobol, list, &[], &c), ok("/a/f"));
        assert_eq!(output("dir/f", list, &["/b/f"]), ok("/b/f"));
        assert_eq!(output("dir/f", list, &[]), ok("/a/f"));
        refused(output("dir/f", &[("dd_dir", "/a;/c;")], &["f"]), "2.3.1 of fhname, Object COBOL 4.1; BKFHFHNAMES009"); // MFN-035
        assert_eq!(on("dir/f", false, V::ObjectCobol, &[("dd_dir", "/a;/b"), ("COBDATA", "/c")], &["/b/f"], &c), ok("/b/f"));
        refused(on("F", false, V::ObjectCobol, &[("dd_F", "a;b"), ("COBDATA", "/c")], &[], &c), "2.3.1, 2.3.7 of fhname (Object COBOL 4.1); BKFHFHNAMES009, HRENRHENVV01");
        refused(on("dir/f", false, V::ObjectCobol, &[("dd_dir", "/a;;/b")], &[], &c), "Object COBOL 4.1 gives the current folder there");
        assert_eq!(on("$file1", false, V::ObjectCobol, &[("dd_file1", "")], &[], &c), Err(Unlocated::Status(*b"35")));
        // The same on Windows: backslash separator, list apart by `;`, COBDATA as for other versions (MFN-012).
        let on_win = |name: &str, env: Env, files: &'static [&'static str], subpaths: bool| {
            let mapping = Mapping::MicroFocus { external: false, windows: Some(true), item: false, version: V::ObjectCobol, subpaths };
            assigned_path_in(name, mapping, &in_env(env), &c, &|ch: char| ch.to_string(), &|_: &Path| None, &readable_of(files), &Search { searched: true, present: &readable_of(files) }, "the file F")
        };
        let win_list: Env = &[("dd_D", "c:\\a;c:\\b;")];
        assert_eq!(on_win("D\\f", win_list, &["c:\\b\\f"], false), ok("c:\\b\\f"));
        assert_eq!(on_win("D\\g", win_list, &[], false), ok("c:\\a\\g"));
        assert_eq!(on_win("D\\f", &[("dd_D", "c:\\a;c:\\b"), ("COBDATA", "c:\\c")], &["c:\\b\\f"], false), ok("c:\\b\\f"));
        refused(on_win("F", &[("dd_F", "a;b"), ("COBDATA", "c:\\c")], &[], false), "2.3.1, 2.3.7 of fhname (Object COBOL 4.1); BKFHFHNAMES009, HRENRHENVV01");
        assert_eq!(on_win("F", &[("COBDATA", "c:\\d1;c:\\d2")], &["c:\\d2\\F"], false), ok("c:\\d2\\F"));
        // DIALECT"ACU" with COBDATA at Object COBOL 4.1: pages 2.3.1 and 2.3.7 are named too (MFN-030).
        let acu_mapping = Mapping::MicroFocus { external: false, windows: Some(false), item: false, version: V::ObjectCobol, subpaths: true };
        let acu = assigned_path_in(
            "dir/f", acu_mapping, &in_env(&[("dd_dir", "/a;/b"), ("COBDATA", "/c")]), &c, &|ch: char| ch.to_string(), &|_: &Path| None,
            &readable_of(&[]), &Search { searched: true, present: &readable_of(&[]) }, "the file F",
        );
        assert!(matches!(&acu, Err(Unlocated::Refused(w)) if w.contains("DIALECT\"ACU\"") && w.contains("(2.3.1, 2.3.7 of fhname (Object COBOL 4.1); BKFHFHNAMES009, HRENRHENVV01)")), "{acu:?}");
    }

    /// A name as written is cut at the first space or X'00', and an empty name stops at OPEN with EMPTY_NAME; the standard
    /// files stdin, stdout and stderr are refused with the word, and no environment variable is read (3021-3-602-50,
    /// pp. 124, 125 and 129).
    #[test]
    fn names_as_written_3021_3_602_50_p_124() {
        assert_eq!(name_as_written(b"f.dat rest"), b"f.dat");
        assert_eq!(name_as_written(b"f.dat\0rest"), b"f.dat");
        assert_eq!(name_as_written(b" e.dat"), b"");
        let hitachi = FileRules { names_as_written: true, ..Default::default() };
        assert_eq!(without_name(&hitachi), EMPTY_NAME);
        assert_eq!(not_known(EMPTY_NAME), Some("as its name is empty: it ends at the first space or X'00' (3021-3-602-50, p. 124)"));
        assert_eq!(without_name(&FileRules { has_gnucobol_statuses: true, ..Default::default() }), *b"31");
        assert_eq!(without_name(&FileRules::default()), NO_NAME);
        let c = crate::configuration::Configuration::default();
        let env = |name: &str| (name == "DD_f.dat").then(|| std::ffi::OsString::from("/elsewhere"));
        let at = |name: &str| {
            assigned_path_in(name, Mapping::AsWritten, &env, &c, &|ch: char| ch.to_string(), &|_: &std::path::Path| None, &|_: &std::path::Path| false, &Search { searched: true, present: &|_: &std::path::Path| false }, "the file F")
        };
        assert_eq!(at("f.dat rest"), Ok("f.dat".into()));
        assert_eq!(at("f.dat\0rest"), Ok("f.dat".into()));
        assert_eq!(at(" e.dat"), Ok(std::path::PathBuf::new()));
        assert_eq!(at("STDOUT"), Ok("STDOUT".into()));
        assert_eq!(at("./stdout"), Ok("./stdout".into()));
        for word in ["stdin", "stdout", "stderr"] {
            let expected = format!("not supported: the file F is assigned to {word}, which is a standard file of the process (3021-3-602-50, p. 125) and not done yet");
            assert_eq!(at(word), Err(Unlocated::Refused(expected)), "{word}");
        }
    }

    /// Device names of Micro Focus (device_name_detection, HRRTRHRTCF1S; デバイス名の割り当て, BKFHFHNAMES011; Table
    /// 14-1 of prdevc, Object COBOL 4.1; 15.2.1 of prdevc, Server Express 4.0 SP2), after the filename mapping.
    #[test]
    fn device_names_of_micro_focus() {
        let (windows, unix) = (Some(true), Some(false));
        let on = |name: &str, platform| micro_focus_device(name, platform);
        let refused = |name: &str, platform, page: &str| matches!(on(name, platform), Err(r) if r.starts_with("not supported") && r.contains(page));
        // UNIX: six names, in their case; LPT1 and LPT2 are files, as PRINTER and PRINTER-1 have them.
        for (name, device) in [(":CI:", Device::Input), ("stdin", Device::Input), (":CO:", Device::Output), ("stdout", Device::Output), (":CE:", Device::Error), ("stderr", Device::Error)] {
            assert_eq!(on(name, unix), Ok(Some(device)), "{name}");
        }
        assert_eq!(on("LPT1", unix), Ok(None));
        assert_eq!(on("LPT2", unix), Ok(None));
        assert_eq!(on("data.txt", unix), Ok(None));
        for name in ["STDOUT", "NUL", "CON", "con:", "LPT3", "COM1", ":BB", "ERR"] {
            assert!(refused(name, unix, "15.2.1"), "{name}");
        }
        // Windows: in any case, and a colon after some.
        for (name, device) in [
            (":CI:", Device::Input), (":ci", Device::Input), ("RDR", Device::Input), ("stdin", Device::Input),
            (":CO:", Device::Output), (":CO", Device::Output), ("STDOUT", Device::Output),
            (":CE:", Device::Error), ("ERR", Device::Error), ("err:", Device::Error), ("StdErr", Device::Error),
            ("con", Device::Console), ("CON:", Device::Console), (":BB", Device::Null), ("nul", Device::Null),
        ] {
            assert_eq!(on(name, windows), Ok(Some(device)), "{name}");
        }
        for name in ["LPT1", "lpt1:", "PRN", ":LP", "LST", "LPT", "LPT9"] {
            assert!(refused(name, windows, "printer"), "{name}");
        }
        for name in ["COM1", "com2:", "COM3", "AUX"] {
            assert!(refused(name, windows, "port"), "{name}");
        }
        assert!(refused("PUN", windows, "auxiliary"));
        assert!(refused("NUL:", windows, "colon"));
        assert_eq!(on("LPT1.TXT", windows), Ok(None));
        // Not known: the same on both, or refused.
        assert_eq!(on(":CO:", None), Ok(Some(Device::Output)));
        assert_eq!(on("stdin", None), Ok(Some(Device::Input)));
        assert_eq!(on("data.txt", None), Ok(None));
        assert!(matches!(on("NUL", None), Err(r) if r.ends_with(cobaltite_rules::Platform::HOW_TO_SET)));
        // After the mapping, and only with device_name_detection on.
        let c = crate::configuration::Configuration::default();
        let found = |name: &str| (name == "dd_REPORT").then(|| ":CO:".into());
        let nothing = |_: &std::path::Path| None;
        let never = |_: &std::path::Path| false;
        let at = |name: &str, c: &crate::configuration::Configuration| micro_focus_path_on(name, false, unix, false, MappingVersion::EveryElement, false, c, &|ch: char| ch.to_string(), &found, &nothing, &never, &Search { searched: true, present: &never });
        assert_eq!(at("REPORT", &c), Err(Unlocated::Device(Device::Output)));
        assert_eq!(at("stderr", &c), Err(Unlocated::Device(Device::Error)));
        let off = crate::configuration::Configuration { device_names: false, ..Default::default() };
        assert_eq!(at("stderr", &off), Ok("stderr".into()));
        assert_eq!(at("NUL", &off), Ok("NUL".into()));
        // Which files can be on a device, in which mode (16.2.2 of prdevc, Object COBOL 4.1).
        let why = |device: Device, organization, keyed, mode| device_refused("F", &device, organization, keyed, mode);
        assert_eq!(why(Device::Output, Organization::Lines, false, OpenMode::Output), None);
        assert_eq!(why(Device::Output, Organization::Fixed, false, OpenMode::Extend), None);
        assert_eq!(why(Device::Input, Organization::Lines, false, OpenMode::Input), None);
        assert_eq!(why(Device::Console, Organization::Lines, false, OpenMode::Input), None);
        assert!(why(Device::Output, Organization::Fixed, true, OpenMode::Output).is_some_and(|r| r.contains("relative or indexed")));
        assert!(why(Device::Output, Organization::Headed, false, OpenMode::Output).is_some_and(|r| r.contains("varying")));
        assert!(why(Device::Console, Organization::Lines, false, OpenMode::Both).is_some_and(|r| r.contains("I-O")));
        assert!(why(Device::Input, Organization::Lines, false, OpenMode::Output).is_some());
        assert!(why(Device::Error, Organization::Lines, false, OpenMode::Input).is_some());
        assert!(why(Device::Null, Organization::Lines, false, OpenMode::Input).is_some());
    }

    /// [MF] The point UFI009 accepted: REWRITE of a line by a shorter one is successful (HRLHLHPDFB05), with spaces up to the end of the old line.
    #[test]
    fn a_shorter_line_is_filled_ufi009_hrlhlhpdfb05() {
        with_file("mf-shorter", |path| {
            std::fs::write(path, "abcd\nefgh\n").unwrap();
            let mut policy = cobaltite_rules::unspecified::Policy::default();
            policy.take("UFI009=unguaranteed").unwrap();
            let rules = FileRules { has_micro_focus_statuses: true, lines_of_micro_focus: true, windows: Some(false), ..FileRules::default() };
            let mut f = SequentialFile::new(Organization::Lines, 4, rules).under(policy);
            let mut record = [0; 4];
            assert_eq!((f.open(path, OpenMode::Both), f.read(&mut record).0, f.rewrite(b"xy  ")), (OK, OK, OK));
            assert_eq!((f.read(&mut record).0, &record, f.close()), (OK, b"efgh", OK));
            assert_eq!(std::fs::read(path).unwrap(), b"xy  \nefgh\n");
        });
    }

    /// [MF] A part record at the end of the file is 9/018 (emrunt of Server Express 2.0), and the READ after it 46 (HRLHLPDF613U908); the others give 04.
    #[test]
    fn a_part_record_hrlhlpdf613u908() {
        with_file("part-record", |path| {
            std::fs::write(path, "aaaabb").unwrap();
            let read = |rules| {
                let mut f = SequentialFile::new(Organization::Fixed, 4, rules);
                assert_eq!(f.open(path, OpenMode::Input), OK);
                [(); 3].map(|_| f.read(&mut [0; 4]).0)
            };
            assert_eq!(read(FileRules { has_micro_focus_statuses: true, ..FileRules::default() }), [OK, PART_RECORD, *b"46"]);
            assert_eq!(read(FileRules::default()), [OK, WRONG_LENGTH, AT_END]);
        });
    }

    /// [MF] OPEN which makes a file in a folder which is not there: 9/009 (HRERRHRERR0B). One which does not make it is the point UFI055: 35 is for a file
    /// which is not present (HRLHLPDF613U907).
    #[test]
    fn a_folder_which_is_not_there_hrerrhrerr0b_hrlhlpdf613u907() {
        let path = std::env::temp_dir().join(format!("cobaltite-{}-no-folder", std::process::id())).join("f.dat");
        let mf = FileRules { has_micro_focus_statuses: true, ..FileRules::default() };
        for mode in [OpenMode::Output, OpenMode::Both, OpenMode::Extend] {
            let mut f = SequentialFile::new(Organization::Fixed, 4, mf).optional_for_update(true);
            assert_eq!((f.refused_before("F", &path, mode), f.open(&path, mode)), (Ok(()), NO_FOLDER), "{mode:?}");
        }
        let mut f = SequentialFile::new(Organization::Fixed, 4, mf);
        let refused = f.refused_before("F", &path, OpenMode::Input).unwrap_err();
        assert!(refused.starts_with("not supported: OPEN INPUT of the file F, whose folder is not there (UFI055 "), "{refused}");
        assert_eq!(f.open(&path, OpenMode::Input), *b"35");
        let mut policy = cobaltite_rules::unspecified::Policy::default();
        policy.take("UFI055=unguaranteed").unwrap();
        assert_eq!(f.under(policy).refused_before("F", &path, OpenMode::Input), Ok(()));
        // Other dialects have no such point.
        assert_eq!(SequentialFile::new(Organization::Fixed, 4, FileRules::default()).refused_before("F", &path, OpenMode::Input), Ok(()));
    }

    /// OPEN of what may only be read gives 37 (HRLHLPDF613U907; cobc 3.2), whether the file, its folder or the whole file system is protected.
    #[test]
    fn a_read_only_file_system_hrlhlpdf613u907() {
        for rules in [FileRules::default(), FileRules { has_micro_focus_statuses: true, ..FileRules::default() }] {
            for is_created in [false, true] {
                let status = |kind: ErrorKind| not_opened(&kind.into(), is_created, &rules);
                assert_eq!([ErrorKind::PermissionDenied, ErrorKind::ReadOnlyFilesystem, ErrorKind::StorageFull].map(status), [*b"37", *b"37", FAILED]);
            }
        }
    }

    /// On a full disk CLOSE tells once in the run that records which WRITE left in the buffer (HRFLRHEXFH26) may be missing; a WRITE
    /// which has the status of a full disk itself leaves nothing to tell. That is 9/007 for Micro Focus (BKFHFHFSTAS008), 34 for the others.
    #[cfg(target_os = "linux")]
    #[test]
    fn records_which_close_cannot_write_are_told_once_hrflrhexfh26() {
        let full = Path::new("/dev/full");
        let written = |record: &[u8]| {
            let rules = FileRules { has_micro_focus_statuses: true, ..FileRules::default() };
            let mut f = SequentialFile::new(Organization::Fixed, record.len(), rules);
            f.named("F", full);
            assert_eq!(f.open(full, OpenMode::Output), OK);
            let statuses = (f.write(record, None), f.close());
            assert_eq!(f.take_output(), None);
            (statuses, f.take_unsaved())
        };
        let told = |(statuses, text): ((Status, Status), Option<String>)| {
            assert_eq!(statuses, (OK, DISK_FULL));
            text.map(|t| t.starts_with("warning: the end of the file F (/dev/full) could not be written, so records may be missing in it although their WRITE was successful: "))
        };
        assert_eq!(told(written(b"AB")), Some(true));
        assert_eq!(told(written(b"AB")), None);
        crate::keyed::forget_unsaved();
        assert_eq!(told(written(b"AB")), Some(true));
        crate::keyed::forget_unsaved();
        assert_eq!(written(&[b'A'; 9000]), ((DISK_FULL, OK), None));
        assert_eq!(FileRules::default().status(Err(ErrorKind::StorageFull.into())), *b"34");
    }

    /// [MF] A WRITE which is put on the disk (HRCDRHCDIR7D) and cannot be leaves nothing of its record, and the records before it stay, also those
    /// which were written before it was turned on.
    #[cfg(target_os = "linux")]
    #[test]
    fn what_cannot_be_put_through_is_taken_back_hrcdrhcdir7d() {
        let folder = std::env::temp_dir().join(format!("cobaltite-through-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("data");
        std::fs::write(&path, b"old").unwrap();
        let rules = FileRules { has_micro_focus_statuses: true, ..FileRules::default() };
        let mut f = SequentialFile::new(Organization::Fixed, 3, rules);
        assert_eq!((f.open(&path, OpenMode::Extend), f.write(b"one", None)), (OK, OK));
        assert_eq!(std::fs::read(&path).unwrap(), b"old");
        f.put_through(true);
        assert_eq!(std::fs::read(&path).unwrap(), b"oldone");
        assert_eq!(f.write(b"two", None), OK);
        assert_eq!(std::fs::read(&path).unwrap(), b"oldonetwo");
        // As a disk which takes only some of the bytes.
        std::fs::write(&path, b"oldonetwoth").unwrap();
        assert_eq!(f.through(DISK_FULL), DISK_FULL);
        assert_eq!(std::fs::read(&path).unwrap(), b"oldonetwo");
        assert_eq!((f.write(b"new", None), f.close()), (OK, OK));
        assert_eq!(std::fs::read(&path).unwrap(), b"oldonetwonew");
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// [MF] After a WRITE which was taken back so (HRCDRHCDIR7D) the printer is where it was: LINAGE-COUNTER is as before, and CLOSE has no line to end.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_line_which_was_taken_back_is_not_ended_hrcdrhcdir7d() {
        let full = Path::new("/dev/full");
        let opened = || {
            let rules = FileRules { has_micro_focus_statuses: true, ..FileRules::default() };
            let mut f = SequentialFile::new(Organization::Print, 2, rules);
            assert_eq!(f.open(full, OpenMode::Output), OK);
            f.put_through(true);
            f
        };
        let mut f = opened();
        assert_eq!((f.write(b"AB", Some((Advance::Lines(1), false))), f.close()), (DISK_FULL, OK));
        let mut f = opened();
        let page = Page { lines: 5, footing: None, top: 1, bottom: 0 };
        assert_eq!(f.start_page(page), OK);
        assert_eq!(f.write_on_page(b"AB", Some((Advance::Lines(2), false)), None).status, DISK_FULL);
        assert_eq!((f.line(), f.close()), (1, OK));
    }

    /// A file on a device: the records read are those which are given, and those written are taken.
    #[test]
    fn files_on_devices() {
        let mut f = SequentialFile::new(Organization::Lines, 5, FileRules::default());
        assert_eq!(f.open_device(Device::Console, OpenMode::Output), OK);
        assert_eq!(f.write(b"ab   ", None), OK);
        assert_eq!(f.take_output(), Some((Device::Output, b"ab\n".to_vec())));
        assert_eq!(f.write(b"cd   ", None), OK);
        assert_eq!(f.close(), OK);
        assert_eq!(f.take_output(), Some((Device::Output, b"cd\n".to_vec())));
        assert_eq!(f.open_device(Device::Input, OpenMode::Input), OK);
        let mut input: &[u8] = b"xy\nz";
        let mut record = [0; 5];
        f.feed(&mut input).unwrap();
        assert_eq!(f.read(&mut record), (OK, 2));
        assert_eq!(&record, b"xy   ");
        assert_eq!(input, b"z");
        f.feed(&mut input).unwrap();
        assert_eq!(f.read(&mut record).0, OK);
        f.feed(&mut input).unwrap();
        assert_eq!(f.read(&mut record).0, AT_END);
        assert_eq!(f.close(), OK);
        let mut n = SequentialFile::new(Organization::Fixed, 3, FileRules::default());
        assert_eq!(n.open_device(Device::Null, OpenMode::Output), OK);
        assert_eq!(n.write(b"abc", None), OK);
        assert_eq!(n.take_output(), Some((Device::Null, Vec::new())));
    }

    /// HRERRHRERR18: the status of a broken pipe is 9 and the number 42 in a byte, which a message tells as 9/042; the others
    /// are characters.
    #[test]
    fn the_status_of_a_broken_pipe_hrerrhrerr18() {
        assert_eq!((status_bytes(BROKEN_PIPE), status_text(BROKEN_PIPE)), ([b'9', 0x2A], "9/042".to_string()));
        assert_eq!((status_bytes(FILE_LOCKED), status_text(FILE_LOCKED)), ([b'9', 0x41], "9/065".to_string()));
        assert_eq!((status_bytes(RECORD_LOCKED), status_text(RECORD_LOCKED)), ([b'9', 0x44], "9/068".to_string()));
        // Which of them leave the record area as it is, so that FDCLEAR does not clear it (HRLHLHPDFC0E).
        assert_eq!([*b"21", *b"22", *b"24", *b"34"].map(leaves_record_area), [true; 4]);
        assert_eq!([OK, *b"02", FAILED, *b"44", *b"48", DISK_FULL, RECORD_LOCKED].map(leaves_record_area), [false; 7]);
        assert_eq!((status_bytes(DISK_FULL), status_text(DISK_FULL)), ([b'9', 7], "9/007".to_string()));
        assert_eq!((status_bytes(OK), status_text(*b"35")), (*b"00", "35".to_string()));
    }

    /// A command which ends at once: the WRITE tells of the broken pipe, OPEN starts the command again, and CLOSE after such a
    /// WRITE has the status 00 (HRERRHRERR18; BKFHFHNAMES013).
    #[cfg(unix)]
    #[test]
    fn a_broken_pipe_is_opened_again_hrerrhrerr18() {
        let policy = cobaltite_rules::unspecified::Policy::default();
        let pipe = Pipe { way: Way::Output, command: "exit 5".into(), variables: Vec::new() };
        let mut f = SequentialFile::new(Organization::Lines, 5, FileRules::default());
        for _ in 0..2 {
            assert_eq!(f.open_pipe("F", &pipe, &policy), Ok(OK));
            assert!(f.is_on_pipe());
            assert!((0..1_000_000).any(|_| f.write(b"ab   ", None) == BROKEN_PIPE));
            assert_eq!(f.write(b"cd   ", None), BROKEN_PIPE);
        }
        assert_eq!((f.close(), f.take_refusal(), f.is_open()), (OK, None, false));
        // One which ended without a WRITE is told by its exit code (UFI020).
        assert_eq!(f.open_pipe("F", &pipe, &policy), Ok(OK));
        assert_eq!(f.close(), OK);
        assert!(f.take_refusal().is_some_and(|why| why.contains("(UFI020 ")));
    }

    /// The parts of an assignment-name of IBM (p. 142 of SC27-8713-03).
    #[test]
    fn assignment_names_of_ibm() {
        assert_eq!(external_name("UT-S-MASTER"), Some("MASTER"));
        assert_eq!(external_name("AS-MASTER"), Some("MASTER"));
        assert_eq!(external_name("MASTER"), Some("MASTER"));
        assert_eq!(external_name("MASTER-"), None);
        assert!(is_vsam_sequential("UT-AS-MASTER"));
        assert!(is_vsam_sequential("AS-MASTER"));
        assert!(!is_vsam_sequential("S-MASTER"));
        assert!(!is_vsam_sequential("MASTER"));
    }
}

/// What OPEN, CLOSE and the like give when there is no tape to do more with.
pub const NO_TAPE: Status = *b"07";

/// How an operation with a file ended, by its status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    Succeeded,
    /// The end of the file, or an invalid key, which the statement can have a phrase for.
    Failed,
    Error,
}

pub fn ending(status: Status) -> Ending {
    match status[0] {
        b'0' => Ending::Succeeded,
        b'1' | b'2' => Ending::Failed,
        _ => Ending::Error,
    }
}

/// Why the program ends after an operation with a file, which it has neither a FILE STATUS
/// nor a declarative for.
/// `rm_statuses`: FILETYPE"21", see [`crate::rm_statuses`].
pub fn failed_text(what: &str, name: &str, path: &Path, status: Status, rm_statuses: bool) -> String {
    let status = if rm_statuses { crate::rm_statuses::text(status) } else { status_text(status) };
    crate::end_of_run::error(format!("{what} {name} ({}) failed with the status {status}", path.display()))
}

/// Why a file which was left open could not be closed at the end.
pub fn not_closed_text(name: &str) -> String {
    crate::end_of_run::error(format!("{name} could not be written"))
}

/// The status of OPEN for a file which an environment variable of IBM does not allocate (p. 143 of
/// SC27-8713-03: "If the environment variable does not contain a valid PATH or DSN option or if the dynamic
/// allocation fails, then attempting to open the file results in file status 98").
pub const NOT_ALLOCATED: Status = *b"98";

/// How the name which a file is assigned to becomes a path, by environment variables (the rule
/// run.files.variable-contents).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Mapping {
    /// `DD_` and the name, or else the name, has the path.
    ByName,
    /// IBM: `DD_` and the name stands for the DD statement and has a path; the name alone holds the options of
    /// a dynamic allocation for such a file ([`allocation`]).
    Allocated(Allocated),
    /// Micro Focus, element by element (ファイル名マッピング, BKFHFHNAMEU002 of Enterprise Developer 11.0).
    /// `external`: the file is ASSIGN TO EXTERNAL, or ASSIGN"EXTERNAL" makes it so, when an element is also
    /// mapped by itself. `windows`: whether the separator of the elements is that of Windows, `\`, or that of
    /// UNIX, `/`; `None` if the platform is not known.
    /// `item`: the name is the value of a data item, not a literal. `version`: which procedure the version of Micro
    /// Focus has, see [`MappingVersion`]. `subpaths`: the program is compiled with DIALECT"ACU", so that a name with
    /// a sub-path is looked for in the locations of COBDATA too (HRENRHENVV01), see [`with_cobdata`].
    MicroFocus { external: bool, windows: Option<bool>, item: bool, version: MappingVersion, subpaths: bool },
    /// The name as written, cut at the first space or X'00' (3021-3-602-50, pp. 124 and 129), which is the path:
    /// no environment variable is read.
    AsWritten,
}

/// A name as written, cut at the first X'20' or X'00' (3021-3-602-50, pp. 124 and 129).
pub fn name_as_written(name: &[u8]) -> &[u8] {
    let end = name.iter().position(|&b| b == b' ' || b == 0).unwrap_or(name.len());
    &name[..end]
}

/// Why a file cannot be found: the status of OPEN, or what is not supported.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unlocated {
    Status(Status),
    Refused(String),
    /// It is no file but a device of Micro Focus ([`micro_focus_device`]), or a process which its name starts
    /// ([`crate::pipes`]).
    Device(Device),
}

/// The device of Micro Focus which a file of this name, after the filename mapping, is on, with `device_name_detection`
/// on, its default (HRRTRHRTCF1S); `None` for a file. Device names come from the static, the dynamic or the external
/// assignment of names (デバイス名の割り当て, BKFHFHNAMES011), so the name is the one which the mapping gives. Where
/// a page tells a name but not what the device does with records, as for printers and ports, it is refused.
///
/// On UNIX, as Server Express 4.0 SP2 has them, in the case they are in (15.2.1 of prdevc): `:CI:` and `stdin` are
/// the standard input, `:CO:` and `stdout` the standard output, `:CE:` and `stderr` the standard error. LPT1 and
/// LPT2, which PRINTER and PRINTER-1 are assigned to, are files of that name in the current directory (15.2.3 of
/// prdevc; ディスクへのプリンター出力の書き込み, BKCGCGRMCIS002F004). The other names of HRRTRHRTCF1S, which names no
/// platform, and of BKFHFHNAMES011, are refused, as that version has no such devices on UNIX.
///
/// On Windows, as the 32-bit run-time system of Object COBOL 4.1 has them (Table 14-1 of prdevc) and HRRTRHRTCF1S,
/// in any case, as BKFHFHNAMES011 assigns "con" and "lpt1:": `:CI:`, `:CI`, `RDR` and `STDIN` are the standard input,
/// `:CO:`, `:CO` and `STDOUT` the standard output, `:CE:`, `ERR` and `STDERR` the standard error, `CON` the console,
/// `:BB` and `NUL` discard what is written. A colon may follow CON, PRN, LPT1 to LPT3, COM1 and COM2 (BKFHFHNAMES011),
/// and ERR (Table 14-1).
pub fn micro_focus_device(name: &str, windows: Option<bool>) -> Result<Option<Device>, String> {
    match windows {
        Some(true) => device_on_windows(name),
        Some(false) => device_on_unix(name),
        None => {
            let (on_windows, on_unix) = (device_on_windows(name), device_on_unix(name));
            if on_windows != on_unix {
                return Err(format!(
                    "not supported: the file {name}, as its name means something else on Windows (Table 14-1 of prdevc, \
                     Object COBOL 4.1; BKFHFHNAMES011) than on UNIX (15.2.1 of prdevc, Server Express 4.0 SP2), and the \
                     platform is not known: {}",
                    cobaltite_rules::Platform::HOW_TO_SET
                ));
            }
            on_windows
        }
    }
}

fn device_on_unix(name: &str) -> Result<Option<Device>, String> {
    match name {
        ":CI:" | "stdin" => Ok(Some(Device::Input)),
        ":CO:" | "stdout" => Ok(Some(Device::Output)),
        ":CE:" | "stderr" => Ok(Some(Device::Error)),
        "LPT1" | "LPT2" => Ok(None),
        _ if is_detected(name.strip_suffix(':').unwrap_or(name)) => Err(format!(
            "not supported: the file {name}, a device by device_name_detection (HRRTRHRTCF1S), which names no platform, \
             and by デバイス名の割り当て (BKFHFHNAMES011), while on UNIX the devices are only :CI:, stdin, :CO:, stdout, :CE: \
             and stderr, in that case (15.2.1 of prdevc, Server Express 4.0 SP2), and LPT1 and LPT2 are files (15.2.3; \
             BKCGCGRMCIS002F004): no page tells which counts on UNIX"
        )),
        _ => Ok(None),
    }
}

fn device_on_windows(name: &str) -> Result<Option<Device>, String> {
    let upper = name.to_ascii_uppercase();
    let bare = match upper.strip_suffix(':') {
        Some(b @ ("CON" | "PRN" | "LPT1" | "LPT2" | "LPT3" | "COM1" | "COM2" | "ERR")) => b,
        _ => upper.as_str(),
    };
    let refused = |why: &str| Err(format!("not supported: the file {name}, {why}"));
    let numbered = |prefix: &str| bare.strip_prefix(prefix).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    match bare {
        ":CI:" | ":CI" | "RDR" | "STDIN" => Ok(Some(Device::Input)),
        ":CO:" | ":CO" | "STDOUT" => Ok(Some(Device::Output)),
        ":CE:" | "ERR" | "STDERR" => Ok(Some(Device::Error)),
        "CON" => Ok(Some(Device::Console)),
        ":BB" | "NUL" => Ok(Some(Device::Null)),
        ":LP" | "LPT" | "LST" | "PRN" => refused(
            "a printer (Table 14-1 of prdevc, Object COBOL 4.1; HRRTRHRTCF1S; BKFHFHNAMES011), and no page tells what is \
             printed, nor how",
        ),
        _ if numbered("LPT") => refused(
            "a printer (Table 14-1 of prdevc, Object COBOL 4.1; HRRTRHRTCF1S; BKFHFHNAMES011), and no page tells what is \
             printed, nor how",
        ),
        "AUX" => refused("a communications port (Table 14-2 of prdevc, Object COBOL 4.1; HRRTRHRTCF1S), and no page tells what it sends and receives"),
        _ if numbered("COM") => refused(
            "a communications port (BKFHFHNAMES011; HRRTRHRTCF1S), and no page tells what it sends and receives",
        ),
        "PUN" => refused("the standard auxiliary stream (Table 14-1 of prdevc, Object COBOL 4.1; HRRTRHRTCF1S), and no page tells what that is"),
        _ if upper.ends_with(':') && is_detected(bare.trim_end_matches(':')) => refused(
            "a device name with a colon after it, which only CON, PRN, LPT1 to LPT3, COM1 and COM2 (BKFHFHNAMES011) and ERR \
             (Table 14-1 of prdevc, Object COBOL 4.1) may have: no page tells what it is",
        ),
        _ => Ok(None),
    }
}

/// Why a file cannot be opened on a device in this mode, if it cannot. Only sequential and line sequential files
/// can be on the standard streams (16.2.2 of prdevc, Object COBOL 4.1).
pub fn device_refused(name: &str, device: &Device, organization: Organization, keyed: bool, mode: OpenMode) -> Option<String> {
    let is_pipe = matches!(device, Device::Pipe(_));
    let why = if is_pipe && (keyed || matches!(organization, Organization::Headed | Organization::Varying | Organization::Counted)) {
        "whose name starts a process: its organization has to be LINE SEQUENTIAL or RECORD SEQUENTIAL (BKFHFHNAMES012), with \
         records of one length (2.3.6.1 of fhname, Object COBOL 4.1), as no page tells of the headers of others"
    } else if keyed {
        "a relative or indexed file on a device: only sequential and line sequential files can be on the standard \
         streams (16.2.2 of prdevc, Object COBOL 4.1)"
    } else if matches!(organization, Organization::Headed | Organization::Varying | Organization::Counted) {
        "a file with records of varying length on a device: no page tells whether the headers of the file and of its \
         records are read from and written to it (16.2.2 of prdevc, Object COBOL 4.1)"
    } else {
        match (device, mode) {
            // `Pipe::refused_mode` has looked at it.
            (Device::Pipe(_), _) => return None,
            (_, OpenMode::Both) => {
                "OPEN I-O of a device: a device is read or written (Table 14-1 of prdevc, Object COBOL 4.1), and no page \
                 tells what REWRITE does on one"
            }
            (Device::Input, OpenMode::Output | OpenMode::Extend) => {
                "writing the standard input (Table 14-1 of prdevc, Object COBOL 4.1), which no page tells"
            }
            (Device::Output | Device::Error, OpenMode::Input) => {
                "reading the standard output or error (Table 14-1 of prdevc, Object COBOL 4.1), which no page tells"
            }
            (Device::Null, OpenMode::Input) => {
                "reading NUL or :BB, whose output is discarded (Table 14-1 of prdevc, Object COBOL 4.1): no page tells \
                 what is read"
            }
            _ => return None,
        }
    };
    Some(format!("not supported: the file {name}, {why}"))
}

/// Where a file is: as the environment variables tell by [`Mapping`]. If there are none it has that name
/// itself. For IBM it is [`NOT_ALLOCATED`] if the options are not valid, or are those of a data set of z/OS,
/// which cannot be allocated here. The name, the variables and the path are text: see [`assigned_os_path`] for
/// those of the system. The file is one to be found, not one which OPEN OUTPUT makes (see [`Search`]).
pub fn assigned_path(
    assigned: &str,
    mapping: Mapping,
    value: impl Fn(&str) -> Option<std::ffi::OsString>,
) -> Result<std::path::PathBuf, Unlocated> {
    let read = |p: &std::path::Path| std::fs::read_to_string(p).ok();
    let readable = |p: &std::path::Path| std::fs::File::open(p).is_ok();
    let search = Search { searched: true, present: &is_present };
    assigned_path_in(assigned, mapping, &value, &crate::configuration::current(), &|ch: char| ch.to_string(), &read, &readable, &search, "the file")
}

/// Whether a file is at `path` as the search of a path list sees it: only "file not found" moves on to the next path
/// ("最初のパスに対して「ファイルが見つからない」という状態が返されると、システムは次のファイルを検索します",
/// BKFHFHNAMES009), so a file which cannot be looked at for another reason counts as there, and its OPEN fails.
fn is_present(path: &std::path::Path) -> bool {
    std::fs::metadata(path).map_or_else(|e| e.kind() != std::io::ErrorKind::NotFound, |_| true)
}

/// How the file of a path list (複数パス, BKFHFHNAMES009) is chosen: `searched`, the first path where `present` finds
/// it, else the first path; or not `searched`, for OPEN OUTPUT without SEARCHONCREATE=ON (HRFLRHEXFH29), whose path
/// [`listed_path`] chooses by the version: the first path, "定義されている最初のパス", from Server Express 4.0 SP2 on,
/// the one where the file is before.
pub struct Search<'a> {
    pub searched: bool,
    pub present: &'a dyn Fn(&std::path::Path) -> bool,
}

impl Search<'_> {
    /// Whether the paths are searched for a file opened in `creating` (OPEN OUTPUT, or SORT GIVING, which writes it as
    /// OPEN OUTPUT does), by the file handler configuration file which the run started with.
    pub fn searched_for(creating: bool) -> bool {
        !creating || crate::handler::current().search_on_create
    }
}

/// What [`assigned_os_path`] needs to know of the names of the system, which the encoding in which the source is read
/// tells: on UNIX the names are the bytes of the program, on Windows UTF-8.
pub struct SystemNames<'a> {
    /// Whether each byte of a name starts a character: the second byte of a character of Shift_JIS can be `\`, `^`,
    /// `|` or a letter, which is then no separator, escape, quote or letter.
    pub starts: &'a dyn Fn(&[u8]) -> Vec<bool>,
    /// The bytes of a character of the run-time configuration (`filename_quote_char`, `filename_escape_char`), if it
    /// has some.
    pub bytes_of: &'a dyn Fn(char) -> Option<Vec<u8>>,
    /// The characters of the bytes of a name, for a message.
    pub shown: &'a dyn Fn(&[u8]) -> String,
    /// The policy for behaviour no manual settles of the program which opens the file (UFI015).
    pub policy: &'a cobaltite_rules::unspecified::Policy,
    /// What the name is the name of, for the refusal of the standard files: `the file F`.
    pub whose: &'a str,
}

/// [`assigned_path`] for a name of the bytes which the system has, as a program gives them: on UNIX the bytes of the
/// program, unchanged, so that a name in Shift_JIS is the file whose name has those bytes; on Windows the UTF-8 of
/// its characters. `value` gives the value of the variable of a name of such bytes, as such bytes: one which the
/// program has set, or one of the environment of the run. The path is of such bytes too, and so are the paths which
/// are probed (COBDATA) and read (mfextmap.dat, whose contents are bytes as well): a path from the environment and a
/// name of the program are joined as bytes. The mapping works on text with a character for each byte (see
/// [`text_of`]), and makes the bytes again at each of these places, so no byte is changed or lost. `creating`: the
/// file is opened OUTPUT (see [`Search`]).
pub fn assigned_os_path(
    assigned: &[u8],
    mapping: Mapping,
    value: &dyn Fn(&[u8]) -> Option<Vec<u8>>,
    names: &SystemNames,
    creating: bool,
) -> Result<std::path::PathBuf, Unlocated> {
    assigned_os_path_on(assigned, mapping, value, names, &crate::configuration::current(), Search::searched_for(creating))
}

/// Where a file which the mapping reads or looks for is. A folder of MFEXTMAP or COBDIR is one of a configuration file, whose variables tell
/// it from the folder in which the run began (design/mf-library-files.md); the mapping file in the current folder itself, and the files of
/// the program, are looked for in the folder to which CBL_CHANGE_DIR changed.
fn mapper_at(path: &std::path::Path) -> std::path::PathBuf {
    let is_of_variable = path.file_name().is_some_and(|n| n == "mfextmap.dat") && path.parent().is_some_and(|p| !p.as_os_str().is_empty());
    if is_of_variable { path.to_path_buf() } else { current_folder::at(path) }
}

/// [`assigned_os_path`] with the configuration `c`, and the paths of a list `searched` (see [`Search`]).
fn assigned_os_path_on(
    assigned: &[u8],
    mapping: Mapping,
    value: &dyn Fn(&[u8]) -> Option<Vec<u8>>,
    names: &SystemNames,
    c: &crate::configuration::Configuration,
    searched: bool,
) -> Result<std::path::PathBuf, Unlocated> {
    let text = |bytes: &[u8]| text_of(bytes, &(names.starts)(bytes));
    let os = |p: &std::path::Path| p.to_str().and_then(|t| os_path_of(bytes_of(t)));
    let found = |name: &str| value(&bytes_of(name)).map(|v| std::ffi::OsString::from(text(&v)));
    let read = |p: &std::path::Path| os(p).and_then(|p| std::fs::read(mapper_at(&p)).ok()).map(|b| text(&b));
    let readable = |p: &std::path::Path| os(p).is_some_and(|p| std::fs::File::open(mapper_at(&p)).is_ok());
    let present = |p: &std::path::Path| os(p).is_some_and(|p| is_present(&current_folder::at(&p)));
    let search = Search { searched, present: &present };
    let configured = |ch: char| (names.bytes_of)(ch).map_or_else(|| ch.to_string(), |b| text(&b));
    match assigned_path_in(&text(assigned), mapping, &found, c, &configured, &read, &readable, &search, names.whose) {
        // A character of ISO-2022-JP can have the byte X'2F' (渥 is ESC $ B 0/ ESC ( B, WHATWG Encoding Standard 12.2.1),
        // which the mapping takes as part of the character but UNIX as the separator of folders: the name would be
        // another file. No page tells how such a name is given to UNIX: the point UFI015, decided with the policy of the
        // program which opens the file; it has no recorded value, so no level accepts it. On Windows the name is the UTF-8
        // of its characters (`os_name` of cobaltite-runtime), whose bytes beyond ASCII are no separator, quote or ESC.
        Ok(path) if cfg!(unix) && path.to_str().is_some_and(|t| t.contains(char::from_u32(0x100 + 0x2F).expect("U+012F"))) => {
            // Shown whole in the characters of its bytes, as its escape sequences are ASCII.
            let shown = (names.shown)(&bytes_of(&path.to_string_lossy()));
            let place = format!(
                "not supported: the file {shown}, a character of whose name has the byte X'2F' among its bytes, which UNIX takes \
                 as the separator of folders"
            );
            match cobaltite_rules::unspecified::registry().decide("UFI015", names.policy) {
                cobaltite_rules::unspecified::Decision::Refuse(r) => Err(Unlocated::Refused(r.with(&place))),
                cobaltite_rules::unspecified::Decision::Accept { notice, .. } => unreachable!("{}: a point without a value is accepted at no level", notice.code),
            }
        }
        Ok(path) => os(&path).map(|p| current_folder::at(&p)).ok_or_else(|| {
            let shown = shown_bytes(&path.to_string_lossy(), names.shown);
            Unlocated::Refused(format!("not supported: the file {shown}, whose name is not UTF-8, which Windows needs"))
        }),
        Err(Unlocated::Refused(why)) => Err(Unlocated::Refused(shown_bytes(&why, names.shown))),
        // The command is in the bytes of the system too.
        Err(Unlocated::Device(Device::Pipe(pipe))) => match os(std::path::Path::new(&pipe.command)) {
            Some(command) => Err(Unlocated::Device(Device::Pipe(Pipe { command: command.into_os_string(), ..pipe }))),
            None => Err(Unlocated::Refused(format!(
                "not supported: the command {}, which the name of a file starts, is not UTF-8, which Windows needs",
                shown_bytes(&pipe.command.to_string_lossy(), names.shown)
            ))),
        },
        Err(other) => Err(other),
    }
}

/// The text on which the mapping works for these bytes, of which `starts` tells those which start a character: such
/// a byte is the character of its number (U+0000 to U+00FF), so that ASCII is itself; another byte of a character is
/// U+0100 and its number, which no separator, quote, escape or letter of ASCII is. A character of the configuration
/// is the text of its bytes; one after U+01FF is left as it is (see [`bytes_of`]).
fn text_of(bytes: &[u8], starts: &[bool]) -> String {
    let next = |i: usize, b: u8| char::from_u32(if starts.get(i).copied().unwrap_or(true) { u32::from(b) } else { 0x100 + u32::from(b) });
    bytes.iter().enumerate().map(|(i, &b)| next(i, b).expect("below U+0200")).collect()
}

/// The bytes of [`text_of`] again. A character after U+01FF, which only the configuration can give where the system
/// has no bytes for it, is its UTF-8.
fn bytes_of(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    for c in text.chars() {
        match u32::from(c) {
            n @ 0..=0x1FF => out.push((n & 0xFF) as u8),
            _ => out.extend(c.encode_utf8(&mut [0; 4]).as_bytes()),
        }
    }
    out
}

/// The path of the system with these bytes: on UNIX the bytes, on Windows their characters if they are UTF-8.
#[cfg(unix)]
pub fn os_path_of(bytes: Vec<u8>) -> Option<std::path::PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    Some(std::ffi::OsString::from_vec(bytes).into())
}

#[cfg(not(unix))]
pub fn os_path_of(bytes: Vec<u8>) -> Option<std::path::PathBuf> {
    String::from_utf8(bytes).ok().map(Into::into)
}

/// A message of the mapping, whose names are in [`text_of`], with the characters which `shown` gives for the bytes of
/// each run of characters of names beyond ASCII (U+0080 to U+01FF): a character of the encoding is whole in it, as
/// its bytes after the first are such characters. The text of the message itself, in ASCII or in Japanese after
/// U+01FF, stays as it is.
fn shown_bytes(text: &str, shown: &dyn Fn(&[u8]) -> String) -> String {
    let (mut out, mut run) = (String::new(), String::new());
    for c in text.chars() {
        if (0x80..=0x1FF).contains(&u32::from(c)) {
            run.push(c);
            continue;
        }
        if !run.is_empty() {
            out += &shown(&bytes_of(&std::mem::take(&mut run)));
        }
        out.push(c);
    }
    if !run.is_empty() {
        out += &shown(&bytes_of(&run));
    }
    out
}

/// [`assigned_path`] with the configuration `c`, files read by `read`, and `readable` telling whether one is there
/// to be read, and `search` choosing the path of a list.
#[allow(clippy::too_many_arguments)]
fn assigned_path_in(
    assigned: &str,
    mapping: Mapping,
    value: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    c: &crate::configuration::Configuration,
    configured: &dyn Fn(char) -> String,
    read: &dyn Fn(&std::path::Path) -> Option<String>,
    readable: &dyn Fn(&std::path::Path) -> bool,
    search: &Search,
    whose: &str,
) -> Result<std::path::PathBuf, Unlocated> {
    let found = |name: &str| value(name).filter(|v| !v.is_empty());
    if mapping == Mapping::AsWritten {
        // The name ends at the first space or X'00' (3021-3-602-50, pp. 124 and 129); no environment variable is read.
        let cut = &assigned[..assigned.find([' ', '\0']).unwrap_or(assigned.len())];
        if cut.is_empty() {
            return Ok(std::path::PathBuf::new());
        }
        if matches!(cut, "stdin" | "stdout" | "stderr") {
            return Err(Unlocated::Refused(format!(
                "not supported: {whose} is assigned to {cut}, which is a standard file of the process (3021-3-602-50, p. 125) and not done yet"
            )));
        }
        return Ok(cut.into());
    }
    let allocated = match mapping {
        Mapping::MicroFocus { external, windows, item, version, subpaths } => {
            return micro_focus_path_on(assigned, external, windows, item, version, subpaths, c, configured, &found, read, readable, search)
        },
        Mapping::ByName => None,
        Mapping::Allocated(kind) => Some(kind),
        Mapping::AsWritten => unreachable!("handled above"),
    };
    let is_name = !assigned.is_empty() && !assigned.contains(['/', '\\', '=', '\0']);
    if !is_name {
        return Ok(assigned.into());
    }
    if let Some(path) = found(&format!("DD_{assigned}")) {
        return Ok(path.into());
    }
    match (found(assigned), allocated) {
        (None, _) => Ok(assigned.into()),
        (Some(path), None) => Ok(path.into()),
        (Some(contents), Some(kind)) => match allocation(&contents.to_string_lossy(), kind) {
            Some(Allocation::Path(path)) => Ok(path.into()),
            Some(Allocation::DataSet(_)) | None => Err(Unlocated::Status(NOT_ALLOCATED)),
        },
    }
}

/// Why the value of a data item with spaces in it, and not in quotes, is refused. A literal with spaces is the name
/// with them ("ファイル名に空白文字を使用すると、そのファイル名は自動的に引用符で囲まれます", ファイル名の静的割り当て,
/// BKFHFHNAMES004), but "埋め込み空白文字を含むファイル名は引用符で囲む必要があります" (filename_quote_char, HRRTRHRTCF11,
/// and filename_escape_char, HRRTRHRTCF12; BKFHFHNAMES005 for Windows), and no page tells what such a name is
/// without them, while a name which ends at a space ends at the first one (HRCLRHCALL0A).
const SPACES_IN_ITEMS: &str = "the value of a data item with spaces in it, not in quotes: a literal keeps them (BKFHFHNAMES004), but \
     a name with spaces has to be in quotes (HRRTRHRTCF11, HRRTRHRTCF12, BKFHFHNAMES005), and no page tells what it is \
     without them (HRCLRHCALL0A, BKFHFHNAMES002)";

/// The file of a name by the filename mapping of Micro Focus (BKFHFHNAMEU002 of Enterprise Developer 11.0, the
/// same as xyn1742952235418 of Visual COBOL 11.0), with the run-time configuration `c` ([`crate::configuration`]),
/// files read by `read`, and `readable` telling whether one is there to be read. Where the separator matters and
/// the platform is not known, it is refused unless both give the same. A name in the quotes of `filename_quote_char`
/// is what is in them (HRRTRHRTCF11; Example 2 of ファイル名の動的割り当て, BKFHFHNAMES005). Then COBDATA, see
/// [`with_cobdata`].
#[allow(clippy::too_many_arguments)]
fn micro_focus_path_on(
    name: &str,
    external: bool,
    windows: Option<bool>,
    item: bool,
    version: MappingVersion,
    subpaths: bool,
    c: &crate::configuration::Configuration,
    configured: &dyn Fn(char) -> String,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    read: &dyn Fn(&std::path::Path) -> Option<String>,
    readable: &dyn Fn(&std::path::Path) -> bool,
    search: &Search,
) -> Result<std::path::PathBuf, Unlocated> {
    let refused = |why: String| Unlocated::Refused(format!("not supported: the file {name}, {why}"));
    let (quote, escape) = (configured(c.quote), c.escape.map(configured));
    let name = &literal_name_with(name, item, &quote, escape.as_deref()).map_err(refused)?;
    // Without a name nothing is mapped, and COBDATA has nothing to put after its locations: OPEN tells it, see [`without_name`].
    if name.is_empty() {
        return Ok(std::path::PathBuf::new());
    }
    match version {
        MappingVersion::Cobol32 => cobol32_path(name, external, windows, c, found, readable),
        MappingVersion::Level10 => {
            let of_32 = cobol32_path(name, external, windows, c, found, readable);
            let of_41 = later_path(name, external, windows, MappingVersion::ObjectCobol, subpaths, c, found, read, readable, search);
            level10_path(name, of_32, of_41)
        }
        _ => later_path(name, external, windows, version, subpaths, c, found, read, readable, search),
    }
}

/// [`micro_focus_path_on`] for the name without its quotes and escapes, by a version after COBOL 3.2.
#[allow(clippy::too_many_arguments)]
fn later_path(
    name: &str,
    external: bool,
    windows: Option<bool>,
    version: MappingVersion,
    subpaths: bool,
    c: &crate::configuration::Configuration,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    read: &dyn Fn(&std::path::Path) -> Option<String>,
    readable: &dyn Fn(&std::path::Path) -> bool,
    search: &Search,
) -> Result<std::path::PathBuf, Unlocated> {
    let refused = |why: String| Unlocated::Refused(format!("not supported: the file {name}, {why}"));
    // A name which starts a process is a command whole: none of its elements is mapped.
    // In Object COBOL 4.1 only an environment variable starts one (2.3.6.1 of fhname).
    if starts_process(name) && version != MappingVersion::ObjectCobol {
        return Err(pipe_of(name, name, windows, version));
    }
    let mapper = match c.mapper {
        true => external_mapper(found, read, readable).map_err(refused)?,
        false => None,
    };
    let mapped = match mapper {
        None => micro_focus_mapped_path(name, external, windows, version, found)?,
        Some(entries) => {
            let conflict = std::cell::RefCell::new(None);
            let with_mapper = |variable: &str| match (entries.iter().find(|(n, _)| n == variable), found(variable)) {
                (Some((_, a)), Some(b)) if std::ffi::OsStr::new(a) != b.as_os_str() => {
                    *conflict.borrow_mut() = Some(format!(
                        "as {variable} is {a} in mfextmap.dat and {} in the environment, and no page tells which counts \
                         (BKFHFHNAMEU002, BKFHFHNAMES017)",
                        b.to_string_lossy()
                    ));
                    None
                }
                (Some((_, a)), _) => Some(a.into()),
                (None, b) => {
                    if entries.iter().any(|(n, _)| n.eq_ignore_ascii_case(variable)) && b.is_none() {
                        *conflict.borrow_mut() = Some(format!(
                            "as mfextmap.dat has {variable} in other letters, and no page tells whether the case counts \
                             (BKFHFHNAMES016)"
                        ));
                    }
                    b
                }
            };
            let mapped = micro_focus_mapped_path(name, external, windows, version, &with_mapper)?;
            if let Some(why) = conflict.into_inner() {
                return Err(refused(why));
            }
            mapped
        }
    };
    if mapped.pipe {
        return Err(pipe_of(name, &mapped.paths[0], windows, version));
    }
    let listed = mapped.is_list();
    let mapped = match listed {
        true => listed_path(name, mapped, windows, version, subpaths, search, found)?,
        false => mapped.paths[0].clone().into(),
    };
    if c.device_names {
        if let Some(device) = mapped.to_str().map(|m| micro_focus_device(m, windows)).transpose().map_err(Unlocated::Refused)?.flatten() {
            return Err(Unlocated::Device(device));
        }
    }
    reserved_cobdata(name, version, windows, found)?;
    match listed {
        // `listed_path` has refused a list to which COBDATA could apply.
        true => Ok(mapped),
        false => with_cobdata(name, mapped, windows, subpaths, found, readable),
    }
}

/// The process which `value`, the name of the file `name` or what an environment variable maps it to, starts, as the device
/// of the file; or why it is refused: on Windows, whose commands are not run here, where the platform is not known, and for the
/// levels before 10, whose pages are not here.
fn pipe_of(name: &str, value: &str, windows: Option<bool>, version: MappingVersion) -> Unlocated {
    let refused = |why: String| Unlocated::Refused(format!("not supported: the file {name}, whose name starts a process, {value} (BKFHFHNAMES012), {why}"));
    if version == MappingVersion::Older {
        return refused("in a level before 10, whose File Handling is not here".into());
    }
    match (windows, Pipe::of(value)) {
        (Some(true), _) => refused("a command of Windows, which is not run here".into()),
        (None, _) => refused(format!("a command of UNIX or of Windows, and the platform is not known: {}", cobaltite_rules::Platform::HOW_TO_SET)),
        (Some(false), None) => refused("without a command after its first character".into()),
        (Some(false), Some(pipe)) => Unlocated::Device(Device::Pipe(pipe)),
    }
}

/// The path of a list (複数パス, BKFHFHNAMES009 of Visual COBOL 2.3 Update 2, the same in 11.0) for an OPEN by
/// `search`: "OPEN INPUT、OPEN I-O、OPEN EXTEND ... で既存ファイルを開く場合、環境変数は、対象のファイルが検出された最初
/// のパスに展開されます", and a file which is in none is made "定義されている最初のパス"; so is one of OPEN OUTPUT, but with
/// SEARCHONCREATE=ON, which looks for it in the paths first (HRFLRHEXFH29); the same in fhname of Server Express 4.0
/// SP2, 5.0 and Net Express 5.0, and `fhname_7` of 5.1 ("expanded to the first path named"). Before them OPEN OUTPUT
/// looks for the file too: "For files opened I/O, OUTPUT or EXTEND, if the file is not found on any part of the path, it
/// will be created in the first directory in the search sequence" (3.3.1 of fhname of Net Express 3.0, 3.1, 4.0 and
/// Server Express 1.0, 2.0; the same in Japanese in Server Express 2.2), see [`output_searched`]. Refused:
///
/// - for OPEN OUTPUT where the version may be either (level 12, Server Express 4.0 SP1, levels before 10), a file
///   which is in another path than the first;
/// - while COBDATA is set, a path without a separator, or any path with DIALECT"ACU", which puts a sub-path after the
///   locations of COBDATA too: the pages do not tell whether COBDATA applies to the paths of a list (HRENRHENVV01);
/// - a file which is in no path of a list with an empty last entry, as `dd_dir=/a/b;/c/d;` of the page, but at the name
///   without the listed element: that entry may stand for the current directory, which the page does not tell (for
///   Object COBOL 4.1 its 2.3.1 is named, and COBDATA messages name its 2.3.1 and 2.3.7).
fn listed_path(
    name: &str,
    mapped: Mapped,
    windows: Option<bool>,
    version: MappingVersion,
    subpaths: bool,
    search: &Search,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
) -> Result<std::path::PathBuf, Unlocated> {
    let refused = |why: String| Err(Unlocated::Refused(format!("not supported: the file {name}, {why}")));
    let paths = mapped.shown();
    let pages = if version == MappingVersion::ObjectCobol {
        "2.3.1, 2.3.7 of fhname (Object COBOL 4.1); BKFHFHNAMES009, HRENRHENVV01"
    } else {
        "BKFHFHNAMES009, HRENRHENVV01"
    };
    if found("COBDATA").is_some() {
        let separators: &[char] = match windows {
            Some(true) => &['\\'],
            Some(false) => &['/'],
            None => &['\\', '/'],
        };
        if subpaths {
            return refused(format!(
                "whose environment variable has several paths, {paths}, while COBDATA is set and the program is compiled with \
                 DIALECT\"ACU\", which looks for a sub-path in the locations of COBDATA too: the pages do not tell whether \
                 COBDATA applies to the paths of a list ({pages})"
            ));
        }
        if let Some(bare) = mapped.paths.iter().find(|p| !p.contains(separators)) {
            return refused(format!(
                "whose environment variable has several paths, {paths}, of which {bare} has no separator, while COBDATA is \
                 set: the pages do not tell whether COBDATA applies to the paths of a list ({pages})"
            ));
        }
    }
    let first = mapped.paths[0].clone();
    let output_searched = output_searched(version);
    if !search.searched && output_searched == Some(false) {
        return Ok(first.into());
    }
    if let Some(there) = mapped.paths.iter().find(|p| (search.present)(std::path::Path::new(p))) {
        if !search.searched && output_searched.is_none() && *there != first {
            return refused(format!(
                "which is opened OUTPUT and is in {there}, not in the first of the paths {paths}: {OUTPUT_OF_LISTS}, and the \
                 version is {}",
                told(version)
            ));
        }
        return Ok(there.into());
    }
    if let Some(unlisted) = mapped.unlisted.as_deref().filter(|u| (search.present)(std::path::Path::new(u))) {
        let page = if version == MappingVersion::ObjectCobol {
            "2.3.1 of fhname, Object COBOL 4.1; BKFHFHNAMES009"
        } else {
            "BKFHFHNAMES009"
        };
        return refused(format!(
            "which is in none of the paths {paths}, but is {unlisted}: the list ends with an empty entry, as \
             \"dd_dir=/a/b;/c/d;\" does, and the page does not tell whether it stands for the current directory ({page})"
        ));
    }
    Ok(first.into())
}

/// What the versions say of OPEN OUTPUT of a file of a path list, for a message.
const OUTPUT_OF_LISTS: &str = "Net Express 3.0 to 4.0 and Server Express 1.0 to 2.2 make the file of OPEN OUTPUT where it is \
     found (\"For files opened I/O, OUTPUT or EXTEND, if the file is not found on any part of the path, it will be created in \
     the first directory\", 3.3.1 of fhname), Server Express 4.0 SP2, Net Express 5.0 and later in the first path (\"expanded \
     to the first path named\", fhname of Server Express 4.0 SP2; BKFHFHNAMES009)";

/// Whether OPEN OUTPUT (or SORT GIVING) of `version` looks for the file in the paths of a list without SEARCHONCREATE
/// (see [`listed_path`]): it does in Net Express 3.0 to 4.0 and Server Express 1.0 to 2.2 (3.3.1 of their fhname), so
/// at level 11 too, and in Object COBOL 4.1 (2.3.1 of fhname: "For files opened I/O, OUTPUT, or EXTEND, if the file is
/// not found on any part of the path, it will be created in the first directory in the search sequence"); it does not
/// from Server Express 4.0 SP2 and Net Express 5.0 on (fhname of 4.0 SP2, BKFHFHNAMES009 of Visual COBOL 2.3 Update 2
/// and 11.0). None where the version may be either: level 12 (Net Express 4.0 or 5.0), Server Express 4.0 SP1, whose
/// English File Handling is on no mirror, and the levels before 10. COBOL 3.2 does not come here: its mapping has its
/// own (`cobol32_path`).
fn output_searched(version: MappingVersion) -> Option<bool> {
    match version {
        MappingVersion::NetExpress | MappingVersion::ServerExpress | MappingVersion::Level11 | MappingVersion::ObjectCobol => Some(true),
        MappingVersion::EveryElement | MappingVersion::ReservedCobdata => Some(false),
        _ => None,
    }
}

/// COBDATA on Windows in Enterprise Developer 2.1 to 2.2 Update 2, where it "システムで使用するために予約されています"
/// (HRENRHENVV01 of 2.1, 2.2, 2.2 Update 1 and 2.2 Update 2): what it does there no page tells, so it is refused while
/// it is set; from 2.3 it locates data files (HRENRHENVV01 of 2.3 to 2.3 Update 2). Levels 16 to 18 without a product
/// may be one of those (18 is 2.2 Update 2 or 2.3). On UNIX COBDATA locates data files in all of them (BKCYCYAENV).
fn reserved_cobdata(
    name: &str,
    version: MappingVersion,
    windows: Option<bool>,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
) -> Result<(), Unlocated> {
    if version != MappingVersion::ReservedCobdata || windows == Some(false) || found("COBDATA").is_none() {
        return Ok(());
    }
    let unknown = match windows {
        None => format!(", and the platform is not known: {}", cobaltite_rules::Platform::HOW_TO_SET),
        _ => String::new(),
    };
    Err(Unlocated::Refused(format!(
        "not supported: the file {name}, as COBDATA is set, which on Windows \"システムで使用するために予約されています\" in \
         Enterprise Developer 2.1 to 2.2 Update 2 (HRENRHENVV01 of 2.1, 2.2, 2.2 Update 1 and 2.2 Update 2), and no page \
         tells what it does then; levels 16 to 18 may be one of those (name the product, as MF:VC-2.3){unknown}"
    )))
}

/// The name as it is meant, without its quotes and escapes. In the quotes of `filename_quote_char`, `"` unless the
/// configuration has another, it is what is in them, two of them in a row being one ("引用符で囲まれたファイル名の
/// 中で、2 つの隣接する引用符文字はそのファイル名を抽出する際に一重引用符として解釈されます", HRRTRHRTCF11); this
/// page names no platform, nor does that of the escape. The escape of `filename_escape_char`, none by default, is
/// not part of the name, and the character after it is taken as it is (HRRTRHRTCF12); one before `$` or a separator,
/// whose meaning in the filename mapping no page tells, is refused.
#[cfg(test)]
fn literal_name(name: &str, item: bool, c: &crate::configuration::Configuration) -> Result<String, String> {
    literal_name_with(name, item, &c.quote.to_string(), c.escape.map(String::from).as_deref())
}

/// [`literal_name`] with the quote and the escape as the text of their bytes (see [`text_of`]), which are matched
/// only where a character starts, so that the second byte of a character of Shift_JIS, such as the `^` of タ
/// (X'835E') or the `|` of ポ (X'837C'), is neither.
fn literal_name_with(name: &str, item: bool, quote: &str, escape: Option<&str>) -> Result<String, String> {
    // The length of the next character of the name: its first character of text and those of its other bytes.
    let next = |rest: &str| -> Option<usize> {
        let mut chars = rest.char_indices();
        chars.next()?;
        Some(chars.find(|(_, c)| !(0x100..=0x1FF).contains(&u32::from(*c))).map_or(rest.len(), |(i, _)| i))
    };
    if let Some(mut rest) = name.strip_prefix(quote).filter(|_| !quote.is_empty()) {
        let mut inner = String::new();
        loop {
            if let Some(after) = rest.strip_prefix(quote) {
                match after.strip_prefix(quote) {
                    Some(again) => {
                        inner.push_str(quote);
                        rest = again;
                        continue;
                    }
                    None if after.is_empty() => return Ok(inner),
                    None => break,
                }
            }
            let Some(n) = next(rest) else { break };
            inner.push_str(&rest[..n]);
            rest = &rest[n..];
        }
        return Err(format!("whose quotes, {quote}, do not enclose it (HRRTRHRTCF11, BKFHFHNAMES005)"));
    }
    let mut out = String::new();
    let mut rest = name;
    while let Some(n) = next(rest) {
        if let Some(after) = escape.filter(|e| !e.is_empty()).and_then(|e| rest.strip_prefix(e)) {
            let e = &rest[..rest.len() - after.len()];
            match next(after) {
                Some(m) if matches!(&after[..m], "$" | "\\" | "/") => {
                    return Err(format!(
                        "with {} after the escape {e} (filename_escape_char, HRRTRHRTCF12), and no page tells what the \
                         filename mapping does with it (BKFHFHNAMEU002)",
                        &after[..m]
                    ))
                }
                Some(m) => {
                    out.push_str(&after[..m]);
                    rest = &after[m..];
                }
                None => return Err(format!("which ends with the escape {e} (HRRTRHRTCF12)")),
            }
        } else if rest.starts_with(' ') && item {
            return Err(SPACES_IN_ITEMS.into());
        } else {
            out.push_str(&rest[..n]);
            rest = &rest[n..];
        }
    }
    Ok(out)
}

/// The entries of the external file mapper, Mfextmap, which the configuration has turned on, if its file is there
/// (外部ファイル マッパー, BKFHFHNAMEU003, BKFHFHNAMES016 to BKFHFHNAMES019 of Enterprise Developer 11.0): they are
/// Micro Focus extended environment variables, which the filename mapping looks up as others (BKFHFHNAMEU002). The
/// file `mfextmap.dat` is in the folder of MFEXTMAP if it is set, else in the current one or that of COBDIR
/// (BKFHFHNAMES017); without it the environment alone counts. MFEXTMAP and COBDIR can each have several paths
/// (BKFHFHNAMES017; 3.5.2 of fhname, Net Express 3.1; 2.2.3.2.2 of fhname, Object COBOL 4.1), apart by `;` as the
/// paths of COBDIR are on Windows ("[;] path-name [; path-name ] ...", 1.12 of prwrit, Object COBOL 4.1; the mapper
/// is there alone, see `configuration::parse`), and the first folder with the file is used. An empty path is the
/// current directory, as a leading `;` is there.
fn external_mapper(
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    read: &dyn Fn(&std::path::Path) -> Option<String>,
    readable: &dyn Fn(&std::path::Path) -> bool,
) -> Result<Option<Vec<(String, String)>>, String> {
    // The paths of `variable`, apart by `;`, each with `mfextmap.dat`; an empty one is the current directory.
    let files = |variable: &str| -> Vec<std::path::PathBuf> {
        found(variable)
            .map(|v| v.to_string_lossy().split(';').map(|folder| std::path::PathBuf::from(folder).join("mfextmap.dat")).collect())
            .unwrap_or_default()
    };
    let file = match found("MFEXTMAP") {
        Some(_) => files("MFEXTMAP").into_iter().find(|f| readable(f)),
        None => std::iter::once(std::path::PathBuf::from("mfextmap.dat")).chain(files("COBDIR")).find(|f| readable(f)),
    };
    let Some(file) = file else { return Ok(None) };
    let text = read(&file).ok_or_else(|| format!("as {} cannot be read", file.display()))?;
    mapper_entries(&text).map(Some).map_err(|why| format!("as {} {why} (BKFHFHNAMES016)", file.display()))
}

/// The lines of `mfextmap.dat`: an assigned name and a physical name, apart by spaces, the second in double quotes if
/// it has spaces (BKFHFHNAMES016). Options of the file handler in the quotes, as `"my file name(printer)"`, are
/// told of there but nowhere else, so they are refused, and so is what that page does not tell of.
fn mapper_entries(text: &str) -> Result<Vec<(String, String)>, String> {
    let mut entries = Vec::new();
    for line in text.lines().map(|l| l.trim_matches(|c: char| c.is_ascii_whitespace())).filter(|l| !l.is_empty()) {
        let (assigned, physical) = line.split_once(|c: char| c.is_ascii_whitespace()).map(|(a, p)| (a, p.trim_matches(|c: char| c.is_ascii_whitespace()))).unwrap_or((line, ""));
        if assigned.starts_with('"') || physical.is_empty() {
            return Err(format!("has the line \"{line}\", which is not an assigned name and a physical name"));
        }
        let physical = match physical.strip_prefix('"') {
            Some(quoted) => match quoted.strip_suffix('"').filter(|inner| !inner.contains('"')) {
                Some(inner) => inner,
                None => return Err(format!("has the line \"{line}\", whose quotes do not enclose the physical name")),
            },
            None if physical.contains(|c: char| c.is_ascii_whitespace()) => {
                return Err(format!("has the line \"{line}\", with more than two names"));
            }
            None => physical,
        };
        if physical.ends_with(')') && physical.contains('(') {
            return Err(format!("has the line \"{line}\", with options of the file handler, which no page tells of"));
        }
        entries.push((assigned.to_string(), physical.to_string()));
    }
    Ok(entries)
}

/// COBDATA: "1 つ以上の場所を指定します。区切り文字には、; (Windows) または : (UNIX) を使用します。実行時には、この
/// 場所でデータ ファイルを検索します。ファイルの割り当てにサブパスが含まれている (つまり、文字列に \ または / が含まれて
/// いる) 場合を除き、ファイルを見つけるために、COBDATA で指定された各場所にファイルの割り当てが付加されます" (環境変数,
/// HRENRHENVV01 of Visual COBOL 11.0, the same from 4.0 on). What that page leaves open is from COBDATA of the
/// environment variables of Server Express 4.0 SP2 (cyaenv, 付録 A): it comes after the mapping by `dd_`; an
/// empty location is the current directory; a file which is not found or cannot be read is looked for in the
/// next location, and one which is in none is made in the first. A name which begins with `-`, which that page
/// says COBDATA does not map, nor `dd_`, which the page of 11.0 does not tell, is refused while COBDATA is set.
/// With DIALECT"ACU" (`subpaths`), a name with a sub-path is looked for in the locations as well: "RM/COBOL または
/// ACUCOBOL-GT レガシー コードを最新化するユーザーはファイルの割り当てでサブパスを使用できますが、各ファイル処理システムの
/// 関連する DIALECT 値または IDXFORMAT 値を使用してコンパイルする必要があります" (HRENRHENVV01 of Enterprise Developer
/// and Visual COBOL 3.0 to 11.0). DIALECT"RM" and an IDXFORMAT other than "0" are refused by the compiler, so this
/// is DIALECT"ACU" alone. A name from the root, `/` or `\` first or a drive, is refused then, as the page does not
/// tell whether it is put after a location.
/// `readable` tells whether a file is there to be read.
fn with_cobdata(
    name: &str,
    mapped: std::path::PathBuf,
    windows: Option<bool>,
    subpaths: bool,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    readable: &dyn Fn(&std::path::Path) -> bool,
) -> Result<std::path::PathBuf, Unlocated> {
    let Some(locations) = found("COBDATA") else { return Ok(mapped) };
    let locations = locations.to_string_lossy().into_owned();
    let text = mapped.to_string_lossy().into_owned();
    let refused = |why: String| Err(Unlocated::Refused(format!("not supported: the file {name}, {why}")));
    if text.contains(['\\', '/']) {
        if !subpaths {
            return Ok(mapped);
        }
        if text.starts_with(['\\', '/']) || (windows != Some(false) && text.chars().nth(1) == Some(':')) {
            return refused(
                "which begins at the root, while COBDATA is set and the program is compiled with DIALECT\"ACU\": with it \
                 a sub-path is looked for in the locations of COBDATA, and the page does not tell whether this is \
                 (HRENRHENVV01)"
                    .into(),
            );
        }
    }
    if text.starts_with('-') {
        return refused(
            "which begins with -, while COBDATA is set: the environment variables of Server Express 4.0 SP2 (cyaenv) \
             say that neither dd_ nor COBDATA map such a name, and those of 11.0 (HRENRHENVV01) and BKFHFHNAMEU002 do \
             not tell"
                .into(),
        );
    }
    let (list, separator) = match windows {
        Some(true) => (';', '\\'),
        Some(false) => (':', '/'),
        None => {
            return refused(format!(
                "as COBDATA is set, whose locations are apart by ; on Windows and by : on UNIX (HRENRHENVV01), and the \
                 platform is not known: {}",
                cobaltite_rules::Platform::HOW_TO_SET
            ))
        }
    };
    let candidates: Vec<std::path::PathBuf> = locations
        .split(list)
        .map(|location| match location {
            "" => text.clone().into(),
            _ if location.ends_with(separator) => format!("{location}{text}").into(),
            _ => format!("{location}{separator}{text}").into(),
        })
        .collect();
    let first = candidates.first().cloned().unwrap_or(mapped);
    Ok(candidates.into_iter().find(|c| readable(c)).unwrap_or(first))
}

/// The pages of the file-name mapping of COBOL 3.2, which its refusals name.
const PAGE_32: &str = "ch 11, p. 51 of the System Reference Vol 1 of COBOL 3.2, B2433-90044";

/// What the mapping of level 10 alone adds to a refusal, and to the files of 3.2 and 4.1 where they differ.
const LEVEL_10: &str = "level 10 is COBOL 3.2 or Object COBOL 4.1, and does not tell which (name the product, as MF:COBOL-3.2 or MF:OC-4.1)";

/// The file of a name by the file-name mapping of COBOL 3.2 ("Operation" in ch 11, External File-name Mapping, p. 51 of
/// the Micro Focus COBOL System Reference Vol 1, B2433-90044, Issue 2 April 1994; COBDATA also in App L, p. 72 of Vol
/// 2, B2433-90046), on UNIX, of which that book is:
///
/// - A name which begins with `/`, `-` or a digit is not mapped by dd_ ("File-names which begin with a slash ( / ), a
///   hyphen ( - ) or the digits 0 to 9 are not mapped"); COBDATA leaves those with `/` or `-` ("All mappings are
///   ignored for any file-name starting with a hyphen ( - ) character or a "/"").
/// - The first element, before the first `/`, with `.` written `_` ("dd_file_PNT ... refers to the logical file-name
///   "file.PNT""), gives the variable `DD_` and it, or `dd_` and it ("dd_" is also recognized"): its value takes the
///   place of the element, and the rest comes after it. A variable which is not set, or empty ("the contents of this
///   are not set"), maps nothing. Both set, to different values, is refused, as the page does not tell which wins.
/// - Several paths in the value, apart by `:`, are looked for in turn ("if a "file not found" condition is returned
///   for the first file in the path"), a leading `:` being the current directory; a file in none is made in the first
///   ("it will be created in the first directory in the search sequence"; "If no file is found, the first directory
///   is used if a file is to be created", p. 72 of Vol 2).
/// - ASSIGN TO EXTERNAL: "only the last element of the file-name following the final hyphen is significant", and after
///   dd_ and cobconfig come "$filename environment variables" (the variable `$<name>`), then "file-name literals" (the
///   variable without `dd_`). A hyphenated name which nothing maps is refused, as the page does not tell what is
///   opened then.
/// - `$` first "forces the system to attempt to map the specified file": by dd_ and `$file1`, and without them a "file
///   not found" condition, status 35, and "does not search for the unmapped file-name". `file1` alone set while they
///   are not is refused (the page does not look for it, later pages do). It is "supported only when mapping is to a
///   file-name": a path list, pipe or `&` in its value is refused with the sentence of p. 51.
/// - Without a variable, COBDATA (":directory:directory...", which "must begin with a colon"): the name after each
///   directory, the first which can be read, or else the first, which is the current one.
/// - Refused: `%NLS%`, `&` (index and data apart), the pipes `<`, `>` and `|`, which are not done here.
///
/// A variable which `setenv` of the run-time configuration file gave another value than the environment had is
/// refused: those values "override values already set in the environment" (p. 19 of Vol 2), while the mapping looks at
/// dd_ environment variables before those of cobconfig.
fn cobol32_path(
    name: &str,
    external: bool,
    windows: Option<bool>,
    c: &crate::configuration::Configuration,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    readable: &dyn Fn(&std::path::Path) -> bool,
) -> Result<std::path::PathBuf, Unlocated> {
    let no = |why: String| Unlocated::Refused(format!("not supported: the file {name}, {why}"));
    if c.mapper {
        return Err(no(format!(
            "as the run-time configuration file turns on the external file mapper (environment_mapper, HRRTRHRTCF06), \
             of which no page of COBOL 3.2 tells ({PAGE_32}; ch 26 of Vol 2, B2433-90046)"
        )));
    }
    match windows {
        Some(false) => {}
        Some(true) => {
            return Err(no(format!(
                "as the file-name mapping of COBOL 3.2 here ({PAGE_32}) is that of UNIX, and no page tells that of DOS, \
                 Windows or OS/2"
            )))
        }
        None => {
            return Err(no(format!(
                "as the file-name mapping of COBOL 3.2 here ({PAGE_32}) is that of UNIX, and the platform is not known: {}",
                cobaltite_rules::Platform::HOW_TO_SET
            )))
        }
    }
    if name.starts_with("%NLS%") {
        return Err(no(format!(
            "which begins with %NLS%, which has it processed by the rules of National Language Support ({PAGE_32}), which \
             are not done here"
        )));
    }
    if name.starts_with(['/', '-']) {
        return Ok(name.into());
    }
    // The value of a variable, if it is set and not one which setenv took from the environment.
    let look = |variable: &str| -> Result<Option<String>, Unlocated> {
        let Some(value) = found(variable) else { return Ok(None) };
        let value = value.to_string_lossy().into_owned();
        let by_file = c.environment.iter().rev().find(|(n, _)| n == variable).map(|(_, v)| v);
        if c.overridden.iter().any(|n| n == variable) && by_file == Some(&value) {
            return Err(no(format!(
                "as {variable} is set in the environment, and to another value by setenv of the run-time configuration \
                 file, whose values \"override values already set in the environment\" (p. 19 of B2433-90046), while the \
                 mapping looks at dd_ environment variables before those of cobconfig ({PAGE_32})"
            )));
        }
        Ok(Some(value))
    };
    // dd_ or DD_ and the variable of an element.
    let dd = |variable: &str| -> Result<Option<(String, String)>, Unlocated> {
        let (lower, upper) = (format!("dd_{variable}"), format!("DD_{variable}"));
        match (look(&lower)?, look(&upper)?) {
            (Some(a), Some(b)) if a != b => Err(no(format!(
                "as {lower} and {upper} are both set, to different paths, and the page recognizes both without telling \
                 which wins ({PAGE_32})"
            ))),
            (Some(a), _) => Ok(Some((lower, a))),
            (None, Some(b)) => Ok(Some((upper, b))),
            (None, None) => Ok(None),
        }
    };
    if let Some(bare) = name.strip_prefix('$') {
        if bare.is_empty() || bare.contains('/') {
            return Err(no(format!("with $ before what is no file-name: the page tells of $ only before one, as \"$file1\" ({PAGE_32})")));
        }
        let variable = bare.replace('.', "_");
        let (which, value) = match dd(&variable)? {
            Some(pair) => pair,
            None => {
                let dollar = format!("${variable}");
                if let Some(value) = look(&dollar)? {
                    (dollar, value)
                } else if look(&variable)?.is_some() {
                    return Err(no(format!(
                        "with $, as {variable} is set: the page searches for the environment variable dd_{variable} then \
                         \"{dollar}\" and does not search for {variable} ({PAGE_32}), while later pages look for {variable} \
                         (HHFLCHNAME06, mgfile)"
                    )));
                } else {
                    return Err(Unlocated::Status(*b"35"));
                }
            }
        };
        if value.starts_with(['<', '>', '|', '&']) {
            return Err(no(format!(
                "with $, as {which} is {value}: forcing the mapping \"is supported only when mapping is to a file-name. \
                 It is not supported to a directory path list, pipes or to split index and data-names\" ({PAGE_32})"
            )));
        }
        let paths = cobol32_paths(&which, &value, None).map_err(no)?;
        if paths.len() > 1 {
            return Err(no(format!(
                "with $, as {which} has several paths, {value}: forcing the mapping \"is supported only when mapping is to a \
                 file-name. It is not supported to a directory path list\" ({PAGE_32})"
            )));
        }
        return cobol32_located(name, &paths[0], Some(&which), c, found, readable);
    }
    let hyphen = external && name.contains('-');
    let key = if hyphen { name.rsplit('-').next().unwrap_or_default() } else { name };
    let (first, rest) = key.split_once('/').map_or((key, None), |(f, r)| (f, Some(r)));
    let variable = first.replace('.', "_");
    let mut mapping = None;
    if !key.starts_with(|ch: char| ch.is_ascii_digit()) && !variable.is_empty() {
        mapping = dd(&variable)?;
        if mapping.is_none() && external {
            let dollar = format!("${variable}");
            mapping = match look(&dollar)? {
                Some(value) => Some((dollar, value)),
                None => look(&variable)?.map(|v| (variable.clone(), v)),
            };
        }
    }
    let Some((which, value)) = mapping else {
        if hyphen {
            return Err(no(format!(
                "assigned to EXTERNAL with a hyphen, and no variable of {variable} maps it: only what follows the final \
                 hyphen \"is significant for file-name mapping\" ({PAGE_32}), and the page does not tell which file is \
                 opened then"
            )));
        }
        return cobol32_located(name, name, None, c, found, readable);
    };
    let paths = cobol32_paths(&which, &value, rest).map_err(no)?;
    if let [path] = paths.as_slice() {
        return cobol32_located(name, path, Some(&which), c, found, readable);
    }
    if found("COBDATA").is_some() {
        return Err(no(format!(
            "as {which} has several paths, {value}, and COBDATA is set: the pages do not tell whether COBDATA applies to \
             the paths of a dd_ list too ({PAGE_32}; p. 72 of B2433-90046)"
        )));
    }
    let first = paths[0].clone();
    Ok(paths.into_iter().find(|p| readable(std::path::Path::new(p))).unwrap_or(first).into())
}

/// The paths which the value of the variable `which` of COBOL 3.2 gives for a name whose element it maps, with `rest`
/// the elements after it: one, or several apart by `:` ([`cobol32_path`]). Why it is refused, if it is.
fn cobol32_paths(which: &str, value: &str, rest: Option<&str>) -> Result<Vec<String>, String> {
    if value.starts_with('&') {
        return Err(format!(
            "as {which} is {value}: \"&\" at its start puts the index and the data of an indexed file in separate \
             directories ({PAGE_32}), which is not done here"
        ));
    }
    if value.starts_with(['<', '>', '|']) {
        return Err(format!("as {which} is {value}, which sets up a pipe ({PAGE_32}), which is not done here"));
    }
    if value.starts_with("%NLS%") {
        return Err(format!(
            "as {which} is {value}: %NLS% has the file processed by the rules of National Language Support ({PAGE_32}), \
             which are not done here"
        ));
    }
    // "if you want to reference any file whose name begins with this character you must precede the name with a
    // backslash ( \ ) character".
    let value = match value.strip_prefix('\\') {
        Some(after) if after.starts_with(['&', '<', '>', '|']) => after,
        _ => value,
    };
    value
        .split(':')
        .map(|entry| match (entry.is_empty(), rest) {
            (true, Some(rest)) => Ok(rest.to_string()),
            (true, None) => Err(format!(
                "as {which} is {value}, with an empty path, the current directory, for a name of one element, which the \
                 page does not tell of ({PAGE_32})"
            )),
            (false, Some(rest)) if entry.ends_with('/') => Ok(format!("{entry}{rest}")),
            (false, Some(rest)) => Ok(format!("{entry}/{rest}")),
            (false, None) => Ok(entry.to_string()),
        })
        .collect()
}

/// The file of `path` for the name, which the variable `which`, if any, mapped to it, by COBOL 3.2 ([`cobol32_path`]):
/// a device, if it is one, or else by COBDATA. COBDATA comes after dd_ in the order of the mappings ("1. Any dd_ or
/// cobcap environment mappings ... 3. Any COBDATA environment mappings", p. 72 of B2433-90046), which does not tell
/// whether it also applies to a name which dd_ gave: as COBDATA begins with the current directory, the two give the
/// same file unless that name is not there but in another directory of COBDATA, which is refused.
fn cobol32_located(
    name: &str,
    path: &str,
    which: Option<&str>,
    c: &crate::configuration::Configuration,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    readable: &dyn Fn(&std::path::Path) -> bool,
) -> Result<std::path::PathBuf, Unlocated> {
    let no = |why: String| Unlocated::Refused(format!("not supported: the file {name}, {why}"));
    if c.device_names {
        if let Some(device) = micro_focus_device(path, Some(false)).map_err(Unlocated::Refused)? {
            return Err(Unlocated::Device(device));
        }
    }
    let Some(locations) = found("COBDATA") else { return Ok(path.into()) };
    if path.starts_with(['/', '-']) {
        return Ok(path.into());
    }
    let locations = locations.to_string_lossy().into_owned();
    if !locations.starts_with(':') {
        return Err(no(format!(
            "as COBDATA is {locations}, which does not begin with a colon: \"The COBDATA value string must begin with a colon \
             ( : ) character or the search will not work\" ({PAGE_32}; p. 72 of B2433-90046), which does not tell what is \
             opened then"
        )));
    }
    let candidates: Vec<String> = locations
        .split(':')
        .map(|location| match location {
            "" => path.to_string(),
            _ if location.ends_with('/') => format!("{location}{path}"),
            _ => format!("{location}/{path}"),
        })
        .collect();
    match (candidates.iter().position(|p| readable(std::path::Path::new(p))), which) {
        (None | Some(0), _) => Ok(path.into()),
        (Some(i), None) => Ok(candidates[i].clone().into()),
        (Some(i), Some(which)) => Err(no(format!(
            "which {which} maps to {path}, which is not in the current directory but is {} by COBDATA: the order of the \
             mappings puts dd_ before COBDATA, and does not tell whether COBDATA also applies to the name which dd_ gives \
             (p. 72 of B2433-90046; {PAGE_32})",
            candidates[i]
        ))),
    }
}

/// The file of level 10 alone: that of COBOL 3.2 if that of Object COBOL 4.1 is the same, else refused.
fn level10_path(
    name: &str,
    of_32: Result<std::path::PathBuf, Unlocated>,
    of_41: Result<std::path::PathBuf, Unlocated>,
) -> Result<std::path::PathBuf, Unlocated> {
    let told = |r: &Result<std::path::PathBuf, Unlocated>| match r {
        Ok(path) => path.display().to_string(),
        Err(Unlocated::Status(status)) => format!("status {}", String::from_utf8_lossy(status)),
        Err(Unlocated::Device(device)) => format!("the device {device:?}"),
        Err(Unlocated::Refused(why)) => why.clone(),
    };
    match (of_32, of_41) {
        (a, b) if a == b => a,
        (Err(Unlocated::Refused(why)), _) | (_, Err(Unlocated::Refused(why))) => Err(Unlocated::Refused(format!("{why}; {LEVEL_10}"))),
        (a, b) => Err(Unlocated::Refused(format!(
            "not supported: the file {name}, which is {} by the file-name mapping of COBOL 3.2 ({PAGE_32}) and {} by that \
             of Object COBOL 4.1 (2.3 of fhname): {LEVEL_10}",
            told(&a),
            told(&b)
        ))),
    }
}

/// What the mapping of a name gives ([`mapped_by`]): its path, or where an environment variable has several paths
/// (複数パス, BKFHFHNAMES009), a path for each, in their order. `unlisted`: where that list ends with an empty entry,
/// the name without the element which it maps, if the element is not the last (see [`listed_path`]).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Mapped {
    paths: Vec<String>,
    unlisted: Option<String>,
    /// It is no path but starts a process (BKFHFHNAMES012), see [`pipe_of`].
    pipe: bool,
}

impl Mapped {
    fn one(path: String) -> Mapped {
        Mapped { paths: vec![path], unlisted: None, pipe: false }
    }

    /// Whether it is a list, whose path [`listed_path`] chooses.
    fn is_list(&self) -> bool {
        self.paths.len() > 1 || self.unlisted.is_some()
    }

    /// The paths, apart by `;`, for a message.
    fn shown(&self) -> String {
        self.paths.join(";")
    }
}

/// [`micro_focus_path_on`] but for COBDATA and the choice of a path of a list.
fn micro_focus_mapped_path(
    name: &str,
    external: bool,
    windows: Option<bool>,
    version: MappingVersion,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
) -> Result<Mapped, Unlocated> {
    let by = |separator| {
        // The products of a level are for Windows or for UNIX: those of the platform whose separator this is.
        let procedures = procedures(version, separator == '\\');
        let mut mapped = Vec::new();
        for procedure in procedures {
            mapped.push((*procedure, mapped_by(name, separator, external, *procedure, version, found)?));
        }
        let (first, path) = mapped[0].clone();
        match mapped.iter().find(|(_, p)| *p != path) {
            None => Ok(path),
            Some((other, elsewhere)) => Err(Unlocated::Refused(format!(
                "not supported: the file {name}, which is {} by {} and {} by {}, and {} does not tell which of them \
                 the run has",
                path.shown(),
                first.told(),
                elsewhere.shown(),
                other.told(),
                told(version)
            ))),
        }
    };
    match windows {
        Some(true) => by('\\'),
        Some(false) => by('/'),
        None => {
            let (on_windows, on_unix) = (by('\\')?, by('/')?);
            if on_windows != on_unix {
                return Err(Unlocated::Refused(format!(
                    "not supported: the file {name}, which is {} on Windows and {} on UNIX, as the separator of the \
                     elements of its name is \\ on Windows and / on UNIX (BKFHFHNAMEU002), and the platform is not \
                     known: {}",
                    on_windows.shown(),
                    on_unix.shown(),
                    cobaltite_rules::Platform::HOW_TO_SET
                )));
            }
            Ok(on_windows)
        }
    }
}

pub use cobaltite_rules::run_time_files::MappingVersion;

/// The procedures which a version can have, on Windows or on UNIX.
fn procedures(version: MappingVersion, windows: bool) -> &'static [Procedure] {
    use Procedure as P;
    const EVERY: &[Procedure] = &[P::EVERY];
    const NET: &[Procedure] = &[P::FIRST, P::FIRST_UPPER];
    const SERVER: &[Procedure] = &[P::PERIODS, P::PERIODS_UPPER];
    const NET_12: &[Procedure] = &[P::FIRST, P::FIRST_UPPER, P::EVERY];
    const SERVER_12: &[Procedure] = &[P::PERIODS, P::PERIODS_UPPER, P::EVERY];
    const OLDER: &[Procedure] = &[P::FIRST, P::FIRST_UPPER, P::PERIODS, P::PERIODS_UPPER, P::EVERY, P::OBJECT_COBOL];
    match (version, windows) {
        (MappingVersion::EveryElement | MappingVersion::ReservedCobdata, _) => EVERY,
        (MappingVersion::NetExpress, _) | (MappingVersion::Level11, true) => NET,
        (MappingVersion::ServerExpress, _) | (MappingVersion::Level11, false) => SERVER,
        (MappingVersion::Level12, true) => NET_12,
        (MappingVersion::Level12, false) | (MappingVersion::ServerExpress40Sp1, _) => SERVER_12,
        (MappingVersion::ObjectCobol, _) => &[P::OBJECT_COBOL],
        // Never asked: `micro_focus_path_on` takes these aside, as the procedure of 3.2 is not one of an element.
        (MappingVersion::Cobol32 | MappingVersion::Level10, _) => unreachable!("the mapping of COBOL 3.2 is not a procedure of elements"),
        (MappingVersion::Older, _) => OLDER,
    }
}

/// Why a version does not tell which procedure it has.
fn told(version: MappingVersion) -> &'static str {
    match version {
        MappingVersion::Level11 => "level 11, Net Express 3.0 and 3.1 or Server Express 2.0 and 2.2 (name the product, as MF:NE-3.1)",
        MappingVersion::Level12 => {
            "level 12, Net Express 4.0, which maps only the first element, or Server Express 4.0 SP2, 5.0 and Net \
             Express 5.0, 5.1, which map every one (name the product, as MF:NE-4.0)"
        }
        MappingVersion::ServerExpress40Sp1 => "Server Express 4.0 SP1, whose File Handling is on no mirror",
        MappingVersion::Older => "a level before 10, whose File Handling is not here",
        _ => "the File Handling of the version",
    }
}

/// One procedure of filename mapping, see [`MappingVersion`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Procedure {
    every_element: bool,
    upper: bool,
    periods: bool,
    object_cobol: bool,
}

impl Procedure {
    const EVERY: Procedure = Procedure { every_element: true, upper: true, periods: false, object_cobol: false };
    const FIRST: Procedure = Procedure { every_element: false, upper: false, periods: false, object_cobol: false };
    const FIRST_UPPER: Procedure = Procedure { upper: true, ..Procedure::FIRST };
    const PERIODS: Procedure = Procedure { periods: true, ..Procedure::FIRST };
    const PERIODS_UPPER: Procedure = Procedure { upper: true, ..Procedure::PERIODS };
    const OBJECT_COBOL: Procedure = Procedure { every_element: false, upper: true, periods: true, object_cobol: true };

    /// What it is, with its pages, for a message. That of every element is also the one of 2.1 to 2.3 Update 2
    /// (BKFHFHNAMEU002 of Visual COBOL 2.3 Update 2; `DD_` in HRENRHENVV01 of 2.1 to 2.3 Update 2, after `dd_` by mgfile
    /// of Server Express 4.0 SP2).
    fn told(self) -> String {
        if self.object_cobol {
            return "the mapping of Object COBOL 4.1 (2.3 of fhname)".into();
        }
        let elements = match self.every_element {
            true => "every element (BKFHFHNAMEU002; fhname of Server Express 4.0 SP2, Net Express 5.0)",
            false => "the first element only (fhname of Server Express 2.0, Net Express 3.1 and 4.0)",
        };
        let upper = match self.upper {
            true => ", dd_ and DD_ (mgfile of Server Express 4.0 SP2)",
            false => ", dd_ only",
        };
        let periods = if self.periods { ", . written _ in the variable (fhname of Server Express 2.0)" } else { "" };
        format!("mapping {elements}{upper}{periods}")
    }
}

/// The name of the environment variable of `element` by `procedure`.
fn variable_of(element: &str, procedure: Procedure) -> String {
    if procedure.periods {
        element.replace('.', "_")
    } else {
        element.to_string()
    }
}

/// The paths of the value of an environment variable which maps an element of a file by every element or the first
/// ([`mapped_by`]), if they can be used: one, or several apart by `;` on Windows and on UNIX alike ("Windows：
/// dd_dir=\a\b;\c\d;", "UNIX： dd_dir=/a/b;/c/d;", 複数パス, BKFHFHNAMES009 of Visual COBOL 2.3 Update 2 and 11.0; fhname
/// of Server Express 2.0 to 5.1). Whether the list ends with an empty entry, as those of the page do, which is left
/// out (see [`listed_path`]). Refused: an empty entry before the last, of which the page does not tell, and a library
/// (`.lbr`, ライブラリ名, BKFHFHNAMES010), which is not done here.
fn listed_values(name: &str, element: &str, value: std::ffi::OsString, object_cobol: bool) -> Result<(Vec<String>, bool), Unlocated> {
    let v = value.to_string_lossy().into_owned();
    let refused = |why: String| Err(Unlocated::Refused(format!("not supported: the file {name}, {why}")));
    if !v.contains(';') {
        return Ok((vec![v], false));
    }
    let mut entries: Vec<String> = v.split(';').map(str::to_string).collect();
    let trailing = entries.last().is_some_and(String::is_empty);
    if trailing {
        entries.pop();
    }
    if entries.iter().any(String::is_empty) {
        return refused(if object_cobol {
            format!(
                "whose environment variable for {element} has several paths, {v}, with an empty one before the last: Object \
                 COBOL 4.1 gives the current folder there (2.3.1 of fhname), which is not done here"
            )
        } else {
            format!(
                "whose environment variable for {element} has several paths, {v}, with an empty one before the last, of which \
                 the page does not tell (BKFHFHNAMES009)"
            )
        });
    }
    if let Some(library) = entries.iter().find(|e| e.to_ascii_lowercase().contains(".lbr")) {
        return refused(format!(
            "whose environment variable for {element} has several paths, {v}, with the library {library} (BKFHFHNAMES010), \
             which is not done here"
        ));
    }
    Ok((entries, trailing))
}

/// The value of an environment variable which maps a file by Object COBOL 4.1, if it can be used: no pipe.
fn mapping_value(name: &str, element: &str, value: std::ffi::OsString) -> Result<String, Unlocated> {
    let v = value.to_string_lossy().into_owned();
    let refused = |why: String| Err(Unlocated::Refused(format!("not supported: the file {name}, {why}")));
    if v.starts_with(['<', '>', '|']) {
        return refused(format!(
            "whose environment variable for {element} sets up a pipe, {v}, which is not done here for Object COBOL 4.1: its page \
             does not have it with several records or RECORDING MODE (2.3.6.1 of fhname), which are not looked at"
        ));
    }
    Ok(v)
}

/// The value of an environment variable which a name with `$` first forces the mapping by (2.3.5 of fhname, Object
/// COBOL 4.1): "It is supported only when mapping is to a file-name. It is not supported to a directory path list,
/// pipes or to split index and data-names".
fn forced_value(name: &str, which: &str, value: std::ffi::OsString) -> Result<String, Unlocated> {
    let v = value.to_string_lossy().into_owned();
    if v.contains(';') || v.starts_with(['<', '>', '|', '&']) {
        return Err(Unlocated::Refused(format!(
            "not supported: the file {name}, whose environment variable {which} is {v}: forcing the mapping with $ \"is \
             supported only when mapping is to a file-name. It is not supported to a directory path list, pipes or to \
             split index and data-names\" (2.3.5 of fhname, Object COBOL 4.1)"
        )));
    }
    Ok(v)
}

/// The mapping of Object COBOL 4.1 (2.3, 2.3.1, 2.3.2 and 2.3.5 of fhname): a name which starts with `$` forces the
/// mapping by `dd_`, `DD_` or `$<variable>` (2.3.5); otherwise the first element alone, by `dd_` or `DD_` with `.`
/// written `_`, and for ASSIGN TO EXTERNAL also by `$<variable>` before `<variable>` (2.3.2). A value with `;` is a
/// list of paths (2.3.1). A name which starts with the separator, a hyphen or a digit is not mapped. An external
/// name, whose whole word the IR gives, is mapped by what follows its final hyphen ("only the last element of the
/// filename following the final hyphen is significant", 2.3.2), and one with a hyphen which nothing maps is refused,
/// as the page does not tell which file is opened then.
fn object_cobol_mapped(
    name: &str,
    separator: char,
    external: bool,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
) -> Result<Mapped, Unlocated> {
    let refused = |why: String| Err(Unlocated::Refused(format!("not supported: the file {name}, {why}")));
    if name.starts_with([separator, '-']) {
        return Ok(Mapped::one(name.into()));
    }
    if let Some(bare) = name.strip_prefix('$') {
        if bare.is_empty() || bare.contains(['/', '\\']) {
            return refused(
                "with $ before what is no one file name: 2.3.5 of fhname (Object COBOL 4.1) tells of $ before a file \
                 name, as \"$file1\", which 2.3 takes as one element, and no page tells what $ before a separator or \
                 alone does"
                    .into(),
            );
        }
        let variable = bare.replace('.', "_");
        let (which, value) = match (found(&format!("dd_{variable}")), found(&format!("DD_{variable}"))) {
            (Some(a), Some(b)) if a != b => {
                return refused(format!(
                    "as dd_{variable} and DD_{variable} are both set, to different paths, and Object COBOL 4.1 recognizes \
                     both without telling which wins (2.3 of fhname)"
                ))
            }
            (Some(v), _) => (format!("dd_{variable}"), v),
            (None, Some(v)) => (format!("DD_{variable}"), v),
            (None, None) => {
                let dollar = format!("${variable}");
                if let Some(v) = found(&dollar) {
                    (dollar, v)
                } else if found(&variable).is_some() {
                    return refused(format!(
                        "with $, as {variable} is set: 2.3.5 of fhname (Object COBOL 4.1) searches for the environment \
                         variable dd_{variable} then \"${variable}\" and does not search for {variable}, while later \
                         pages look for {variable} (HHFLCHNAME06, mgfile)"
                    ));
                } else {
                    return Err(Unlocated::Status(*b"35"));
                }
            }
        };
        return Ok(Mapped::one(forced_value(name, &which, value)?));
    }
    let hyphen = external && name.contains('-');
    let key = if hyphen { name.rsplit('-').next().unwrap_or_default() } else { name };
    let (first, rest) = key.split_once(separator).map_or((key, None), |(f, r)| (f, Some(r)));
    let variable = first.replace('.', "_");
    let value = if key.starts_with(|c: char| c.is_ascii_digit()) || variable.is_empty() {
        None
    } else {
        match (found(&format!("dd_{variable}")), found(&format!("DD_{variable}"))) {
            (Some(a), Some(b)) if a != b => {
                return refused(format!(
                    "as dd_{variable} and DD_{variable} are both set, to different paths, and Object COBOL 4.1 recognizes \
                     both without telling which wins (2.3 of fhname)"
                ))
            }
            (Some(v), _) | (None, Some(v)) => Some(v),
            (None, None) if hyphen => found(&format!("${variable}")).or_else(|| found(&variable)),
            (None, None) if external => found(&variable),
            (None, None) => None,
        }
    };
    let Some(value) = value else {
        if hyphen {
            return refused(format!(
                "assigned to EXTERNAL with a hyphen, and no variable of {variable} maps it: of such a name \"only the last \
                 element of the filename following the final hyphen is significant\" in Object COBOL 4.1 (2.3.2 of \
                 fhname), which does not tell which file is opened then"
            ));
        }
        return Ok(Mapped::one(name.into()));
    };
    let value = mapping_value(name, first, value)?;
    let (entries, trailing) = listed_values(name, first, value.into(), true)?;
    let with_rest = |entry: &str| match rest {
        Some(rest) => format!("{entry}{separator}{rest}"),
        None => entry.to_string(),
    };
    if entries.len() == 1 && !trailing {
        return Ok(Mapped::one(with_rest(&entries[0])));
    }
    let paths = entries.iter().map(|e| with_rest(e)).collect();
    let unlisted = if trailing { rest.map(str::to_string) } else { None };
    Ok(Mapped { paths, unlisted, pipe: false })
}

/// Object COBOL 4.1 as levels 1 to 9 have it (MFN-050 to MFN-053): the previous rules, unchanged. `$` in any element
/// is refused ("with $, of which the filename mapping of Object COBOL 4.1 tells nothing (2.3 of fhname)"); a value
/// with `;` is refused (`BKFHFHNAMES009`); `ASSIGN TO EXTERNAL` is mapped by `<variable>` alone, not `$<variable>`.
fn object_cobol_mapped_older(
    name: &str,
    separator: char,
    external: bool,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
) -> Result<Mapped, Unlocated> {
    let refused = |why: String| Err(Unlocated::Refused(format!("not supported: the file {name}, {why}")));
    if name.starts_with([separator, '-']) {
        return Ok(Mapped::one(name.into()));
    }
    if name.split(separator).any(|e| e.starts_with('$')) {
        return refused("with $, of which the filename mapping of Object COBOL 4.1 tells nothing (2.3 of fhname)".into());
    }
    let hyphen = external && name.contains('-');
    let key = if hyphen { name.rsplit('-').next().unwrap_or_default() } else { name };
    let (first, rest) = key.split_once(separator).map_or((key, None), |(f, r)| (f, Some(r)));
    let variable = first.replace('.', "_");
    let value = if key.starts_with(|c: char| c.is_ascii_digit()) || variable.is_empty() {
        None
    } else {
        match (found(&format!("dd_{variable}")), found(&format!("DD_{variable}"))) {
            (Some(a), Some(b)) if a != b => {
                return refused(format!(
                    "as dd_{variable} and DD_{variable} are both set, to different paths, and Object COBOL 4.1 recognizes \
                     both without telling which wins (2.3 of fhname)"
                ))
            }
            (Some(v), _) | (None, Some(v)) => Some(v),
            (None, None) => external.then(|| found(&variable)).flatten(),
        }
    };
    let Some(value) = value else {
        if hyphen {
            return refused(format!(
                "assigned to EXTERNAL with a hyphen, and no variable of {variable} maps it: of such a name \"only the last \
                 element of the filename following the final hyphen is significant\" in Object COBOL 4.1 (2.3.2 of \
                 fhname), which does not tell which file is opened then"
            ));
        }
        return Ok(Mapped::one(name.into()));
    };
    let v = value.to_string_lossy();
    if v.contains(';') {
        return refused(format!("whose environment variable for {first} has several paths, {v} (BKFHFHNAMES009)"));
    }
    let value = mapping_value(name, first, value)?;
    Ok(Mapped::one(match rest {
        Some(rest) => format!("{value}{separator}{rest}"),
        None => value,
    }))
}

/// The steps of a `procedure` for the elements of the name, before each `separator` (BKFHFHNAMEU002): without a
/// `$` before it, the element is mapped by the environment variable `dd_` and it, then `DD_` and it (Example 1 of
/// "Filename Mapping" of mgfile, Server Express 4.0 SP2), then for ASSIGN TO EXTERNAL or a `$` by the element
/// alone. If none is set the element is as it is, but one with `$` is left out with the separator after it, which
/// only an element before the last has ("ファイル名の先頭が $ 記号で始まり、少なくとも 1 個のバックスラッシュ文字を含む
/// 場合" its first element goes, BKFHFHNAMEU002 of Visual COBOL 2.3 Update 2 and 11.0): the last element stays, as
/// "$file1" alone is opened as it is (強制ファイル名マッピングの例, HHFLCHNAME06). A procedure of the first element only
/// leaves the others as they are. A value with several paths gives a path for each ([`listed_values`]); such a list
/// in two elements of one name is refused, as the page tells of one list (複数パス, BKFHFHNAMES009).
fn mapped_by(
    name: &str,
    separator: char,
    external: bool,
    procedure: Procedure,
    version: MappingVersion,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
) -> Result<Mapped, Unlocated> {
    if procedure.object_cobol {
        return if version == MappingVersion::Older {
            object_cobol_mapped_older(name, separator, external, found)
        } else {
            object_cobol_mapped(name, separator, external, found)
        };
    }
    let refused = |why: String| Err(Unlocated::Refused(format!("not supported: the file {name}, {why}")));
    if name.starts_with("$$") {
        return refused("whose name tells a Fileshare server with $$ (BKFHFHNAMEU002), which is not there".into());
    }
    let elements: Vec<&str> = name.split(separator).collect();
    // The paths so far, one for each entry of the list if an element has one; the element which has it; and the name
    // without that element, if its list ends with an empty entry.
    let mut paths = vec![String::new()];
    let mut listed: Option<&str> = None;
    let mut unlisted: Option<String> = None;
    let add = |paths: &mut Vec<String>, unlisted: &mut Option<String>, part: &str| {
        paths.iter_mut().for_each(|p| p.push_str(part));
        if let Some(u) = unlisted {
            u.push_str(part);
        }
    };
    for (i, element) in elements.iter().enumerate() {
        let is_last = i + 1 == elements.len();
        let after = if is_last { String::new() } else { separator.to_string() };
        if i > 0 && !procedure.every_element {
            add(&mut paths, &mut unlisted, &format!("{element}{after}"));
            continue;
        }
        let (dollar, bare) = element.strip_prefix('$').map_or((false, *element), |b| (true, b));
        let variable = variable_of(bare, procedure);
        let value = if bare.is_empty() {
            None
        } else {
            found(&format!("dd_{variable}"))
                .or_else(|| procedure.upper.then(|| found(&format!("DD_{variable}"))).flatten())
                .or_else(|| (external || dollar).then(|| found(&variable)).flatten())
        };
        match value {
            Some(v) if starts_process(&v.to_string_lossy()) => {
                // Those of Object COBOL 4.1 (2.3.6.1 of fhname), which later pages do not take back.
                if elements.len() > 1 || dollar {
                    return refused(format!(
                        "whose environment variable for {bare} sets up a pipe, {}, for a name of several elements or with $: a pipe is \
                         only for a name of one element, whose mapping is not forced (2.3.6.1 of fhname, Object COBOL 4.1; \
                         BKFHFHNAMES012 does not tell of others)",
                        v.to_string_lossy()
                    ));
                }
                return Ok(Mapped { pipe: true, ..Mapped::one(v.to_string_lossy().into_owned()) });
            }
            Some(v) => {
                let (entries, trailing) = listed_values(name, bare, v, false)?;
                if entries.len() == 1 && !trailing {
                    add(&mut paths, &mut unlisted, &format!("{}{after}", entries[0]));
                    continue;
                }
                if let Some(other) = listed {
                    return refused(format!(
                        "whose environment variables for {other} and {element} both have several paths: the page tells of \
                         a list for one element (BKFHFHNAMES009)"
                    ));
                }
                listed = Some(element);
                if trailing && !is_last {
                    unlisted = Some(paths[0].clone());
                }
                paths = entries.iter().map(|e| format!("{}{e}{after}", paths[0])).collect();
            }
            None if dollar && !is_last => {}
            None => add(&mut paths, &mut unlisted, &format!("{element}{after}")),
        }
    }
    Ok(Mapped { paths, unlisted, pipe: false })
}

pub use cobaltite_rules::external_name;

/// Whether an assignment-name of IBM is that of a VSAM sequential file: its organization is `AS-` (p. 142 of
/// SC27-8713-03: "For VSAM sequential files, the AS- (organization) field must be specified").
pub fn is_vsam_sequential(word: &str) -> bool {
    word.rsplit('-').nth(1).is_some_and(|organization| organization.eq_ignore_ascii_case("AS"))
}

/// Which files of IBM an environment variable allocates: their options are not the same (pp. 144-145 of
/// SC27-8713-03).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Allocated {
    /// QSAM files: PATH, or DSN with the options of a data set.
    Qsam,
    /// Line-sequential files: PATH.
    LineSequential,
    /// VSAM files, indexed, relative or sequential: DSN with OLD or SHR.
    Vsam,
}

/// What an environment variable allocates for a file of IBM.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Allocation {
    /// A z/OS UNIX file, by its absolute path.
    Path(String),
    /// A data set of z/OS, by its name.
    DataSet(String),
}

/// The options in an environment variable which allocate a file of IBM, as "Environment variable contents for
/// a QSAM file", "for a line-sequential file" and "for a VSAM file" draw them (pp. 144-145 of SC27-8713-03; the
/// same in 4.2, 5.2 and 6.1 to 6.3). Blanks at the beginning and end do not count; there are none within the
/// parentheses, nor between a keyword and its parenthesis; the options after DSN come in any order, each
/// once, after a comma or blanks. Nothing if they are not valid. The values themselves are those of the DD
/// statement of z/OS, which is not here: they are only taken as they are drawn.
pub fn allocation(contents: &str, kind: Allocated) -> Option<Allocation> {
    let text = contents.trim_matches(' ');
    let inside = |s: &str| !s.is_empty() && !s.contains([' ', '(', ')', ',']);
    if let Some(rest) = text.strip_prefix("PATH(") {
        let path = rest.strip_suffix(')')?;
        // "path-name must be an absolute path name; that is, it must begin with a slash."
        let is_valid = kind != Allocated::Vsam && path.starts_with('/') && !path.contains([' ', '(', ')']);
        return is_valid.then(|| Allocation::Path(path.to_string()));
    }
    let rest = text.strip_prefix("DSN(").filter(|_| kind != Allocated::LineSequential)?;
    let end = rest.find(['(', ')'])?;
    let (name, mut rest) = (&rest[..end], &rest[end..]);
    // "The data set must not be a temporary data set; that is, it must not start with an ampersand."
    if !inside(name) || name.starts_with('&') {
        return None;
    }
    // A member of a partitioned data set, for QSAM files: DSN(data-set-name(member-name)).
    if let Some(member) = rest.strip_prefix('(').filter(|_| kind == Allocated::Qsam) {
        let end = member.find(')')?;
        if !inside(&member[..end]) {
            return None;
        }
        rest = &member[end + 1..];
    }
    rest = rest.strip_prefix(')')?;
    // Each group once: the disposition, the unit of SPACE, and what is done at the end.
    let groups: &[&[&str]] = match kind {
        Allocated::Vsam => &[&["OLD", "SHR"]],
        _ => &[&["NEW", "OLD", "SHR", "MOD"], &["TRACKS", "CYL"], &["KEEP", "DELETE", "CATALOG", "UNCATALOG"]],
    };
    let with_values: &[&str] = match kind {
        Allocated::Vsam => &[],
        _ => &["SPACE", "VOL", "UNIT", "STORCLAS", "MGMTCLAS", "DATACLAS"],
    };
    let mut seen: Vec<&str> = Vec::new();
    while !rest.is_empty() {
        rest = match rest.strip_prefix(',') {
            Some(after) => after,
            None if rest.starts_with(' ') => rest.trim_start_matches(' '),
            None => return None,
        };
        let length = rest.find([' ', ',', '(']).unwrap_or(rest.len());
        let keyword = &rest[..length];
        rest = &rest[length..];
        let group = groups.iter().position(|g| g.contains(&keyword));
        let key = match group {
            Some(g) => groups[g][0],
            None if with_values.contains(&keyword) => {
                let value = rest.strip_prefix('(')?;
                let end = value.find(')')?;
                let value = &value[..end];
                rest = &rest[end + 2..];
                let is_valid = match keyword {
                    // SPACE(nnn,mmmm): the primary and the secondary quantity.
                    "SPACE" => value.split_once(',').is_some_and(|(a, b)| [a, b].iter().all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))),
                    _ => inside(value),
                };
                if !is_valid {
                    return None;
                }
                keyword
            }
            None => return None,
        };
        if seen.contains(&key) {
            return None;
        }
        seen.push(key);
    }
    Some(Allocation::DataSet(name.to_string()))
}

/// Why a file cannot be used in this way: it is written with ADVANCING.
pub fn print_only_text(what: &str, name: &str) -> String {
    format!("not supported: {what} the EXTERNAL file {name}, which another program writes with ADVANCING")
}
