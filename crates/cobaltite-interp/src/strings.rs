//! STRING, UNSTRING and INSPECT.

use cobaltite_ir::{Field, Operand, Phrase, Place, Region};
use cobaltite_runtime::text::{self, Delimiter};
use cobaltite_runtime::{move_to, Decimal, Figurative, Kind, Repr, SignPlace, Source};

use crate::{Machine, Outcome, Problem, Result1};

impl Machine<'_> {
    pub(crate) fn integer(&self, place: &Place) -> Result1<i128> {
        Ok(self.number(place)?.to_integer().unwrap_or_default())
    }

    /// For what the program counts with, which has to be large enough.
    pub(crate) fn set_integer(&mut self, place: &Place, value: i128) -> Result1<()> {
        let range = self.range(place)?;
        match &*place.kind {
            Kind::Number(n) if n.put(&mut self.memory[range], Decimal::new(value, 0), false, true) => Ok(()),
            _ => Err(Problem::Text(format!("{} is too small for {value}", place.name))),
        }
    }

    /// The position, from 0, which a POINTER phrase gives. `None` if it is
    /// not within the text.
    fn start(&self, pointer: Option<&Place>, length: usize) -> Result1<Option<usize>> {
        let Some(p) = pointer else { return Ok(Some(0)) };
        let at = self.integer(p)? - 1;
        Ok(usize::try_from(at).ok().filter(|&at| at < length))
    }

    pub(crate) fn string(
        &mut self,
        items: &[(Operand, Option<Operand>)],
        into: &Place,
        pointer: Option<&Place>,
    ) -> Result1<()> {
        self.outcome = Outcome::Failed;
        let target = self.range(into)?;
        let Some(mut at) = self.start(pointer, target.len())? else { return Ok(()) };
        self.outcome = Outcome::Succeeded;
        for (item, delimiter) in items {
            let all = self.characters(item, 1)?;
            let part = match delimiter {
                Some(d) => text::before(&all, &self.characters(d, 1)?).to_vec(),
                None => all,
            };
            let (next, fits) = text::append(&mut self.memory[target.clone()], at, &part);
            at = next;
            if !fits {
                self.outcome = Outcome::Failed;
                break;
            }
        }
        match pointer {
            Some(p) => self.set_integer(p, at as i128 + 1),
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
        let text = self.memory[self.range(from)?].to_vec();
        let Some(mut at) = self.start(pointer, text.len())? else { return Ok(()) };
        let delimiters = delimiters
            .iter()
            .map(|(d, all)| Ok(Delimiter { text: self.characters(d, 1)?, all: *all }))
            .collect::<Result1<Vec<_>>>()?;
        let mut count = 0;
        for field in into {
            if at >= text.len() {
                break;
            }
            let piece = if delimiters.is_empty() {
                let end = text.len().min(at + self.capacity(&field.to)?);
                text::Piece { text: at..end, delimiter: None, next: end }
            } else {
                text::next_piece(&text, at, &delimiters)
            };
            at = piece.next;
            self.put_text(&field.to, &text[piece.text.clone()])?;
            if let Some(d) = &field.delimiter {
                self.put_text(d, piece.delimiter.map_or(&[], |i| &delimiters[i].text))?;
            }
            if let Some(c) = &field.count {
                self.set_integer(c, piece.text.len() as i128)?;
            }
            count += 1;
        }
        if at >= text.len() {
            self.outcome = Outcome::Succeeded;
        }
        if let Some(p) = pointer {
            self.set_integer(p, at as i128 + 1)?;
        }
        if let Some(t) = tally {
            self.set_integer(t, self.integer(t)? + count)?;
        }
        Ok(())
    }

    /// How many characters an item takes if there are no delimiters.
    fn capacity(&self, place: &Place) -> Result1<usize> {
        let separate = [Repr::Zoned(SignPlace::Leading), Repr::Zoned(SignPlace::Trailing)];
        let has_sign = matches!(&*place.kind, Kind::Number(n) if n.signed && separate.contains(&n.repr));
        Ok(self.range(place)?.len() - has_sign as usize)
    }

    /// As with MOVE. If there is nothing the item becomes empty.
    fn put_text(&mut self, to: &Place, text: &[u8]) -> Result1<()> {
        let source = match &*to.kind {
            _ if !text.is_empty() => Source::Text(text),
            Kind::Number(_) => Source::Figurative(&Figurative::Zero),
            _ => Source::Figurative(&Figurative::Space),
        };
        let range = self.range(to)?;
        move_to(&to.kind, &mut self.memory[range], source).map_err(|_| {
            Problem::Text(format!("{} cannot get {:?}, which is not a number", to.name, String::from_utf8_lossy(text)))
        })
    }

    // -- INSPECT -------------------------------------------------------------

    /// The characters of an operand, which are digits without a sign for a
    /// number.
    fn inspected(&self, operand: &Operand, length: usize) -> Result1<Vec<u8>> {
        match operand {
            Operand::Item(p) if is_signed(p) => Ok(Source::Item(&p.kind, &self.memory[self.range(p)?]).characters(0)?.into_owned()),
            _ => self.characters(operand, length),
        }
    }

    fn inspected_item(&self, item: &Place) -> Result1<Vec<u8>> {
        match is_signed(item) {
            true => self.inspected(&Operand::Item(item.clone()), 1),
            false => Ok(self.memory[self.range(item)?].to_vec()),
        }
    }

    /// Puts them back, and the sign stays.
    fn put_inspected(&mut self, item: &Place, text: &[u8]) -> Result1<()> {
        let range = self.range(item)?;
        match &*item.kind {
            Kind::Number(n) if n.signed => n.put_characters(&mut self.memory[range], text).map_err(|_| {
                Problem::Text(format!("{} has a sign, and can only get digits from INSPECT", item.name))
            }),
            _ => {
                self.memory[range].copy_from_slice(text);
                Ok(())
            }
        }
    }

    fn region(&self, text: &[u8], region: &Region) -> Result1<std::ops::Range<usize>> {
        let of = |o: &Option<Operand>| o.as_ref().map(|o| self.inspected(o, 1)).transpose();
        Ok(text::region(text, of(&region.before)?.as_deref(), of(&region.after)?.as_deref()))
    }

    fn phrase(&self, text: &[u8], phrase: &Phrase) -> Result1<text::Phrase> {
        let pattern = match &phrase.pattern {
            Some(p) => self.inspected(p, 1)?,
            None => Vec::new(),
        };
        Ok(text::Phrase { search: phrase.search, pattern, region: self.region(text, &phrase.region)? })
    }

    fn inspect(&self, text: &[u8], phrases: &[text::Phrase]) -> Vec<(usize, usize)> {
        match self.rules().inspects_by_phrase {
            true => text::inspect_by_phrase(text, phrases),
            false => text::inspect(text, phrases),
        }
    }

    pub(crate) fn tally(&mut self, item: &Place, phrases: &[(Phrase, Place)]) -> Result1<()> {
        let text = self.inspected_item(item)?;
        let all = phrases.iter().map(|(p, _)| self.phrase(&text, p)).collect::<Result1<Vec<_>>>()?;
        let found = self.inspect(&text, &all);
        for (i, (_, counter)) in phrases.iter().enumerate() {
            let n = found.iter().filter(|f| f.0 == i).count();
            self.set_integer(counter, self.integer(counter)? + n as i128)?;
        }
        Ok(())
    }

    pub(crate) fn replace(&mut self, item: &Place, phrases: &[(Phrase, Operand)]) -> Result1<()> {
        let mut text = self.inspected_item(item)?;
        let (mut all, mut by) = (Vec::new(), Vec::new());
        for (p, new) in phrases {
            let p = self.phrase(&text, p)?;
            by.push(self.replacement(new, p.pattern.len().max(1))?);
            all.push(p);
        }
        for (i, at) in self.inspect(&text, &all) {
            text[at..at + by[i].len()].copy_from_slice(&by[i]);
        }
        self.put_inspected(item, &text)
    }

    pub(crate) fn convert(&mut self, item: &Place, from: &Operand, to: &Operand, region: &Region) -> Result1<()> {
        let mut text = self.inspected_item(item)?;
        let from = self.inspected(from, 1)?;
        let to = self.replacement(to, from.len())?;
        let part = self.region(&text, region)?;
        text::convert(&mut text[part], &from, &to);
        self.put_inspected(item, &text)
    }

    /// What has to be as long as what it is for.
    fn replacement(&self, by: &Operand, length: usize) -> Result1<Vec<u8>> {
        let by = self.inspected(by, length)?;
        if by.len() != length {
            return Err(Problem::Text(format!("{length} characters cannot be replaced by {}", by.len())));
        }
        Ok(by)
    }
}

fn is_signed(place: &Place) -> bool {
    matches!(&*place.kind, Kind::Number(n) if n.signed)
}
