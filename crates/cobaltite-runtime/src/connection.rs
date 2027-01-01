//! What a program does with a file around the operations of [`SequentialFile`] and
//! [`KeyedFile`]: the mode it was opened in, CLOSE WITH LOCK, which declarative is needed,
//! what WRITE and REWRITE write. The interpreter and the runtime of compiled programs both
//! use it, so that they do the same.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::files::{self, Advance, Ending, FileRules, OpenMode, Organization, Page, PlainRecord, SequentialFile, Status, NO_TAPE, OK};
use crate::file_keys;
use crate::keyed::{Access, Direction, Key, KeyedFile, Start, UncheckedKeys};
use crate::one_path::{self, Elsewhere, Locking, OnePath};
use crate::record_locks::{ReadLocking, RecordLocks};

/// What CLOSE does. There are no tapes, so none of it is more than this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closing {
    Simple,
    /// WITH LOCK: it cannot be opened again.
    Lock,
    /// WITH NO REWIND: only the FILE STATUS tells that it is not a tape.
    NoRewind,
    /// REEL and UNIT: the same, and the file stays open.
    Reel,
}

/// How READ finds a record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    Next,
    Previous,
    /// By this one of the keys, or by the number.
    Key(usize),
}

/// What a file is, as far as opening it is concerned.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Shape {
    pub organization: Organization,
    /// What a WRITE without ADVANCING does, if the organization is [`Organization::Print`].
    #[serde(default)]
    pub plain_write: PlainRecord,
    /// The length of the longest record.
    pub largest: usize,
    pub smallest: usize,
    /// VLR of IBM: the lengths of records which are read without 04, in sequential files
    /// whose records have their lengths, and in keyed files.
    pub fits: Option<(usize, usize)>,
    pub is_optional: bool,
    /// I-O and EXTEND take it as OPTIONAL.
    pub is_optional_for_update: bool,
    /// [MF] NOT OPTIONAL, which counts for I-O only (HRLHLHPDF209).
    #[serde(default)]
    pub is_not_optional: bool,
    pub rules: FileRules,
    pub keyed: Option<KeyedShape>,
    /// [MF] Some statement of the run opens it.
    #[serde(default)]
    pub is_opened: bool,
    /// The policy of the program which describes it, for UFI062.
    #[serde(default)]
    pub unspecified: cobaltite_rules::unspecified::Policy,
    /// [MF] WRITETHROUGH (HRCDRHCDIR7D): each change is on the disk before its statement has ended.
    #[serde(default)]
    pub writes_through: bool,
    /// [MF] What an OPEN does while another file, of the run unit or of another run, has its path open.
    #[serde(default)]
    pub one_path: Option<OnePath>,
    /// The policy for behaviour no manual settles of a program of GnuCOBOL, which an OPEN of an indexed file of Micro Focus with another
    /// organization asks (UFI047, UFI049); none for the others.
    #[serde(default)]
    pub gnucobol: Option<cobaltite_rules::unspecified::Policy>,
    /// A relative or indexed file of another dialect than Micro Focus: one run writes it, or several read it. None for the others.
    #[serde(default)]
    pub one_writer: Option<OneWriter>,
}

/// What an OPEN gives where another run has the file so that it cannot be opened beside it: only INPUT goes beside INPUT.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OneWriter {
    /// The status. None where the dialect has none for it, as X3.23-1985, which leaves 9x to the implementor (VIII-5, IX-6): the run ends.
    pub refused: Option<Status>,
    /// Two files of one run on an indexed file have its records together (SC23-6855-02, p. 194; X3.23-1985, IX-33). In GnuCOBOL each has them as they were at
    /// its OPEN, and the CLOSE which comes last wins (cobc 3.2, measured). A relative file has one store for its path in every dialect.
    pub has_one_store: bool,
}

impl Shape {
    /// [MF] What it is for INTEROP of the file handler configuration file.
    pub fn kind(&self) -> crate::handler::FileKind {
        crate::handler::FileKind::of(self.organization, self.keyed.as_ref().map(|k| !k.keys.is_empty()))
    }

    /// [MF] Why the run is refused when it starts, before its first statement: some statement opens the file `name`, and the file handler
    /// configuration file has INTEROP=RM, with which its format is not one of those here (GUID-D5474B13); or the file is indexed, some statement
    /// opens it, and the file handler configuration file of the run has a format of indexed files which is not done here and wins over
    /// IDXFORMAT of the program (HRFLRHEXFH15; see [`crate::handler::Directive`]), or KEYCHECK=ON for some files against its NOKEYCHECK.
    pub fn refused_by_handler(&self, name: &str, handler: &crate::handler::Handler) -> Option<String> {
        if let Some(text) = self.is_opened.then(|| handler.refused_interop(name, self.kind(), &self.unspecified)).flatten() {
            return Some(text);
        }
        let k = self.keyed.as_ref().filter(|k| k.is_opened && !k.keys.is_empty())?;
        let key_check = || handler.refused_key_check(name, k.key_check_of_handler, &k.unspecified);
        handler.refused_open(name, k.index_format_directive, &k.unspecified).or_else(key_check)
    }
}

/// [MF] IDXFORMAT"21", the format of RM/COBOL (HRCDRHCDIR3N), which FILETYPE"21" sets too (HRCDRHCDIR37).
pub const RM_COBOL: u8 = 21;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KeyedShape {
    pub access: Access,
    pub keys: Vec<Key>,
    /// Of the RELATIVE KEY, if it is a number.
    pub digits: Option<u32>,
    /// [MF] NOKEYCHECK (HRCDRHCDIR3Z): keys which do not match those of the file are not a 39 at OPEN, see
    /// [`KeyedFile::without_key_check`].
    #[serde(default)]
    pub unchecked_keys: bool,
    /// [MF] The run-time system whose rules check the keys of an indexed file at OPEN: for COBOL 3.2 and level 10 alone,
    /// the run-time tunable isam_open_key_check, see [`KeyedShape::unchecked`].
    #[serde(default)]
    pub edition: crate::configuration::Edition,
    /// [MF] What IDXFORMAT of the program is against that of the file handler configuration file, see [`Shape::refused_by_handler`]. For an
    /// EXTERNAL file the least of the programs which describe it, as no page tells which program's directive it is opened with (HRLHLHPDF409).
    #[serde(default)]
    pub index_format_directive: crate::handler::Directive,
    /// [MF] What KEYCHECK=ON of the file handler configuration file is against NOKEYCHECK of the program. Of an EXTERNAL file the greatest of the
    /// programs which describe it.
    #[serde(default)]
    pub key_check_of_handler: crate::handler::KeyCheck,
    /// [MF] The program has IDXFORMAT"21" for this indexed file ([`RM_COBOL`]): see [`crate::rm_cobol`]. The programs which describe an
    /// EXTERNAL file agree in it.
    #[serde(default)]
    pub is_rm_cobol: bool,
    /// [MF] An indexed file of a program of Micro Focus: one which it makes begins with the record of its keys, see [`KeyedFile::recording_keys`].
    #[serde(default)]
    pub records_keys: bool,
    /// [MF] What NOKEYCHECK does with a file which has that record.
    #[serde(default)]
    pub unchecked_as: UncheckedKeys,
    /// [MF] KEYCHECK was written.
    #[serde(default)]
    pub asks_for_key_check: bool,
    /// Some statement opens it (OPEN, or SORT or MERGE with USING or GIVING), see [`Shape::refused_by_handler`].
    #[serde(default)]
    pub is_opened: bool,
    /// The policy for behaviour no manual settles of the program which describes the file, which an OPEN refused
    /// when it happens asks (URR054, URR055), see [`KeyedFile::under`](crate::keyed::KeyedFile::under).
    #[serde(default)]
    pub unspecified: cobaltite_rules::unspecified::Policy,
}

impl KeyedShape {
    /// [MF] Why keys which do not match those of the file are not checked at OPEN, with `isam_open_key_check` of the
    /// run-time configuration: NOKEYCHECK (HRCDRHCDIR3Z), or for an indexed file of COBOL 3.2, or of level 10 alone, that
    /// tunable FALSE, its default, which "Specifies whether or not the key descriptions specified in the program should
    /// be verified with those in an existing file during open processing" (ch 26, p. 19 of the System Reference Vol 2,
    /// B2433-90046). Later levels check them (KEYCHECK, the default).
    /// `read_by` is the run-time system which read the configuration: where it is a later level, which has no such
    /// tunable, whether 3.2 checks the keys is not known.
    pub fn unchecked(&self, isam_open_key_check: bool, read_by: Option<crate::configuration::Edition>) -> Option<crate::keyed::Unchecked> {
        use crate::configuration::Edition;
        use crate::keyed::Unchecked;
        let later = matches!(read_by, Some(Edition::Later | Edition::Underscored));
        match self.edition {
            // KEYCHECK=ON of the file handler, which wins over NOKEYCHECK (mgdirs of Server Express).
            _ if self.key_check_of_handler == crate::handler::KeyCheck::Wins && crate::handler::current().checks_all_keys() => None,
            _ if self.unchecked_keys => Some(Unchecked::Directive),
            _ if self.keys.is_empty() => None,
            Edition::Cobol32 | Edition::Level10 if later => Some(Unchecked::NotRead(self.edition == Edition::Level10)),
            _ if isam_open_key_check => None,
            Edition::Cobol32 => Some(Unchecked::Cobol32),
            Edition::Level10 => Some(Unchecked::Level10),
            Edition::Later | Edition::Underscored => None,
        }
    }
}

/// A file, or for the interpreter the work file of a SORT, which is `S`.
pub enum Opened<S> {
    Sequential(SequentialFile),
    Keyed(KeyedFile),
    Sort(S),
}

impl<S> Opened<S> {
    pub fn new(shape: &Shape) -> Opened<S> {
        match &shape.keyed {
            Some(k) => {
                let file = KeyedFile::new(shape.organization, k.access, k.keys.clone(), shape.largest, shape.rules)
                    .with_fits(shape.fits)
                    .optional(shape.is_optional)
                    .optional_for_update(shape.is_optional_for_update)
                    .not_optional(shape.is_not_optional)
                    .unchecked_by({
                        let c = crate::configuration::current();
                        k.unchecked(c.isam_open_key_check, c.read_by)
                    })
                    .under(k.unspecified.clone())
                    .with_smallest(shape.smallest);
                let file = match k.records_keys {
                    true => file.recording_keys(shape.smallest, k.unchecked_as, k.asks_for_key_check),
                    false => file,
                };
                Opened::Keyed(match k.digits {
                    Some(digits) => file.with_digits(digits),
                    None => file,
                })
            }
            None => Opened::Sequential(
                SequentialFile::new(shape.organization, shape.largest, shape.rules)
                    .with_plain_write(shape.plain_write)
                    .with_shortest(shape.smallest)
                    .with_fits(shape.fits)
                    .optional(shape.is_optional)
                    .optional_for_update(shape.is_optional_for_update)
                    .not_optional(shape.is_not_optional),
            ),
        }
    }

    pub fn open(&mut self, path: &Path, mode: OpenMode) -> Status {
        match self {
            Opened::Sequential(f) => f.open(path, mode),
            Opened::Keyed(f) => f.open(path, mode),
            Opened::Sort(_) => unreachable!("is not opened"),
        }
    }

    /// [MF] Before an OPEN: why it is refused, if it is, where no page tells its status (UFI055).
    fn refused_before(&self, name: &str, path: &Path, mode: OpenMode) -> Result<(), String> {
        match self {
            Opened::Sequential(f) => f.refused_before(name, path, mode),
            Opened::Keyed(f) => f.refused_before(name, path, mode),
            Opened::Sort(_) => Ok(()),
        }
    }

    /// [MF] Whether each WRITE, REWRITE and DELETE puts its change on the disk, and tells by its own status if it cannot.
    fn put_through(&mut self, through: bool) {
        match self {
            Opened::Sequential(f) => f.put_through(through),
            Opened::Keyed(f) => f.put_through(through),
            Opened::Sort(_) => {}
        }
    }

    /// What was written to a device since this was asked last, see [`SequentialFile::take_output`]; or after CLOSE the warning of
    /// [`Opened::take_unsaved`], for the standard error.
    pub fn take_output(&mut self) -> Option<(files::Device, Vec<u8>)> {
        let written = match self {
            Opened::Sequential(f) => f.take_output(),
            _ => None,
        };
        written.or_else(|| self.take_unsaved().map(|text| (files::Device::Error, text.into_bytes())))
    }

    /// See [`KeyedFile::take_unsaved`] and [`SequentialFile::take_unsaved`].
    pub fn take_unsaved(&mut self) -> Option<String> {
        match self {
            Opened::Sequential(f) => f.take_unsaved(),
            Opened::Keyed(f) => f.take_unsaved(),
            Opened::Sort(_) => None,
        }
    }

    /// [MF] After CLOSE: what the command of a pipe wrote, see [`SequentialFile::take_kept`].
    pub fn take_kept(&mut self) -> Vec<(files::Device, Vec<u8>)> {
        match self {
            Opened::Sequential(f) => f.take_kept(),
            _ => Vec::new(),
        }
    }

    /// Before READ: the next record of a device of input, see [`SequentialFile::feed`].
    pub fn feed(&mut self, input: &mut dyn std::io::BufRead) -> std::io::Result<()> {
        match self {
            Opened::Sequential(f) => f.feed(input),
            _ => Ok(()),
        }
    }

    /// Before READ of the file `file`: the next record of a device of input, or with `command_line_accept`
    /// (`line`, the command line, when the run started with it) that line if `first` gives it to this READ.
    pub fn feed_first(&mut self, input: &mut dyn std::io::BufRead, first: &mut crate::configuration::FirstInput, file: usize, line: Option<&[u8]>) -> Result<(), String> {
        let Opened::Sequential(f) = self else { return Ok(()) };
        if let (Some(line), Some((opening, lines))) = (line, f.waits_for_input()) {
            if first.takes_command_line(true, crate::configuration::Taker::Read { file, opening }, lines)? {
                f.give(line);
                f.give(b"\n");
                return Ok(());
            }
        }
        f.feed(input).map_err(|e| crate::end_of_run::io_text(&e))
    }

    /// [MF] Whether it is open on a process which its name started, see [`crate::pipes`]: what the run wrote before goes
    /// to its standard streams first.
    pub fn is_on_pipe(&mut self) -> bool {
        match self {
            Opened::Sequential(f) => f.is_on_pipe(),
            _ => false,
        }
    }

    /// [MF] After an operation: why the run is refused at it, see [`SequentialFile::take_refusal`].
    pub fn take_refusal(&mut self) -> Option<String> {
        match self {
            Opened::Sequential(f) => f.take_refusal(),
            _ => None,
        }
    }

    fn forget_broken(&mut self) {
        if let Opened::Sequential(f) = self {
            f.forget_broken();
        }
    }

    pub fn is_open(&self) -> bool {
        match self {
            Opened::Sequential(f) => f.is_open(),
            Opened::Keyed(f) => f.is_open(),
            Opened::Sort(_) => false,
        }
    }

    /// [MF] After an OPEN which gave 39: why it is refused instead, if the file has NOKEYCHECK and its keys did not
    /// match those of the file (HRCDRHCDIR3Z), see [`KeyedFile::without_key_check`].
    pub fn refused_open(&self, name: &str) -> Option<String> {
        match self {
            Opened::Keyed(f) => f.refused_open(name),
            _ => None,
        }
    }

    /// After a READ, REWRITE or DELETE: why it is refused instead, see [`KeyedFile::refused_change`].
    pub fn refused_change(&mut self, name: &str, statement: &str) -> Option<String> {
        match self {
            Opened::Sequential(f) => f.refused_change(name, statement),
            Opened::Keyed(f) => f.refused_change(name, statement),
            Opened::Sort(_) => None,
        }
    }

    /// It is open, but not there, as it is OPTIONAL.
    pub fn is_missing(&self) -> bool {
        match self {
            Opened::Sequential(f) => f.is_missing(),
            Opened::Keyed(f) => f.is_missing(),
            Opened::Sort(_) => false,
        }
    }

    pub fn close(&mut self) -> Status {
        match self {
            Opened::Sequential(f) => f.close(),
            Opened::Keyed(f) => f.close(),
            Opened::Sort(_) => unreachable!("is not opened"),
        }
    }

    /// The implicit CLOSE at the end of the run or at CANCEL. It is no statement of a program: what is decided for a pipe takes
    /// the policy of the program whose OPEN started the command (UFI020).
    pub fn close_left(&mut self) -> Status {
        let _again = crate::running::running_again();
        if let Opened::Sequential(f) = self {
            f.opener().into_iter().for_each(crate::running::set_running);
        }
        self.close()
    }

    /// The next record, its length, and its number in a relative file.
    pub fn read_next(&mut self, record: &mut [u8]) -> (Status, usize, Option<u64>) {
        match self {
            Opened::Sequential(f) => {
                let (status, length) = f.read(record);
                (status, length, None)
            }
            Opened::Keyed(f) => f.read_next(record),
            Opened::Sort(_) => unreachable!("is not read"),
        }
    }

    /// READ, with the number in the RELATIVE KEY for one by the key.
    pub fn read(&mut self, record: &mut [u8], by: Reading, number: Option<u64>) -> (Status, usize, Option<u64>) {
        match by {
            Reading::Next => self.read_next(record),
            Reading::Previous => self.keyed().read_on(record, Direction::Previous),
            Reading::Key(key) => self.keyed().read_key(record, key, number),
        }
    }

    /// [MF] READ with what it does about locks.
    pub fn read_locking(&mut self, record: &mut [u8], by: Reading, number: Option<u64>, lock: ReadLocking) -> (Status, usize, Option<u64>) {
        self.with_locking(lock);
        let read = self.read(record, by, number);
        self.with_locking(ReadLocking::default());
        read
    }

    fn with_locking(&mut self, lock: ReadLocking) {
        match self {
            Opened::Sequential(f) => f.with_locking(lock),
            Opened::Keyed(f) => f.with_locking(lock),
            Opened::Sort(_) => {}
        }
    }

    /// [MF] UNLOCK, see [`KeyedFile::unlock`].
    pub fn unlock(&mut self) {
        match self {
            Opened::Sequential(f) => f.unlock(),
            Opened::Keyed(f) => f.unlock(),
            Opened::Sort(_) => {}
        }
    }

    /// [MF] COMMIT and ROLLBACK, see [`KeyedFile::free_locks`].
    pub fn free_locks(&mut self) {
        match self {
            Opened::Sequential(f) => f.free_locks(),
            Opened::Keyed(f) => f.free_locks(),
            Opened::Sort(_) => {}
        }
    }

    /// [MF] After an I/O which the file did not see, see [`KeyedFile::ended`].
    fn ended(&mut self, status: Status) {
        match self {
            Opened::Sequential(f) => f.ended(status),
            Opened::Keyed(f) => f.ended(status),
            Opened::Sort(_) => {}
        }
    }

    fn keyed(&mut self) -> &mut KeyedFile {
        match self {
            Opened::Keyed(f) => f,
            _ => unreachable!("has keys"),
        }
    }

    /// The line of the page after OPEN, for LINAGE-COUNTER, and the status.
    pub fn start_page(&mut self, page: Page) -> (Status, usize) {
        let Opened::Sequential(f) = self else { unreachable!("has LINAGE") };
        (f.start_page(page), f.line())
    }

    /// Before a WRITE or REWRITE (`statement`) of `bytes`, see [`record_bytes`]: why it is refused where the file is not open for it, or has no record
    /// for it, and the length of the record is not valid either. No manual tells which of the two states counts (docs/evidence/README.md,
    /// "state-before-length"): UFI056. In GnuCOBOL it is measured.
    pub fn refused_state(&self, name: &str, statement: &str, bytes: Option<&[u8]>, rules: &FileRules) -> Option<String> {
        if bytes.is_some() || rules.has_gnucobol_statuses {
            return None;
        }
        let status = match (self, statement) {
            (Opened::Sequential(f), "WRITE") => (!f.can_write()).then_some(*b"48"),
            (Opened::Keyed(f), "WRITE") => (!f.can_write()).then_some(*b"48"),
            (Opened::Sequential(f), _) => f.cannot_rewrite(),
            (Opened::Keyed(f), _) => f.cannot_rewrite(),
            (Opened::Sort(_), _) => None,
        }?;
        let refusal = crate::running::decide("UFI056", &Default::default()).noted().err()?;
        let state = if status == *b"43" { "for which no record was read" } else { "which is not open for it" };
        Some(refusal.with(&format!("not supported: {statement} of a record whose length is not valid for the file {name}, {state}")))
    }

    /// REWRITE of `bytes`, see [`record_bytes`]; `None` if their length is not valid, which only counts where the file has
    /// a record to replace.
    pub fn rewrite(&mut self, bytes: Option<&[u8]>, area: &[u8], number: Option<u64>) -> Status {
        let Some(bytes) = bytes else {
            let status = match self {
                Opened::Sequential(f) => f.cannot_rewrite(),
                Opened::Keyed(f) => f.cannot_rewrite(),
                Opened::Sort(_) => None,
            };
            let status = status.unwrap_or(*b"44");
            self.ended(status);
            return status;
        };
        match self {
            Opened::Sequential(f) => f.rewrite(bytes),
            Opened::Keyed(f) => f.rewrite(area, bytes.len(), number),
            Opened::Sort(_) => unreachable!("is not rewritten"),
        }
    }

    pub fn delete(&mut self, area: &[u8], number: Option<u64>) -> Status {
        self.keyed().delete(area, number)
    }

    /// [MF] Before a READ by a key or a START which has no KEY: with NOKEYCHECK that is another case than one which names the record key
    /// (HRCDRHCDIR3Z).
    pub fn by_unnamed_key(&mut self) {
        if let Opened::Keyed(f) = self {
            f.by_unnamed_key();
        }
    }

    pub fn start(&mut self, area: &[u8], key: usize, length: usize, relation: Start, number: Option<u64>) -> Status {
        self.keyed().start(area, key, length, relation, number)
    }
}

/// What WRITE did.
pub struct Wrote {
    pub status: Status,
    /// For the phrases it is the same as another end.
    pub at_end_of_page: bool,
    /// For LINAGE-COUNTER, if the file has LINAGE.
    pub line: Option<usize>,
    /// For the RELATIVE KEY of a file with sequential access.
    pub number: Option<u64>,
}

impl<S> Opened<S> {
    /// Whether a WRITE which advances so goes to the next page of LINAGE, so that its values are used.
    pub fn turns_page(&self, advance: Option<(Advance, bool)>) -> bool {
        match self {
            Opened::Sequential(f) => f.turns_page(advance),
            Opened::Keyed(_) | Opened::Sort(_) => false,
        }
    }

    /// WRITE of `bytes`, see [`record_bytes`]. `has_control_byte` is NOADV of IBM, for a file
    /// which is written with ADVANCING; `page` is there for a file with LINAGE, with what LINAGE has now if this WRITE
    /// [`turns_page`](Self::turns_page); `number` is the RELATIVE KEY, and `area` the record area, of a keyed file. A length which is not valid only counts where the file can be written.
    pub fn write(
        &mut self,
        bytes: Option<&[u8]>,
        has_control_byte: bool,
        advance: Option<(Advance, bool)>,
        page: Option<Option<Page>>,
        area: &[u8],
        number: Option<u64>,
    ) -> Wrote {
        let wrote = |status| Wrote { status, at_end_of_page: false, line: None, number: None };
        let Some(bytes) = bytes else {
            let is_open = match self {
                Opened::Sequential(f) => f.can_write(),
                Opened::Keyed(f) => f.can_write(),
                Opened::Sort(_) => true,
            };
            let status = if is_open { *b"44" } else { *b"48" };
            self.ended(status);
            return wrote(status);
        };
        match self {
            // That byte is for the printer.
            Opened::Sequential(f) if has_control_byte => wrote(f.write(bytes.get(1..).unwrap_or_default(), advance)),
            Opened::Sequential(f) => match page {
                Some(next) => {
                    let written = f.write_on_page(bytes, advance, next);
                    Wrote { status: written.status, at_end_of_page: written.at_end_of_page, line: Some(f.line()), number: None }
                }
                None => wrote(f.write(bytes, advance)),
            },
            Opened::Keyed(f) => {
                let is_sequential = f.access() == Access::Sequential;
                let (status, number) = f.write(area, bytes.len(), number);
                Wrote { status, at_end_of_page: false, line: None, number: number.filter(|_| is_sequential) }
            }
            Opened::Sort(_) => unreachable!("is not for SORT"),
        }
    }
}

/// A file of a program, with how it was opened.
pub struct Connection<S> {
    pub opened: Opened<S>,
    /// How it is or should be opened, see `RunRules::closed_files_have_modes`.
    pub mode: Option<OpenMode>,
    /// The mode of the OPEN which is under way, until its status is told, see [`Connection::starts_opening`].
    opening: Option<OpenMode>,
    /// What SORT or MERGE did with it when that needed a USE procedure, and the status, see [`crate::sorting::ends_file`].
    pub sorting: Option<(&'static str, Status)>,
    /// CLOSE WITH LOCK was executed for it.
    pub is_locked: bool,
    /// [MF] The same, for the other files of the run unit at its path.
    locked: Option<one_path::ClosedWithLock>,
    /// [MF] The path of the last OPEN which opened it.
    path: Option<std::path::PathBuf>,
    /// [MF] For the file of OUTDD.
    pub displayed: crate::statements::Displayed,
    one_path: Option<OnePath>,
    /// See [`Shape::one_writer`].
    one_writer: Option<OneWriter>,
    /// See [`Shape::gnucobol`].
    gnucobol: Option<cobaltite_rules::unspecified::Policy>,
    /// See [`Shape::writes_through`]; of an EXTERNAL file, whether a program which was called has it so.
    writes_through: bool,
    /// See [`KeyedShape::is_rm_cobol`].
    is_rm_cobol: bool,
}

impl<S> Connection<S> {
    /// Of a file with this shape, or of the work file `sort` of a SORT.
    pub fn new(shape: &Shape, sort: Option<S>) -> Connection<S> {
        let opened = match sort {
            Some(work) => Opened::Sort(work),
            None => Opened::new(shape),
        };
        Connection {
            opened,
            mode: None,
            opening: None,
            sorting: None,
            is_locked: false,
            locked: None,
            path: None,
            displayed: Default::default(),
            one_path: shape.one_path.clone(),
            one_writer: shape.one_writer,
            gnucobol: shape.gnucobol.clone(),
            writes_through: shape.writes_through,
            is_rm_cobol: shape.keyed.as_ref().is_some_and(|k| k.is_rm_cobol),
        }
    }

    /// Another program which was called has this file `name` too, an EXTERNAL one, with the sharing `shares` and, if locks for records are done,
    /// `locks`, and with WRITETHROUGH if it writes `through`. `Err`: the file is open together with another one, and which locks count is not known
    /// any more.
    pub fn is_shared_as(&mut self, name: &str, shares: Option<crate::one_path::Shares>, locks: Option<RecordLocks>, through: bool) -> Result<(), String> {
        // Without it changes are written "later" (yza1742952086742), which at once is too. So it counts if one of the programs has it.
        if through && !self.writes_through {
            self.writes_through = true;
            self.opened.put_through(true);
        }
        let Some(one_path) = &mut self.one_path else { return Ok(()) };
        let before = one_path.locks.len();
        one_path.also(shares, locks);
        match &self.opened {
            _ if one_path.locks.len() == before => Ok(()),
            Opened::Sequential(f) => f.has_locks(name, &one_path.locks),
            Opened::Keyed(f) => f.has_locks(name, &one_path.locks),
            Opened::Sort(_) => Ok(()),
        }
    }

    /// [MF] Whether an OPEN looks at the other files which have the path open, also those of other processes of the run, and gives 9/065 where they
    /// do not go together: see [`crate::one_path`].
    pub fn looks_at_run_units(&self) -> bool {
        self.one_path.as_ref().is_some_and(|o| o.is_told)
    }

    /// OPEN begins, before the name of the file is looked up, which can give the status already: a USE for a mode is for the
    /// files being opened in it too (X3.23-1985, VII-51, general rule 5).
    pub fn starts_opening(&mut self, mode: OpenMode) {
        // It stays open as it was if it is already.
        if !self.opened.is_open() {
            self.mode = Some(mode);
        }
        self.opening = Some(mode);
    }

    /// For the status which is told now: the mode in which it is or should be opened, and the one of an OPEN under way.
    pub fn modes(&mut self) -> (Option<OpenMode>, Option<OpenMode>) {
        (self.mode, self.opening.take())
    }

    /// OPEN of the file `name`, before LINAGE is looked at and the status is told, with `locking` if it has that. `assigned`: the name to which
    /// the file is assigned, which is that of `path` or is mapped to it. `Err`: why it is refused.
    pub fn open(&mut self, name: &str, assigned: &[u8], path: &Path, mode: OpenMode, locking: Option<Locking>) -> Result<Status, String> {
        self.opened.forget_broken();
        self.refused_open(name, path)?;
        let was_open = self.opened.is_open();
        let status = self.open_at(name, path, mode, locking, false)?;
        if !was_open && self.opened.is_open() && self.one_path.is_some() {
            self.path = Some(path.into());
        }
        if let (false, Opened::Sequential(f)) = (was_open, &mut self.opened) {
            f.opened_at(assigned, path);
        }
        Ok(status)
    }

    /// [MF] Whether a WRITE without ADVANCING writes the whole record area and nothing else now, see [`SequentialFile::writes_area_alone`].
    pub fn writes_area_alone(&self) -> bool {
        matches!(&self.opened, Opened::Sequential(f) if f.writes_area_alone())
    }

    /// [MF] The next OPEN has REVERSED, or not: see [`SequentialFile::reversed`].
    pub fn reversed(&mut self, is_reversed: bool) {
        if let Opened::Sequential(f) = &mut self.opened {
            f.reversed(is_reversed);
        }
    }

    /// The program with the file has left the memory: a CLOSE WITH LOCK does not last longer.
    pub fn forget_lock(&mut self) {
        (self.is_locked, self.locked) = (false, None);
    }

    /// [MF] What no page tells of an OPEN: that of a file which another SELECT of the run unit closed WITH LOCK (UFI064).
    fn refused_open(&self, name: &str, path: &Path) -> Result<(), String> {
        match self.opened.is_open() || self.is_locked || path.as_os_str().is_empty() {
            true => Ok(()),
            false => self.refused_after_lock(name, path, "OPEN"),
        }
    }

    fn refused_after_lock(&self, name: &str, path: &Path, statement: &str) -> Result<(), String> {
        let Some(one_path) = self.one_path.as_ref().filter(|_| one_path::is_closed_with_lock(path)) else { return Ok(()) };
        let place = format!("not supported: {statement} of the file {name} ({}), which another SELECT of the run unit closed WITH LOCK", path.display());
        crate::running::decide("UFI064", &one_path.policy).noted().map(drop).map_err(|r| r.with(&place))
    }

    /// [MF] DELETE FILE of the file `name` at `path` (HRLHLHPDF80C): the file is removed, with what is kept beside it. "Attempt to delete open file" is
    /// 9/029 (HRERRHRERR0V). `Err`: why the run is refused.
    pub fn delete_file(&mut self, name: &str, path: &Path) -> Result<Status, String> {
        if self.opened.is_open() {
            return Ok(files::DELETES_OPEN);
        }
        if self.is_locked {
            return Ok(*b"38");
        }
        if path.as_os_str().is_empty() {
            return Ok(files::without_name(&files::FileRules::default()));
        }
        self.refused_after_lock(name, path, "DELETE FILE")?;
        let rules = files::FileRules { has_micro_focus_statuses: true, ..Default::default() };
        match std::fs::metadata(path) {
            Ok(m) if m.is_dir() => return Ok(rules.is_folder(OpenMode::Output)),
            Ok(_) => {}
            Err(e) => return Ok(rules.not_opened(&e, OpenMode::Input, false)),
        }
        let policy = self.one_path.as_ref().map(|o| o.policy.clone()).unwrap_or_default();
        // Before the lock is asked for, as closing its file would free the one which this run has.
        let is_here = one_path::is_open_here(path);
        let lock = if is_here { Ok(None) } else { one_path::Apart::take(path, true) };
        if matches!(lock, Ok(None)) {
            let place = format!("not supported: DELETE FILE of the file {name} ({}), which another SELECT or another run has open", path.display());
            crate::running::decide("UFI069", &policy).noted().map_err(|r| r.with(&place))?;
        }
        // Of a symbolic link only the link goes, as for the system, and what is kept beside the file itself stays.
        let is_link = std::fs::symlink_metadata(path).is_ok_and(|m| m.is_symlink());
        let beside = (!is_link).then(|| crate::run_lock::beside(path, one_path::RECORDS));
        if let Err(e) = std::fs::remove_file(path) {
            return Ok(rules.not_opened(&e, OpenMode::Input, false));
        }
        if let Some(beside) = beside {
            let _ = std::fs::remove_file(beside);
        }
        Ok(OK)
    }

    /// The same for a file of USING or GIVING. [`Connection::mode`] is for the USE procedures for a mode as long as SORT has the file; it
    /// puts back what was there.
    pub fn open_for_sort(&mut self, name: &str, path: &Path, mode: OpenMode) -> Result<Status, String> {
        if !self.opened.is_open() {
            self.mode = Some(mode);
        }
        self.reversed(false);
        self.refused_open(name, path)?;
        self.open_at(name, path, mode, None, true)
    }

    fn open_at(&mut self, name: &str, path: &Path, mode: OpenMode, locking: Option<Locking>, by_sort: bool) -> Result<Status, String> {
        if self.is_locked {
            return Ok(*b"38");
        }
        let looks = self.is_rm_cobol && !self.opened.is_open();
        if looks {
            crate::rm_cobol::refused_file(name, path)?;
        }
        let status = self.open_there(name, path, mode, locking, by_sort)?;
        if looks && self.opened.is_open() && !self.opened.is_missing() {
            crate::rm_cobol::warn(name, path);
        }
        Ok(status)
    }

    /// Whether an indexed file with the record of its keys is opened as one of another organization by a program of another dialect than Micro Focus. The
    /// organization is a fixed file attribute, and a conflict 39: status 39 of Enterprise COBOL 4.2 (Language Reference, p. 310) and of X3.23-1985
    /// (p. VIII-4). `Err`: a program of GnuCOBOL, whose manual is silent; cobc reads the bytes of a sequential or line sequential one (UFI049), and its
    /// relative files are not laid out as here (UFI047).
    fn is_of_other_organization(&self, name: &str, path: &Path, mode: OpenMode) -> Result<bool, String> {
        let organization = match &self.opened {
            Opened::Sequential(f) if matches!(f.organization(), Organization::Lines | Organization::Print | Organization::LineAdvancing) => "LINE SEQUENTIAL",
            Opened::Sequential(_) => "SEQUENTIAL",
            Opened::Keyed(f) if f.is_relative() => "RELATIVE",
            _ => return Ok(false),
        };
        if !file_keys::is_indexed(path) {
            return Ok(false);
        }
        let Some(policy) = &self.gnucobol else { return Ok(true) };
        let text = file_keys::gnucobol_organization_text(name, path, mode, organization);
        if organization == "RELATIVE" {
            return Err(crate::keyed::unsettled(crate::running::decide("UFI047", policy), text));
        }
        // The one value, "bytes": it is opened as any other file.
        crate::running::decide("UFI049", policy).noted().map(|_| false).map_err(|r| r.with(&text))
    }

    /// The rest of [`Connection::open_there`] for a file which is open already, and for one of another dialect than Micro Focus. A file with
    /// [`Shape::one_writer`] is taken for this run first, and nothing is made, emptied or written before.
    fn open_of_other_dialect(&mut self, name: &str, path: &Path, mode: OpenMode, is_keyed: bool) -> Result<Status, String> {
        let is_new = !self.opened.is_open();
        let one_writer = self.one_writer.filter(|_| is_new);
        // Until CLOSE has written the file, or until here if it is not opened.
        let (mut lease, mut unlocked) = (None, None);
        if let Some(one_writer) = one_writer {
            match one_path::take_for_one_writer(name, path, mode)? {
                Elsewhere::Free(free) => lease = free,
                Elsewhere::Unlocked(place, why) => unlocked = Some((place, why)),
                Elsewhere::Locked => return one_writer.refused.ok_or_else(|| one_path::no_status_text(name, path, mode)),
                Elsewhere::WithoutRecords(..) => unreachable!("it is with no other run which writes"),
            }
            // With the lock: no run which still has the file is in the middle of it.
            one_path::refused_by_side_file(name, path, mode, is_keyed, false)?;
        }
        if is_new && mode != OpenMode::Output && self.is_of_other_organization(name, path, mode)? {
            return Ok(*b"39");
        }
        if let Opened::Keyed(f) = &mut self.opened {
            if is_new {
                // For a relative one it would ask for one record length, as Micro Focus does.
                f.with_one_store(one_writer.is_some_and(|w| w.has_one_store) && !f.is_relative());
            }
        }
        let status = self.opened.open(path, mode);
        let Opened::Keyed(f) = &mut self.opened else { return Ok(status) };
        if let Some(why) = f.take_open_refusal() {
            return Err(why);
        }
        if one_writer.is_some() && f.is_open() && !f.is_missing() {
            // One who only reads undoes nothing of what others write.
            if let Some((place, why)) = unlocked.filter(|_| mode != OpenMode::Input) {
                one_path::warn_unlocked(name, path, place, &why);
            }
            let held = one_path::for_one_writer().hold(name, path, mode, None, Some(f.records()), None, lease);
            f.hold(held);
        }
        Ok(status)
    }

    fn open_there(&mut self, name: &str, path: &Path, mode: OpenMode, locking: Option<Locking>, by_sort: bool) -> Result<Status, String> {
        match &mut self.opened {
            Opened::Sequential(f) => f.named(name, path),
            Opened::Keyed(f) => f.named(name, path),
            Opened::Sort(_) => {}
        }
        if !self.opened.is_open() {
            // WRITETHRU of the file handler too. SORT and MERGE are one operation, whose CLOSE writes what GIVING has.
            let through = self.writes_through || crate::handler::writes_through();
            self.opened.put_through(through && self.one_path.is_some() && !by_sort);
        }
        let is_keyed = matches!(self.opened, Opened::Keyed(_));
        let can_apply = self.one_path.is_some();
        // Before anything is taken or changed: no run which still has the file can be in the middle of one of its files.
        if !self.opened.is_open() {
            self.opened.refused_before(name, path, mode)?;
            one_path::refused_by_side_file(name, path, mode, is_keyed, can_apply)?;
        }
        let Some(one_path) = self.one_path.as_ref().filter(|_| !self.opened.is_open()) else {
            return self.open_of_other_dialect(name, path, mode, is_keyed);
        };
        if let Opened::Keyed(f) = &mut self.opened {
            f.with_one_store(one_path.is_told);
            f.look_at(path, mode);
        }
        let keyed = match &self.opened {
            Opened::Keyed(f) => Some(f),
            _ => None,
        };
        let layout = match &self.opened {
            Opened::Sequential(f) => Some(f.layout()),
            _ => None,
        };
        let keyed_layout = keyed.map(|f| f.keyed_layout());
        let joins = || keyed.and_then(|f| f.joins(path, mode));
        if one_path.is_locked(name, path, mode, locking, layout, by_sort, &joins)? {
            return Ok(files::FILE_LOCKED);
        }
        // Until CLOSE has written the file, or until here if it is not opened.
        let (lease, unlocked, without_records) = match one_path.take(name, path, mode, locking, layout, by_sort, keyed_layout.as_ref())? {
            Elsewhere::Free(lease) => (lease, None, None),
            Elsewhere::Unlocked(place, why) => (None, Some((place, why)), None),
            Elsewhere::WithoutRecords(lease, place, why) => (Some(lease), None, Some((place, why))),
            Elsewhere::Locked => return Ok(files::FILE_LOCKED),
        };
        // With the lock: no run which still has the file is in the middle of it.
        one_path::refused_by_side_file(name, path, mode, is_keyed, can_apply)?;
        if self.is_rm_cobol {
            // Something else can have put it there while this run waited for the lock.
            crate::rm_cobol::refused_file(name, path)?;
        }
        if layout.is_some() && mode != OpenMode::Output && file_keys::is_indexed(path) {
            // [MF] The organization is another one (HRLHLPDF613U907), which has no word on line sequential files.
            let Opened::Sequential(f) = &self.opened else { unreachable!("has a layout") };
            if matches!(f.organization(), Organization::Lines | Organization::Print | Organization::LineAdvancing) {
                let decided = crate::running::decide("UFI046", &one_path.policy).noted();
                decided.map_err(|r| r.with(&file_keys::lines_text(name, path, mode)))?;
            }
            return Ok(*b"39");
        }
        // Where the programs of an EXTERNAL file differ in it no other file is open with it, and nobody finds the locks.
        let locks = one_path.locks(locking).first().copied();
        match &mut self.opened {
            Opened::Sequential(f) => {
                let runs = lease.as_ref().and_then(|l| l.runs());
                f.with_others(one_path.writes_with_others(mode, locking, false), locks, one_path.policy.clone(), runs);
            }
            Opened::Keyed(f) => {
                f.without_lock(unlocked.is_some());
                f.with_locks(locks);
                f.with_runs(lease.as_ref().and_then(|l| l.runs()));
                f.with_entries(can_apply);
            }
            Opened::Sort(_) => {}
        }
        let alone = one_path.alone_to_make(path, mode, locking, is_keyed);
        let status = self.opened.open(path, mode);
        drop(alone);
        if let Opened::Keyed(f) = &mut self.opened {
            if let Some(why) = f.take_open_refusal() {
                return Err(why);
            }
        }
        if self.opened.is_open() && !self.opened.is_missing() {
            // One who only reads undoes nothing of what others write.
            if let Some((place, why)) = unlocked.filter(|_| mode != OpenMode::Input) {
                one_path::warn_unlocked(name, path, place, &why);
            }
            if let Some((place, why)) = without_records {
                one_path::warn_without_records(name, path, mode == OpenMode::Both && !one_path.is_lines, place, &why);
            } else if is_keyed {
                one_path::warn_foreign(name, path);
            }
            let records = match &self.opened {
                Opened::Keyed(f) => Some(f.records()),
                _ => None,
            };
            if let Some(lease) = &lease {
                lease.stays_alone();
            }
            let held = one_path.hold(name, path, mode, locking, records, layout, lease);
            match &mut self.opened {
                Opened::Sequential(f) => f.hold(held),
                Opened::Keyed(f) => f.hold(held),
                Opened::Sort(_) => unreachable!("is not opened"),
            }
        }
        Ok(status)
    }

    /// OPEN on a device of Micro Focus, or on a process which the name of the file starts. Why it cannot be, if it cannot,
    /// as [`files::device_refused`] and [`crate::pipes`] tell for a file called `name`; `policy` is that of the program for
    /// behaviour no manual settles.
    pub fn open_device(&mut self, name: &str, device: files::Device, mode: OpenMode, policy: &cobaltite_rules::unspecified::Policy) -> Result<Status, String> {
        self.opened.forget_broken();
        if !self.opened.is_open() {
            // A device is at no path.
            self.path = None;
        }
        let (organization, keyed) = match &self.opened {
            Opened::Sequential(f) => (f.organization(), false),
            Opened::Keyed(_) => (Organization::Fixed, true),
            Opened::Sort(_) => unreachable!("is not opened"),
        };
        if let Some(why) = files::device_refused(name, &device, organization, keyed, mode) {
            return Err(why);
        }
        if matches!(&self.opened, Opened::Sequential(f) if f.opens_reversed()) {
            return Err(format!("not supported: OPEN INPUT REVERSED of the file {name}, which is a device or a process and no file on disk (HRLHLHPDFA07)"));
        }
        if let files::Device::Pipe(pipe) = &device {
            // Nothing is started then; the status says so.
            let is_opened = !self.opened.is_open() && !self.is_locked;
            if let Some(why) = pipe.refused_mode(name, mode, policy).filter(|_| is_opened) {
                return Err(why);
            }
        }
        Ok(match (&mut self.opened, device) {
            (Opened::Sequential(f), files::Device::Pipe(pipe)) if !self.is_locked => f.open_pipe(name, &pipe, policy)?,
            (Opened::Sequential(f), device) if !self.is_locked => f.open_device(device, mode),
            _ => *b"38",
        })
    }

    /// After USING or GIVING of SORT, which opened and closed the file: a closed one has the mode of SORT where it has any
    /// (GnuCOBOL, measured with cobc 3.2), and one which was open already, which is an error, its own, `before`.
    pub fn sorted(&mut self, before: Option<OpenMode>, closed_files_have_modes: bool) {
        if self.opened.is_open() || !closed_files_have_modes {
            self.mode = before;
        }
    }

    /// After the status of OPEN or CLOSE was told.
    pub fn forget_mode(&mut self, closed_files_have_modes: bool) {
        if !self.opened.is_open() && !closed_files_have_modes {
            self.mode = None;
        }
    }

    /// CLOSE: the status to tell, and what it was in the end. `forgives_locked` is for the
    /// statuses of GnuCOBOL.
    pub fn close(&mut self, how: Closing, forgives_locked: bool) -> (Status, Closing) {
        let how = match how {
            // GnuCOBOL does not look for a tape then.
            Closing::Reel | Closing::NoRewind if forgives_locked && self.opened.is_missing() => Closing::Simple,
            _ => how,
        };
        let closed = match how {
            Closing::Reel if self.opened.is_open() => OK,
            // With GnuCOBOL one which is locked can be closed again, and is not
            // locked any more if that is without LOCK.
            _ if self.is_locked && forgives_locked => OK,
            _ => self.opened.close(),
        };
        if closed == OK && how != Closing::Reel {
            self.is_locked = how == Closing::Lock;
            self.locked = self.path.as_deref().filter(|_| self.is_locked).map(one_path::closed_with_lock);
        }
        let is_tape_only = closed == OK && matches!(how, Closing::NoRewind | Closing::Reel);
        (if is_tape_only { NO_TAPE } else { closed }, how)
    }

    /// After the status of CLOSE was told.
    pub fn closed(&mut self, how: Closing, closed_files_have_modes: bool) {
        if how != Closing::Reel && !closed_files_have_modes {
            self.mode = None;
        }
    }
}

/// How an operation with a file ended, as the program sees it.
pub struct Done {
    pub ending: Ending,
    /// It failed, and not with the end of the file or an invalid key that the statement
    /// has a phrase for.
    pub is_open: bool,
    /// The declarative which is performed then, of those of the file.
    pub declared: Option<usize>,
    /// The mode of an OPEN of a file which is open already, if there is a declarative for that one and one for the mode in
    /// which it is open, which is `declared`: see [`second_open`].
    pub second: Option<OpenMode>,
}

/// [MF] RM-FILE-ERRORS (GUID-E8684D0C), for an error which neither AT END nor INVALID KEY handled: with "1" a
/// file status greater than 2 ends the run, even with FILE STATUS, and with "2" an invalid key too; a declarative
/// still comes first.
pub fn stops_despite_status(status: Status, rm_file_errors: u8) -> bool {
    match rm_file_errors {
        1 => status[0] > b'2',
        2 => status[0] >= b'2',
        _ => false,
    }
}

/// What a status means for a program, whose file has declaratives for these modes, each with how many programs further out
/// it is, and which was opened in `mode`. `second` is the mode of an OPEN of a file which is open already, for which a
/// declarative can be needed too. `Err` with what Micro Focus is not known to do then.
pub fn done(
    status: Status,
    handled: bool,
    declaratives: impl IntoIterator<Item = (Option<OpenMode>, usize)>,
    mode: Option<OpenMode>,
    second: Option<OpenMode>,
) -> Result<Done, &'static str> {
    if let Some(case) = files::not_known(status) {
        return Err(case);
    }
    let ending = files::ending(status);
    let is_open = ending != Ending::Succeeded && !(handled && ending == Ending::Failed);
    if !is_open {
        return Ok(Done { ending, is_open, declared: None, second: None });
    }
    let all: Vec<(Option<OpenMode>, usize)> = declaratives.into_iter().collect();
    let second = second.filter(|s| Some(*s) != mode);
    let is_for = |d: Option<OpenMode>| d.is_none() || d == mode || second.is_some() && d == second;
    let first = all.iter().position(|d| is_for(d.0));
    // Both conditions of the rule hold then, and one program has a declarative for each.
    let both = first.filter(|&i| all[i].0.is_some()).and_then(|i| {
        let of = |m: Option<OpenMode>| all.iter().position(|d| m.is_some() && d.0 == m && d.1 == all[i].1);
        of(mode).zip(of(second))
    });
    Ok(Done { ending, is_open, declared: both.map(|b| b.0).or(first), second: both.and(second) })
}

/// [MF] An OPEN of the file `name`, which is open in `mode`, in the mode `second`, where [`Done::second`] says so: a USE for
/// INPUT is for the files open for input, and one for OUTPUT for those being opened for output (X3.23-1985, VII-51, general
/// rule 5), and no page tells which of the two runs: UFI044.
pub fn second_open(name: &str, mode: Option<OpenMode>, second: OpenMode, policy: &cobaltite_rules::unspecified::Policy) -> Result<(), String> {
    let shown = |m: OpenMode| match m {
        OpenMode::Input => "INPUT",
        OpenMode::Output => "OUTPUT",
        OpenMode::Both => "I-O",
        OpenMode::Extend => "EXTEND",
    };
    let place = format!(
        "not supported: OPEN {} of the file {name}, which is open {}, where there is a USE procedure for each of the two modes",
        shown(second),
        mode.map_or("", shown)
    );
    cobaltite_rules::unspecified::registry().decide("UFI044", policy).noted().map(drop).map_err(|r| r.with(&place))
}

/// What WRITE and REWRITE write of `record`, the place which they name, in a file whose record
/// area is `area`. `length` is the value of the item which gives the length of records, if the
/// file has one, `None` inside if that is not a length at all. `whole`: a WRITE without ADVANCING where
/// [`Connection::writes_area_alone`], which writes what it would if no WRITE of the file had the phrase. `None` if the length is not valid.
pub fn record_bytes(record: &[u8], area: &[u8], shape: &Shape, length: Option<Option<usize>>, cuts_lengths: bool, rewrites: bool, whole: bool) -> Option<Vec<u8>> {
    let Some(length) = length else {
        let is_text = matches!(shape.organization, Organization::Lines | Organization::Print) && !whole;
        return match record.len() < shape.smallest && !is_text {
            // They belong to the file as they are, whatever is there.
            true if shape.smallest == shape.largest => Some(area.to_vec()),
            true => None,
            false => Some(record.to_vec()),
        };
    };
    let length = match cuts_lengths {
        // GnuCOBOL cuts a length which is too large only for WRITE. In a sequential
        // file it replaces no other records than those of the size described.
        true if rewrites => {
            let is_possible = |n: &usize| *n == record.len() || shape.keyed.is_some() && *n <= shape.largest;
            length.filter(is_possible).map(|n| n.min(record.len()))
        }
        true => length.map(|n| n.min(record.len())),
        false => length,
    };
    let length = length.filter(|n| (shape.smallest..=shape.largest).contains(n));
    length.map(|n| area[..n].to_vec())
}

/// The values which LINAGE has now: each as an integer, if it is one.
pub fn page(lines: Option<i128>, footing: Option<Option<i128>>, top: Option<i128>, bottom: Option<i128>) -> Page {
    let mut is_negative = false;
    let mut number = |n: Option<i128>| {
        let n = n.and_then(|n| usize::try_from(n).ok());
        is_negative |= n.is_none();
        n.unwrap_or(0)
    };
    let lines = number(lines);
    let footing = footing.map(&mut number);
    let page = Page { lines, footing, top: number(top), bottom: number(bottom) };
    // A page without lines is not valid either.
    if is_negative { Page { lines: 0, ..page } } else { page }
}

/// [MF] Why DELETE FILE of the file `name` is refused, which is on a device, or a process.
pub fn delete_device(name: &str) -> String {
    format!("not supported: DELETE FILE of the file {name}, which is a device or a process and no file on disk")
}

/// [MF] WITH SIZE of a START of the file `name`: the first `size` of the `length` bytes of the key are compared (HRLHLHPDFC05). `Err`: no page tells what
/// another size does, UFI065.
pub fn key_size(size: Option<i128>, length: usize, name: &str, policy: &cobaltite_rules::unspecified::Policy) -> Result<usize, String> {
    if let Some(n) = size.and_then(|n| usize::try_from(n).ok()).filter(|n| (1..=length).contains(n)) {
        return Ok(n);
    }
    let given = size.map_or("a number which is no integer".to_string(), |n| n.to_string());
    let place = format!("not supported: START of the file {name} WITH SIZE {given}, where the key has {length} bytes");
    match cobaltite_rules::unspecified::registry().decide("UFI065", policy).noted() {
        Ok(_) => Ok(length),
        Err(r) => Err(r.with(&place)),
    }
}

/// The number in a RELATIVE KEY. Those which are not valid are for no record, as 0.
pub fn record_number(n: i128) -> u64 {
    u64::try_from(n).unwrap_or(0)
}

/// Why the program ends when LINAGE has numbers which are not valid, without the statuses of
/// GnuCOBOL.
pub fn wrong_page_text(name: &str) -> String {
    format!("the numbers of lines for the LINAGE of {name} are not valid")
}

/// What READ by a key, which found the end of a file which is not there, means: with GnuCOBOL
/// that is not INVALID KEY.
pub fn is_end_of_missing(status: Status, by: Reading) -> bool {
    status == files::AT_END && matches!(by, Reading::Key(_))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A record of 2 in an area of 4: with ADVANCING, and for a printer, it has its own length; a WRITE without it gives the area where the file
    /// writes that alone (HRLHLHPDFC0E), with the bytes which are there, as in a file without ADVANCING. A line has its own length always.
    #[test]
    fn a_short_record_beside_advancing_hrlhlhpdfc0e() {
        let of = |organization, whole| {
            let shape = Shape {
                organization,
                plain_write: PlainRecord::Alone,
                largest: 4,
                smallest: 4,
                fits: None,
                is_optional: false,
                is_optional_for_update: false,
                is_not_optional: false,
                rules: FileRules::default(),
                keyed: None,
                is_opened: true,
                unspecified: Default::default(),
                writes_through: false,
                one_path: None,
                gnucobol: None,
                one_writer: None,
            };
            String::from_utf8(record_bytes(b"AB", b"ABcd", &shape, None, false, false, whole).unwrap()).unwrap()
        };
        assert_eq!([of(Organization::Print, false), of(Organization::Print, true), of(Organization::Fixed, false)], ["AB", "ABcd", "ABcd"]);
        assert_eq!(of(Organization::Lines, false), "AB");
    }

    /// Which USE is for an OPEN of a file which is open already: one for the mode in which it is open, or for that of the OPEN
    /// (X3.23-1985, VII-51, general rule 5); with both in one program UFI044 (`second`); that of the program with the statement
    /// comes before the GLOBAL ones around it (X-34).
    #[test]
    fn declaratives_of_a_second_open_x3_23_1985_vii_51() {
        use OpenMode::{Input, Output};
        let of = |all: &[(Option<OpenMode>, usize)], second| {
            let done = done(*b"41", false, all.iter().copied(), Some(Input), second).unwrap();
            (done.declared, done.second)
        };
        let out = Some(Output);
        assert_eq!(of(&[(out, 0)], out), (Some(0), None));
        assert_eq!(of(&[(out, 0)], None), (None, None));
        assert_eq!(of(&[(out, 0), (Some(Input), 0)], out), (Some(1), out));
        assert_eq!(of(&[(Some(Input), 0), (out, 0)], Some(Input)), (Some(0), None));
        assert_eq!(of(&[(out, 0), (Some(Input), 1)], out), (Some(0), None));
        assert_eq!(of(&[(None, 0), (out, 1), (Some(Input), 1)], out), (Some(0), None));
        let done = done(*b"00", false, [(None, 0)], Some(Input), out).unwrap();
        assert_eq!((done.declared, done.second), (None, None));
        let policy = cobaltite_rules::unspecified::Policy::default();
        let why = second_open("F", Some(Input), Output, &policy).unwrap_err();
        assert!(why.starts_with("not supported: OPEN OUTPUT of the file F, which is open INPUT, where there is a USE procedure for each of the two modes (UFI044 "), "{why}");
    }
}
