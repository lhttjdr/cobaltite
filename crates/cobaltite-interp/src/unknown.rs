//! Bytes whose value is not known, by the rules of [`cobaltite_ir::unknown`].

use std::ops::Range;

use cobaltite_ir::checks::{self, Moment};
use cobaltite_ir::{unknown, End, Place, TextCall};

use crate::{Machine, Problem, Result1, Turns};

impl Machine<'_> {
    /// Of what a function gives, the parts which are not known, from its start, with why: as the
    /// argument which [`unknown::moved_by_function`] gives is moved into it. Ends the program if where they
    /// are is not known: TRIM needs to know its first and its last character which is not a space.
    pub(crate) fn unknown_of_function(&self, f: &TextCall) -> Result1<Vec<(Range<usize>, String)>> {
        let Some(item) = unknown::moved_by_function(f).filter(|_| !self.unknown.is_empty()) else { return Ok(Vec::new()) };
        let range = self.range(item)?;
        let taken = self.unknown.taken(&range);
        cobaltite_runtime::unknown::of_function(f.function, &self.memory[range], taken, &item.name).map_err(Problem::Text)
    }
}

impl<'a> Machine<'a> {
    /// Ends the program if an operation uses bytes which are not known. MOVE of characters to
    /// characters does not use those it moves, but its subscripts. Of a receiver with a turn that is asked when it comes.
    pub(crate) fn check_known_in(&self, turns: Turns, moment: Moment) -> Result1<()> {
        if self.unknown.is_empty() {
            return Ok(());
        }
        let places = unknown::checked(turns.operation, &self.programs[self.current.program], turns.first, moment);
        self.check_known_places(&places, checks::passes_over(turns.operation, self.rules()))
    }

    /// Ends the program if some bytes of these places are not known. A place which cannot be found says nothing here: what uses it
    /// finds it again, and tells that.
    pub(crate) fn check_known(&self, places: &[&Place]) -> Result1<()> {
        self.check_known_places(places, true)
    }

    /// The same; without `passes_over` such a place ends the program ([`checks::passes_over`]).
    pub(crate) fn check_known_places(&self, places: &[&Place], passes_over: bool) -> Result1<()> {
        if self.unknown.is_empty() {
            return Ok(());
        }
        for p in places {
            if let Some(range) = self.range_to_look_at(p, passes_over)? {
                self.unknown.check(range, &p.name).map_err(Problem::Text)?;
            }
        }
        Ok(())
    }

    pub(crate) fn range_to_look_at(&self, place: &Place, passes_over: bool) -> Result1<Option<Range<usize>>> {
        match passes_over {
            true => self.range_if_there(place),
            false => self.range(place).map(Some),
        }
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
    /// condition, the arguments of a CALL and what GOBACK gives are checked where they are used, and so is the storage which
    /// EXEC CICS, EXEC DLI and XML PARSE read ([`unknown::end_places`]).
    pub(crate) fn check_known_at_end(&self, end: &End) -> Result1<()> {
        match end {
            // What goes back is looked at where a program gets it (`given_back`).
            End::Leave { .. } => Ok(()),
            _ => self.check_known_places(&unknown::end_places(end, &self.programs[self.current.program]), checks::end_passes_over(end)),
        }
    }
}
