//! The screen of ACCEPT and DISPLAY as GnuCOBOL 3.2 has them, as `tools/screens` measured
//! them with cobc: where things are put, and how fields are edited. Where it is not known what
//! cobc does, or what it does cannot be meant, a key gives [`Reaction::Unsupported`].

use super::{Cell, FieldOptions, Key, Look, Screen, Verb};
use crate::{move_to, Decimal, Kind, Source};

/// White on black, and nothing else.
pub const PLAIN: Look = Look { foreground: 7, background: 0, blinks: false, is_reverse: false, is_underlined: false, is_bold: false, is_dim: false };

/// Values of CRT STATUS.
pub const ENTER: u16 = 0;
pub const TAB: u16 = 2007;
pub const BACK_TAB: u16 = 2008;
/// ACCEPT of a screen without anything to type.
pub const NO_FIELDS: u16 = 8000;
pub const TIMED_OUT: u16 = 8001;

impl Screen {
    pub fn lines(&self) -> usize {
        self.lines
    }

    /// Where the last statement with this verb ended.
    pub fn end_of(&self, verb: Verb) -> usize {
        match verb {
            Verb::Accept => self.after_accept,
            Verb::Display => self.after_display,
        }
    }

    /// Where a line and a column are, both counted from 1. Zero is for the line or the
    /// column of where the last statement with the same verb ended, but for a line with
    /// a column it is the line after that. `None` if it is not on the screen.
    pub fn place_of(&self, verb: Verb, line: i128, column: i128) -> Option<usize> {
        let end = self.end_of(verb);
        let (end_line, end_column) = ((end / self.columns) as i128, (end % self.columns) as i128);
        let (line, column) = match (line, column) {
            (0, 0) => return Some(end),
            (0, c) => (end_line + 1, c - 1),
            (l, 0) => (l - 1, end_column),
            (l, c) => (l - 1, c - 1),
        };
        let is_there = (0..self.lines as i128).contains(&line) && (0..self.columns as i128).contains(&column);
        is_there.then(|| line as usize * self.columns + column as usize)
    }

    /// Where a statement ended, and the cursor with it.
    pub fn end_at(&mut self, verb: Verb, at: usize) {
        let at = at.min(self.cells.len() - 1);
        *self.after(verb) = at;
        self.cursor = at;
    }

    /// Puts characters on the screen, and goes on at the next line after the last
    /// column. On the last cell it stops, and the end is there. Gives the end.
    pub fn put(&mut self, verb: Verb, at: usize, text: &[u8], look: Look) -> usize {
        for (cell, &byte) in self.cells.iter_mut().skip(at).zip(text) {
            *cell = Cell { byte, look };
        }
        self.end_at(verb, at + text.len());
        self.cursor
    }

    /// Writes a field, which does not change where statements end.
    pub fn paint_field(&mut self, at: usize, text: &[u8], look: Look) {
        for (cell, &byte) in self.cells.iter_mut().skip(at).zip(text) {
            *cell = Cell { byte, look };
        }
    }

    /// Clears from one place up to another, with these colours.
    pub fn fill(&mut self, from: usize, to: usize, (foreground, background): (u8, u8)) {
        let to = to.min(self.cells.len());
        let look = Look { foreground, background, ..PLAIN };
        for cell in &mut self.cells[from.min(to)..to] {
            *cell = Cell { byte: b' ', look };
        }
    }

    /// The start of the line of a place, and the start of the next one.
    pub fn line_around(&self, at: usize) -> (usize, usize) {
        let start = at / self.columns * self.columns;
        (start, start + self.columns)
    }
}

/// What is typed into a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Text,
    /// A number which has all of its digits as characters. In the SCREEN SECTION one with a
    /// sign can get a sign first.
    Digits { signed: bool },
    /// A numeric-edited item, outside of the SCREEN SECTION: only digits are typed.
    /// `point` is the decimal point.
    Edited { point: u8 },
}

/// What a key did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reaction {
    Done,
    /// The terminal rings. What was typed may still have changed something.
    Rings,
    /// With the value of CRT STATUS.
    Ended(u16),
    /// cobc does something else, which is not known, or which cannot be what is meant.
    Unsupported(String),
}

fn unsupported(what: &str) -> Reaction {
    Reaction::Unsupported(format!("not supported: {what}"))
}

/// The value of CRT STATUS for a function key, by the numbers of [`Key::Function`]. As
/// measured: F1 to F12 are 1001 to 1012, and with shift they are 1013 on.
pub fn function_status(key: Key) -> Option<u16> {
    match key {
        Key::Function(n @ 1..=10) => Some(1000 + n as u16),
        Key::Function(n @ 11..=20) => Some(1002 + n as u16),
        Key::Function(n @ 91..=92) => Some(920 + n as u16),
        Key::Function(n @ 93..=94) => Some(930 + n as u16),
        _ => None,
    }
}

/// Curses waits whether more comes after Esc, and takes it with the next key, which cobc rings
/// for and leaves out: what is done depends on the time between them.
const ESC: &str = "Esc in an ACCEPT for GnuCOBOL, as curses takes it together with the key after it";

/// How cobc shows a space which was typed into a field of a screen after it is moved, was not
/// measured.
const MOVED_SPACES: &str = "Backspace, Delete and inserting in a field of a screen into which a space was typed";

/// A field which is edited.
#[derive(Clone, Debug)]
pub struct Field {
    /// Where it is on the screen.
    pub at: usize,
    /// What was typed, or was there at first.
    pub content: Vec<u8>,
    /// For a number which is not in the SCREEN SECTION, what is shown where nothing is
    /// typed: its zeros.
    backdrop: Option<Vec<u8>>,
    pub shape: Shape,
    /// Of the item in the SCREEN SECTION, which it is checked and shown again by.
    kind: Kind,
    pub look: Look,
    pub options: FieldOptions,
    position: usize,
    /// A character was typed into the last column, and the next one rings.
    is_past: bool,
    /// Where a space was typed in a screen: it is shown as a space, and other ones as `_`.
    typed_spaces: Vec<bool>,
}

impl Field {
    pub fn new(at: usize, content: Vec<u8>, backdrop: Option<Vec<u8>>, shape: Shape, kind: Kind, look: Look, options: FieldOptions) -> Field {
        let typed_spaces = vec![false; content.len()];
        Field { at, content, backdrop, shape, kind, look, options, position: 0, is_past: false, typed_spaces }
    }

    pub fn width(&self) -> usize {
        self.content.len()
    }

    fn last(&self) -> usize {
        self.content.len() - 1
    }

    /// Where the cursor is on the screen.
    pub fn cursor(&self) -> usize {
        self.at + self.position
    }

    pub fn go_to(&mut self, offset: usize) {
        (self.position, self.is_past) = (offset.min(self.last()), false);
    }

    fn first_filled(&self) -> Option<usize> {
        self.content.iter().position(|b| *b != b' ')
    }

    fn after_filled(&self) -> Option<usize> {
        self.content.iter().rposition(|b| *b != b' ').map(|i| i + 1)
    }

    /// What an ACCEPT of an item shows of it, if anything.
    pub fn shown_alone(&self) -> Option<Vec<u8>> {
        if self.options.is_hidden {
            return None;
        }
        let mut out = match &self.backdrop {
            Some(b) => self.content.iter().zip(b).map(|(c, b)| if *c == b' ' { *b } else { *c }).collect(),
            None => self.content.clone(),
        };
        if self.options.is_secure {
            out.iter_mut().filter(|b| **b != b' ').for_each(|b| *b = b'*');
        }
        if let (Some(prompt), Shape::Text) = (self.options.prompt, self.shape) {
            let end = self.after_filled().unwrap_or(0);
            out[end..].fill(prompt);
        }
        Some(out)
    }

    /// What an ACCEPT of a screen shows of it: spaces as `_`, but those which were typed, and all
    /// of a SECURE one as `*`.
    pub fn shown_in_screen(&self) -> Vec<u8> {
        if self.options.is_secure {
            return vec![b'*'; self.width()];
        }
        self.content.iter().zip(&self.typed_spaces).map(|(&b, &typed)| if b == b' ' && !typed { b'_' } else { b }).collect()
    }

    fn advance(&mut self) {
        if self.position == self.last() {
            self.is_past = true;
        } else {
            self.position += 1;
        }
    }

    /// Whether the last character typed went into the last column.
    pub fn is_full(&self) -> bool {
        self.is_past
    }

    fn type_character(&mut self, c: char, inserts: bool, in_screen: bool) -> Reaction {
        let c = match self.options.is_upper {
            Some(true) => c.to_ascii_uppercase(),
            Some(false) => c.to_ascii_lowercase(),
            None => c,
        };
        let b = match u8::try_from(c) {
            Ok(b @ b' '..=b'~') => b,
            _ => return unsupported("characters other than those of ASCII which are shown, in fields on the screen"),
        };
        match self.shape {
            Shape::Text => {}
            Shape::Digits { .. } | Shape::Edited { .. } if b.is_ascii_digit() => {}
            Shape::Digits { .. } if !in_screen => return Reaction::Rings,
            Shape::Digits { signed: true } if matches!(b, b'+' | b'-') && self.position == 0 && !self.is_past => {}
            Shape::Digits { .. } | Shape::Edited { .. } if matches!(b, b'+' | b'-') => {
                return unsupported("a sign which is not typed first into a number which has one, as cobc does not check it then");
            }
            Shape::Digits { .. } | Shape::Edited { .. } => return Reaction::Rings,
        }
        let last = self.last();
        if in_screen && inserts && (b == b' ' || self.typed_spaces.contains(&true)) {
            return unsupported(MOVED_SPACES);
        }
        if inserts {
            if self.shape != Shape::Text {
                return unsupported("inserting into a number on the screen, as cobc then loses digits");
            }
            if self.content[last] != b' ' {
                return Reaction::Rings;
            }
            self.content.insert(self.position, b);
            self.content.pop();
            self.advance();
            return Reaction::Done;
        }
        if self.is_past {
            self.content[last] = b;
            self.typed_spaces[last] = in_screen && b == b' ';
            return Reaction::Rings;
        }
        self.content[self.position] = b;
        self.typed_spaces[self.position] = in_screen && b == b' ';
        self.advance();
        Reaction::Done
    }

    fn removes(&self) -> Result<u8, Reaction> {
        match self.shape {
            Shape::Text => Ok(b' '),
            // The rest moves to the left, and a 0 comes in at the end, in an ACCEPT of an item as on the
            // screen: measured (tools/screens/gnucobol.out, cases u27a to u27d).
            Shape::Digits { .. } if !self.content.contains(&b' ') => Ok(b'0'),
            _ => Err(unsupported("Backspace and Delete in a number with spaces in it, as that was not measured")),
        }
    }

    fn backspace(&mut self) -> Reaction {
        if self.typed_spaces.contains(&true) {
            return unsupported(MOVED_SPACES);
        }
        let fill = match self.removes() {
            Ok(fill) => fill,
            Err(r) => return r,
        };
        if self.position == 0 {
            return Reaction::Rings;
        }
        self.content.remove(self.position - 1);
        self.content.push(fill);
        self.position -= 1;
        self.is_past = false;
        Reaction::Done
    }

    fn delete(&mut self) -> Reaction {
        if self.typed_spaces.contains(&true) {
            return unsupported(MOVED_SPACES);
        }
        let fill = match (self.removes(), self.shape) {
            (Ok(fill), _) => fill,
            // As text.
            (Err(_), Shape::Edited { .. }) => b' ',
            (Err(r), _) => return r,
        };
        self.content.remove(self.position);
        self.content.push(fill);
        self.is_past = false;
        Reaction::Done
    }

    /// Home and End of an ACCEPT of an item: first to the first or behind the last
    /// character which is not a space, and then to the first or the last column.
    fn home(&mut self) {
        let first = self.first_filled().unwrap_or(0);
        self.position = if self.position == first { 0 } else { first };
        self.is_past = false;
    }

    fn end(&mut self) {
        let behind = self.after_filled().map_or(self.last(), |a| a.min(self.last()));
        self.position = if self.position == behind { self.last() } else { behind };
        self.is_past = false;
    }

    /// The number which was typed into an item outside of the SCREEN SECTION: its digits
    /// without the spaces between them, and for one which is edited, which can have one
    /// already, with the decimal point. `None` if there is anything else.
    pub fn number_alone(&self) -> Option<Decimal> {
        let text: Vec<u8> = self.content.iter().copied().filter(|b| *b != b' ').collect();
        let point = match self.shape {
            Shape::Edited { point } => Some(point),
            _ => None,
        };
        let (whole, part) = match point.and_then(|p| text.iter().position(|b| *b == p)) {
            Some(i) => (&text[..i], &text[i + 1..]),
            None => (&text[..], &[][..]),
        };
        if !whole.iter().chain(part).all(u8::is_ascii_digit) || whole.len() + part.len() > 31 {
            return None;
        }
        let digits: String = whole.iter().chain(part).map(|b| *b as char).collect();
        Some(Decimal::new(digits.parse().unwrap_or(0), part.len() as i32))
    }

    /// The number in a field of the SCREEN SECTION: digits, with spaces only before and
    /// after them, and a sign before or after them. `None` if it is not such.
    pub fn number_in_screen(&self) -> Option<Decimal> {
        let start = self.first_filled().unwrap_or(0);
        let end = self.after_filled().unwrap_or(0).max(start);
        let mut text = &self.content[start..end];
        let mut is_negative = false;
        if let Some((&sign @ (b'+' | b'-'), rest)) = text.split_first() {
            (is_negative, text) = (sign == b'-', rest);
        } else if let Some((&sign @ (b'+' | b'-'), rest)) = text.split_last() {
            (is_negative, text) = (sign == b'-', rest);
        }
        if !text.iter().all(u8::is_ascii_digit) || text.len() > 31 {
            return None;
        }
        let value: i128 = std::str::from_utf8(text).ok()?.parse().unwrap_or(0);
        Some(Decimal::new(if is_negative { -value } else { value }, 0))
    }

    /// Whether ENTER can end the ACCEPT of a screen with the field as it is.
    fn is_complete(&self) -> bool {
        match self.shape {
            Shape::Text => {
                let is_empty = self.first_filled().is_none();
                let is_full = !self.content.contains(&b' ');
                !(self.options.is_required && is_empty) && !(self.options.has_to_be_full && !is_empty && !is_full)
            }
            _ => match self.number_in_screen() {
                Some(n) => !(self.options.is_required && n.value == 0),
                None => false,
            },
        }
    }

    /// The characters which a number in the SCREEN SECTION is shown with. `None` if the
    /// field does not have a number.
    pub fn as_stored(&self) -> Option<Vec<u8>> {
        let number = self.number_in_screen()?;
        let mut bytes = self.content.clone();
        let digits = self.content.iter().filter(|b| b.is_ascii_digit()).count().max(1) as u32;
        move_to(&self.kind, &mut bytes, Source::Literal(number, digits)).ok()?;
        Some(bytes)
    }

    /// What becomes of a field of the SCREEN SECTION when the cursor leaves it: a number
    /// is shown as it is stored.
    fn leave(&mut self) {
        if let (Shape::Digits { .. }, Some(bytes)) = (self.shape, self.as_stored()) {
            self.content = bytes;
        }
    }
}

/// An ACCEPT of an item which is not of the SCREEN SECTION. `inserts` is the mode of
/// inserting, which goes on from one ACCEPT to the next.
pub fn key_alone(field: &mut Field, key: Key, inserts: &mut bool) -> Reaction {
    let last = field.last();
    match key {
        Key::Character(c) => {
            let did = field.type_character(c, *inserts, false);
            if did == Reaction::Done && field.is_past && field.options.skips { Reaction::Ended(ENTER) } else { did }
        }
        Key::Backspace => field.backspace(),
        Key::Delete => field.delete(),
        Key::Left if field.position == 0 => Reaction::Rings,
        Key::Left => {
            (field.position, field.is_past) = (field.position - 1, false);
            Reaction::Done
        }
        Key::Right if field.position == last => Reaction::Rings,
        Key::Right => {
            field.position += 1;
            Reaction::Done
        }
        Key::Home => {
            field.home();
            Reaction::Done
        }
        Key::End => {
            field.end();
            Reaction::Done
        }
        Key::Insert => {
            *inserts = !*inserts;
            Reaction::Done
        }
        Key::Enter => Reaction::Ended(ENTER),
        Key::Tab => Reaction::Ended(TAB),
        Key::BackTab => Reaction::Ended(BACK_TAB),
        // As long as COB_SCREEN_EXCEPTIONS and COB_SCREEN_ESC are not set.
        Key::Up | Key::Down | Key::Function(53 | 54) => Reaction::Rings,
        Key::Function(0) => unsupported(ESC),
        Key::Function(_) => match function_status(key) {
            Some(status) => Reaction::Ended(status),
            None => unsupported("this key in an ACCEPT for GnuCOBOL, as it was not measured"),
        },
        // Ctrl+T, and Ctrl+Home and Ctrl+End (w01a to w01e and w02a to w02c of tools/screens/cases.txt).
        Key::InsertMode | Key::Unused => Reaction::Rings,
        Key::ClearField | Key::ClearToEnd | Key::Undo => unsupported("this key in an ACCEPT for GnuCOBOL, as it was not measured"),
    }
}

/// The fields of an ACCEPT of a screen, in the order in which they are described.
pub struct Form {
    pub fields: Vec<Field>,
    pub current: usize,
    columns: usize,
    /// It ended after the last field was full, and the cursor is behind it.
    is_behind: bool,
}

impl Form {
    /// There has to be at least one field.
    pub fn new(fields: Vec<Field>, columns: usize) -> Form {
        Form { fields, current: 0, columns, is_behind: false }
    }

    pub fn cursor(&self) -> usize {
        let field = &self.fields[self.current];
        if self.is_behind { field.at + field.width() } else { field.cursor() }
    }

    /// Which field starts at this place.
    pub fn starting_at(&self, place: usize) -> Option<usize> {
        self.fields.iter().position(|f| f.at == place)
    }

    /// Whether the place is in a field, but not at its start.
    pub fn is_inside(&self, place: usize) -> bool {
        self.fields.iter().any(|f| (f.at + 1..f.at + f.width()).contains(&place))
    }

    fn select(&mut self, field: usize, offset: usize) -> Reaction {
        self.fields[self.current].leave();
        self.current = field;
        self.fields[field].go_to(offset);
        Reaction::Done
    }

    /// The first fields of those which follow each other on the same line.
    fn groups(&self) -> Vec<usize> {
        let line = |i: usize| self.fields[i].at / self.columns;
        (0..self.fields.len()).filter(|&i| i == 0 || line(i) != line(i - 1)).collect()
    }

    pub fn key(&mut self, key: Key, inserts: &mut bool) -> Reaction {
        let (count, current) = (self.fields.len(), self.current);
        let field = &mut self.fields[current];
        let last = field.last();
        match key {
            Key::Character(c) => {
                let did = field.type_character(c, *inserts, true);
                if did != Reaction::Done || !field.is_past || !field.options.skips {
                    return did;
                }
                if current + 1 < count {
                    return self.select(current + 1, 0);
                }
                field.leave();
                self.is_behind = true;
                Reaction::Ended(ENTER)
            }
            Key::Backspace => field.backspace(),
            Key::Delete => field.delete(),
            Key::Left if field.position > 0 => {
                (field.position, field.is_past) = (field.position - 1, false);
                Reaction::Done
            }
            Key::Left if current > 0 => {
                let offset = self.fields[current - 1].last();
                self.select(current - 1, offset)
            }
            Key::Right if field.position < last => {
                field.position += 1;
                Reaction::Done
            }
            Key::Right if current + 1 < count => self.select(current + 1, 0),
            // Left at the start of the first field goes to the end of the last one, and Right at the end
            // of the last one to the start of the first: measured (tools/screens/gnucobol.out, cases u28a,
            // u28b, u28d and u28e).
            Key::Left => {
                let offset = self.fields[count - 1].last();
                self.select(count - 1, offset)
            }
            Key::Right => self.select(0, 0),
            Key::Tab => self.select((current + 1) % count, 0),
            Key::BackTab => self.select((current + count - 1) % count, 0),
            Key::Up | Key::Down => {
                let groups = self.groups();
                let group = groups.iter().rposition(|&g| g <= current).expect("the first one starts a group");
                let to = match key {
                    Key::Down => (group + 1) % groups.len(),
                    _ => (group + groups.len() - 1) % groups.len(),
                };
                self.select(groups[to], 0)
            }
            Key::Home => self.select(0, 0),
            Key::End => self.select(count - 1, 0),
            Key::Insert => {
                *inserts = !*inserts;
                Reaction::Done
            }
            Key::Enter if self.fields.iter().all(Field::is_complete) => Reaction::Ended(ENTER),
            Key::Enter => Reaction::Rings,
            Key::Function(53 | 54) => Reaction::Rings,
            Key::Function(0) => unsupported(ESC),
            Key::Function(_) => match function_status(key) {
                Some(status) => Reaction::Ended(status),
                None => unsupported("this key in an ACCEPT for GnuCOBOL, as it was not measured"),
            },
            // As above.
            Key::InsertMode | Key::Unused => Reaction::Rings,
            Key::ClearField | Key::ClearToEnd | Key::Undo => unsupported("this key in an ACCEPT for GnuCOBOL, as it was not measured"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Number, Repr, SignPlace};

    fn text(content: &str) -> Field {
        Field::new(0, content.as_bytes().to_vec(), None, Shape::Text, Kind::Text, PLAIN, FieldOptions::default())
    }

    fn typed(f: &mut Field, keys: &[Key]) -> (String, usize, Vec<Reaction>) {
        let mut inserts = false;
        let all = keys.iter().map(|k| key_alone(f, *k, &mut inserts)).collect();
        (String::from_utf8(f.content.clone()).unwrap(), f.cursor(), all)
    }

    fn characters(s: &str) -> Vec<Key> {
        s.chars().map(Key::Character).collect()
    }

    #[test]
    fn places() {
        let mut s = Screen::new(25, 80);
        assert_eq!(s.place_of(Verb::Display, 0, 5), Some(84));
        assert_eq!(s.place_of(Verb::Display, 26, 1), None);
        s.put(Verb::Display, 2 * 80 + 3, b"x", PLAIN);
        assert_eq!((s.place_of(Verb::Display, 0, 5), s.place_of(Verb::Display, 5, 0)), (Some(3 * 80 + 4), Some(4 * 80 + 4)));
        assert_eq!(s.place_of(Verb::Accept, 0, 0), Some(0));
        // On the last cell it stops.
        assert_eq!(s.put(Verb::Display, 24 * 80 + 77, b"GHIJKL", PLAIN), 25 * 80 - 1);
        assert_eq!(s.text().lines().last(), Some(&*format!("{:77}GHI", "")));
    }

    #[test]
    fn texts() {
        // When it is full, the next one rings and takes the place of the last one.
        let mut f = text("     ");
        let (content, cursor, reactions) = typed(&mut f, &characters("abcdef"));
        assert_eq!((content.as_str(), cursor, reactions.last()), ("abcdf", 4, Some(&Reaction::Rings)));
        let (content, cursor, _) = typed(&mut f, &[Key::Left, Key::Left, Key::Character('X'), Key::Delete]);
        assert_eq!((content.as_str(), cursor), ("abXf ", 3));
        // Backspace takes the one before the cursor away.
        let mut f = text("     ");
        assert_eq!(typed(&mut f, &[characters("abcde"), vec![Key::Backspace]].concat()).0, "abce ");
        // Home and End go first to what is filled, and then to the ends.
        let mut f = text("  ab ");
        assert_eq!(typed(&mut f, &[Key::Home]).1, 2);
        assert_eq!(typed(&mut f, &[Key::Home]).1, 0);
        assert_eq!(typed(&mut f, &[Key::End]).1, 4);
        assert_eq!(typed(&mut f, &[Key::End]).1, 4);
        let mut f = text("vw   ");
        assert_eq!(typed(&mut f, &[Key::End, Key::Insert, Key::Character('Y')]).0, "vwY  ");
    }

    #[test]
    fn numbers() {
        let kind = Kind::Number(Number { repr: Repr::Zoned(SignPlace::Last), digits: 5, scale: 0, signed: false, signs: crate::Signs::Ascii });
        let mut f = Field::new(0, b"     ".to_vec(), Some(b"00000".to_vec()), Shape::Digits { signed: false }, kind, PLAIN, FieldOptions::default());
        let (_, _, reactions) = typed(&mut f, &characters("1x-2"));
        assert_eq!(reactions[1..3], [Reaction::Rings, Reaction::Rings]);
        assert_eq!(f.shown_alone(), Some(b"12000".to_vec()));
        assert_eq!(f.number_alone().map(|d| (d.value, d.scale)), Some((12, 0)));
        f.content = b"1   0".to_vec();
        assert_eq!(f.number_alone().map(|d| (d.value, d.scale)), Some((10, 0)));
        let edited = Field::new(0, b"  3.50".to_vec(), None, Shape::Edited { point: b'.' }, Kind::Text, PLAIN, FieldOptions::default());
        assert_eq!(edited.number_alone().map(|d| (d.value, d.scale)), Some((350, 2)));
    }

    #[test]
    fn screens() {
        let kind = Kind::Number(Number { repr: Repr::Zoned(SignPlace::Last), digits: 3, scale: 0, signed: true, signs: crate::Signs::Ascii });
        let mut number = Field::new(80, b"000".to_vec(), None, Shape::Digits { signed: true }, kind, PLAIN, FieldOptions::default());
        number.options.is_required = true;
        let mut form = Form::new(vec![text("     "), text("   "), number], 80);
        form.fields[1].at = 10;
        let mut inserts = false;
        assert_eq!(form.fields[0].shown_in_screen(), b"_____");
        assert_eq!(form.key(Key::Down, &mut inserts), Reaction::Done);
        assert_eq!(form.cursor(), 80);
        assert_eq!(form.key(Key::Enter, &mut inserts), Reaction::Rings);
        for c in "-5".chars() {
            assert_eq!(form.key(Key::Character(c), &mut inserts), Reaction::Done);
        }
        assert_eq!(form.key(Key::Tab, &mut inserts), Reaction::Done);
        assert_eq!(form.fields[2].content, b"05p");
        // From the first line it goes to the last one.
        assert_eq!((form.key(Key::Up, &mut inserts), form.cursor()), (Reaction::Done, 80));
        assert_eq!((form.key(Key::Left, &mut inserts), form.cursor()), (Reaction::Done, 12));
        assert_eq!((form.key(Key::Home, &mut inserts), form.cursor()), (Reaction::Done, 0));
        // Left at the start of the first field goes to the end of the last one, Right at its end
        // back to the start of the first (measured: tools/screens/gnucobol.out, u28a and u28b).
        assert_eq!((form.key(Key::Left, &mut inserts), form.cursor()), (Reaction::Done, 82));
        assert_eq!((form.key(Key::Right, &mut inserts), form.cursor()), (Reaction::Done, 0));
        // A negative number is shown as it is stored, which cobc does not take as a number.
        assert_eq!(form.key(Key::Enter, &mut inserts), Reaction::Rings);
        form.fields[2].content = b"-50".to_vec();
        assert_eq!(form.key(Key::Enter, &mut inserts), Reaction::Ended(ENTER));
    }
}
