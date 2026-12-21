//! Bytes of record areas which READ left undefined, and items which ACCEPT ... FROM ENVIRONMENT of
//! Micro Focus left undefined, as the interpreter and compiled programs keep them;
//! `cobaltite_ir::undefined` has the rules.

use std::ops::Range;

/// What left bytes undefined.
#[derive(Clone)]
enum Cause {
    /// READ of the file of this name.
    Read(String),
    /// ACCEPT ... FROM ENVIRONMENT, without the variable.
    Accept,
}

/// Ranges of addresses, each with what left it undefined.
#[derive(Default)]
pub struct Marks {
    marks: Vec<(Range<usize>, Cause)>,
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
            self.marks.push((range, Cause::Read(file.to_string())));
        }
    }

    /// The item of ACCEPT ... FROM ENVIRONMENT, whose variable is not there.
    pub fn mark_accepted(&mut self, range: Range<usize>) {
        if !range.is_empty() {
            self.defines(range.clone());
            self.marks.push((range, Cause::Accept));
        }
    }

    /// What is put there is not undefined any more.
    pub fn defines(&mut self, range: Range<usize>) {
        if self.marks.is_empty() {
            return;
        }
        let mut rest = Vec::new();
        for (r, cause) in std::mem::take(&mut self.marks) {
            let (before, after) = (r.start..range.start.min(r.end), range.end.max(r.start)..r.end);
            if !before.is_empty() {
                rest.push((before, cause.clone()));
            }
            if !after.is_empty() {
                rest.push((after, cause));
            }
        }
        self.marks = rest;
    }

    /// The bytes of `name` are used: the message if some of them are undefined.
    pub fn check(&self, range: Range<usize>, name: &str) -> Result<(), String> {
        match self.marks.iter().find(|(r, _)| r.start < range.end && range.start < r.end) {
            Some((_, Cause::Read(file))) => Err(text(name, file)),
            Some((_, Cause::Accept)) => Err(accepted_text(name)),
            None => Ok(()),
        }
    }
}

/// Why a program ends which uses undefined bytes.
pub fn text(name: &str, file: &str) -> String {
    format!(
        "{name} is used, but READ left it undefined, as the record of {file} was shorter (\"READ statement notes\" in the Language Reference of 6.4; no IBM manual from OS/VS COBOL of 1983 to Enterprise COBOL 6.4 tells what these bytes hold, see docs/evidence.md#ibm-rest-of-area)"
    )
}

/// Why a program ends which uses the item of ACCEPT ... FROM ENVIRONMENT of Micro Focus when the
/// variable was not there.
pub fn accepted_text(name: &str) -> String {
    format!("{name} is used, but ACCEPT ... FROM ENVIRONMENT left it undefined, as the environment variable was not there (HRLHLHPDF801)")
}
