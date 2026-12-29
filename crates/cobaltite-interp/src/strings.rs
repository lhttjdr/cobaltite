//! STRING, UNSTRING and INSPECT, step by step as in `cobaltite_runtime::strings`, which compiled
//! programs share. Each item is found when the statement comes to it.

use std::cell::Cell;

use cobaltite_ir::{unknown, Field, Operand, Phrase, Place, Region};
use cobaltite_runtime::statements;
use cobaltite_runtime::strings::{self, Inspecting, Stringing, Unstringing};
use cobaltite_runtime::unknown::Symbol;
use cobaltite_runtime::{Kind, Source};

use crate::{Machine, Outcome, Problem, Result1};

impl Machine<'_> {
    pub(crate) fn integer(&self, place: &Place) -> Result1<i128> {
        statements::integer_of(&place.kind, &self.memory[self.range(place)?], &place.name).map_err(Problem::Text)
    }

    /// For what the program counts with, which has to be large enough.
    pub(crate) fn set_integer(&mut self, place: &Place, value: i128) -> Result1<()> {
        let range = self.range(place)?;
        self.defines(&range);
        statements::put_integer(&place.kind, &mut self.memory[range], value, &place.name).map_err(Problem::Text)
    }

    fn pointer(&self, pointer: Option<&Place>) -> Result1<Option<i128>> {
        pointer.map(|p| self.integer(p)).transpose()
    }

    /// The characters of an operand. `length` is for figurative constants.
    fn text_of(&self, operand: &Operand, national: bool, length: usize) -> Result1<Vec<u16>> {
        match operand {
            Operand::Figurative(f) => Ok(strings::characters(Source::Figurative(f), national, length)?),
            _ => Ok(strings::read(&self.characters(operand, length)?, national)),
        }
    }

    pub(crate) fn string(&mut self, items: &[(Operand, Option<Operand>)], into: &Place, pointer: Option<&Place>) -> Result1<()> {
        self.outcome = Outcome::Failed;
        let national = into.kind.is_wide();
        let target = self.range(into)?;
        let Some(mut s) = Stringing::start(national, target.len(), self.pointer(pointer)?) else { return Ok(()) };
        self.outcome = Outcome::Succeeded;
        for (item, delimiter) in items {
            let all = self.text_of(item, national, 1)?;
            let delimiter = delimiter.as_ref().map(|d| self.text_of(d, national, 1)).transpose()?;
            // What is not known of the characters it moves, which `check_known_in` let it move.
            let (taken, name) = match item {
                Operand::Item(p) if !self.unknown.is_empty() && unknown::moves_characters(p, into) => (self.unknown.taken(&self.range(p)?), p.name.as_str()),
                Operand::Function(f) if !national => (self.unknown_of_function(f)?, "the result of the function"),
                _ => (Vec::new(), ""),
            };
            // Where the delimiter is has to be known, whatever the characters which are not.
            if let (Some(d), Some((_, why))) = (&delimiter, taken.first()) {
                let seen = Cell::new(false);
                let unknown: Vec<_> = taken.iter().map(|(r, why)| (r.clone(), why.as_str())).collect();
                let text = Symbol::text(&all, &cobaltite_runtime::unknown::positions(&unknown, all.len()), &seen);
                cobaltite_runtime::text::before(&text, &Symbol::known(d, &seen));
                if seen.get() {
                    return Err(Problem::Text(cobaltite_runtime::unknown::text(name, why)));
                }
            }
            let at = s.at;
            let fits = s.item(self.memory.part(target.clone()), &all, delimiter.as_deref());
            let width = if national { 2 } else { 1 };
            let written = target.start + at * width..target.start + s.at * width;
            self.memory.wrote(written.clone());
            if !self.unknown.is_empty() {
                self.unknown.put(&taken, written);
            }
            if !fits {
                self.outcome = Outcome::Failed;
                break;
            }
        }
        match pointer {
            Some(p) => self.set_integer(p, s.pointer()),
            None => Ok(()),
        }
    }

    pub(crate) fn unstring(
        &mut self,
        from: &Operand,
        delimiters: &[(Operand, bool)],
        into: &[Field],
        pointer: Option<&Place>,
        tally: Option<&Place>,
    ) -> Result1<()> {
        self.outcome = Outcome::Failed;
        let item = match from {
            Operand::Item(p) => Some(p),
            _ => None,
        };
        let national = item.map_or(from.is_national(), |p| p.kind.is_wide());
        let text = self.characters(from, 0)?;
        let Some(mut u) = Unstringing::start(national, &text, self.pointer(pointer)?) else { return Ok(()) };
        for (d, all) in delimiters {
            u.delimiter(self.text_of(d, national, 1)?, *all);
        }
        // What is not known of the characters, which `check_known_in` let it take apart: where
        // each piece ends has to be known, and the pieces move it on into characters.
        // All of the arguments of a function are known then.
        let source = item.map(|p| self.range(p)).transpose()?;
        let unknown = item.map(|p| self.unknown_positions(p)).transpose()?.flatten();
        let name = item.map_or("the result of the function", |p| p.name.as_str());
        for field in into {
            if !u.has_more() {
                break;
            }
            if let Some((positions, why)) = &unknown {
                if !u.next_is_known(positions) {
                    return Err(Problem::Text(cobaltite_runtime::unknown::text(name, why)));
                }
            }
            let range = self.range(&field.to)?;
            // That what is not known goes into a number is told before what it is not.
            let took = u.take(&field.to.kind, &mut self.memory[range.clone()], &field.to.name);
            if !self.unknown.is_empty() {
                let piece = u.piece().expect("a piece was taken");
                let taken = source.as_ref().map_or(Vec::new(), |s| self.unknown.taken(&(s.start + piece.start..s.start + piece.end)));
                if !taken.is_empty() && !item.is_some_and(|p| unknown::moves_characters(p, &field.to)) {
                    return Err(Problem::Text(cobaltite_runtime::unknown::text(name, &taken[0].1)));
                }
                took?;
                self.unknown.put(&taken, range.clone());
            } else {
                took?;
            }
            self.undefined.defines(range);
            if let Some(d) = &field.delimiter {
                let range = self.range(d)?;
                u.delimiter_in(&d.kind, &mut self.memory[range.clone()], &d.name)?;
                self.defines(&range);
            }
            if let Some(c) = &field.count {
                let range = self.range(c)?;
                u.count_in(&c.kind, &mut self.memory[range.clone()], &c.name)?;
                self.defines(&range);
            }
        }
        if u.is_done() {
            self.outcome = Outcome::Succeeded;
        }
        if let Some(p) = pointer {
            self.set_integer(p, u.pointer())?;
        }
        if let Some(t) = tally {
            self.set_integer(t, self.integer(t)? + u.count())?;
        }
        Ok(())
    }

    // -- INSPECT -------------------------------------------------------------

    /// The characters of an operand, which are digits without a sign for a
    /// number with one.
    fn inspected(&self, operand: &Operand, national: bool, length: usize) -> Result1<Vec<u16>> {
        match operand {
            Operand::Item(p) if matches!(&*p.kind, Kind::Number(n) if n.signed) => {
                Ok(strings::inspected(Source::Item(&p.kind, &self.memory[self.range(p)?]), national, length)?)
            }
            _ => self.text_of(operand, national, length),
        }
    }

    fn inspecting(&self, item: &Place) -> Result1<Inspecting> {
        Ok(Inspecting::start(&item.kind, &self.memory[self.range(item)?], item.kind.is_wide())?)
    }

    fn region(&self, i: &mut Inspecting, region: &Region) -> Result1<()> {
        let national = i.is_national();
        i.before = region.before.as_ref().map(|o| self.inspected(o, national, 1)).transpose()?;
        i.after = region.after.as_ref().map(|o| self.inspected(o, national, 1)).transpose()?;
        Ok(())
    }

    fn phrase(&self, i: &mut Inspecting, phrase: &Phrase) -> Result1<()> {
        i.pattern = phrase.pattern.as_ref().map(|p| self.inspected(p, i.is_national(), 1)).transpose()?;
        self.region(i, &phrase.region)?;
        i.phrase(phrase.search);
        Ok(())
    }

    fn put_inspected(&mut self, item: &Place, i: &Inspecting) -> Result1<()> {
        let range = self.range(item)?;
        Ok(i.put(&item.kind, &mut self.memory[range], &item.name)?)
    }

    pub(crate) fn tally(&mut self, item: &Place, phrases: &[(Phrase, Place)]) -> Result1<()> {
        let mut i = self.inspecting(item)?;
        for (p, _) in phrases {
            self.phrase(&mut i, p)?;
        }
        // A count is only known if it is the same whatever the characters which are not known.
        let by_phrase = self.rules().inspects_by_phrase;
        if let Some((positions, why)) = self.unknown_positions(item)? {
            if !i.finds_the_same(&positions, by_phrase) {
                return Err(Problem::Text(cobaltite_runtime::unknown::text(&item.name, &why)));
            }
        }
        i.search(by_phrase);
        for (n, (_, counter)) in phrases.iter().enumerate() {
            self.set_integer(counter, self.integer(counter)? + i.tallied(n))?;
        }
        Ok(())
    }

    pub(crate) fn replace(&mut self, item: &Place, phrases: &[(Phrase, Operand)]) -> Result1<()> {
        let mut i = self.inspecting(item)?;
        for (p, by) in phrases {
            self.phrase(&mut i, p)?;
            let by = self.inspected(by, i.is_national(), i.replaced_length())?;
            i.replacement(by)?;
        }
        // What it finds has to be the same whatever the characters which are not known; then
        // what it replaces is known. If each character is replaced by what it is, those which are
        // not known stay so, and only where the phrases look has to be known.
        let by_phrase = self.rules().inspects_by_phrase;
        let unknown = self.unknown_positions(item)?;
        let all_found = match &unknown {
            Some((positions, why)) if !i.finds_the_same(positions, by_phrase) => {
                if !i.replaces_by_position() || !i.regions_are_known(positions) {
                    return Err(Problem::Text(cobaltite_runtime::unknown::text(&item.name, why)));
                }
                false
            }
            _ => true,
        };
        i.search(by_phrase);
        i.replace();
        self.put_inspected(item, &i)?;
        if unknown.is_some() && all_found {
            let start = self.range(item)?.start;
            for r in i.replaced() {
                self.unknown.knows(start + r.start..start + r.end);
            }
        }
        Ok(())
    }

    pub(crate) fn convert(&mut self, item: &Place, from: &Operand, to: &Operand, region: &Region) -> Result1<()> {
        let mut i = self.inspecting(item)?;
        let from = self.inspected(from, i.is_national(), 1)?;
        let length = from.len();
        i.convert_from(from);
        let to = self.inspected(to, i.is_national(), length)?;
        i.convert_to(to)?;
        self.region(&mut i, region)?;
        // Each character becomes what it is converted to, so those which are not known stay so;
        // only where it converts has to be known.
        if let Some((positions, why)) = self.unknown_positions(item)? {
            if !i.region_is_known(&positions) {
                return Err(Problem::Text(cobaltite_runtime::unknown::text(&item.name, &why)));
            }
        }
        i.convert();
        self.put_inspected(item, &i)
    }

    /// Of an item of characters some of which are not known, which they are, and why the first
    /// is not. `None` if all are known, or if it is not of characters: `check_known_in` lets
    /// only those be used.
    fn unknown_positions(&self, item: &Place) -> Result1<Option<(Vec<bool>, String)>> {
        if self.unknown.is_empty() || !matches!(*item.kind, Kind::Text) {
            return Ok(None);
        }
        let range = self.range(item)?;
        let within = self.unknown.within(&range);
        let Some((_, why)) = within.first() else { return Ok(None) };
        let why = why.to_string();
        Ok(Some((cobaltite_runtime::unknown::positions(&within, range.len()), why)))
    }
}
