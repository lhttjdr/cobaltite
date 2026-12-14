//! STRING, UNSTRING and INSPECT.

use cobaltite_ir::{Field, Operand, Phrase, Place, Region};
use cobaltite_runtime::text::{self, Delimiter};
use cobaltite_runtime::{figurative_bytes, move_to, national_figurative, Decimal, Figurative, Kind, Repr, SignPlace, Source};

use crate::{Machine, Outcome, Problem, Result1};

/// A character as these statements count them: a byte, or one of the two-byte
/// units of national items.
trait Character: Copy + PartialEq {
    const WIDTH: usize;
    fn read(bytes: &[u8]) -> Vec<Self>;
    fn write(text: &[Self]) -> Vec<u8>;
    fn figurative(f: &Figurative, length: usize) -> Result1<Vec<u8>>;
    fn source(bytes: &[u8]) -> Source<'_>;
}

impl Character for u8 {
    const WIDTH: usize = 1;

    fn read(bytes: &[u8]) -> Vec<u8> {
        bytes.to_vec()
    }

    fn write(text: &[u8]) -> Vec<u8> {
        text.to_vec()
    }

    fn figurative(f: &Figurative, length: usize) -> Result1<Vec<u8>> {
        Ok(figurative_bytes(f, length))
    }

    fn source(bytes: &[u8]) -> Source<'_> {
        Source::Text(bytes)
    }
}

impl Character for u16 {
    const WIDTH: usize = 2;

    fn read(bytes: &[u8]) -> Vec<u16> {
        bytes.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect()
    }

    fn write(text: &[u16]) -> Vec<u8> {
        text.iter().flat_map(|c| c.to_be_bytes()).collect()
    }

    fn figurative(f: &Figurative, length: usize) -> Result1<Vec<u8>> {
        Ok(national_figurative(f, 2 * length)?)
    }

    fn source(bytes: &[u8]) -> Source<'_> {
        Source::National(bytes)
    }
}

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

    /// The characters of an operand. `length` is for figurative constants.
    fn text_of<T: Character>(&self, operand: &Operand, length: usize) -> Result1<Vec<T>> {
        Ok(T::read(&match operand {
            Operand::Figurative(f) => T::figurative(f, length)?,
            _ => self.characters(operand, length)?,
        }))
    }

    pub(crate) fn string(&mut self, items: &[(Operand, Option<Operand>)], into: &Place, pointer: Option<&Place>) -> Result1<()> {
        match into.kind.is_national() {
            true => self.string_of::<u16>(items, into, pointer),
            false => self.string_of::<u8>(items, into, pointer),
        }
    }

    fn string_of<T: Character>(
        &mut self,
        items: &[(Operand, Option<Operand>)],
        into: &Place,
        pointer: Option<&Place>,
    ) -> Result1<()> {
        self.outcome = Outcome::Failed;
        let target = self.range(into)?;
        let Some(mut at) = self.start(pointer, target.len() / T::WIDTH)? else { return Ok(()) };
        self.outcome = Outcome::Succeeded;
        for (item, delimiter) in items {
            let all = self.text_of::<T>(item, 1)?;
            let part = match delimiter {
                Some(d) => text::before(&all, &self.text_of(d, 1)?).to_vec(),
                None => all,
            };
            let mut text = T::read(&self.memory[target.clone()]);
            let (next, fits) = text::append(&mut text, at, &part);
            self.memory[target.clone()].copy_from_slice(&T::write(&text));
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
        match from.kind.is_national() {
            true => self.unstring_of::<u16>(from, delimiters, into, pointer, tally),
            false => self.unstring_of::<u8>(from, delimiters, into, pointer, tally),
        }
    }

    fn unstring_of<T: Character>(
        &mut self,
        from: &Place,
        delimiters: &[(Operand, bool)],
        into: &[Field],
        pointer: Option<&Place>,
        tally: Option<&Place>,
    ) -> Result1<()> {
        self.outcome = Outcome::Failed;
        let text = T::read(&self.memory[self.range(from)?]);
        let Some(mut at) = self.start(pointer, text.len())? else { return Ok(()) };
        let delimiters = delimiters
            .iter()
            .map(|(d, all)| Ok(Delimiter { text: self.text_of::<T>(d, 1)?, all: *all }))
            .collect::<Result1<Vec<_>>>()?;
        let mut count = 0;
        for field in into {
            if at >= text.len() {
                break;
            }
            let piece = if delimiters.is_empty() {
                let end = text.len().min(at + self.capacity(&field.to, T::WIDTH)?);
                text::Piece { text: at..end, delimiter: None, next: end }
            } else {
                text::next_piece(&text, at, &delimiters)
            };
            at = piece.next;
            self.put_text(&field.to, &text[piece.text.clone()])?;
            if let Some(d) = &field.delimiter {
                self.put_text(d, piece.delimiter.map_or(&[][..], |i| &delimiters[i].text))?;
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
    fn capacity(&self, place: &Place, width: usize) -> Result1<usize> {
        let separate = |r| matches!(r, Repr::Zoned(p) | Repr::National(p) if matches!(p, SignPlace::Leading | SignPlace::Trailing));
        let has_sign = matches!(&*place.kind, Kind::Number(n) if n.signed && separate(n.repr));
        Ok(self.range(place)?.len() / width - has_sign as usize)
    }

    /// As with MOVE. If there is nothing the item becomes empty.
    fn put_text<T: Character>(&mut self, to: &Place, text: &[T]) -> Result1<()> {
        let text = &T::write(text)[..];
        let source = match &*to.kind {
            _ if !text.is_empty() => T::source(text),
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
    fn inspected<T: Character>(&self, operand: &Operand, length: usize) -> Result1<Vec<T>> {
        match operand {
            Operand::Item(p) if is_signed(p) => Ok(T::read(&Source::Item(&p.kind, &self.memory[self.range(p)?]).characters(0)?)),
            _ => self.text_of(operand, length),
        }
    }

    fn inspected_item<T: Character>(&self, item: &Place) -> Result1<Vec<T>> {
        match is_signed(item) {
            true => self.inspected(&Operand::Item(item.clone()), 1),
            false => Ok(T::read(&self.memory[self.range(item)?])),
        }
    }

    /// Puts them back, and the sign stays.
    fn put_inspected<T: Character>(&mut self, item: &Place, text: &[T]) -> Result1<()> {
        let text = &T::write(text)[..];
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

    fn region<T: Character>(&self, text: &[T], region: &Region) -> Result1<std::ops::Range<usize>> {
        let of = |o: &Option<Operand>| o.as_ref().map(|o| self.inspected(o, 1)).transpose();
        Ok(text::region(text, of(&region.before)?.as_deref(), of(&region.after)?.as_deref()))
    }

    fn phrase<T: Character>(&self, text: &[T], phrase: &Phrase) -> Result1<text::Phrase<T>> {
        let pattern = match &phrase.pattern {
            Some(p) => self.inspected(p, 1)?,
            None => Vec::new(),
        };
        Ok(text::Phrase { search: phrase.search, pattern, region: self.region(text, &phrase.region)? })
    }

    fn inspect<T: Character>(&self, text: &[T], phrases: &[text::Phrase<T>]) -> Vec<(usize, usize)> {
        match self.rules().inspects_by_phrase {
            true => text::inspect_by_phrase(text, phrases),
            false => text::inspect(text, phrases),
        }
    }

    pub(crate) fn tally(&mut self, item: &Place, phrases: &[(Phrase, Place)]) -> Result1<()> {
        match item.kind.is_national() {
            true => self.tally_in::<u16>(item, phrases),
            false => self.tally_in::<u8>(item, phrases),
        }
    }

    fn tally_in<T: Character>(&mut self, item: &Place, phrases: &[(Phrase, Place)]) -> Result1<()> {
        let text = self.inspected_item::<T>(item)?;
        let all = phrases.iter().map(|(p, _)| self.phrase(&text, p)).collect::<Result1<Vec<_>>>()?;
        let found = self.inspect(&text, &all);
        for (i, (_, counter)) in phrases.iter().enumerate() {
            let n = found.iter().filter(|f| f.0 == i).count();
            self.set_integer(counter, self.integer(counter)? + n as i128)?;
        }
        Ok(())
    }

    pub(crate) fn replace(&mut self, item: &Place, phrases: &[(Phrase, Operand)]) -> Result1<()> {
        match item.kind.is_national() {
            true => self.replace_in::<u16>(item, phrases),
            false => self.replace_in::<u8>(item, phrases),
        }
    }

    fn replace_in<T: Character>(&mut self, item: &Place, phrases: &[(Phrase, Operand)]) -> Result1<()> {
        let mut text = self.inspected_item::<T>(item)?;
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
        match item.kind.is_national() {
            true => self.convert_in::<u16>(item, from, to, region),
            false => self.convert_in::<u8>(item, from, to, region),
        }
    }

    fn convert_in<T: Character>(&mut self, item: &Place, from: &Operand, to: &Operand, region: &Region) -> Result1<()> {
        let mut text = self.inspected_item::<T>(item)?;
        let from = self.inspected::<T>(from, 1)?;
        let to = self.replacement(to, from.len())?;
        let part = self.region(&text, region)?;
        text::convert(&mut text[part], &from, &to);
        self.put_inspected(item, &text)
    }

    /// What has to be as long as what it is for.
    fn replacement<T: Character>(&self, by: &Operand, length: usize) -> Result1<Vec<T>> {
        let by = self.inspected::<T>(by, length)?;
        if by.len() != length {
            return Err(Problem::Text(format!("{length} characters cannot be replaced by {}", by.len())));
        }
        Ok(by)
    }
}

fn is_signed(place: &Place) -> bool {
    matches!(&*place.kind, Kind::Number(n) if n.signed)
}
