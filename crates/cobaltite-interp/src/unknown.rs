//! Bytes whose value is not known, by the rules of [`cobaltite_ir::unknown`].

use std::ops::Range;

use cobaltite_ir::{unknown, End, Given, Operand, Operation, Place, TextCall, TextFunction};
use cobaltite_runtime::Kind;

use crate::{Machine, Problem, Result1};

/// The argument of a function which moves its characters on as they are, if some of them are not
/// known: an item of characters of TRIM, UPPER-CASE, LOWER-CASE and REVERSE, without reference
/// modification of what it gives. See [`Machine::unknown_of_function`].
fn moved_by_function(f: &TextCall) -> Option<&Place> {
    use TextFunction::{LowerCase, Reverse, Trim, UpperCase};
    if f.is_national || f.part.is_some() || !matches!(f.function, Trim { .. } | UpperCase | LowerCase | Reverse) {
        return None;
    }
    match f.arguments.as_slice() {
        [Given::One(Operand::Item(p))] if matches!(*p.kind, Kind::Text) => Some(p),
        _ => None,
    }
}

impl Machine<'_> {
    /// Of what a function gives, the parts which are not known, from its start, with why: as the
    /// argument which [`moved_by_function`] gives is moved into it. Ends the program if where they
    /// are is not known: TRIM needs to know its first and its last character which is not a space.
    pub(crate) fn unknown_of_function(&self, f: &TextCall) -> Result1<Vec<(Range<usize>, String)>> {
        let Some(item) = moved_by_function(f).filter(|_| !self.unknown.is_empty()) else { return Ok(Vec::new()) };
        let range = self.range(item)?;
        let (bytes, taken) = (&self.memory[range.clone()], self.unknown.taken(&range));
        let out = match f.function {
            TextFunction::UpperCase | TextFunction::LowerCase => taken,
            TextFunction::Reverse => taken.into_iter().map(|(r, why)| (bytes.len() - r.end..bytes.len() - r.start, why)).collect(),
            TextFunction::Trim { start, end } => {
                let name = &item.name;
                let unknown = cobaltite_runtime::unknown::positions(&taken.iter().map(|(r, w)| (r.clone(), w.as_str())).collect::<Vec<_>>(), bytes.len());
                // The first, or last, which is not a space has to be one which is known.
                let n = bytes.len();
                let not_space = |i: &usize| unknown[*i] || bytes[*i] != b' ';
                let (from_start, from_end) = ((0..n).find(not_space), (0..n).rev().find(not_space));
                let looked_at = start.then_some(from_start).flatten().into_iter().chain(end.then_some(from_end).flatten());
                if let Some(i) = looked_at.into_iter().find(|i| unknown[*i]) {
                    let why = &taken.iter().find(|(r, _)| r.contains(&i)).expect("it is not known").1;
                    return Err(Problem::Text(cobaltite_runtime::unknown::text(name, why)));
                }
                // As `calls::text_function` does it.
                let first = if start { from_start.unwrap_or(n) } else { 0 };
                let last = if end { from_end.map_or(0, |i| i + 1) } else { n }.max(first);
                taken
                    .into_iter()
                    .filter_map(|(r, why)| {
                        let r = r.start.max(first)..r.end.min(last);
                        (!r.is_empty()).then(|| (r.start - first..r.end - first, why))
                    })
                    .collect()
            }
            _ => unreachable!("`moved_by_function` has no others"),
        };
        Ok(out)
    }
}

impl<'a> Machine<'a> {
    /// Ends the program if an operation uses bytes which are not known. MOVE of characters to
    /// characters does not use those it moves, but its subscripts.
    pub(crate) fn check_known_in(&self, operation: &Operation) -> Result1<()> {
        if self.unknown.is_empty() {
            return Ok(());
        }
        let text = |p: &Place| matches!(*p.kind, Kind::Text);
        // Those which the operation can use though not all of their characters are known, as it
        // checks itself what it needs to know of them.
        let mut moved: Vec<&Place> = Vec::new();
        match operation {
            Operation::Move { from: Operand::Item(from), to } if to.iter().all(|t| unknown::moves_characters(from, t)) => moved.push(from),
            // A function which moves the characters of its arguments (`unknown_of_function`).
            Operation::Move { from: Operand::Function(f), to } if to.iter().all(text) => moved.extend(moved_by_function(f)),
            // STRING of characters, with what it keeps of the target: `string` moves what is not
            // known on, and ends the program if a delimiter is to be found in it.
            Operation::String { items, into, .. } if text(into) => {
                moved.push(into);
                for (item, _) in items {
                    match item {
                        Operand::Item(i) if unknown::moves_characters(i, into) => moved.push(i),
                        Operand::Function(f) => moved.extend(moved_by_function(f)),
                        _ => {}
                    }
                }
            }
            // UNSTRING of characters: `unstring` checks that where each piece ends is known, and
            // moves what is not into fields of characters. What it puts into the fields is known.
            Operation::Unstring { from: Operand::Item(from), into, .. } if text(from) => {
                moved.push(from);
                for x in into {
                    moved.extend(std::iter::once(&x.to).chain(&x.delimiter).chain(&x.count));
                }
            }
            // INSPECT of characters: `tally`, `replace` and `convert` check that what they find
            // does not depend on what is not known.
            Operation::Tally { item, .. } | Operation::Replace { item, .. } | Operation::Convert { item, .. } if text(item) => moved.push(item),
            _ => {}
        }
        let mut places = unknown::places(operation, Some(&self.programs[self.current.program])).expect("the files of a statement are in its program");
        places.retain(|p| !moved.iter().any(|m| std::ptr::eq(*p, *m)));
        self.check_known(&places)
    }

    pub(crate) fn check_known(&self, places: &[&Place]) -> Result1<()> {
        if self.unknown.is_empty() {
            return Ok(());
        }
        for p in places {
            self.unknown.check(self.range(p)?, &p.name).map_err(Problem::Text)?;
        }
        Ok(())
    }

    /// Ends the program if these bytes, which it reads as `name`, are not known.
    pub(crate) fn check_known_at(&self, range: &Range<usize>, name: &str) -> Result1<()> {
        self.unknown.check(range.clone(), name).map_err(Problem::Text)
    }

    /// Where a place is which the statement reads, found as by `range_at`: ends the program if
    /// some of its bytes, or where it is, are not known.
    pub(crate) fn known_range_at(&self, place: &Place, numbers: &[usize]) -> Result1<Range<usize>> {
        if self.unknown.is_empty() {
            return self.range_at(place, numbers);
        }
        let uses = unknown::place_uses(place);
        self.check_known(&uses[..uses.len() - 1])?;
        let range = self.range_at(place, numbers)?;
        self.check_known_at(&range, &place.name)?;
        Ok(range)
    }
}

impl<'a> Machine<'a> {
    /// Ends the program if the end of a block uses bytes which are not known. Those of a
    /// condition, a CALL and GOBACK are checked where they are used, and so is the storage which
    /// EXEC CICS, EXEC DLI and XML PARSE read ([`unknown::end_places`]).
    pub(crate) fn check_known_at_end(&self, end: &End) -> Result1<()> {
        match end {
            End::Switch { .. } => self.check_known(&cobaltite_ir::undefined::end_uses(end)),
            End::Call { program, .. } => self.check_known(&unknown::operand_uses(program)),
            _ => self.check_known(&unknown::end_places(end, &self.programs[self.current.program])),
        }
    }
}
