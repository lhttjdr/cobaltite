//! Files.

use std::io;
use std::ops::Range;
use std::path::PathBuf;

use cobaltite_ir::{Advance, Area, Closing, Declarative, Expression, File, FileId, Operand, Place, Program, Reading, RestOfArea, Rules};
use cobaltite_runtime::connection::{self, Connection};
use cobaltite_runtime::files::{self, OpenMode, Organization, Page, Status};
use cobaltite_runtime::keyed::Start;
use cobaltite_runtime::Decimal;

use cobaltite_runtime::sorting::Work as Sort;
use crate::{Machine, Outcome, Problem, Result1};

/// A file of a program which was called, or of several if it is EXTERNAL.
pub(crate) struct Connector<'a> {
    /// The first program which has it, and how it is described there.
    program: usize,
    file: &'a File,
    connection: Connection<Option<Sort>>,
    /// Some program writes it with ADVANCING.
    is_print: bool,
}

impl Connector<'_> {
    /// As it is when a program is called anew. An EXTERNAL file stays.
    pub(crate) fn renew(&mut self, rules: &Rules) {
        if self.file.external.is_none() {
            let organization = if self.is_print { Organization::Print } else { self.file.organization };
            self.connection = Connection::new(opened(self.file, rules, organization));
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

/// A file, or the work file of a SORT, while that is executed.
pub(crate) type Opened = connection::Opened<Option<Sort>>;

/// As it is when its program is called anew.
fn opened(f: &File, rules: &Rules, organization: Organization) -> Opened {
    match f.is_for_sort {
        true => Opened::Sort(None),
        false => Opened::new(&connection::Shape { organization, ..cobaltite_ir::shape(f, rules) }),
    }
}

use files::{assigned_path as path, NO_TAPE};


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
        let organization = if is_print { Organization::Print } else { file.organization };
        let connection = Connection::new(opened(file, &p.rules, organization));
        self.files.push(Connector { program, file, connection, is_print });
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
        let mode = self.home(id).connection.mode;
        let done = connection::done(status, handled, file.declaratives.iter().map(|d: &Declarative| d.mode), mode);
        let done = done.map_err(|case| Problem::Text(files::not_known_text(what, &file.name, case)))?;
        self.note_status(id, status);
        let file = &self.programs[self.current.program].files[id];
        self.outcome = match done.ending {
            files::Ending::Succeeded => Outcome::Succeeded,
            files::Ending::Failed => Outcome::Failed,
            files::Ending::Error => Outcome::Error,
        };
        self.declared = done.declared;
        if let Some(place) = &file.status {
            let range = self.range(place)?;
            self.defines(&range);
            self.memory[range].copy_from_slice(&status);
        } else if done.is_open && self.declared.is_none() {
            return Err(Problem::Text(files::failed_text(what, &file.name, &self.path(file)?, status)));
        }
        Ok(())
    }

    pub(crate) fn open(&mut self, id: FileId, mode: OpenMode, no_rewind: bool) -> Result1<()> {
        let path = self.path(&self.programs[self.current.program].files[id])?;
        self.check_print(id, "reading", matches!(mode, OpenMode::Output | OpenMode::Extend))?;
        let mut status = self.home(id).connection.open(&path, mode);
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
        Ok(())
    }

    /// The values which LINAGE has now, if the file has it.
    fn page(&self, id: FileId) -> Result1<Option<Page>> {
        let Some(l) = &self.programs[self.current.program].files[id].linage else { return Ok(None) };
        let number = |e: &Expression| -> Result1<Option<i128>> { Ok(self.evaluate(e)?.to_integer()) };
        let footing = l.footing.as_ref().map(number).transpose()?;
        let (lines, top, bottom) = (number(&l.lines)?, number(&l.top)?, number(&l.bottom)?);
        Ok(Some(connection::page(lines, footing, top, bottom)))
    }

    /// Sets LINAGE-COUNTER after OPEN and WRITE.
    fn set_line(&mut self, id: FileId, status: Status, line: usize) -> Result1<()> {
        let file = &self.programs[self.current.program].files[id];
        let Some(l) = &file.linage else { return Ok(()) };
        if status == files::WRONG_PAGE && !self.rules().has_gnucobol_statuses {
            return Err(Problem::Text(connection::wrong_page_text(&file.name)));
        }
        self.set_integer(&l.counter, line as i128)
    }

    pub(crate) fn open_file(&mut self, id: FileId, path: &std::path::Path, mode: OpenMode) -> Status {
        let c = &mut self.home(id).connection;
        if c.is_locked { *b"38" } else { c.opened.open(path, mode) }
    }

    pub(crate) fn close(&mut self, id: FileId, how: Closing) -> Result1<()> {
        let forgives_locked = self.rules().has_gnucobol_statuses;
        let (status, how) = self.home(id).connection.close(how, forgives_locked);
        self.done("closing", id, status, false)?;
        let has_modes = self.rules().closed_files_have_modes;
        self.home(id).connection.closed(how, has_modes);
        Ok(())
    }

    pub(crate) fn read(&mut self, id: FileId, by: Reading, handled: bool) -> Result1<()> {
        let file = &self.programs[self.current.program].files[id];
        let range = self.range(&file.record)?;
        let mut record = self.memory[range.clone()].to_vec();
        let number = match by {
            Reading::Key(_) | Reading::Previous => self.record_number(id)?,
            Reading::Next => None,
        };
        let (status, length, number) = self.file(id).read(&mut record, by, number);
        // Otherwise the record stays as it is.
        if status[0] == b'0' {
            self.defines(&range);
            // What is after a shorter record ("READ statement notes" in the Language Reference
            // of 6.4). Lines are followed by spaces.
            let is_text = matches!(file.organization, Organization::Lines | Organization::Print);
            if self.rules().rest_of_area == RestOfArea::Undefined && length < range.len() && !is_text {
                self.undefined.push((range.start + length..range.end, file.name.clone()));
            }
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
        let is_print = self.programs[self.current.program].files[id].organization == Organization::Print;
        self.check_print(id, "writing without ADVANCING to", is_print || self.rules().writes_without_line)?;
        let page = self.page(id)?;
        let file = &self.programs[self.current.program].files[id];
        // NOADV of IBM: that byte is for the printer.
        let has_control_byte = file.has_control_byte && file.organization == Organization::Print;
        let bytes = self.record_bytes(id, record, false)?;
        let (area, number) = self.keyed_operands(id, bytes.is_some())?;
        let wrote = self.file(id).write(bytes.as_deref(), has_control_byte, advance.map(|a| (a, before)), page, &area, number);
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

    /// What is written. `None` if the length given for it is not valid.
    pub(crate) fn record_bytes(&self, id: FileId, record: &Place, rewrites: bool) -> Result1<Option<Vec<u8>>> {
        let file = &self.programs[self.current.program].files[id];
        let length = file.length.as_ref().map(|place| Ok::<_, Problem>(usize::try_from(self.integer(place)?).ok())).transpose()?;
        let shape = cobaltite_ir::shape(file, self.rules());
        let range = self.range(record)?;
        let bytes = &self.memory[range.clone()];
        let area = &self.memory[self.range(&file.record)?];
        let written = connection::record_bytes(bytes, area, &shape, length, self.rules().cuts_lengths, rewrites);
        if let Some(w) = &written {
            self.check_defined(&(range.start..range.start + w.len().min(range.len())), &record.name)?;
        }
        Ok(written)
    }

    /// The bytes of a place which is used: they must not be undefined, see [`Machine::undefined`].
    pub(crate) fn used(&self, place: &Place) -> Result1<Range<usize>> {
        let range = self.range(place)?;
        self.check_defined(&range, &place.name)?;
        Ok(range)
    }

    pub(crate) fn check_defined(&self, range: &Range<usize>, name: &str) -> Result1<()> {
        match self.undefined.iter().find(|(r, _)| r.start < range.end && range.start < r.end) {
            Some((_, file)) => Err(Problem::Text(format!(
                "{name} is used, but READ left it undefined, as the record of {file} was shorter (\"READ statement notes\" in the Language Reference of 6.4)"
            ))),
            None => Ok(()),
        }
    }

    /// What is put there is not undefined any more.
    pub(crate) fn defines(&mut self, range: &Range<usize>) {
        if self.undefined.is_empty() {
            return;
        }
        let mut rest = Vec::new();
        for (r, file) in std::mem::take(&mut self.undefined) {
            let (before, after) = (r.start..range.start.min(r.end), range.end.max(r.start)..r.end);
            if !before.is_empty() {
                rest.push((before, file.clone()));
            }
            if !after.is_empty() {
                rest.push((after, file));
            }
        }
        self.undefined = rest;
    }

    pub(crate) fn rewrite(&mut self, id: FileId, record: &Place, handled: bool) -> Result1<()> {
        let bytes = self.record_bytes(id, record, true)?;
        let (area, number) = self.keyed_operands(id, bytes.is_some())?;
        let status = self.file(id).rewrite(bytes.as_deref(), &area, number);
        self.done("rewriting", id, status, handled)
    }

    /// The record area and the RELATIVE KEY of a keyed file, for WRITE and REWRITE of a record
    /// which is written.
    fn keyed_operands(&self, id: FileId, is_written: bool) -> Result1<(Vec<u8>, Option<u64>)> {
        match self.programs[self.current.program].files[id].keyed.is_some() && is_written {
            true => Ok((self.area(id)?, self.record_number(id)?)),
            false => Ok((Vec::new(), None)),
        }
    }

    fn area(&self, id: FileId) -> Result1<Vec<u8>> {
        Ok(self.memory[self.range(&self.programs[self.current.program].files[id].record)?].to_vec())
    }

    pub(crate) fn delete(&mut self, id: FileId, handled: bool) -> Result1<()> {
        let area = self.area(id)?;
        let number = self.record_number(id)?;
        let status = self.file(id).delete(&area, number);
        self.done("deleting from", id, status, handled)
    }

    pub(crate) fn start_reading(&mut self, id: FileId, key: usize, length: usize, relation: Start, handled: bool) -> Result1<()> {
        let area = self.area(id)?;
        let number = self.record_number(id)?;
        let status = self.file(id).start(&area, key, length, relation, number);
        self.done("starting", id, status, handled)
    }

    /// Closes the files of a program which it left open.
    pub(crate) fn close_files(&mut self, program: usize) -> io::Result<()> {
        let closes_externals = self.programs[program].rules.cancel_closes_externals;
        let own = self.loaded[program].iter().flat_map(|l| &l.files);
        let own = own.filter(|&&f| closes_externals || self.files[f].file.external.is_none()).copied().collect::<Vec<_>>();
        // A lock does not last longer than they do.
        own.iter().for_each(|&f| self.files[f].connection.is_locked = false);
        own.into_iter().map(|f| close(&mut self.files[f])).fold(Ok(()), Result::and)
    }

    pub(crate) fn close_all(&mut self) -> io::Result<()> {
        self.files.iter_mut().map(close).fold(Ok(()), Result::and)
    }
}

fn close(c: &mut Connector) -> io::Result<()> {
    match c.connection.opened.is_open() && c.connection.opened.close() != files::OK {
        true => Err(io::Error::other(files::not_closed_text(&c.file.name))),
        false => Ok(()),
    }
}
