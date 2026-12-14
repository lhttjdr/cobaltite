//! Sequential files.

use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::Path;

/// How records are kept in a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Organization {
    /// Records of the same length, one right after the other.
    Fixed,
    /// Records with a length before each, as IBM has them outside of blocks:
    /// two bytes, of which the value includes these and the two after them,
    /// which are zero.
    Varying,
    /// The same for GnuCOBOL: the length is that of the record alone.
    Counted,
    /// LINE SEQUENTIAL: lines, without the spaces at their end. Written with
    /// a line feed; a carriage return before one is ignored when read.
    Lines,
    /// What WRITE ... ADVANCING makes: lines and pages for a printer.
    Print,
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

enum Stream {
    Reader(BufReader<File>),
    Writer(BufWriter<File>),
    Both(File),
    /// For an OPTIONAL file which is not there: it has no records.
    Missing,
}

struct Open {
    stream: Stream,
    /// After the last record, and whether one was asked for since.
    at_end: bool,
    /// The length of the record which was read last, for REWRITE.
    last_read: Option<usize>,
    /// For a printer: whether there is text on the line.
    in_line: bool,
}

/// Where compilers differ. The default is as IBM.
#[derive(Clone, Copy, Debug, Default)]
pub struct FileRules {
    /// The rest of the area stays as it is when a record is shorter.
    pub keeps_rest_of_area: bool,
    /// What is written to a printer without ADVANCING just follows the rest.
    pub writes_without_line: bool,
    /// The status codes are those of GnuCOBOL.
    pub has_gnucobol_statuses: bool,
}

/// A file of a program.
pub struct SequentialFile {
    organization: Organization,
    largest: usize,
    rules: FileRules,
    is_optional: bool,
    open: Option<Open>,
}

impl SequentialFile {
    /// `largest`: the length of the longest record. A file which is
    /// [`Organization::Counted`] and starts with a longer one does not fit the
    /// program.
    pub fn new(organization: Organization, largest: usize, rules: FileRules) -> SequentialFile {
        SequentialFile { organization, largest, rules, is_optional: false, open: None }
    }

    /// For OPTIONAL: one which is not there is opened as if it had no records,
    /// or made.
    pub fn optional(self, is_optional: bool) -> SequentialFile {
        SequentialFile { is_optional, ..self }
    }

    /// It is open, but not there.
    pub fn is_missing(&self) -> bool {
        matches!(self.open, Some(Open { stream: Stream::Missing, .. }))
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn open(&mut self, path: &Path, mode: OpenMode) -> Status {
        if self.open.is_some() {
            return *b"41";
        }
        let is_missing = self.is_optional && matches!(path.try_exists(), Ok(false));
        if is_missing && mode == OpenMode::Input {
            self.open = Some(Open { stream: Stream::Missing, at_end: false, last_read: None, in_line: false });
            return WAS_MISSING;
        }
        let mut options = OpenOptions::new();
        let file = match mode {
            OpenMode::Input => options.read(true),
            OpenMode::Output => options.write(true).create(true).truncate(true),
            OpenMode::Both => options.read(true).write(true).create(is_missing),
            OpenMode::Extend => options.append(true).create(is_missing),
        };
        let file = match file.open(path) {
            Ok(f) if f.metadata().is_ok_and(|m| m.is_dir()) => return *b"37",
            Ok(f) => f,
            Err(e) => {
                return match e.kind() {
                    ErrorKind::NotFound => *b"35",
                    ErrorKind::PermissionDenied => *b"37",
                    _ => FAILED,
                }
            }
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
        let stream = match mode {
            OpenMode::Input => Stream::Reader(BufReader::new(file)),
            OpenMode::Output | OpenMode::Extend => Stream::Writer(BufWriter::new(file)),
            // Records are replaced in place, which lines cannot be.
            OpenMode::Both if matches!(self.organization, Organization::Lines | Organization::Print) => return *b"37",
            OpenMode::Both => Stream::Both(file),
        };
        self.open = Some(Open { stream, at_end: false, last_read: None, in_line: false });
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
        let status = self.read_record(record, &mut length);
        (status, length)
    }

    fn read_record(&mut self, record: &mut [u8], length: &mut usize) -> Status {
        let Some(open) = &mut self.open else { return *b"47" };
        open.last_read = None;
        let reader: &mut dyn Read = match &mut open.stream {
            Stream::Writer(_) => return *b"47",
            _ if open.at_end => return *b"46",
            Stream::Missing => {
                open.at_end = true;
                return AT_END;
            }
            Stream::Reader(r) if matches!(self.organization, Organization::Lines | Organization::Print) => {
                return match line(r, record, length) {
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
                record[n..].fill(b' ');
            }
            open.last_read = Some(size);
            *length = size;
            return if n < size { WRONG_LENGTH } else { OK };
        }
        let Ok(n) = fill(reader, record) else { return FAILED };
        *length = n;
        if n == 0 {
            open.at_end = true;
            return AT_END;
        }
        open.last_read = Some(n);
        if n < record.len() && !self.rules.keeps_rest_of_area {
            record[n..].fill(b' ');
        }
        if n < record.len() && !self.rules.has_gnucobol_statuses { WRONG_LENGTH } else { OK }
    }

    /// `before`: the line is written before advancing, not after.
    pub fn write(&mut self, record: &[u8], advance: Option<(Advance, bool)>) -> Status {
        let Some(Open { stream: Stream::Writer(w), in_line, .. }) = &mut self.open else { return *b"48" };
        let more = if self.organization == Organization::Varying { 4 } else { 0 };
        match self.organization {
            Organization::Fixed => status(w.write_all(record)),
            Organization::Varying | Organization::Counted => match u16::try_from(record.len() + more) {
                Ok(n) => status(w.write_all(&[n.to_be_bytes(), [0, 0]].concat()).and_then(|_| w.write_all(record))),
                Err(_) => *b"44",
            },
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
        }
    }

    /// Replaces the record which was read last.
    pub fn rewrite(&mut self, record: &[u8]) -> Status {
        let Some(Open { stream: Stream::Both(f), last_read, .. }) = &mut self.open else { return *b"49" };
        match last_read.take() {
            None => *b"43",
            Some(n) if n != record.len() => *b"44",
            Some(n) => status(f.seek(SeekFrom::Current(-(n as i64))).and_then(|_| f.write_all(record))),
        }
    }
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
}
