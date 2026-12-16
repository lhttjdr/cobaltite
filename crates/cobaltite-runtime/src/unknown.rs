//! Bytes whose value is not known, as those of a parameter which the description of the input
//! does not have: the statement which calls the program is not there. A program may move them
//! on as characters, and put them into the text of a dynamic SQL statement, which is then only
//! known in part. Anything else which uses them ends the program, as what it does then is not
//! known.

use std::ops::Range;

/// In the text of a dynamic SQL statement: a part which is not known. The same as
/// `UNKNOWN_PART` of `cobaltite_semantics::dataflow`, which finds the tables in what is known.
pub const PART: char = '\u{FFFC}';

/// Ranges of addresses, each with why it is not known.
#[derive(Default)]
pub struct Unknown {
    marks: Vec<(Range<usize>, String)>,
}

impl Unknown {
    pub fn is_empty(&self) -> bool {
        self.marks.is_empty()
    }

    /// Why the first bytes which are not known are not.
    pub fn first(&self) -> Option<&str> {
        self.marks.first().map(|(_, why)| why.as_str())
    }

    pub fn mark(&mut self, range: Range<usize>, why: &str) {
        if !range.is_empty() {
            self.knows(range.clone());
            self.marks.push((range, why.to_string()));
        }
    }

    /// What is put there is known.
    pub fn knows(&mut self, range: Range<usize>) {
        if self.marks.is_empty() || range.is_empty() {
            return;
        }
        let mut rest = Vec::new();
        for (r, why) in std::mem::take(&mut self.marks) {
            let (before, after) = (r.start..range.start.min(r.end), range.end.max(r.start)..r.end);
            if !before.is_empty() {
                rest.push((before, why.clone()));
            }
            if !after.is_empty() {
                rest.push((after, why));
            }
        }
        self.marks = rest;
    }

    /// The parts of `range` which are not known, from its start, with why.
    pub fn within(&self, range: &Range<usize>) -> Vec<(Range<usize>, &str)> {
        let mut out: Vec<_> = self
            .marks
            .iter()
            .filter(|(r, _)| r.start < range.end && range.start < r.end)
            .map(|(r, why)| (r.start.max(range.start) - range.start..r.end.min(range.end) - range.start, why.as_str()))
            .collect();
        out.sort_by_key(|(r, _)| r.start);
        out
    }

    /// The bytes of `name` are used: the message if some of them are not known.
    pub fn check(&self, range: Range<usize>, name: &str) -> Result<(), String> {
        match self.within(&range).first() {
            Some((_, why)) => Err(text(name, why)),
            None => Ok(()),
        }
    }

    /// The parts of `range` which are not known, from its start, to be [`Unknown::put`] where
    /// its characters are moved to.
    pub fn taken(&self, range: &Range<usize>) -> Vec<(Range<usize>, String)> {
        self.within(range).into_iter().map(|(r, why)| (r, why.to_string())).collect()
    }

    /// The characters [`Unknown::taken`] were moved to `to`, as they are: as many as fit, and
    /// spaces or nothing after them. Those which were not known still are not, the rest is.
    pub fn put(&mut self, taken: &[(Range<usize>, String)], to: Range<usize>) {
        self.knows(to.clone());
        for (r, why) in taken {
            let r = to.start + r.start..(to.start + r.end).min(to.end);
            if !r.is_empty() {
                self.marks.push((r, why.clone()));
            }
        }
    }
}

/// Why a program ends which uses bytes which are not known.
pub fn text(name: &str, why: &str) -> String {
    format!("{name} is used, but what is in it is not known, as it comes from {why}")
}

/// Why it is not known: a parameter which the description of the input does not have.
pub fn of_parameter(name: &str) -> String {
    format!("the parameter {name}, which the description of the input does not have")
}

/// Why it is not known: what the description of the input does not tell of a parameter, by
/// `rest = "unknown"`.
pub fn of_rest(name: &str) -> String {
    format!("the parameter {name}, of which the description of the input does not tell all")
}
