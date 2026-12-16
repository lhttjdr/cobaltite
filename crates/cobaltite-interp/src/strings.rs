//! STRING, UNSTRING and INSPECT, step by step as in `cobaltite_runtime::strings`, which compiled
//! programs share. Each item is found when the statement comes to it.

use cobaltite_ir::{unknown, Field, Operand, Phrase, Place, Region};
use cobaltite_runtime::statements;
use cobaltite_runtime::strings::{self, Inspecting, Stringing, Unstringing};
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
        let national = into.kind.is_national();
        let target = self.range(into)?;
        let Some(mut s) = Stringing::start(national, target.len(), self.pointer(pointer)?) else { return Ok(()) };
        self.outcome = Outcome::Succeeded;
        for (item, delimiter) in items {
            let all = self.text_of(item, national, 1)?;
            let delimiter = delimiter.as_ref().map(|d| self.text_of(d, national, 1)).transpose()?;
            // What is not known of the characters it moves, which `check_known_in` let it move.
            let taken = match item {
                Operand::Item(p) if !self.unknown.is_empty() && unknown::moves_characters(p, into) => self.unknown.taken(&self.range(p)?),
                _ => Vec::new(),
            };
            // Where the delimiter is has to be known: it is before the first byte which is not.
            if let (Some(d), Some((first, why)), Operand::Item(p)) = (&delimiter, taken.first(), item) {
                let known = &all[..first.start];
                if cobaltite_runtime::text::before(known, d).len() == known.len() {
                    return Err(Problem::Text(cobaltite_runtime::unknown::text(&p.name, why)));
                }
            }
            let at = s.at;
            let fits = s.item(&mut self.memory[target.clone()], &all, delimiter.as_deref());
            let width = if national { 2 } else { 1 };
            let written = target.start + at * width..target.start + s.at * width;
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
        from: &Place,
        delimiters: &[(Operand, bool)],
        into: &[Field],
        pointer: Option<&Place>,
        tally: Option<&Place>,
    ) -> Result1<()> {
        self.outcome = Outcome::Failed;
        let national = from.kind.is_national();
        let text = self.memory[self.range(from)?].to_vec();
        let Some(mut u) = Unstringing::start(national, &text, self.pointer(pointer)?) else { return Ok(()) };
        for (d, all) in delimiters {
            u.delimiter(self.text_of(d, national, 1)?, *all);
        }
        for field in into {
            if !u.has_more() {
                break;
            }
            let range = self.range(&field.to)?;
            u.take(&field.to.kind, &mut self.memory[range], &field.to.name)?;
            if let Some(d) = &field.delimiter {
                let range = self.range(d)?;
                u.delimiter_in(&d.kind, &mut self.memory[range], &d.name)?;
            }
            if let Some(c) = &field.count {
                let range = self.range(c)?;
                u.count_in(&c.kind, &mut self.memory[range], &c.name)?;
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
        Ok(Inspecting::start(&item.kind, &self.memory[self.range(item)?], item.kind.is_national())?)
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
        i.search(self.rules().inspects_by_phrase);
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
        i.search(self.rules().inspects_by_phrase);
        i.replace();
        self.put_inspected(item, &i)
    }

    pub(crate) fn convert(&mut self, item: &Place, from: &Operand, to: &Operand, region: &Region) -> Result1<()> {
        let mut i = self.inspecting(item)?;
        let from = self.inspected(from, i.is_national(), 1)?;
        let length = from.len();
        i.convert_from(from);
        let to = self.inspected(to, i.is_national(), length)?;
        i.convert_to(to)?;
        self.region(&mut i, region)?;
        i.convert();
        self.put_inspected(item, &i)
    }
}
