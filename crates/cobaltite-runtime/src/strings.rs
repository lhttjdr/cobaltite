//! What STRING, UNSTRING and INSPECT do, step by step, shared by the interpreter
//! (`cobaltite-interp`) and compiled programs (`cobaltite-native`).
//!
//! The caller finds each item when the statement comes to it, and gives its bytes to the next
//! step: so items are found in the same order by both, also those whose subscripts depend on
//! what the statement stored before. Characters are kept as `u16`: a byte each, or one of the
//! two-byte units of national items, as the item which the statement is about has them.

use std::cell::Cell;
use std::ops::Range;

use crate::statements::{put_integer, Wrong};
use crate::unknown::Symbol;
use crate::text::{self, Delimiter, Search};
use crate::{figurative_bytes, move_to, national_figurative, Figurative, Kind, Repr, SignPlace, Source};

/// The characters of bytes.
pub fn read(bytes: &[u8], national: bool) -> Vec<u16> {
    match national {
        true => bytes.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect(),
        false => bytes.iter().map(|&b| b as u16).collect(),
    }
}

/// The bytes of characters.
pub fn write(text: &[u16], national: bool) -> Vec<u8> {
    match national {
        true => text.iter().flat_map(|c| c.to_be_bytes()).collect(),
        false => text.iter().map(|&c| c as u8).collect(),
    }
}

fn width(national: bool) -> usize {
    if national { 2 } else { 1 }
}

/// The characters of an operand. `length` is for figurative constants. A number has the bytes
/// it is stored with.
pub fn characters(source: Source, national: bool, length: usize) -> Result<Vec<u16>, Wrong> {
    Ok(read(
        &match source {
            Source::Figurative(f) if national => national_figurative(f, 2 * length)?,
            Source::Figurative(f) => figurative_bytes(f, length),
            Source::Item(_, bytes) | Source::Text(bytes) | Source::National(bytes) => bytes.to_vec(),
            Source::Literal(..) => unreachable!("only those in quotes have characters"),
        },
        national,
    ))
}

fn is_signed(kind: &Kind) -> bool {
    matches!(kind, Kind::Number(n) if n.signed)
}

/// The characters of an operand of INSPECT, which are digits without a sign for a number with
/// one.
pub fn inspected(source: Source, national: bool, length: usize) -> Result<Vec<u16>, Wrong> {
    match source {
        Source::Item(kind, _) if is_signed(kind) => Ok(read(&source.characters(0)?, national)),
        _ => characters(source, national, length),
    }
}

/// The value of POINTER, as a position from 0, if it is within `length` characters.
fn start(pointer: Option<i128>, length: usize) -> Option<usize> {
    let Some(p) = pointer else { return Some(0) };
    usize::try_from(p - 1).ok().filter(|&at| at < length)
}

// -- STRING -------------------------------------------------------------------

/// A STRING which goes on.
#[derive(Debug)]
pub struct Stringing {
    national: bool,
    /// The next position in the target.
    pub at: usize,
}

impl Stringing {
    pub fn national(&self) -> bool {
        self.national
    }

    /// With the target of `length` bytes, and the value of POINTER. `None` if that is not within
    /// the target: there is an overflow then, and nothing changes.
    pub fn start(national: bool, length: usize, pointer: Option<i128>) -> Option<Stringing> {
        start(pointer, length / width(national)).map(|at| Stringing { national, at })
    }

    /// Adds an item, up to its delimiter if there is one. Gives whether all of it fitted; if not,
    /// there is an overflow, and the statement ends.
    pub fn item(&mut self, target: &mut [u8], item: &[u16], delimiter: Option<&[u16]>) -> bool {
        let part = match delimiter {
            Some(d) => text::before(item, d),
            None => item,
        };
        let mut text = read(target, self.national);
        let (next, fits) = text::append(&mut text, self.at, part);
        target.copy_from_slice(&write(&text, self.national));
        self.at = next;
        fits
    }

    /// For POINTER at the end.
    pub fn pointer(&self) -> i128 {
        self.at as i128 + 1
    }

    /// How many characters behind the start `item` of an item what it adds is put, if it is behind it, into the target which starts at `target`.
    pub fn behind(&self, item: usize, target: usize) -> Option<usize> {
        let width = width(self.national);
        let to = target + self.at * width;
        (to > item && (to - item) % width == 0).then(|| (to - item) / width)
    }

    /// [MF] What an item adds, up to its delimiter, which is a part of the target itself: characters go "one at a time" (HRLHLHPDFC07),
    /// so where they go to starts within them, those which were moved are moved again. `item` is where it starts, and `target` where that is.
    /// Also gives whether it does not matter when the delimiter is looked for: in the characters as they were (this is what is
    /// given), or in those which are there when their turn comes, the point URR068.
    pub fn one_by_one(&self, all: &[u16], delimiter: Option<&[u16]>, item: usize, target: Range<usize>) -> (Vec<u16>, bool) {
        let mut part = delimiter.map_or(all, |d| text::before(all, d)).to_vec();
        let Some(distance) = self.behind(item, target.start) else { return (part, true) };
        (distance..part.len()).for_each(|i| part[i] = part[i - distance]);
        // More than one behind the room is an overflow like any other.
        let room = (target.len() / width(self.national)).saturating_sub(self.at);
        let is_same = delimiter.is_none_or(|d| {
            let (mut now, mut i) = (all.to_vec(), 0);
            while i < now.len() && !now[i..].starts_with(d) {
                if i < room && i + distance < now.len() {
                    now[i + distance] = now[i];
                }
                i += 1;
            }
            i.min(room + 1) == part.len().min(room + 1)
        });
        (part, is_same)
    }
}

// -- UNSTRING -----------------------------------------------------------------

/// An UNSTRING which goes on.
#[derive(Debug)]
pub struct Unstringing {
    national: bool,
    text: Vec<u16>,
    at: usize,
    delimiters: Vec<Delimiter<u16>>,
    /// The fields which got something.
    count: i128,
    /// The last one which was taken.
    piece: Option<text::Piece>,
}

impl Unstringing {
    pub fn national(&self) -> bool {
        self.national
    }

    /// Of these bytes, from POINTER. `None` if that is not within them: there is an overflow
    /// then, and nothing changes.
    pub fn start(national: bool, from: &[u8], pointer: Option<i128>) -> Option<Unstringing> {
        let text = read(from, national);
        let at = start(pointer, text.len())?;
        Some(Unstringing { national, text, at, delimiters: Vec::new(), count: 0, piece: None })
    }

    /// [GC] Before the next field: the sender is what it is now, as cobc 3.2 reads it again for each, and the delimiters too, which
    /// are given again after this.
    pub fn read_again(&mut self, from: &[u8]) {
        self.text = read(from, self.national);
        self.delimiters.clear();
    }

    /// A delimiter, with ALL or not.
    pub fn delimiter(&mut self, text: Vec<u16>, all: bool) {
        self.delimiters.push(Delimiter { text, all });
    }

    /// Whether the next piece is the same whatever the characters at the positions which
    /// `unknown` has are: those are not known.
    pub fn next_is_known(&self, unknown: &[bool]) -> bool {
        if self.delimiters.is_empty() {
            return true;
        }
        let seen = Cell::new(false);
        let text = Symbol::text(&self.text, unknown, &seen);
        let delimiters: Vec<_> = self.delimiters.iter().map(|d| Delimiter { text: Symbol::known(&d.text, &seen), all: d.all }).collect();
        text::next_piece(&text, self.at, &delimiters);
        !seen.get()
    }

    /// The characters of the last piece which was taken.
    pub fn piece(&self) -> Option<Range<usize>> {
        self.piece.as_ref().map(|p| p.text.clone())
    }

    /// Whether there is something left for the next field.
    pub fn has_more(&self) -> bool {
        self.at < self.text.len()
    }

    /// Takes the next piece for a field, and puts it there. Without delimiters it is as many
    /// characters as the field has.
    pub fn take(&mut self, kind: &Kind, to: &mut [u8], name: &str) -> Result<(), Wrong> {
        let piece = if self.delimiters.is_empty() {
            let end = self.text.len().min(self.at + capacity(kind, to.len(), width(self.national)));
            text::Piece { text: self.at..end, delimiter: None, next: end }
        } else {
            text::next_piece(&self.text, self.at, &self.delimiters)
        };
        self.at = piece.next;
        let range = piece.text.clone();
        self.piece = Some(piece);
        self.count += 1;
        put_text(kind, to, &self.text[range], self.national, name)
    }

    /// DELIMITER IN of the field: the delimiter which ended its piece.
    pub fn delimiter_in(&self, kind: &Kind, to: &mut [u8], name: &str) -> Result<(), Wrong> {
        let piece = self.piece.as_ref().expect("a piece was taken");
        let text = piece.delimiter.map_or(&[][..], |i| &self.delimiters[i].text[..]);
        put_text(kind, to, text, self.national, name)
    }

    /// COUNT IN of the field: how many characters its piece has.
    pub fn count_in(&self, kind: &Kind, to: &mut [u8], name: &str) -> Result<(), Wrong> {
        let piece = self.piece.as_ref().expect("a piece was taken");
        Ok(put_integer(kind, to, piece.text.len() as i128, name)?)
    }

    /// Whether all was taken, which it has to be for there not to be an overflow.
    pub fn is_done(&self) -> bool {
        !self.has_more()
    }

    /// For POINTER at the end.
    pub fn pointer(&self) -> i128 {
        self.at as i128 + 1
    }

    /// How many fields got something, for TALLYING.
    pub fn count(&self) -> i128 {
        self.count
    }
}

/// How many characters an item takes if there are no delimiters.
fn capacity(kind: &Kind, length: usize, width: usize) -> usize {
    let separate = |r| matches!(r, Repr::Zoned(p) | Repr::National(p) if matches!(p, SignPlace::Leading | SignPlace::Trailing));
    let has_sign = matches!(kind, Kind::Number(n) if n.signed && separate(n.repr));
    length / width - has_sign as usize
}

/// As with MOVE. If there is nothing the item becomes empty.
fn put_text(kind: &Kind, to: &mut [u8], text: &[u16], national: bool, name: &str) -> Result<(), Wrong> {
    if matches!(kind, Kind::ExternalFloat(_)) {
        return Err(Wrong::Text(format!("not yet: UNSTRING with the external floating-point item {name}: no Micro Focus page tells it")));
    }
    let text = &write(text, national)[..];
    let source = match kind {
        _ if !text.is_empty() && national => Source::National(text),
        _ if !text.is_empty() => Source::Text(text),
        Kind::Number(_) | Kind::Floating(_) => Source::Figurative(&Figurative::Zero),
        k if k.numeric_editing().is_some() => Source::Figurative(&Figurative::Zero),
        _ => Source::Figurative(&Figurative::Space),
    };
    // [GC] Of anything but digits cobc 3.2 makes another number in floating point: "-3.4" is 13444 (measured).
    if matches!(kind, Kind::Floating(_)) && !text.iter().all(|b| crate::charset::local(b'0') <= *b && *b <= crate::charset::local(b'9')) {
        return Err(Wrong::Text(format!("not supported: UNSTRING of {:?} into {name}, which is in floating point and gets digits only", String::from_utf8_lossy(text))));
    }
    move_to(kind, to, source).map_err(|fault| match fault {
        crate::Fault::NotMoved => Wrong::Text(crate::characters_moved::NOT_MOVED.to_string()),
        // [MF] Error 163 (emrunt), as in a MOVE of these characters. Other faults, as those of NCHAR and bit items, are refusals.
        crate::Fault::NotNumeric => Wrong::Text(crate::statements::cannot_get(name, text)),
        _ => Wrong::Text(format!("{name} cannot get {:?}, which is not a number", String::from_utf8_lossy(text))),
    })
}

// -- INSPECT ------------------------------------------------------------------

/// An INSPECT which goes on: its phrases are added one by one, each with the operands which the
/// caller found for it before.
#[derive(Debug)]
pub struct Inspecting {
    national: bool,
    text: Vec<u16>,
    phrases: Vec<text::Phrase<u16>>,
    /// Of REPLACING, for each phrase.
    by: Vec<Vec<u16>>,
    /// The characters of the operands of the next phrase: its pattern, BEFORE and AFTER.
    pub pattern: Option<Vec<u16>>,
    pub before: Option<Vec<u16>>,
    pub after: Option<Vec<u16>>,
    /// Of CONVERTING.
    from: Vec<u16>,
    to: Vec<u16>,
    /// Where each phrase found something.
    found: Vec<(usize, usize)>,
    /// BEFORE and AFTER of each phrase, as they were given.
    bounds: Vec<(Option<Vec<u16>>, Option<Vec<u16>>)>,
}

impl Inspecting {
    /// Of an item: its characters, which are digits without the sign for a number with one.
    pub fn start(kind: &Kind, bytes: &[u8], national: bool) -> Result<Inspecting, Wrong> {
        let text = match is_signed(kind) {
            true => inspected(Source::Item(kind, bytes), national, 1)?,
            false => read(bytes, national),
        };
        Ok(Inspecting::of_characters(text, national))
    }

    /// Of characters which are no item, as those which a function gives, for TALLYING.
    pub fn of_characters(text: Vec<u16>, national: bool) -> Inspecting {
        Inspecting { national, text, phrases: Vec::new(), by: Vec::new(), pattern: None, before: None, after: None, from: Vec::new(), to: Vec::new(), found: Vec::new(), bounds: Vec::new() }
    }

    pub fn is_national(&self) -> bool {
        self.national
    }

    fn region(&mut self) -> Range<usize> {
        let (before, after) = (self.before.take(), self.after.take());
        let region = text::region(&self.text, before.as_deref(), after.as_deref());
        self.bounds.push((before, after));
        region
    }

    /// The regions of the phrases, with the characters which `text` does not know.
    fn regions<'a>(&self, text: &[Symbol<'a>], seen: &'a Cell<bool>) -> Vec<Range<usize>> {
        let known = |t: &Option<Vec<u16>>| t.as_ref().map(|t| Symbol::known(t, seen));
        self.bounds.iter().map(|(b, a)| text::region(text, known(b).as_deref(), known(a).as_deref())).collect()
    }

    /// Whether the regions of the phrases are the same whatever the characters at the positions
    /// which `unknown` has are: those are not known.
    pub fn regions_are_known(&self, unknown: &[bool]) -> bool {
        let seen = Cell::new(false);
        self.regions(&Symbol::text(&self.text, unknown, &seen), &seen);
        !seen.get()
    }

    /// Whether the region of the BEFORE and AFTER which were given last, as for CONVERTING, is
    /// the same whatever the characters at the positions which `unknown` has are: those are not
    /// known.
    pub fn region_is_known(&self, unknown: &[bool]) -> bool {
        let seen = Cell::new(false);
        let text = Symbol::text(&self.text, unknown, &seen);
        let known = |t: &Option<Vec<u16>>| t.as_ref().map(|t| Symbol::known(t, &seen));
        text::region(&text, known(&self.before).as_deref(), known(&self.after).as_deref());
        !seen.get()
    }

    /// Whether what the phrases find is the same whatever the characters at the positions which
    /// `unknown` has are, as [`Inspecting::search`] finds it.
    pub fn finds_the_same(&self, unknown: &[bool], by_phrase: bool) -> bool {
        let seen = Cell::new(false);
        let text = Symbol::text(&self.text, unknown, &seen);
        let regions = self.regions(&text, &seen);
        let phrases: Vec<_> = self
            .phrases
            .iter()
            .zip(regions)
            .map(|(p, region)| text::Phrase { search: p.search, pattern: Symbol::known(&p.pattern, &seen), region })
            .collect();
        match by_phrase {
            true => text::inspect_by_phrase(&text, &phrases),
            false => text::inspect(&text, &phrases),
        };
        !seen.get()
    }

    /// Whether each character is replaced by what it is, not by those around it: each phrase is
    /// CHARACTERS or ALL of one character.
    pub fn replaces_by_position(&self) -> bool {
        self.phrases.iter().all(|p| p.search == Search::Characters || p.search == Search::All && p.pattern.len() <= 1)
    }

    /// The characters which REPLACING replaced, after [`Inspecting::search`].
    pub fn replaced(&self) -> Vec<Range<usize>> {
        self.found.iter().map(|&(i, at)| at..at + self.by[i].len()).collect()
    }

    /// A phrase with the operands which were given: the pattern, if it is not CHARACTERS, then
    /// BEFORE and AFTER.
    pub fn phrase(&mut self, search: Search) {
        let pattern = self.pattern.take().unwrap_or_default();
        let region = self.region();
        self.phrases.push(text::Phrase { search, pattern, region });
    }

    /// How many characters REPLACING puts for the last phrase.
    pub fn replaced_length(&self) -> usize {
        self.phrases.last().expect("comes after the phrase").pattern.len().max(1)
    }

    /// What REPLACING puts for the last phrase, which has to be as long as what it replaces.
    pub fn replacement(&mut self, by: Vec<u16>) -> Result<(), Wrong> {
        let length = self.replaced_length();
        self.by.push(replacement(by, length)?);
        Ok(())
    }

    /// Finds what the phrases are for, one by one if `by_phrase` (see `run.inspect` in
    /// `cobaltite-rules`), or else at each position all phrases.
    pub fn search(&mut self, by_phrase: bool) {
        self.found = match by_phrase {
            true => text::inspect_by_phrase(&self.text, &self.phrases),
            false => text::inspect(&self.text, &self.phrases),
        };
    }

    /// How much phrase `i` of TALLYING found.
    pub fn tallied(&self, i: usize) -> i128 {
        self.found.iter().filter(|f| f.0 == i).count() as i128
    }

    /// Replaces what the phrases found.
    pub fn replace(&mut self) {
        for &(i, at) in &self.found {
            self.text[at..at + self.by[i].len()].copy_from_slice(&self.by[i]);
        }
    }

    /// CONVERTING: the characters to convert.
    pub fn convert_from(&mut self, from: Vec<u16>) {
        self.from = from;
    }

    /// CONVERTING: how many characters are converted.
    pub fn from_length(&self) -> usize {
        self.from.len()
    }

    /// CONVERTING: those they become, as many.
    pub fn convert_to(&mut self, to: Vec<u16>) -> Result<(), Wrong> {
        self.to = replacement(to, self.from.len())?;
        Ok(())
    }

    /// CONVERTING, with BEFORE and AFTER as they were given.
    pub fn convert(&mut self) {
        let part = self.region();
        text::convert(&mut self.text[part], &self.from, &self.to);
    }

    /// Puts the characters back into the item, whose sign stays.
    pub fn put(&self, kind: &Kind, bytes: &mut [u8], name: &str) -> Result<(), Wrong> {
        let text = &write(&self.text, self.national)[..];
        match kind {
            Kind::Number(n) if n.signed => {
                n.put_characters(bytes, text).map_err(|_| Wrong::Text(format!("{name} has a sign, and can only get digits from INSPECT")))
            }
            _ => {
                bytes.copy_from_slice(text);
                Ok(())
            }
        }
    }
}

/// What has to be as long as what it is for.
fn replacement(by: Vec<u16>, length: usize) -> Result<Vec<u16>, Wrong> {
    if by.len() != length {
        return Err(Wrong::Text(format!("{length} characters cannot be replaced by {}", by.len())));
    }
    Ok(by)
}
