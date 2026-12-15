//! Bytes of record areas which READ left undefined, as the interpreter and compiled programs
//! keep them; `cobaltite_ir::undefined` has the rules.

use std::ops::Range;

/// Ranges of addresses, each with the name of the file whose READ left it undefined.
#[derive(Default)]
pub struct Marks {
    marks: Vec<(Range<usize>, String)>,
}

impl Marks {
    pub fn is_empty(&self) -> bool {
        self.marks.is_empty()
    }

    /// All are forgotten.
    pub fn clear(&mut self) {
        self.marks.clear();
    }

    pub fn mark(&mut self, range: Range<usize>, file: &str) {
        if !range.is_empty() {
            self.marks.push((range, file.to_string()));
        }
    }

    /// What is put there is not undefined any more.
    pub fn defines(&mut self, range: Range<usize>) {
        if self.marks.is_empty() {
            return;
        }
        let mut rest = Vec::new();
        for (r, file) in std::mem::take(&mut self.marks) {
            let (before, after) = (r.start..range.start.min(r.end), range.end.max(r.start)..r.end);
            if !before.is_empty() {
                rest.push((before, file.clone()));
            }
            if !after.is_empty() {
                rest.push((after, file));
            }
        }
        self.marks = rest;
    }

    /// The bytes of `name` are used: the message if some of them are undefined.
    pub fn check(&self, range: Range<usize>, name: &str) -> Result<(), String> {
        match self.marks.iter().find(|(r, _)| r.start < range.end && range.start < r.end) {
            Some((_, file)) => Err(text(name, file)),
            None => Ok(()),
        }
    }
}

/// Why a program ends which uses undefined bytes.
pub fn text(name: &str, file: &str) -> String {
    format!(
        "{name} is used, but READ left it undefined, as the record of {file} was shorter (\"READ statement notes\" in the Language Reference of 6.4)"
    )
}
