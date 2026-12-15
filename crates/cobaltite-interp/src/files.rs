//! Files.

use std::io;
use std::path::PathBuf;

use cobaltite_ir::{Access, Advance, Area, Closing, Declarative, Expression, File, FileId, Operand, Place, Program, Reading, Rules};
use cobaltite_runtime::files::{self, FileRules, OpenMode, Organization, Page, SequentialFile, Status};
use cobaltite_runtime::keyed::{Direction, KeyedFile, Start};
use cobaltite_runtime::{Decimal, Kind};

use crate::sorting::Sort;
use crate::{Machine, Outcome, Problem, Result1};

/// A file of a program which was called, or of several if it is EXTERNAL.
pub(crate) struct Connector<'a> {
    /// The first program which has it, and how it is described there.
    program: usize,
    file: &'a File,
    opened: Opened,
    /// How it is or should be opened, see [`Rules::closed_files_have_modes`].
    mode: Option<OpenMode>,
    /// CLOSE WITH LOCK was executed for it.
    is_locked: bool,
    /// Some program writes it with ADVANCING.
    is_print: bool,
}

impl Connector<'_> {
    /// As it is when a program is called anew. An EXTERNAL file stays.
    pub(crate) fn renew(&mut self, rules: &Rules) {
        if self.file.external.is_none() {
            (self.opened, self.mode, self.is_locked) = (Opened::new(self.file, rules), None, false);
        }
    }
}

/// What is not the same in two descriptions of an EXTERNAL file, if anything.
fn difference((p, a): (&Program, &File), (q, b): (&Program, &File)) -> Option<&'static str> {
    let is_same = |x: &Place, y: &Place| match (x.area, y.area) {
        (Area::External(i), Area::External(j)) => {
            p.externals[i].name.eq_ignore_ascii_case(&q.externals[j].name) && (x.address, x.size, &x.kind) == (y.address, y.size, &y.kind)
        }
        _ => false,
    };
    let are_same = |x: Option<&Place>, y: Option<&Place>| match (x, y) {
        (None, None) => true,
        (Some(x), Some(y)) => is_same(x, y),
        _ => false,
    };
    let assigned = match (&a.assigned, &b.assigned) {
        (Operand::Text(x), Operand::Text(y)) => x == y,
        (Operand::Item(x), Operand::Item(y)) => is_same(x, y),
        _ => false,
    };
    // Whether there is ADVANCING is told by the statements.
    let kept = |f: &File| if f.organization == Organization::Print { None } else { Some(f.organization) };
    let organization = kept(a).zip(kept(b)).is_none_or(|(x, y)| x == y) && a.keyed.is_some() == b.keyed.is_some();
    let access = |f: &File| f.keyed.as_ref().map(|k| k.access);
    let keys = |f: &File| f.keyed.as_ref().map(|k| k.keys.clone());
    let number = |f: &File| f.keyed.as_ref().and_then(|k| k.number.clone());
    let checks = [
        (assigned, "what it is assigned to"),
        (a.record.size == b.record.size && a.smallest == b.smallest, "the length of its records"),
        (organization, "its organization"),
        (a.is_optional == b.is_optional, "whether it is OPTIONAL"),
        (access(a) == access(b), "its ACCESS MODE"),
        (keys(a) == keys(b) && are_same(number(a).as_ref(), number(b).as_ref()), "its keys"),
        (are_same(a.length.as_ref(), b.length.as_ref()), "the item with the length of its records"),
        (a.has_control_byte == b.has_control_byte && a.fits == b.fits, "the options ADV and VLR"),
    ];
    checks.into_iter().find(|c| !c.0).map(|c| c.1)
}

pub(crate) enum Opened {
    Sequential(SequentialFile),
    Keyed(KeyedFile),
    /// The work file of a SORT, while that is executed.
    Sort(Option<Sort>),
}

impl Opened {
    pub(crate) fn new(f: &File, rules: &Rules) -> Opened {
        let largest = f.record.size;
        let rules = FileRules {
            keeps_rest_of_area: rules.keeps_rest_of_area,
            writes_without_line: rules.writes_without_line,
            has_gnucobol_statuses: rules.has_gnucobol_statuses,
            pages_have_whole_lines: rules.pages_have_whole_lines,
            report_pages_are_lines: rules.report_pages_are_lines,
            lines_of_micro_focus: rules.lines_of_micro_focus,
        };
        match &f.keyed {
            _ if f.is_for_sort => Opened::Sort(None),
            Some(k) => {
                let file = KeyedFile::new(f.organization, k.access, k.keys.clone(), largest, rules).optional(f.is_optional);
                Opened::Keyed(match k.number.as_ref().map(|n| &*n.kind) {
                    Some(Kind::Number(n)) => file.with_digits(n.digits),
                    _ => file,
                })
            }
            None => Opened::Sequential(SequentialFile::new(f.organization, largest, rules).with_shortest(f.smallest).with_fits(f.fits).optional(f.is_optional)),
        }
    }

    pub(crate) fn open(&mut self, path: &std::path::Path, mode: OpenMode) -> Status {
        match self {
            Opened::Sequential(f) => f.open(path, mode),
            Opened::Keyed(f) => f.open(path, mode),
            Opened::Sort(_) => unreachable!("is not opened"),
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        match self {
            Opened::Sequential(f) => f.is_open(),
            Opened::Keyed(f) => f.is_open(),
            Opened::Sort(_) => false,
        }
    }

    /// It is open, but not there, as it is OPTIONAL.
    fn is_missing(&self) -> bool {
        match self {
            Opened::Sequential(f) => f.is_missing(),
            Opened::Keyed(f) => f.is_missing(),
            Opened::Sort(_) => false,
        }
    }

    pub(crate) fn close(&mut self) -> Status {
        match self {
            Opened::Sequential(f) => f.close(),
            Opened::Keyed(f) => f.close(),
            Opened::Sort(_) => unreachable!("is not opened"),
        }
    }

    /// The next record, its length, and its number in a relative file.
    pub(crate) fn read_next(&mut self, record: &mut [u8]) -> (Status, usize, Option<u64>) {
        match self {
            Opened::Sequential(f) => {
                let (status, length) = f.read(record);
                (status, length, None)
            }
            Opened::Keyed(f) => f.read_next(record),
            Opened::Sort(_) => unreachable!("is not read"),
        }
    }
}

/// Something only a tape can do was done, as far as it can be without one.
const NO_TAPE: Status = *b"07";

/// Where a file is: as an environment variable says, which has the name with
/// or without `DD_` before it. If there is none it has that name itself.
fn path(assigned: &str, value: impl Fn(&str) -> Option<std::ffi::OsString>) -> PathBuf {
    let variable = || {
        let names = [format!("DD_{assigned}"), assigned.to_string()];
        names.iter().find_map(|n| value(n)).filter(|v| !v.is_empty())
    };
    let is_name = !assigned.is_empty() && !assigned.contains(['/', '\\', '=', '\0']);
    is_name.then(variable).flatten().map_or_else(|| assigned.into(), PathBuf::from)
}

impl<'a> Machine<'a> {
    /// The connector for a file of a program which is called for the first
    /// time. For an EXTERNAL file there can be one already.
    pub(crate) fn connector(&mut self, program: usize, file: &'a File) -> Result1<usize> {
        let programs = self.programs;
        let (p, has_case) = (&programs[program], programs[program].rules.external_files_have_case);
        // One of a program around it is found there.
        let name = |f: &'a File| f.external.as_deref().filter(|_| f.outer.is_none());
        let is_it = |f| name(f).zip(name(file)).is_some_and(|(a, b)| if has_case { a == b } else { a.eq_ignore_ascii_case(b) });
        if let Some(i) = self.files.iter().position(|c| is_it(c.file)) {
            let first = &self.files[i];
            let q = &programs[first.program];
            return match difference((q, first.file), (p, file)) {
                None => Ok(i),
                Some(what) => {
                    let text = format!("not supported: {what} is not the same for the EXTERNAL file {} in {} and in {}", file.name, q.name, p.name);
                    Err(Problem::Text(text))
                }
            };
        }
        let is_print = |f: &File| f.organization == Organization::Print;
        let is_print = is_print(file) || programs.iter().flat_map(|p| &p.files).any(|f| is_it(f) && is_print(f));
        let opened = match is_print {
            true => Opened::new(&File { organization: Organization::Print, ..file.clone() }, &p.rules),
            false => Opened::new(file, &p.rules),
        };
        self.files.push(Connector { program, file, opened, mode: None, is_locked: false, is_print });
        Ok(self.files.len() - 1)
    }

    /// Of the program which a file is in.
    fn home(&mut self, id: FileId) -> &mut Connector<'a> {
        let (up, id) = self.programs[self.current.program].files[id].outer.unwrap_or((0, id));
        let program = self.outer(up);
        let i = self.loaded[program].as_ref().expect("it and those around it were called").files[id];
        &mut self.files[i]
    }

    pub(crate) fn file(&mut self, id: FileId) -> &mut Opened {
        &mut self.home(id).opened
    }

    fn mode(&mut self, id: FileId) -> &mut Option<OpenMode> {
        &mut self.home(id).mode
    }

    /// If only another program writes an EXTERNAL file with ADVANCING, this one
    /// can do less with it than it looks like.
    pub(crate) fn check_print(&mut self, id: FileId, what: &str, is_possible: bool) -> Result1<()> {
        let c = self.home(id);
        if c.is_print && !is_possible {
            let text = format!("not supported: {what} the EXTERNAL file {}, which another program writes with ADVANCING", c.file.name);
            return Err(Problem::Text(text));
        }
        Ok(())
    }

    /// An indexed or relative file, with the number in its RELATIVE KEY.
    fn keyed(&mut self, id: FileId) -> Result1<(&mut KeyedFile, Option<u64>)> {
        let place = self.programs[self.current.program].files[id].keyed.as_ref().and_then(|k| k.number.as_ref());
        // Those which are not valid are for no record, as 0.
        let number = place.map(|p| self.integer(p)).transpose()?.map(|n| u64::try_from(n).unwrap_or(0));
        match self.file(id) {
            Opened::Keyed(f) => Ok((f, number)),
            _ => unreachable!("has keys"),
        }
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

    pub(crate) fn path(&self, file: &File) -> Result1<PathBuf> {
        let name = self.characters(&file.assigned, 1)?;
        let name = String::from_utf8_lossy(&name);
        let name = name.trim_end_matches([' ', '\0']);
        let described = match &self.described {
            Some(d) => d.file(name).map_err(Problem::Text)?,
            None => None,
        };
        Ok(described.unwrap_or_else(|| path(name, |n| self.changed.variable(n))))
    }

    /// Sets the FILE STATUS, and finds the declarative which is needed, if
    /// any. An error ends the program without both of them, unless it is the
    /// end of the file, or an invalid key, and that is `handled`.
    pub(crate) fn done(&mut self, what: &str, id: FileId, status: Status, handled: bool) -> Result1<()> {
        let file = &self.programs[self.current.program].files[id];
        if let Some(case) = files::not_known(status) {
            let text = format!("not supported: {what} {}, as it is not known what Micro Focus does with {case}", file.name);
            return Err(Problem::Text(text));
        }
        self.note_status(id, status);
        let file = &self.programs[self.current.program].files[id];
        self.outcome = match status[0] {
            b'0' => Outcome::Succeeded,
            b'1' | b'2' => Outcome::Failed,
            _ => Outcome::Error,
        };
        let is_open = self.outcome != Outcome::Succeeded && !(handled && self.outcome == Outcome::Failed);
        let mode = self.mode(id);
        let declarative = |d: &Declarative| d.mode.is_none() || d.mode == *mode;
        self.declared = file.declaratives.iter().position(declarative).filter(|_| is_open);
        if let Some(place) = &file.status {
            let range = self.range(place)?;
            self.memory[range].copy_from_slice(&status);
        } else if is_open && self.declared.is_none() {
            let [a, b] = status.map(char::from);
            let text = format!("{what} {} ({}) failed with the status {a}{b}", file.name, self.path(file)?.display());
            return Err(Problem::Text(text));
        }
        Ok(())
    }

    pub(crate) fn open(&mut self, id: FileId, mode: OpenMode, no_rewind: bool) -> Result1<()> {
        let path = self.path(&self.programs[self.current.program].files[id])?;
        self.check_print(id, "reading", matches!(mode, OpenMode::Output | OpenMode::Extend))?;
        // It stays open as it was if it is already.
        if !self.file(id).is_open() {
            *self.mode(id) = Some(mode);
        }
        let mut status = self.open_file(id, &path, mode);
        if status[0] == b'0' {
            if let Some(page) = self.page(id)? {
                let Opened::Sequential(f) = self.file(id) else { unreachable!("has LINAGE") };
                match f.start_page(page) {
                    files::OK => {}
                    failed => status = failed,
                }
                self.set_line(id, status)?;
            }
        }
        if no_rewind && status == files::OK {
            status = NO_TAPE;
        }
        self.done("opening", id, status, false)?;
        if !self.file(id).is_open() && !self.rules().closed_files_have_modes {
            *self.mode(id) = None;
        }
        Ok(())
    }

    /// The values which LINAGE has now, if the file has it.
    fn page(&self, id: FileId) -> Result1<Option<Page>> {
        let Some(l) = &self.programs[self.current.program].files[id].linage else { return Ok(None) };
        let mut is_negative = false;
        let mut number = |e: &Expression| -> Result1<usize> {
            let n = self.evaluate(e)?.to_integer().and_then(|n| usize::try_from(n).ok());
            is_negative |= n.is_none();
            Ok(n.unwrap_or(0))
        };
        let footing = l.footing.as_ref().map(&mut number).transpose()?;
        let page = Page { lines: number(&l.lines)?, footing, top: number(&l.top)?, bottom: number(&l.bottom)? };
        // A page without lines is not valid either.
        Ok(Some(if is_negative { Page { lines: 0, ..page } } else { page }))
    }

    /// Sets LINAGE-COUNTER after OPEN and WRITE.
    fn set_line(&mut self, id: FileId, status: Status) -> Result1<()> {
        let file = &self.programs[self.current.program].files[id];
        let Some(l) = &file.linage else { return Ok(()) };
        if status == files::WRONG_PAGE && !self.rules().has_gnucobol_statuses {
            return Err(Problem::Text(format!("the numbers of lines for the LINAGE of {} are not valid", file.name)));
        }
        let line = match self.file(id) {
            Opened::Sequential(f) => f.line(),
            _ => unreachable!("has LINAGE"),
        };
        self.set_integer(&l.counter, line as i128)
    }

    pub(crate) fn open_file(&mut self, id: FileId, path: &std::path::Path, mode: OpenMode) -> Status {
        let c = self.home(id);
        if c.is_locked { *b"38" } else { c.opened.open(path, mode) }
    }

    pub(crate) fn close(&mut self, id: FileId, how: Closing) -> Result1<()> {
        let forgives_locked = self.rules().has_gnucobol_statuses;
        let c = self.home(id);
        let how = match how {
            // GnuCOBOL does not look for a tape then.
            Closing::Reel | Closing::NoRewind if forgives_locked && c.opened.is_missing() => Closing::Simple,
            _ => how,
        };
        let closed = match how {
            Closing::Reel if c.opened.is_open() => files::OK,
            // With GnuCOBOL one which is locked can be closed again, and is not
            // locked any more if that is without LOCK.
            _ if c.is_locked && forgives_locked => files::OK,
            _ => c.opened.close(),
        };
        if closed == files::OK && how != Closing::Reel {
            c.is_locked = how == Closing::Lock;
        }
        let is_tape_only = closed == files::OK && matches!(how, Closing::NoRewind | Closing::Reel);
        self.done("closing", id, if is_tape_only { NO_TAPE } else { closed }, false)?;
        if how != Closing::Reel && !self.rules().closed_files_have_modes {
            *self.mode(id) = None;
        }
        Ok(())
    }

    pub(crate) fn read(&mut self, id: FileId, by: Reading, handled: bool) -> Result1<()> {
        let file = &self.programs[self.current.program].files[id];
        let range = self.range(&file.record)?;
        let mut record = self.memory[range.clone()].to_vec();
        let (status, length, number) = match by {
            Reading::Next => self.file(id).read_next(&mut record),
            Reading::Previous => self.keyed(id)?.0.read_on(&mut record, Direction::Previous),
            Reading::Key(key) => {
                let (file, number) = self.keyed(id)?;
                file.read_key(&mut record, key, number)
            }
        };
        // Otherwise the record stays as it is.
        if status[0] == b'0' {
            self.memory[range].copy_from_slice(&record);
            if let Some(place) = &file.length {
                self.set_integer(place, length as i128)?;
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
        let is_end = status == files::AT_END && matches!(by, Reading::Key(_));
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
        let is_print = self.programs[self.current.program].files[id].organization == Organization::Print;
        self.check_print(id, "writing without ADVANCING to", is_print || self.rules().writes_without_line)?;
        let page = self.page(id)?;
        let mut at_end_of_page = false;
        let file = &self.programs[self.current.program].files[id];
        // NOADV of IBM: that byte is for the printer.
        let has_control_byte = file.has_control_byte && file.organization == Organization::Print;
        let status = match self.record_bytes(id, record, false)? {
            Some(bytes) if has_control_byte => match self.file(id) {
                Opened::Sequential(f) => f.write(bytes.get(1..).unwrap_or_default(), advance.map(|a| (a, before))),
                _ => unreachable!("is for a printer"),
            },
            Some(bytes) => match (self.file(id), page) {
                (Opened::Sequential(f), Some(next)) => {
                    let written = f.write_on_page(&bytes, advance.map(|a| (a, before)), next);
                    at_end_of_page = written.at_end_of_page;
                    self.set_line(id, written.status)?;
                    written.status
                }
                (Opened::Sequential(f), None) => f.write(&bytes, advance.map(|a| (a, before))),
                _ => self.write_keyed(id, bytes.len())?,
            },
            None => *b"44",
        };
        self.done("writing", id, status, handled)?;
        // For the phrases it is the same as another end.
        if at_end_of_page && status[0] == b'0' {
            self.outcome = Outcome::Failed;
        }
        Ok(())
    }

    /// A line of a report, after so many others.
    pub(crate) fn print(&mut self, id: FileId, lines: &Expression, text: Option<&Place>) -> Result1<()> {
        let lines = self.evaluate(lines)?.to_integer().and_then(|n| usize::try_from(n).ok()).filter(|n| *n > 0);
        let lines = lines.ok_or_else(|| Problem::Text("a line of a report would be above the one before it".into()))?;
        let text = text.map(|t| self.range(t).map(|r| self.memory[r].to_vec())).transpose()?;
        let Opened::Sequential(f) = self.file(id) else { unreachable!("has reports") };
        let status = f.print(lines, text.as_deref());
        self.printed(id, status)
    }

    pub(crate) fn print_page(&mut self, id: FileId, starts: bool) -> Result1<()> {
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
        let file = &self.programs[self.current.program].files[id];
        let [a, b] = status.map(char::from);
        Err(Problem::Text(format!("printing a report to {} ({}) failed with the status {a}{b}", file.name, self.path(file)?.display())))
    }

    fn write_keyed(&mut self, id: FileId, length: usize) -> Result1<Status> {
        let area = self.area(id)?;
        let (file, number) = self.keyed(id)?;
        let (status, number) = file.write(&area, length, number);
        let keyed = &self.programs[self.current.program].files[id].keyed;
        if keyed.as_ref().is_some_and(|k| k.access == Access::Sequential) {
            self.set_number(id, number)?;
        }
        Ok(status)
    }

    /// What is written. `None` if the length given for it is not valid.
    pub(crate) fn record_bytes(&self, id: FileId, record: &Place, rewrites: bool) -> Result1<Option<Vec<u8>>> {
        let file = &self.programs[self.current.program].files[id];
        let Some(place) = &file.length else {
            let bytes = &self.memory[self.range(record)?];
            let is_text = matches!(file.organization, Organization::Lines | Organization::Print);
            return Ok(match bytes.len() < file.smallest && !is_text {
                // They belong to the file as they are, whatever is there.
                true if file.smallest == file.record.size => Some(self.memory[self.range(&file.record)?].to_vec()),
                true => None,
                false => Some(bytes.to_vec()),
            });
        };
        let length = usize::try_from(self.integer(place)?).ok();
        let length = match self.rules().cuts_lengths {
            // GnuCOBOL cuts a length which is too large only for WRITE. In a sequential
            // file it replaces no other records than those of the size described.
            true if rewrites => {
                let is_possible = |n: &usize| *n == record.size || file.keyed.is_some() && *n <= file.record.size;
                length.filter(is_possible).map(|n| n.min(record.size))
            }
            true => length.map(|n| n.min(record.size)),
            false => length,
        };
        let length = length.filter(|n| (file.smallest..=file.record.size).contains(n));
        let all = &self.memory[self.range(&file.record)?];
        Ok(length.map(|n| all[..n].to_vec()))
    }

    pub(crate) fn rewrite(&mut self, id: FileId, record: &Place, handled: bool) -> Result1<()> {
        let status = match self.record_bytes(id, record, true)? {
            Some(bytes) => match self.file(id) {
                Opened::Sequential(f) => f.rewrite(&bytes),
                _ => {
                    let area = self.area(id)?;
                    let (file, number) = self.keyed(id)?;
                    file.rewrite(&area, bytes.len(), number)
                }
            },
            None => *b"44",
        };
        self.done("rewriting", id, status, handled)
    }

    fn area(&self, id: FileId) -> Result1<Vec<u8>> {
        Ok(self.memory[self.range(&self.programs[self.current.program].files[id].record)?].to_vec())
    }

    pub(crate) fn delete(&mut self, id: FileId, handled: bool) -> Result1<()> {
        let area = self.area(id)?;
        let (file, number) = self.keyed(id)?;
        let status = file.delete(&area, number);
        self.done("deleting from", id, status, handled)
    }

    pub(crate) fn start_reading(
        &mut self,
        id: FileId,
        key: usize,
        length: usize,
        relation: Start,
        handled: bool,
    ) -> Result1<()> {
        let area = self.area(id)?;
        let (file, number) = self.keyed(id)?;
        let status = file.start(&area, key, length, relation, number);
        self.done("starting", id, status, handled)
    }

    /// Closes the files of a program which it left open.
    pub(crate) fn close_files(&mut self, program: usize) -> io::Result<()> {
        let closes_externals = self.programs[program].rules.cancel_closes_externals;
        let own = self.loaded[program].iter().flat_map(|l| &l.files);
        let own = own.filter(|&&f| closes_externals || self.files[f].file.external.is_none()).copied().collect::<Vec<_>>();
        // A lock does not last longer than they do.
        own.iter().for_each(|&f| self.files[f].is_locked = false);
        own.into_iter().map(|f| close(&mut self.files[f])).fold(Ok(()), Result::and)
    }

    pub(crate) fn close_all(&mut self) -> io::Result<()> {
        self.files.iter_mut().map(close).fold(Ok(()), Result::and)
    }
}

fn close(c: &mut Connector) -> io::Result<()> {
    match c.opened.is_open() && c.opened.close() != files::OK {
        true => Err(io::Error::other(format!("{} could not be written", c.file.name))),
        false => Ok(()),
    }
}
