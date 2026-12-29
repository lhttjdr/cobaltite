//! Bytes whose value is not known, as those of a parameter which the description of the input
//! does not have: the statement which calls the program is not there. A program may move them
//! on as characters, and put them into the text of a dynamic SQL statement, which is then only
//! known in part. Anything else which uses them ends the program, as what it does then is not
//! known.

use std::ops::Range;

use crate::calls::TextFunction;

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

    /// Where the first byte of `range` is, from its start, which is not known.
    pub fn first(&self, range: &Range<usize>) -> Option<usize> {
        self.within(range).first().map(|(r, _)| r.start)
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

/// The parts which are not known, as [`Unknown::taken`], of `size` characters which go one by one to a place `distance` bytes behind their
/// start: each is the one `distance` before it, so those before that place are there again and again.
pub fn moved_over(taken: &[(Range<usize>, String)], distance: usize, size: usize) -> Vec<(Range<usize>, String)> {
    if distance == 0 {
        return taken.to_vec();
    }
    let first: Vec<_> = taken.iter().filter(|(r, _)| r.start < distance).map(|(r, why)| (r.start..r.end.min(distance), why)).collect();
    let again = (0..size).step_by(distance).flat_map(|at| first.iter().map(move |(r, why)| (at + r.start..(at + r.end).min(size), (*why).clone())));
    again.filter(|(r, _)| r.start < r.end).collect()
}

/// Of what a function gives, the parts which are not known, from its start, with why: `taken` are those of its argument
/// `name`, which has these bytes. The functions are TRIM, UPPER-CASE, LOWER-CASE and REVERSE of characters, which move them on
/// (`cobaltite_ir::unknown::moved_by_function`). An error if where they are is not known: TRIM needs to know its first and
/// its last character which is not a space.
pub fn of_function(function: TextFunction, bytes: &[u8], taken: Vec<(Range<usize>, String)>, name: &str) -> Result<Vec<(Range<usize>, String)>, String> {
    let n = bytes.len();
    match function {
        TextFunction::Reverse => Ok(taken.into_iter().map(|(r, why)| (n - r.end..n - r.start, why)).collect()),
        TextFunction::Trim { start, end } => {
            let unknown = positions(&taken.iter().map(|(r, w)| (r.clone(), w.as_str())).collect::<Vec<_>>(), n);
            // The first, or last, which is not a space has to be one which is known.
            let not_space = |i: &usize| unknown[*i] || bytes[*i] != b' ';
            let (from_start, from_end) = ((0..n).find(not_space), (0..n).rev().find(not_space));
            let looked_at = start.then_some(from_start).flatten().into_iter().chain(end.then_some(from_end).flatten());
            if let Some(i) = looked_at.into_iter().find(|i| unknown[*i]) {
                let why = &taken.iter().find(|(r, _)| r.contains(&i)).expect("it is not known").1;
                return Err(text(name, why));
            }
            // As `calls::text_function` does it.
            let first = if start { from_start.unwrap_or(n) } else { 0 };
            let last = if end { from_end.map_or(0, |i| i + 1) } else { n }.max(first);
            let within = taken.into_iter().filter_map(|(r, why)| {
                let r = r.start.max(first)..r.end.min(last);
                (!r.is_empty()).then(|| (r.start - first..r.end - first, why))
            });
            Ok(within.collect())
        }
        // UPPER-CASE and LOWER-CASE: each character stays where it is.
        _ => Ok(taken),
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

/// A character which may not be known, to find out whether what STRING, UNSTRING and INSPECT
/// do depends on those which are not. Those only compare characters, so if they compare none
/// which is not known, what they do is the same whatever those are. Comparing one is noted in
/// `seen`, and is false: then it is not known what they do.
#[derive(Clone, Copy, Debug)]
pub struct Symbol<'a> {
    pub value: Option<u16>,
    seen: &'a std::cell::Cell<bool>,
}

impl<'a> Symbol<'a> {
    /// The characters of a text, with those at the positions which `unknown` has not known.
    pub fn text(text: &[u16], unknown: &[bool], seen: &'a std::cell::Cell<bool>) -> Vec<Symbol<'a>> {
        text.iter().enumerate().map(|(i, c)| Symbol { value: (!unknown.get(i).copied().unwrap_or(false)).then_some(*c), seen }).collect()
    }

    /// The characters of a text which is known.
    pub fn known(text: &[u16], seen: &'a std::cell::Cell<bool>) -> Vec<Symbol<'a>> {
        text.iter().map(|c| Symbol { value: Some(*c), seen }).collect()
    }
}

impl PartialEq for Symbol<'_> {
    fn eq(&self, other: &Self) -> bool {
        match (self.value, other.value) {
            (Some(a), Some(b)) => a == b,
            _ => {
                self.seen.set(true);
                false
            }
        }
    }
}

/// Of `length` positions from the start of `range`, those which are not known.
pub fn positions(unknown: &[(Range<usize>, &str)], length: usize) -> Vec<bool> {
    let mut out = vec![false; length];
    for (r, _) in unknown {
        out[r.start.min(length)..r.end.min(length)].fill(true);
    }
    out
}
