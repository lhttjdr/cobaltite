//! Files.

use std::io;
use std::path::PathBuf;

use koopa_ir::{Advance, FileId, Place};
use koopa_runtime::files::{self, OpenMode, SequentialFile, Status};
use koopa_runtime::Decimal;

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
            let text = format!("{what} {} ({}) failed with the status {a}{b}", file.name, path(&file.assigned).display());
            return Err(Problem::Text(text));
        }
        Ok(())
    }

    pub(crate) fn open(&mut self, id: FileId, mode: OpenMode) -> Result1<()> {
        let path = path(&self.programs[self.current.program].files[id].assigned);
        let status = self.file(id).open(&path, mode);
        self.done("opening", id, status, false)
    }

    pub(crate) fn close(&mut self, id: FileId) -> Result1<()> {
        let status = self.file(id).close();
        self.done("closing", id, status, false)
    }

    pub(crate) fn read(&mut self, id: FileId, handled: bool) -> Result1<()> {
        let range = self.range(&self.programs[self.current.program].files[id].record)?;
        let mut record = self.memory[range.clone()].to_vec();
        let status = self.file(id).read(&mut record);
        // Otherwise the record stays as it is.
        if status[0] == b'0' {
            self.memory[range].copy_from_slice(&record);
        }
        self.done("reading", id, status, handled)
    }

    pub(crate) fn write(&mut self, id: FileId, record: &Place, advance: Option<&Advance>, before: bool) -> Result1<()> {
        let advance = match advance {
            None => None,
            Some(Advance::Page) => Some(files::Advance::Page),
            Some(Advance::Lines(e)) => {
                let n = self.evaluate(e, Decimal::ZERO)?.to_integer();
                let Some(lines) = n.and_then(|n| usize::try_from(n).ok()) else {
                    return Err(Problem::Text("the number of lines to advance is not valid".into()));
                };
                Some(files::Advance::Lines(lines))
            }
        };
        let bytes = self.memory[self.range(record)?].to_vec();
        let status = self.file(id).write(&bytes, advance.map(|a| (a, before)));
        self.done("writing", id, status, false)
    }

    pub(crate) fn rewrite(&mut self, id: FileId, record: &Place) -> Result1<()> {
        let bytes = self.memory[self.range(record)?].to_vec();
        let status = self.file(id).rewrite(&bytes);
        self.done("rewriting", id, status, false)
    }

    /// Closes the files of a program which it left open.
    pub(crate) fn close_files(&mut self, program: usize) -> io::Result<()> {
        let names = &self.programs[program].files;
        let files = self.loaded[program].iter_mut().flat_map(|l| &mut l.files);
        let mut result = Ok(());
        for (f, x) in files.zip(names) {
            if f.is_open() && f.close() != files::OK {
                result = Err(io::Error::other(format!("{} could not be written", path(&x.assigned).display())));
            }
        }
        result
    }

    pub(crate) fn close_all(&mut self) -> io::Result<()> {
        (0..self.programs.len()).map(|i| self.close_files(i)).fold(Ok(()), Result::and)
    }
}
