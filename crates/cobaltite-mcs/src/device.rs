//! Devices with lines and pages, such as a printer, as text.

use std::fs::{File, OpenOptions};
use std::io::{self, Seek, SeekFrom, Write};
use std::path::Path;

use crate::message::{Advance, Message, Position};

/// A device which shows messages. It keeps the line it is on, as more can be
/// put there.
pub struct Page {
    width: usize,
    line: Vec<u8>,
}

impl Page {
    pub fn new(width: usize) -> Page {
        Page { width, line: Vec::new() }
    }

    /// The line it is on.
    pub fn line(&self) -> &[u8] {
        &self.line
    }

    /// Gives the lines which are finished, with what ends them.
    pub fn show(&mut self, message: &Message) -> Vec<u8> {
        let mut out = Vec::new();
        for s in &message.segments {
            if !s.position.before {
                self.advance(s.position.advance, &mut out);
            }
            self.put(&s.text, s.position, &mut out);
            if s.position.before {
                self.advance(s.position.advance, &mut out);
            }
        }
        out
    }

    /// From the start of the line. What does not fit goes on in the next one.
    fn put(&mut self, text: &[u8], position: Position, out: &mut Vec<u8>) {
        if position.replaces {
            self.line.clear();
        }
        for (i, part) in text.chunks(self.width.max(1)).enumerate() {
            if i > 0 {
                self.advance(Advance::Lines(1), out);
            }
            if self.line.len() < part.len() {
                self.line.resize(part.len(), b' ');
            }
            // Of two characters at one place only the second can be shown, but a
            // space leaves the first one to be seen.
            self.line.iter_mut().zip(part).filter(|(_, c)| **c != b' ').for_each(|(to, c)| *to = *c);
        }
    }

    fn advance(&mut self, by: Advance, out: &mut Vec<u8>) {
        let ends: &[u8] = match by {
            Advance::Lines(0) => return,
            Advance::Lines(_) => b"\n",
            Advance::Page => b"\n\x0C",
        };
        out.append(&mut self.line);
        out.extend(ends);
        if let Advance::Lines(n) = by {
            out.resize(out.len() + n as usize - 1, b'\n');
        }
    }
}

/// A page in a file, which always has all that was sent.
pub(crate) struct Printer {
    page: Page,
    file: File,
    /// Where the line starts which it is on.
    start: u64,
}

impl Printer {
    /// With `continues`, after what is in the file already.
    pub fn open(path: &Path, width: usize, continues: bool) -> io::Result<Printer> {
        let mut file = OpenOptions::new().create(true).write(true).truncate(!continues).open(path)?;
        let start = file.seek(SeekFrom::End(0))?;
        Ok(Printer { page: Page::new(width), file, start })
    }

    pub fn show(&mut self, message: &Message) -> io::Result<()> {
        let finished = self.page.show(message);
        self.file.seek(SeekFrom::Start(self.start))?;
        self.file.write_all(&finished)?;
        self.start += finished.len() as u64;
        self.file.write_all(self.page.line())?;
        // The line can be shorter than before.
        self.file.set_len(self.start + self.page.line().len() as u64)
    }
}
