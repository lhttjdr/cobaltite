//! Sequential files.

use std::borrow::Cow;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::Path;

use crate::charset;
use crate::headed::{Headed, FILE_HEADER};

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

/// Why a file cannot be opened. 35 is for one which has to be there. If it is to be
/// created, its directory is missing.
pub(crate) fn not_opened(e: &std::io::Error, is_created: bool) -> Status {
    match e.kind() {
        ErrorKind::NotFound if !is_created => *b"35",
        ErrorKind::PermissionDenied => *b"37",
        _ => FAILED,
    }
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
const SHORTER_LINE: Status = *b"!S";
/// Not a status either: OPEN of a file whose name is only spaces, where the statuses are not
/// those of GnuCOBOL. cobc 3.2 gives 31 then, for any file and mode.
const NO_NAME: Status = *b"!N";

/// What OPEN gives for a file whose name is only spaces, before it looks at anything else.
pub fn without_name(rules: &FileRules) -> Status {
    if rules.has_gnucobol_statuses { *b"31" } else { NO_NAME }
}

/// What the compiler does is not known for that "status", which is none: the program has to end.
/// Gives why.
pub fn not_known(status: Status) -> Option<&'static str> {
    match status {
        LONGER_LINE => Some("as it is not known what Micro Focus does with a line which is longer than the record"),
        LONE_CONTROL => Some("as it is not known what Micro Focus does with a control character without a NUL before it"),
        SHORTER_LINE => Some("as it is not known what Micro Focus does with REWRITE of a line by one which is shorter on disk"),
        NO_NAME => Some("as its name is only spaces, and it is not known what the compiler does then"),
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
    Reader(BufReader<File>),
    Writer(BufWriter<File>),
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
    Lines(BufReader<File>),
}

struct Open {
    stream: Stream,
    /// After the last record, and whether one was asked for since.
    at_end: bool,
    /// The length of the record which was read last, for REWRITE.
    last_read: Option<usize>,
    /// For Micro Focus: where the line which was read last starts, and its length on disk
    /// without its end.
    line_at: Option<(u64, usize)>,
    /// For [`Organization::Headed`].
    headed: Headed,
    /// For a printer: whether there is text on the line.
    in_line: bool,
    /// For LINAGE, if the values for it were valid.
    page: Option<Page>,
    /// LINAGE-COUNTER. It is 0 if they were not.
    line: usize,
    /// The margin above the first page is still to be written.
    is_above: bool,
    /// For reports: nothing was printed yet, and nothing on this page.
    is_new: bool,
    is_at_top: bool,
}

impl Open {
    fn new(stream: Stream) -> Open {
        let (last_read, page) = (None, None);
        Open { stream, at_end: false, last_read, line_at: None, headed: Headed::of(0), in_line: false, page, line: 0, is_above: false, is_new: true, is_at_top: true }
    }
}

/// Where compilers differ. The default is as IBM.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct FileRules {
    /// The rest of the area stays as it is when a record is shorter.
    pub keeps_rest_of_area: bool,
    /// What is written to a printer without ADVANCING just follows the rest.
    pub writes_without_line: bool,
    /// The status codes are those of GnuCOBOL.
    pub has_gnucobol_statuses: bool,
    /// With LINAGE each record is a whole line, also with AFTER ADVANCING.
    pub pages_have_whole_lines: bool,
    /// The pages of reports are only empty lines, and nothing for the printer.
    pub report_pages_are_lines: bool,
    /// LINE SEQUENTIAL files are as Micro Focus has them, see
    /// `cobaltite_rules::RunRules::lines_of_micro_focus`.
    pub lines_of_micro_focus: bool,
}

/// A file of a program.
pub struct SequentialFile {
    organization: Organization,
    largest: usize,
    smallest: usize,
    rules: FileRules,
    is_optional: bool,
    is_optional_for_update: bool,
    open: Option<Open>,
    /// See [`SequentialFile::with_fits`].
    fits: Option<(usize, usize)>,
}

impl SequentialFile {
    /// `largest`: the length of the longest record. A file which is
    /// [`Organization::Counted`] and starts with a longer one does not fit the
    /// program.
    pub fn new(organization: Organization, largest: usize, rules: FileRules) -> SequentialFile {
        SequentialFile { organization, largest, smallest: 0, rules, is_optional: false, is_optional_for_update: false, open: None, fits: None }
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

    /// The length of the shortest record, which is only told in the header of
    /// a file which is [`Organization::Headed`].
    pub fn with_shortest(self, smallest: usize) -> SequentialFile {
        SequentialFile { smallest, ..self }
    }

    /// For records with their length in front: READ takes those with a length from
    /// `.0` to `.1` without telling that it is wrong, as VLR of IBM has it. Without
    /// this, those which are longer than the area are wrong.
    pub fn with_fits(self, fits: Option<(usize, usize)>) -> SequentialFile {
        SequentialFile { fits, ..self }
    }

    /// It is open, but not there.
    pub fn is_missing(&self) -> bool {
        matches!(self.open, Some(Open { stream: Stream::Missing | Stream::Uncreated, .. }))
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn open(&mut self, path: &Path, mode: OpenMode) -> Status {
        if self.open.is_some() {
            return *b"41";
        }
        if path.as_os_str().is_empty() {
            return without_name(&self.rules);
        }
        let is_optional = self.is_optional || self.is_optional_for_update && matches!(mode, OpenMode::Both | OpenMode::Extend);
        let is_missing = is_optional && matches!(path.try_exists(), Ok(false));
        if is_missing && mode == OpenMode::Input {
            self.open = Some(Open::new(Stream::Missing));
            return WAS_MISSING;
        }
        if path.is_dir() {
            if mode == OpenMode::Input && self.rules.has_gnucobol_statuses {
                self.open = Some(Open::new(Stream::Directory));
                return OK;
            }
            return *b"37";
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
            OpenMode::Extend => options.append(true).create(is_missing),
        };
        let mut file = match file.open(path) {
            Ok(f) => f,
            Err(e) if is_missing && mode == OpenMode::Both && self.rules.has_gnucobol_statuses && e.kind() == ErrorKind::NotFound => {
                self.open = Some(Open::new(Stream::Uncreated));
                return WAS_MISSING;
            }
            Err(e) => return not_opened(&e, is_missing || mode == OpenMode::Output),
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
        let mut headed = Headed::of(self.largest);
        if self.organization == Organization::Headed {
            if mode == OpenMode::Output || is_missing {
                let header = headed.file_header(self.largest, self.smallest);
                if let Err(e) = file.write_all(&header) {
                    return status(Err(e));
                }
            } else {
                let mut header = [0; FILE_HEADER];
                let read = match mode {
                    // That one is only for writing.
                    OpenMode::Extend => File::open(path).and_then(|mut f| fill(&mut f, &mut header)),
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
        let mut stream = match mode {
            OpenMode::Input => Stream::Reader(BufReader::new(file)),
            OpenMode::Output | OpenMode::Extend => Stream::Writer(BufWriter::new(file)),
            OpenMode::Both if rewrites_lines => Stream::Lines(BufReader::new(file)),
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
        self.open = Some(Open { is_new: mode != OpenMode::Extend, headed, ..Open::new(stream) });
        // GnuCOBOL says it for new files with lines as well.
        let tells = mode != OpenMode::Output || self.organization == Organization::Lines && self.rules.has_gnucobol_statuses;
        if is_missing && tells { WAS_MISSING } else { OK }
    }

    pub fn close(&mut self) -> Status {
        let Some(mut open) = self.open.take() else { return *b"42" };
        let Stream::Writer(w) = &mut open.stream else { return OK };
        let ended = if open.in_line { w.write_all(b"\n") } else { Ok(()) };
        status(ended.and_then(|_| w.flush()))
    }

    /// Reads the next record into `record`, with spaces after it. Also gives
    /// the length it has in the file.
    pub fn read(&mut self, record: &mut [u8]) -> (Status, usize) {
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
        open.line_at = None;
        let reader: &mut dyn Read = match &mut open.stream {
            Stream::Writer(_) => return *b"47",
            _ if open.at_end => return *b"46",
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
            Stream::Lines(r) | Stream::Reader(r) if self.rules.lines_of_micro_focus && self.organization == Organization::Lines => {
                let Ok(start) = r.stream_position() else { return FAILED };
                return match line_of_micro_focus(r, record, length) {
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
            Stream::Reader(r) if matches!(self.organization, Organization::Lines | Organization::Print | Organization::LineAdvancing) => {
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
            Stream::Reader(r) => r,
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
        let converted = self.as_written(record);
        let record = &*converted;
        let Some(Open { stream: Stream::Writer(w), in_line, headed, .. }) = &mut self.open else { return *b"48" };
        let more = if self.organization == Organization::Varying { 4 } else { 0 };
        match self.organization {
            Organization::Fixed => status(w.write_all(record)),
            Organization::Varying | Organization::Counted => match u16::try_from(record.len() + more) {
                Ok(n) => status(w.write_all(&[n.to_be_bytes(), [0, 0]].concat()).and_then(|_| w.write_all(record))),
                Err(_) => *b"44",
            },
            Organization::Headed if record.len() > self.largest => *b"44",
            Organization::Headed => {
                let mut all = headed.record_header(record.len());
                all.extend(record);
                all.resize(all.len() + headed.padding(record.len()), b' ');
                status(w.write_all(&all))
            }
            Organization::Lines if self.rules.has_gnucobol_statuses && record.iter().any(|b| *b < b' ') => NOT_TEXT,
            Organization::Lines if self.rules.lines_of_micro_focus => {
                let line = [&on_disk(record)[..], LINE_END].concat();
                status(w.write_all(&line))
            }
            Organization::Lines => {
                let end = record.iter().rposition(|b| *b != b' ').map_or(0, |i| i + 1);
                status(w.write_all(&record[..end]).and_then(|_| w.write_all(b"\n")))
            }
            Organization::Print if advance.is_none() && self.rules.writes_without_line => status(w.write_all(record)),
            Organization::Print => {
                let (advance, before) = advance.unwrap_or((Advance::Lines(1), false));
                let moved = |w: &mut BufWriter<File>| match advance {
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
                status(done)
            }
            Organization::LineAdvancing => {
                let (advance, before) = advance.unwrap_or((Advance::Lines(1), false));
                let moved = match advance {
                    Advance::Lines(n) => vec![b'\n'; n],
                    Advance::Page => vec![0x0C],
                };
                let end = record.iter().rposition(|b| *b != b' ').map_or(0, |i| i + 1);
                let text = [&record[..end], b"\r"].concat();
                status(w.write_all(&if before { [text, moved].concat() } else { [moved, text].concat() }))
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

    /// WRITE for a file with LINAGE. `next` is for the page after this one. If
    /// that is not valid nothing more can be written, or only by some rules.
    pub fn write_on_page(&mut self, record: &[u8], advance: Option<(Advance, bool)>, next: Page) -> Written {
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
        let text = |w: &mut BufWriter<File>| {
            w.write_all(record)?;
            if whole { w.write_all(b"\n") } else { Ok(()) }
        };
        if std::mem::take(is_above) {
            if let Err(e) = lines(w, current.top) {
                return done(status(Err(e)));
            }
        }
        // It was found before that there is no next page.
        if *line == 0 {
            return done(match if before { text(w) } else { Ok(()) } {
                Ok(()) => WRONG_PAGE,
                failed => status(failed),
            });
        }
        let to = match advance {
            Advance::Lines(n) => Some(line.saturating_add(n)).filter(|n| *n <= current.lines),
            Advance::Page => None,
        };
        let mut is_wrong = false;
        // Where a record ends its line itself there is one less to go.
        let mut moved = |w: &mut BufWriter<File>| match (to, advance) {
            (Some(to), _) if whole => lines(w, (to - *line).saturating_sub(1)),
            // Over what is on the line.
            (Some(to), _) if to == *line => w.write_all(b"\r"),
            (Some(to), _) => lines(w, to - *line),
            (None, _) => {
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
        if to.is_none() {
            *page = Some(next);
        }
        *line = to.unwrap_or(1);
        if !is_text {
            return done(NOT_TEXT);
        }
        let is_in_footing = current.footing.is_some_and(|f| *line >= f);
        let at_end_of_page = advance != Advance::Page && (to.is_none() || is_in_footing);
        Written { status: status(written), at_end_of_page }
    }

    /// A line of a report: so many after the one before it on the page. Without a
    /// text these are only empty lines. Spaces at the end are left out.
    pub fn print(&mut self, n: usize, text: Option<&[u8]>) -> Status {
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
        status(done)
    }

    /// The next page for a report. `starts`: only if something was printed yet.
    pub fn print_page(&mut self, starts: bool) -> Status {
        let Some(Open { stream: Stream::Writer(w), in_line, is_new, is_at_top, .. }) = &mut self.open else { return *b"48" };
        if starts && *is_new {
            return OK;
        }
        (*in_line, *is_new, *is_at_top) = (false, false, true);
        status(w.write_all(b"\x0C"))
    }

    /// Replaces the record which was read last.
    pub fn rewrite(&mut self, record: &[u8]) -> Status {
        if matches!(self.open, Some(Open { stream: Stream::Uncreated, .. })) {
            return *b"43";
        }
        let converted = self.as_written(record);
        let record = &*converted;
        if let Some(Open { stream: Stream::Lines(r), last_read, line_at, .. }) = &mut self.open {
            if self.rules.lines_of_micro_focus {
                return rewrite_line_of_micro_focus(r, line_at.take(), record);
            }
            return rewrite_line(r, last_read.take(), record);
        }
        let Some(Open { stream: Stream::Both(f), last_read, headed, .. }) = &mut self.open else { return *b"49" };
        match last_read.take() {
            None => *b"43",
            Some(n) if n != record.len() => *b"44",
            Some(n) => {
                let after = match self.organization {
                    Organization::Headed => headed.padding(n) as i64,
                    _ => 0,
                };
                let written = f.seek(SeekFrom::Current(-(n as i64) - after)).and_then(|_| f.write_all(record));
                status(written.and_then(|_| f.seek(SeekFrom::Current(after))).map(|_| ()))
            }
        }
    }
}

/// As GnuCOBOL does it: the record, without the spaces at its end, replaces the line which was
/// read last, which took `read` bytes with its end; spaces fill the rest of the line. GnuCOBOL
/// takes one of the bytes for the end even if the line was cut, or the last one has no end.
fn rewrite_line(r: &mut BufReader<File>, read: Option<usize>, record: &[u8]) -> Status {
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
    status(replaced())
}

/// How Micro Focus ends lines (BKFHFHORGSS005).
const LINE_END: &[u8] = if cfg!(windows) { b"\r\n" } else { b"\n" };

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

/// How Micro Focus reads a line with its run-time switch N on: the NUL before a control
/// character is taken away, and a tab without one becomes spaces up to the next column after
/// a multiple of 8. Spaces fill the rest of the record. Gives the length of the line on disk,
/// without its end; or what is not known, which is a line longer than the record, and any other
/// control character without a NUL.
fn line_of_micro_focus(r: &mut BufReader<File>, record: &mut [u8], length: &mut usize) -> io::Result<Option<Result<usize, Status>>> {
    let (mut n, mut on_disk) = (0, 0);
    let mut put = |b: u8, n: &mut usize| match record.get_mut(*n) {
        Some(at) => {
            *at = b;
            *n += 1;
            Ok(())
        }
        None => Err(LONGER_LINE),
    };
    let Some(mut b) = next_byte(r)? else { return Ok(None) };
    loop {
        let done = match b {
            b'\n' => break,
            b'\r' if cfg!(windows) && r.fill_buf()?.first() == Some(&b'\n') => Ok(()),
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

/// As Micro Focus does it: the record replaces the line which was read last, if it is as long
/// on disk; 44 if it is longer (HRLHLPDF613U908).
fn rewrite_line_of_micro_focus(r: &mut BufReader<File>, at: Option<(u64, usize)>, record: &[u8]) -> Status {
    let Some((start, old)) = at else { return *b"43" };
    let line = on_disk(record);
    match line.len().cmp(&old) {
        std::cmp::Ordering::Greater => *b"44",
        std::cmp::Ordering::Less => SHORTER_LINE,
        std::cmp::Ordering::Equal => {
            let mut replaced = || -> io::Result<()> {
                let after = r.stream_position()?;
                r.seek(SeekFrom::Start(start))?;
                r.get_mut().write_all(&line)?;
                r.seek(SeekFrom::Start(after)).map(|_| ())
            };
            status(replaced())
        }
    }
}

fn lines(w: &mut BufWriter<File>, n: usize) -> io::Result<()> {
    (0..n).try_for_each(|_| w.write_all(b"\n"))
}

fn status(done: io::Result<()>) -> Status {
    match done {
        Ok(()) => OK,
        Err(e) if e.kind() == ErrorKind::StorageFull => *b"34",
        Err(_) => FAILED,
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
fn line(r: &mut BufReader<File>, record: &mut [u8], length: &mut usize) -> io::Result<Option<Status>> {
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

fn next_byte(r: &mut BufReader<File>) -> io::Result<Option<u8>> {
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

    /// Lines as Micro Focus has them, with its run-time switches N on and T off.
    #[test]
    fn lines_of_micro_focus() {
        let mf = FileRules { lines_of_micro_focus: true, ..FileRules::default() };
        let end = std::str::from_utf8(LINE_END).unwrap();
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
            assert_eq!(f.rewrite(b"Q   "), SHORTER_LINE);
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
                let w = f.write_on_page(r, *a, next);
                format!("{} {}{}", String::from_utf8_lossy(&w.status), f.line(), if w.at_end_of_page { " end" } else { "" })
            });
            let written = written.collect::<Vec<_>>().join(", ");
            f.close();
            (written, String::from_utf8(std::fs::read(path).unwrap()).unwrap().replace('\n', "/"))
        };
        with_file("pages", |path| {
            let same = "00 2, 00 3 end, 00 1 end, 00 1".to_string();
            assert_eq!(write(path, false, page), (same.clone(), "/a //b ///c /////d /".into()));
            assert_eq!(write(path, true, page), (same, "/a/b/c///////d/".into()));
            let wrong = "00 2, 00 3 end, 57 0, 57 0".to_string();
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
        let unix = Mapping::MicroFocus { external: false, windows: Some(false), item: false };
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
        assert!(matches!(on("x/$none", unix), Err(Unlocated::Refused(_))));
        // dd_, then DD_, then the name only for EXTERNAL.
        assert_eq!(on("F", unix), Ok("small".into()));
        assert_eq!(on("G", unix), Ok("large".into()));
        assert_eq!(on("H", unix), Ok("H".into()));
        assert_eq!(on("H", Mapping::MicroFocus { external: true, windows: Some(false), item: false }), Ok("bare".into()));
        // On Windows the separator is \.
        let windows = Mapping::MicroFocus { external: false, windows: Some(true), item: false };
        assert_eq!(on("dir\\file1", windows), Ok("d2\\file1".into()));
        assert_eq!(on("dir/file1", windows), Ok("dir/file1".into()));
        // Without the platform, only where both give the same.
        let unknown = Mapping::MicroFocus { external: false, windows: None, item: false };
        assert_eq!(on("file2", unknown), Ok("d2".into()));
        assert_eq!(on("x/y", unknown), Ok("x/y".into()));
        assert!(matches!(on("dir/file1", unknown), Err(Unlocated::Refused(r)) if r.contains("platform is not known") && r.ends_with(cobaltite_rules::Platform::HOW_TO_SET)));
        // Fileshare, several paths and pipes are not there.
        assert!(matches!(on("$$server/x", unix), Err(Unlocated::Refused(r)) if r.contains("Fileshare")));
        assert!(matches!(on("many", unix), Err(Unlocated::Refused(r)) if r.contains("BKFHFHNAMES009")));
        assert!(matches!(on("pipe", unix), Err(Unlocated::Refused(r)) if r.contains("BKFHFHNAMES012")));
        // On Windows a name with spaces is in quotes, which are not part of it (BKFHFHNAMES005, Example 2); the page
        // tells of them only for Windows.
        assert_eq!(on("\"spacey  filename.dat\"", windows), Ok("spacey  filename.dat".into()));
        assert_eq!(on("\"dir\\x y\"", windows), Ok("d2\\x y".into()));
        assert!(matches!(on("\"open", windows), Err(Unlocated::Refused(r)) if r.contains("do not enclose")));
        assert!(matches!(on("\"a b\"", unix), Err(Unlocated::Refused(r)) if r.contains("this is UNIX")));
        assert!(matches!(on("\"a b\"", unknown), Err(Unlocated::Refused(r)) if r.ends_with(cobaltite_rules::Platform::HOW_TO_SET)));
        // Spaces: a literal keeps them (BKFHFHNAMES004); the value of a data item with them, not in quotes, is
        // refused, as no page tells what it is (BKFHFHNAMES005, HRCLRHCALL0A, BKFHFHNAMES002).
        let item = |windows| Mapping::MicroFocus { external: false, windows, item: true };
        assert_eq!(on("a b", unix), Ok("a b".into()));
        assert!(matches!(on("a b", item(Some(false))), Err(Unlocated::Refused(r)) if r.contains("BKFHFHNAMES004")));
        assert!(matches!(on("a b", item(Some(true))), Err(Unlocated::Refused(r)) if r.contains("BKFHFHNAMES004")));
        assert_eq!(on("\"a b\"", item(Some(true))), Ok("a b".into()));
    }

    /// COBDATA (HRENRHENVV01 of Visual COBOL 11.0; what it leaves open from cyaenv of Server Express 4.0 SP2): the
    /// name, if it has no \ or /, in each location in turn, the first which can be read, else in the first; an
    /// empty location is the current directory.
    #[test]
    fn cobdata() {
        let with = |cobdata: &'static str| move |name: &str| (name == "COBDATA").then(|| cobdata.into());
        let readable = |p: &std::path::Path| p == std::path::Path::new("/b/f") || p == std::path::Path::new("g");
        let on = |name: &str, cobdata: &'static str, windows| with_cobdata(name, name.into(), windows, &with(cobdata), &readable);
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
        assert_eq!(with_cobdata("f", "f".into(), None, &unset, &readable), Ok("f".into()));
    }

    /// The external file mapper (BKFHFHNAMEU003, BKFHFHNAMES016 to 018, HHFLCHNAME04): on with environment_mapper
    /// TRUE in the file of COBCONFIG (HRRTRHRTCF06, HRRTRHRTCF01S001), only on Windows, its entries looked up as
    /// environment variables (BKFHFHNAMEU002); without its file the environment alone counts (BKFHFHNAMES017).
    #[test]
    fn external_file_mapper() {
        let files = |p: &std::path::Path| match p.to_str()? {
            "on.cfg" => Some("# mapper\nset environment_mapper=TRUE\nset other_tuner = 1\n".into()),
            "off.cfg" => Some("set environment_mapper = FALSE\n".into()),
            "env.cfg" => Some("setenv dd_x y\nset environment_mapper=TRUE\n".into()),
            "case.cfg" => Some("set Environment_Mapper=TRUE\n".into()),
            "mfextmap.dat" => Some("bigdata c:\\big\\bigdata.dat\ndd_spaced  \"c:\\my file.dat\"\n".into()),
            "m/mfextmap.dat" | "m\\mfextmap.dat" => Some("printed \"my file(printer)\"\n".into()),
            _ => None,
        };
        let readable = |p: &std::path::Path| files(p).is_some();
        let env = |config: &'static str, more: &'static [(&'static str, &'static str)]| {
            move |name: &str| match name {
                "COBCONFIG" => Some(config.into()),
                _ => more.iter().find(|(n, _)| *n == name).map(|(_, v)| (*v).into()),
            }
        };
        let windows = Some(true);
        let at = |name: &str, external, platform, found: &dyn Fn(&str) -> Option<std::ffi::OsString>| {
            micro_focus_path_on(name, external, platform, found, &files, &readable)
        };
        let on = env("on.cfg", &[]);
        assert_eq!(at("bigdata", true, windows, &on), Ok("c:\\big\\bigdata.dat".into()));
        // As an environment variable: the name alone only for EXTERNAL; dd_ for all.
        assert_eq!(at("bigdata", false, windows, &on), Ok("bigdata".into()));
        assert_eq!(at("spaced", false, windows, &on), Ok("c:\\my file.dat".into()));
        // environment_mapper FALSE: no mapper (BKFHFHNAMES019).
        assert_eq!(at("bigdata", true, windows, &env("off.cfg", &[])), Ok("bigdata".into()));
        // The same name in the environment, with another value; in other letters.
        let both = env("on.cfg", &[("bigdata", "elsewhere")]);
        assert!(matches!(at("bigdata", true, windows, &both), Err(Unlocated::Refused(r)) if r.contains("which counts")));
        assert!(matches!(at("BIGDATA", true, windows, &on), Err(Unlocated::Refused(r)) if r.contains("case")));
        // Not on UNIX; not known; setenv; the case of the tuner; options of the file handler.
        assert!(matches!(at("bigdata", true, Some(false), &on), Err(Unlocated::Refused(r)) if r.contains("not on UNIX")));
        assert!(matches!(at("bigdata", true, None, &on), Err(Unlocated::Refused(r)) if r.ends_with(cobaltite_rules::Platform::HOW_TO_SET)));
        assert!(matches!(at("x", true, windows, &env("env.cfg", &[])), Err(Unlocated::Refused(r)) if r.contains("setenv") || r.contains("environment variable")));
        assert!(matches!(at("x", true, windows, &env("case.cfg", &[])), Err(Unlocated::Refused(r)) if r.contains("other letters")));
        assert!(matches!(at("printed", true, windows, &env("on.cfg", &[("MFEXTMAP", "m")])), Err(Unlocated::Refused(r)) if r.contains("options")));
        // MFEXTMAP without the file there: the environment alone.
        assert_eq!(at("x", true, windows, &env("on.cfg", &[("MFEXTMAP", "none"), ("x", "y")])), Ok("y".into()));
        assert!(matches!(at("x", true, windows, &env("on.cfg", &[("MFEXTMAP", "a;b")])), Err(Unlocated::Refused(r)) if r.contains("several paths")));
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
pub fn failed_text(what: &str, name: &str, path: &Path, status: Status) -> String {
    let [a, b] = status.map(char::from);
    format!("{what} {name} ({}) failed with the status {a}{b}", path.display())
}

/// Why a file which was left open could not be closed at the end.
pub fn not_closed_text(name: &str) -> String {
    format!("{name} could not be written")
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
    /// `item`: the name is the value of a data item, not a literal.
    MicroFocus { external: bool, windows: Option<bool>, item: bool },
}

/// Why a file cannot be found: the status of OPEN, or what is not supported.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unlocated {
    Status(Status),
    Refused(String),
}

/// Where a file is: as the environment variables tell by [`Mapping`]. If there are none it has that name
/// itself. For IBM it is [`NOT_ALLOCATED`] if the options are not valid, or are those of a data set of z/OS,
/// which cannot be allocated here.
pub fn assigned_path(
    assigned: &str,
    mapping: Mapping,
    value: impl Fn(&str) -> Option<std::ffi::OsString>,
) -> Result<std::path::PathBuf, Unlocated> {
    let found = |name: &str| value(name).filter(|v| !v.is_empty());
    let allocated = match mapping {
        Mapping::MicroFocus { external, windows, item } => return micro_focus_path(assigned, external, windows, item, &found),
        Mapping::ByName => None,
        Mapping::Allocated(kind) => Some(kind),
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

/// The file of a name by the filename mapping of Micro Focus (BKFHFHNAMEU002 of Enterprise Developer 11.0, the
/// same as xyn1742952235418 of Visual COBOL 11.0). Where the separator matters and the platform is not known,
/// it is refused unless both give the same. On Windows a name with spaces is in quotes, which are not part of
/// it (Example 2 of ファイル名の動的割り当て, BKFHFHNAMES005 of Enterprise Developer 11.0); the page tells of
/// them only for Windows, so elsewhere a name in quotes is refused. Then COBDATA, see [`with_cobdata`].
fn micro_focus_path(
    name: &str,
    external: bool,
    windows: Option<bool>,
    item: bool,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
) -> Result<std::path::PathBuf, Unlocated> {
    if item && !name.starts_with('"') && name.contains(' ') {
        return Err(Unlocated::Refused(format!("not supported: the file {name}, {}", SPACES_IN_ITEMS)));
    }
    let read = |p: &std::path::Path| std::fs::read_to_string(p).ok();
    let readable = |p: &std::path::Path| std::fs::File::open(p).is_ok();
    micro_focus_path_on(name, external, windows, found, &read, &readable)
}

/// Why the value of a data item with spaces in it, and not in quotes, is refused. A literal with spaces is the name
/// with them ("ファイル名に空白文字を使用すると、そのファイル名は自動的に引用符で囲まれます", ファイル名の静的割り当て,
/// BKFHFHNAMES004), but of a data item BKFHFHNAMES005 says that such a name has to be in quotes on Windows, and not
/// what it is without them, while a name which ends at a space ends at the first one (HRCLRHCALL0A); for UNIX no page
/// tells (BKFHFHNAMES002 only says that some programs cannot take such names).
const SPACES_IN_ITEMS: &str = "the value of a data item with spaces in it, not in quotes: a literal keeps them (BKFHFHNAMES004), but \
     BKFHFHNAMES005 says that such a name in a data item has to be in quotes, on Windows, and no page tells what it is \
     without them (HRCLRHCALL0A, BKFHFHNAMES002)";

/// [`micro_focus_path`], with files read by `read`, and `readable` telling whether one is there to be read.
fn micro_focus_path_on(
    name: &str,
    external: bool,
    windows: Option<bool>,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    read: &dyn Fn(&std::path::Path) -> Option<String>,
    readable: &dyn Fn(&std::path::Path) -> bool,
) -> Result<std::path::PathBuf, Unlocated> {
    let refused = |why: String| Unlocated::Refused(format!("not supported: the file {name}, {why}"));
    let mapper = external_mapper(windows, found, read, readable).map_err(refused)?;
    let mapped = match mapper {
        None => micro_focus_mapped_path(name, external, windows, found)?,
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
            let mapped = micro_focus_mapped_path(name, external, windows, &with_mapper)?;
            if let Some(why) = conflict.into_inner() {
                return Err(refused(why));
            }
            mapped
        }
    };
    with_cobdata(name, mapped, windows, found, readable)
}

/// The entries of the external file mapper, Mfextmap, if it is on and its file is there (外部ファイル マッパー,
/// BKFHFHNAMEU003, BKFHFHNAMES016 to BKFHFHNAMES019 of Enterprise Developer 11.0): they are Micro Focus extended
/// environment variables, which the filename mapping looks up as others (BKFHFHNAMEU002). It is on with the run-time
/// tuner `environment_mapper` set to TRUE, FALSE by default and for native COBOL only (HRRTRHRTCF06), in the
/// configuration file which COBCONFIG names (HRRTRHRTCF00, HRRTRHRTCF01; lines as HRRTRHRTCF01S001 has them). It is
/// not on UNIX ("The External File Mapper is not available on UNIX systems", fhname of Object COBOL 4.1, 2.2.3.2;
/// MFEXTMAP is only among the environment variables of Windows, HRENRHENVV01, not those of UNIX, BKCYCYAENV). The
/// file `mfextmap.dat` is in the folder of MFEXTMAP if it is set, else in the current one or that of COBDIR
/// (BKFHFHNAMES017); without it the environment alone counts. Other tuners of the file are not looked at here.
fn external_mapper(
    windows: Option<bool>,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    read: &dyn Fn(&std::path::Path) -> Option<String>,
    readable: &dyn Fn(&std::path::Path) -> bool,
) -> Result<Option<Vec<(String, String)>>, String> {
    let Some(config) = found("COBCONFIG") else { return Ok(None) };
    let config = std::path::PathBuf::from(config);
    let Some(text) = read(&config) else {
        return Err(format!("as COBCONFIG names {}, which cannot be read, and no page tells what then", config.display()));
    };
    let mut on = false;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let syntax = |why: &str| Err(format!("as the line {line:?} of {} {why} (HRRTRHRTCF01S001; COBRT079, HRERRHRERR1T)", config.display()));
        if line.chars().count() > 80 {
            return syntax("is longer than 80 characters");
        }
        let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        match word {
            "set" => {
                let Some((tuner, value)) = rest.split_once('=') else { return syntax("has no =") };
                let (tuner, value) = (tuner.trim(), value.trim());
                if tuner == "environment_mapper" {
                    on = match value {
                        "TRUE" => true,
                        "FALSE" => false,
                        _ => return syntax("gives environment_mapper neither TRUE nor FALSE"),
                    };
                } else if tuner.eq_ignore_ascii_case("environment_mapper") {
                    return syntax("names environment_mapper in other letters, and no page tells whether the case counts");
                }
            }
            "setenv" => return syntax("sets an environment variable, which is not supported here"),
            _ => return syntax("is neither set nor setenv"),
        }
    }
    if !on {
        return Ok(None);
    }
    match windows {
        Some(true) => {}
        Some(false) => {
            return Err("as COBCONFIG turns on the external file mapper, which is not on UNIX (fhname of Object COBOL 4.1, \
                        2.2.3.2; HRENRHENVV01)"
                .into())
        }
        None => {
            return Err(format!(
                "as COBCONFIG turns on the external file mapper, which is only on Windows (fhname of Object COBOL 4.1, \
                 2.2.3.2; HRENRHENVV01), and the platform is not known: {}",
                cobaltite_rules::Platform::HOW_TO_SET
            ))
        }
    }
    let folder = |variable: &str| -> Result<Option<std::path::PathBuf>, String> {
        match found(variable).map(|v| v.to_string_lossy().into_owned()) {
            Some(v) if v.contains(';') => Err(format!(
                "as {variable} has several paths, {v}, for mfextmap.dat, and no page tells how they are apart (BKFHFHNAMES017)"
            )),
            Some(v) => Ok(Some(std::path::PathBuf::from(v).join("mfextmap.dat"))),
            None => Ok(None),
        }
    };
    let file = match folder("MFEXTMAP")? {
        Some(file) => Some(file).filter(|f| readable(f)),
        None => [Some(std::path::PathBuf::from("mfextmap.dat")), folder("COBDIR")?].into_iter().flatten().find(|f| readable(f)),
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
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (assigned, physical) = line.split_once(char::is_whitespace).map(|(a, p)| (a, p.trim())).unwrap_or((line, ""));
        if assigned.starts_with('"') || physical.is_empty() {
            return Err(format!("has the line {line:?}, which is not an assigned name and a physical name"));
        }
        let physical = match physical.strip_prefix('"') {
            Some(quoted) => match quoted.strip_suffix('"').filter(|inner| !inner.contains('"')) {
                Some(inner) => inner,
                None => return Err(format!("has the line {line:?}, whose quotes do not enclose the physical name")),
            },
            None if physical.contains(char::is_whitespace) => {
                return Err(format!("has the line {line:?}, with more than two names"));
            }
            None => physical,
        };
        if physical.ends_with(')') && physical.contains('(') {
            return Err(format!("has the line {line:?}, with options of the file handler, which no page tells of"));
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
/// `readable` tells whether a file is there to be read.
fn with_cobdata(
    name: &str,
    mapped: std::path::PathBuf,
    windows: Option<bool>,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    readable: &dyn Fn(&std::path::Path) -> bool,
) -> Result<std::path::PathBuf, Unlocated> {
    let Some(locations) = found("COBDATA") else { return Ok(mapped) };
    let locations = locations.to_string_lossy().into_owned();
    let text = mapped.to_string_lossy().into_owned();
    if text.contains(['\\', '/']) {
        return Ok(mapped);
    }
    let refused = |why: String| Err(Unlocated::Refused(format!("not supported: the file {name}, {why}")));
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

/// [`micro_focus_path`] but for COBDATA.
fn micro_focus_mapped_path(
    name: &str,
    external: bool,
    windows: Option<bool>,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
) -> Result<std::path::PathBuf, Unlocated> {
    let refused = |why: String| Err(Unlocated::Refused(format!("not supported: the file {name}, {why}")));
    if let Some(quoted) = name.strip_prefix('"') {
        return match (windows, quoted.strip_suffix('"').filter(|inner| !inner.contains('"'))) {
            (Some(true), Some(inner)) => micro_focus_mapped(inner, '\\', external, found),
            (Some(true), None) => refused("whose quotes do not enclose it (BKFHFHNAMES005)".into()),
            (Some(false), _) => {
                refused("in quotes, which BKFHFHNAMES005 tells of only on Windows, and this is UNIX (nor does filename_quote_char, HRRTRHRTCF11, name a platform)".into())
            }
            (None, _) => refused(format!(
                "in quotes, which BKFHFHNAMES005 tells of only on Windows, and the platform is \
                 not known: {}",
                cobaltite_rules::Platform::HOW_TO_SET
            )),
        };
    }
    let by = |separator| micro_focus_mapped(name, separator, external, found);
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
                    on_windows.display(),
                    on_unix.display(),
                    cobaltite_rules::Platform::HOW_TO_SET
                )));
            }
            Ok(on_windows)
        }
    }
}

/// The steps of BKFHFHNAMEU002 for each element of the name, before each `separator`: without a `$` before it,
/// the element is mapped by the environment variable `dd_` and it, then `DD_` and it (Example 1 of "Filename
/// Mapping" of mgfile, Server Express 4.0 SP2), then for ASSIGN TO EXTERNAL or a `$` by the element alone. If
/// none is set the element is as it is, but one with `$` is left out with the separator after it in a name
/// which has one ("$file1" alone is opened as it is: 強制ファイル名マッピングの例, HHFLCHNAME06).
fn micro_focus_mapped(
    name: &str,
    separator: char,
    external: bool,
    found: &dyn Fn(&str) -> Option<std::ffi::OsString>,
) -> Result<std::path::PathBuf, Unlocated> {
    let refused = |why: String| Err(Unlocated::Refused(format!("not supported: the file {name}, {why}")));
    if name.starts_with("$$") {
        return refused("whose name tells a Fileshare server with $$ (BKFHFHNAMEU002), which is not there".into());
    }
    let elements: Vec<&str> = name.split(separator).collect();
    let mut path = String::new();
    for (i, element) in elements.iter().enumerate() {
        let is_last = i + 1 == elements.len();
        let (dollar, bare) = element.strip_prefix('$').map_or((false, *element), |b| (true, b));
        let value = if bare.is_empty() {
            None
        } else {
            found(&format!("dd_{bare}"))
                .or_else(|| found(&format!("DD_{bare}")))
                .or_else(|| (external || dollar).then(|| found(bare)).flatten())
        };
        let part = match value {
            Some(v) => {
                let v = v.to_string_lossy().into_owned();
                if v.contains(';') {
                    return refused(format!("whose environment variable for {bare} has several paths, {v} (BKFHFHNAMES009)"));
                }
                if v.starts_with(['<', '>', '|']) {
                    return refused(format!("whose environment variable for {bare} sets up a pipe, {v} (BKFHFHNAMES012)"));
                }
                Some(v)
            }
            None if dollar && elements.len() > 1 && is_last => {
                return refused(format!(
                    "whose last element {element} has $ and is not mapped: BKFHFHNAMEU002 leaves it out \"together with \
                     the first slash\", but there is none after it"
                ));
            }
            None if dollar && elements.len() > 1 => None,
            None => Some(element.to_string()),
        };
        if let Some(part) = part {
            path.push_str(&part);
            if !is_last {
                path.push(separator);
            }
        }
    }
    Ok(path.into())
}

/// The external name in an assignment-name which is a word, for IBM: what comes after the last hyphen, as
/// `label-` and the organization `S-` or `AS-` come before it (p. 142 of SC27-8713-03). Nothing if there is
/// none.
pub fn external_name(word: &str) -> Option<&str> {
    word.rsplit('-').next().filter(|name| !name.is_empty())
}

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
