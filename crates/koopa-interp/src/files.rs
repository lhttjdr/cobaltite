//! Files.

use std::io;
use std::path::PathBuf;

use koopa_ir::{Advance, File, FileId, Place};
use koopa_runtime::files::{self, OpenMode, SequentialFile, Status};

use crate::{Machine, Outcome, Problem, Result1};

/// Where a file is: as an environment variable says, which has the name with
/// or without `DD_` before it. If there is none it has that name itself.
fn path(assigned: &str) -> PathBuf {
    let variable = || {
        let names = [format!("DD_{assigned}"), assigned.to_string()];
        names.into_iter().find_map(std::env::var_os).filter(|v| !v.is_empty())
    };
    let is_name = !assigned.is_empty() && !assigned.contains(['/', '\\', '=', '\0']);
    is_name.then(variable).flatten().map_or_else(|| assigned.into(), PathBuf::from)
}

impl Machine<'_> {
    fn file(&mut self, id: FileId) -> &mut SequentialFile {
        &mut self.loaded[self.current.program].as_mut().expect("the program is executed").files[id]
    }

    fn path(&self, file: &File) -> Result1<PathBuf> {
        let name = self.characters(&file.assigned, 1)?;
        Ok(path(String::from_utf8_lossy(&name).trim_end_matches([' ', '\0'])))
    }

    /// Sets the FILE STATUS. Without one an error ends the program, unless it
    /// is the end of the file and that is `handled`.
    fn done(&mut self, what: &str, id: FileId, status: Status, handled: bool) -> Result1<()> {
        let file = &self.programs[self.current.program].files[id];
        self.outcome = match status[0] {
            b'0' => Outcome::Succeeded,
            b'1' => Outcome::Failed,
            _ => Outcome::Error,
        };
        if let Some(place) = &file.status {
            let range = self.range(place)?;
            self.memory[range].copy_from_slice(&status);
        } else if self.outcome != Outcome::Succeeded && !(handled && status == files::AT_END) {
            let [a, b] = status.map(char::from);
            let text = format!("{what} {} ({}) failed with the status {a}{b}", file.name, self.path(file)?.display());
            return Err(Problem::Text(text));
        }
        Ok(())
    }

    pub(crate) fn open(&mut self, id: FileId, mode: OpenMode) -> Result1<()> {
        let path = self.path(&self.programs[self.current.program].files[id])?;
        let status = self.file(id).open(&path, mode);
        self.done("opening", id, status, false)
    }

    pub(crate) fn close(&mut self, id: FileId) -> Result1<()> {
        let status = self.file(id).close();
        self.done("closing", id, status, false)
    }

    pub(crate) fn read(&mut self, id: FileId, handled: bool) -> Result1<()> {
        let file = &self.programs[self.current.program].files[id];
        let range = self.range(&file.record)?;
        let mut record = self.memory[range.clone()].to_vec();
        let (status, length) = self.file(id).read(&mut record);
        // Otherwise the record stays as it is.
        if status[0] == b'0' {
            self.memory[range].copy_from_slice(&record);
            if let Some(place) = &file.length {
                self.set_integer(place, length as i128)?;
            }
        }
        self.done("reading", id, status, handled)
    }

    pub(crate) fn write(&mut self, id: FileId, record: &Place, advance: Option<&Advance>, before: bool) -> Result1<()> {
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
        let status = match self.record_bytes(id, record)? {
            Some(bytes) => self.file(id).write(&bytes, advance.map(|a| (a, before))),
            None => *b"44",
        };
        self.done("writing", id, status, false)
    }

    /// What is written. `None` if the length given for it is not valid.
    fn record_bytes(&self, id: FileId, record: &Place) -> Result1<Option<Vec<u8>>> {
        let file = &self.programs[self.current.program].files[id];
        let Some(place) = &file.length else { return Ok(Some(self.memory[self.range(record)?].to_vec())) };
        let length = usize::try_from(self.integer(place)?).ok();
        // GnuCOBOL writes as much as there is if it is too large.
        let length = length.map(|n| if self.rules().has_gnucobol_files { n.min(file.record.size) } else { n });
        let length = length.filter(|n| (file.smallest..=file.record.size).contains(n));
        let all = &self.memory[self.range(&file.record)?];
        Ok(length.map(|n| all[..n].to_vec()))
    }

    pub(crate) fn rewrite(&mut self, id: FileId, record: &Place) -> Result1<()> {
        let status = match self.record_bytes(id, record)? {
            Some(bytes) => self.file(id).rewrite(&bytes),
            None => *b"44",
        };
        self.done("rewriting", id, status, false)
    }

    /// Closes the files of a program which it left open.
    pub(crate) fn close_files(&mut self, program: usize) -> io::Result<()> {
        let names = &self.programs[program].files;
        let files = self.loaded[program].iter_mut().flat_map(|l| &mut l.files);
        let mut result = Ok(());
        for (f, x) in files.zip(names) {
            if f.is_open() && f.close() != files::OK {
                result = Err(io::Error::other(format!("{} could not be written", x.name)));
            }
        }
        result
    }

    pub(crate) fn close_all(&mut self) -> io::Result<()> {
        (0..self.programs.len()).map(|i| self.close_files(i)).fold(Ok(()), Result::and)
    }
}
