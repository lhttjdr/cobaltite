//! The screen of ACCEPT and DISPLAY as Micro Focus has them: what is on it,
//! and how fields on it are edited. It knows of a terminal only by [`Terminal`].
//!
//! Places are counted from 0 through all lines. One byte takes one column, as
//! the manual tells it for items.

use crate::{move_to, Decimal, Kind, Repr, SignPlace, Source};

pub mod gnucobol;
pub mod program;

/// What came of waiting for a key for a limited time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waited {
    Key(Key),
    /// The time went by first.
    Late,
    /// There will not be any more keys.
    Over,
}

/// Where the screen of a program is shown, and its keys are typed.
pub trait Terminal {
    /// How many lines and columns it has.
    fn size(&self) -> std::io::Result<(usize, usize)>;
    /// Shows all of it, with the cursor.
    fn show(&mut self, screen: &Screen) -> std::io::Result<()>;
    fn bell(&mut self) -> std::io::Result<()>;
    /// Waits for a key. `None` if there will not be any more.
    fn key(&mut self) -> std::io::Result<Option<Key>>;
    /// Waits for a key at most so long, for TIMEOUT of GnuCOBOL, and BEFORE TIME and TIME-OUT of Micro Focus. A key
    /// which was typed before is given also if the limit is zero.
    fn key_within(&mut self, limit: std::time::Duration) -> std::io::Result<Waited> {
        let _ = limit;
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "this terminal cannot wait for a key for a limited time"))
    }
    /// The clock by which the time of an ACCEPT is counted.
    fn now(&self) -> std::time::Instant {
        std::time::Instant::now()
    }
}

/// How a character looks. Colours from 8 on are the bright ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub foreground: u8,
    pub background: u8,
    pub blinks: bool,
    pub is_reverse: bool,
    pub is_underlined: bool,
    /// Only for GnuCOBOL: HIGHLIGHT and LOWLIGHT, which are not other colours there.
    pub is_bold: bool,
    pub is_dim: bool,
}

/// What a statement tells of the look. Where it does not tell a colour, the one
/// which is there stays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Paint {
    pub foreground: Option<u8>,
    pub background: Option<u8>,
    /// HIGHLIGHT or LOWLIGHT.
    pub is_bright: Option<bool>,
    pub blinks: bool,
    pub is_reverse: bool,
    pub is_underlined: bool,
}

impl Paint {
    fn over(&self, old: Look) -> Look {
        let colour = self.foreground.unwrap_or(old.foreground);
        Look {
            foreground: match self.is_bright {
                Some(true) => colour | 8,
                Some(false) => colour & 7,
                None => colour,
            },
            background: self.background.unwrap_or(old.background),
            blinks: self.blinks,
            is_reverse: self.is_reverse,
            is_underlined: self.is_underlined,
            is_bold: false,
            is_dim: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub byte: u8,
    pub look: Look,
}

/// Which statement: each goes on from where the last one of its kind ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    Accept,
    Display,
}

#[derive(Clone, Debug)]
pub struct Screen {
    lines: usize,
    columns: usize,
    cells: Vec<Cell>,
    /// The colours of what is cleared: white on black at first.
    colours: (u8, u8),
    after_accept: usize,
    after_display: usize,
    pub cursor: usize,
    /// How often it went up by a line.
    scrolls: usize,
}

/// Where the statements with each verb ended on a screen, and its colours of what is cleared,
/// which a window of the window syntax keeps while another one is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Marks {
    pub after_accept: usize,
    pub after_display: usize,
    pub cursor: usize,
    pub colours: (u8, u8),
}

/// A rectangle on the screen, from 0 on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub top: usize,
    pub left: usize,
    pub lines: usize,
    pub columns: usize,
}

impl Screen {
    pub fn new(lines: usize, columns: usize) -> Screen {
        let (lines, columns) = (lines.max(1), columns.max(1));
        let look = Look { foreground: 7, background: 0, blinks: false, is_reverse: false, is_underlined: false, is_bold: false, is_dim: false };
        let cells = vec![Cell { byte: b' ', look }; lines * columns];
        Screen { lines, columns, cells, colours: (7, 0), after_accept: 0, after_display: 0, cursor: 0, scrolls: 0 }
    }

    /// How often it went up by a line.
    pub fn scrolls(&self) -> usize {
        self.scrolls
    }

    pub fn marks(&self) -> Marks {
        Marks { after_accept: self.after_accept, after_display: self.after_display, cursor: self.cursor, colours: self.colours }
    }

    /// What is in an area, as a screen of its own with these marks.
    pub fn part(&self, a: Area, marks: Marks) -> Screen {
        let mut part = Screen::new(a.lines, a.columns);
        for (line, row) in part.cells.chunks_mut(a.columns).enumerate() {
            let start = (a.top + line) * self.columns + a.left;
            row.copy_from_slice(&self.cells[start..start + a.columns]);
        }
        let last = part.cells.len();
        (part.after_accept, part.after_display, part.cursor, part.colours) = (marks.after_accept.min(last), marks.after_display.min(last), marks.cursor.min(last - 1), marks.colours);
        part
    }

    /// Puts what a part has back into its area, with the cursor where it is in the part.
    pub fn put_part(&mut self, a: Area, part: &Screen) {
        for (line, row) in part.cells.chunks(a.columns).enumerate() {
            let start = (a.top + line) * self.columns + a.left;
            self.cells[start..start + a.columns].copy_from_slice(row);
        }
        self.cursor = (a.top + part.cursor / a.columns) * self.columns + a.left + part.cursor % a.columns;
    }

    /// Sets the characters from a place on to spaces, and leaves how they look.
    pub fn spaces(&mut self, from: usize) {
        let from = from.min(self.cells.len());
        self.cells[from..].iter_mut().for_each(|c| c.byte = b' ');
    }

    pub fn columns(&self) -> usize {
        self.columns
    }

    pub fn size(&self) -> usize {
        self.cells.len()
    }

    /// The foreground and the background of what is cleared.
    pub fn colours(&self) -> (u8, u8) {
        self.colours
    }

    /// Tells where a statement ended.
    pub fn ends_at(&mut self, verb: Verb, at: usize) {
        *self.after(verb) = at.min(self.cells.len());
        self.cursor = at.min(self.cells.len() - 1);
    }

    pub fn rows(&self) -> impl Iterator<Item = &[Cell]> {
        self.cells.chunks(self.columns)
    }

    fn after(&mut self, verb: Verb) -> &mut usize {
        match verb {
            Verb::Accept => &mut self.after_accept,
            Verb::Display => &mut self.after_display,
        }
    }

    /// Where a line and a column are, both counted from 1. Zero is for where the
    /// last statement with the same verb ended. A column which is too large is on a
    /// later line, and for a line which is too large the screen goes up by one.
    pub fn place(&mut self, verb: Verb, line: usize, column: usize) -> usize {
        let end = *self.after(verb);
        let (end_line, end_column) = (end / self.columns, end % self.columns);
        let line = match (line, column) {
            (0, 0) => end_line,
            (0, _) => end_line + 1,
            (l, _) => l - 1,
        };
        let column = if column == 0 { end_column } else { column - 1 };
        let (line, column) = (line + column / self.columns, column % self.columns);
        if line < self.lines {
            return line * self.columns + column;
        }
        self.scroll();
        (self.lines - 1) * self.columns + column
    }

    fn empty(&self) -> Cell {
        let (foreground, background) = self.colours;
        Cell { byte: b' ', look: Look { foreground, background, blinks: false, is_reverse: false, is_underlined: false, is_bold: false, is_dim: false } }
    }

    fn scroll(&mut self) {
        self.scrolls += 1;
        self.cells.drain(..self.columns);
        self.cells.resize(self.lines * self.columns, self.empty());
    }

    /// Puts characters on the screen, and goes on at the next line after the
    /// last column. What has no room on the screen is left out. Gives where it
    /// ends.
    pub fn write(&mut self, verb: Verb, at: usize, text: &[u8], paint: &Paint) -> usize {
        for (cell, &b) in self.cells.iter_mut().skip(at).zip(text) {
            // Control characters do nothing on this screen.
            let byte = if b < b' ' || b == 0x7F { b' ' } else { b };
            *cell = Cell { byte, look: paint.over(cell.look) };
        }
        let end = (at + text.len()).min(self.cells.len());
        *self.after(verb) = end;
        self.cursor = end.min(self.cells.len() - 1);
        end
    }

    fn clear(&mut self, from: usize, to: usize, paint: &Paint) {
        let empty = self.empty();
        for cell in &mut self.cells[from.min(to)..to] {
            *cell = Cell { byte: b' ', look: paint.over(empty.look) };
        }
    }

    pub fn clear_to_end(&mut self, at: usize, paint: &Paint) {
        self.clear(at, self.cells.len(), paint);
    }

    pub fn clear_to_end_of_line(&mut self, at: usize, paint: &Paint) {
        let end = (at / self.columns + 1) * self.columns;
        self.clear(at, end.min(self.cells.len()), paint);
    }

    pub fn clear_line(&mut self, at: usize, paint: &Paint) {
        self.clear_to_end_of_line(at / self.columns * self.columns, paint);
    }

    /// BLANK SCREEN. If both colours are given they are those for all which is
    /// cleared from now on, and else it is white on black again.
    pub fn clear_all(&mut self, paint: &Paint) {
        self.colours = paint.foreground.zip(paint.background).unwrap_or((7, 0));
        self.clear(0, self.cells.len(), &Paint::default());
        self.cursor = 0;
    }

    /// A DISPLAY which does not name a place, and goes on where the cursor is.
    pub fn print(&mut self, text: &[u8]) {
        for &b in text {
            match b {
                b'\n' => self.cursor = (self.cursor / self.columns + 1) * self.columns,
                b'\r' => self.cursor = self.cursor / self.columns * self.columns,
                _ => {
                    self.make_room();
                    self.cells[self.cursor] = Cell { byte: if b < b' ' { b' ' } else { b }, ..self.empty() };
                    self.cursor += 1;
                }
            }
        }
        self.make_room();
    }

    fn make_room(&mut self) {
        if self.cursor >= self.cells.len() {
            self.scroll();
            self.cursor = (self.lines - 1) * self.columns;
        }
    }

    /// The lines as text, without the spaces at their ends and empty lines at the
    /// end.
    pub fn text(&self) -> String {
        let line = |cells: &[Cell]| {
            let bytes: Vec<u8> = cells.iter().map(|c| c.byte).collect();
            String::from_utf8_lossy(&bytes).trim_end().to_string()
        };
        let mut lines: Vec<String> = self.rows().map(line).collect();
        while lines.last().is_some_and(|l| l.is_empty()) {
            lines.pop();
        }
        lines.iter().map(|l| format!("{l}\n")).collect()
    }
}

/// What is typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Character(char),
    Enter,
    Tab,
    BackTab,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    Backspace,
    Delete,
    Insert,
    ClearField,
    ClearToEnd,
    Undo,
    /// By the numbers of Micro Focus: 0 for Esc, 1 to 10 for F1 to F10, 91 and 92
    /// for F11 and F12, 53 and 54 for PgUp and PgDn.
    Function(u8),
}

/// What ACCEPT tells of a field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FieldOptions {
    /// BLANK WHEN ZERO does nothing while the cursor is in the field: an item of the SCREEN SECTION of Micro Focus (HRLHLHPDF506).
    pub shows_zero: bool,
    /// It goes on as soon as the field is full.
    pub skips: bool,
    pub is_secure: bool,
    pub is_required: bool,
    pub has_to_be_full: bool,
    pub fills_with_zeros: bool,
    /// UPPER or LOWER.
    pub is_upper: Option<bool>,
    /// Shown for spaces at the end.
    pub prompt: Option<u8>,
    /// Only for GnuCOBOL: NO ECHO, UPDATE, and SIZE.
    pub is_hidden: bool,
    pub updates: bool,
    pub size: Option<usize>,
    /// MS of Micro Focus without UPDATE: shown as spaces first.
    pub starts_empty: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Shape {
    Text,
    /// The digits before and after the decimal point. Before it there are at
    /// least `shown`, as many as the picture shows of zero, and at most `most`.
    Number { before: Vec<u8>, after: Vec<u8>, is_negative: bool, shown: usize, most: usize, has_sign: bool },
}

/// A field which is edited. It starts in the mode which replaces characters.
#[derive(Clone, Debug)]
pub struct Field {
    /// Where it is on the screen.
    pub at: usize,
    pub options: FieldOptions,
    pub paint: Paint,
    kind: Kind,
    /// An item with BLANK WHEN ZERO and [`FieldOptions::shows_zero`], which `kind` does not have then: "This clause has no effect when the
    /// cursor is in the field. That is, the contents of the field are always displayed, even if zero, if this is the current
    /// input field" (HRLHLHPDF506). So `content` has the zeros, and `left` and `changed` do not.
    is_blank_when_zero: bool,
    shape: Shape,
    content: Vec<u8>,
    /// As it was at first.
    original: (Shape, Vec<u8>),
    /// Among the characters of a text, or the digits of a number on this side of
    /// the decimal point.
    position: usize,
    is_after_point: bool,
    is_changed: bool,
    comma_is_point: bool,
    /// That of the source of the program, `None` for UTF-8: see [`Field::in_encoding`].
    encoding: Option<Encoding>,
}

/// An encoding of the source of a program other than UTF-8, such as Shift_JIS, in which the characters typed into its
/// items are, as its literals have them. What executes the program gives its functions.
#[derive(Clone, Debug)]
pub struct Encoding {
    pub name: String,
    /// Whether each byte starts a character of the encoding: the second byte of one of Shift_JIS can be that of
    /// ASCII (表 is X'955C').
    pub starts: fn(&[u8], &str) -> Vec<bool>,
    /// The bytes of a character which is not ASCII; `None` if the encoding has no code for it, or more than one
    /// (∪ is X'81BE' and X'879B' of Shift_JIS).
    pub bytes_of: fn(char, &str) -> Option<Vec<u8>>,
}

impl Encoding {
    /// The bytes of a character typed, in this encoding, or in UTF-8 for `None`.
    pub fn typed(encoding: Option<&Encoding>, c: char) -> Option<Vec<u8>> {
        match encoding {
            Some(e) if !c.is_ascii() => (e.bytes_of)(c, &e.name),
            _ => Some(c.encode_utf8(&mut [0; 4]).as_bytes().to_vec()),
        }
    }
}

/// Whether numbers of this kind can be typed on the screen: those which have all
/// their digits as characters, or are edited.
pub fn can_edit(kind: &Kind) -> bool {
    match kind {
        Kind::Number(n) => matches!(n.repr, Repr::Zoned(_)) && (0..=n.digits as i32).contains(&n.scale),
        Kind::Floating(_) | Kind::National | Kind::RightNational | Kind::NationalEdited(_) | Kind::Dbcs(..) | Kind::Bits(_) | Kind::Pointer(_) | Kind::Object => false,
        Kind::Text | Kind::RightText | Kind::Edited(_) => true,
    }
}

/// What is shown of an item: a sign which has no place of its own is not.
pub fn shown(kind: &Kind, bytes: &[u8]) -> Vec<u8> {
    match kind {
        Kind::Number(n) if n.signed => match (n.repr, n.characters(bytes)) {
            (Repr::Zoned(SignPlace::First | SignPlace::Last), Ok(digits)) => digits,
            _ => bytes.to_vec(),
        },
        _ => bytes.to_vec(),
    }
}

impl Field {
    /// `content` has the characters of an item of this kind, see [`can_edit`].
    pub fn new(at: usize, kind: &Kind, content: &[u8], options: FieldOptions, paint: Paint, comma_is_point: bool) -> Field {
        let is_blank_when_zero = options.shows_zero && matches!(kind, Kind::Edited(e) if e.is_numeric && e.blank_when_zero());
        let kind = match kind {
            Kind::Edited(e) if is_blank_when_zero => Kind::Edited(e.clone().without_blank_when_zero()),
            k => k.clone(),
        };
        let mut content = content.to_vec();
        if is_blank_when_zero && content.iter().all(|b| *b == b' ') {
            let _ = move_to(&kind, &mut content, Source::Literal(Decimal::ZERO, 1));
        }
        let number = match &kind {
            Kind::Number(n) => Some((n.digits as usize - n.scale as usize, n.scale as usize, n.signed, n.get(&content).ok())),
            Kind::Edited(e) if e.is_numeric => {
                let (digits, scale) = e.size();
                Some((digits.saturating_sub(scale), scale, e.has_sign(), e.number(&content).ok()))
            }
            _ => None,
        };
        let shape = match number {
            None => Shape::Text,
            Some((most, scale, has_sign, value)) => {
                let digits_of = |value: Decimal| {
                    let all = format!("{:0>width$}", value.rescaled(scale as i32, false).magnitude().to_string(), width = scale);
                    let (a, b) = all.split_at(all.len() - scale);
                    (a.trim_start_matches('0').as_bytes().to_vec(), b.as_bytes().to_vec())
                };
                let shown = match &kind {
                    Kind::Edited(_) => {
                        let mut zero = vec![0; content.len()];
                        let _ = move_to(&kind, &mut zero, Source::Literal(Decimal::ZERO, 1));
                        zero.iter().filter(|b| b.is_ascii_digit()).count().saturating_sub(scale)
                    }
                    _ => most,
                };
                // What is there may not be a number.
                let value = value.unwrap_or(Decimal::ZERO);
                let (before, after) = digits_of(value);
                Shape::Number { before: padded(before, shown), after, is_negative: value.is_negative(), shown, most, has_sign }
            }
        };
        Field {
            at,
            options,
            paint,
            kind,
            is_blank_when_zero,
            original: (shape.clone(), content.clone()),
            is_after_point: matches!(shape, Shape::Number { most: 0, .. }),
            shape,
            content,
            position: 0,
            is_changed: false,
            comma_is_point,
            encoding: None,
        }
    }

    /// The field of an item of a program whose source is read in `encoding` (`None`: UTF-8). A character typed is the
    /// bytes of its code in it ([`Encoding::typed`]); one which has none, or more than one, is not taken. The cursor
    /// goes over the characters of the encoding.
    pub fn in_encoding(mut self, encoding: Option<Encoding>) -> Field {
        self.encoding = encoding;
        self
    }

    /// Whether each byte of the content starts a character.
    fn starts(&self) -> Vec<bool> {
        self.starts_of(&self.content)
    }

    /// Whether each of these bytes starts a character of the encoding of the field.
    fn starts_of(&self, bytes: &[u8]) -> Vec<bool> {
        match &self.encoding {
            None => bytes.iter().map(|b| b & 0xC0 != 0x80).collect(),
            Some(e) => (e.starts)(bytes, &e.name),
        }
    }

    /// The start of the character which the byte at `at` is in.
    fn character_start(&self, at: usize) -> usize {
        let starts = self.starts();
        let mut at = at.min(starts.len().saturating_sub(1));
        while at > 0 && !starts[at] {
            at -= 1;
        }
        at
    }

    /// Puts what Backspace took from the restore buffer in place of the character of `size` bytes at `at`, or spaces
    /// if it is empty (BKCICIADISS043). Where it has more bytes, as 表 which x was typed over (X'955C', and X'7820'
    /// now), it takes the spaces after the character too; where there are no such spaces, it does not fit, and spaces
    /// are put there, as for a character "not valid for the field".
    fn put_back(&mut self, at: usize, size: usize, taken: Option<Vec<u8>>) {
        let mut bytes = taken.unwrap_or_default();
        let has_room = self.content.get(at + size..at + bytes.len()).is_some_and(|rest| rest.iter().all(|b| *b == b' '));
        let length = match bytes.len() <= size {
            true => size,
            false if has_room => bytes.len(),
            false => {
                bytes.clear();
                size
            }
        };
        bytes.resize(length, b' ');
        self.content.splice(at..at + length, bytes);
    }

    /// Fills the last `size` bytes of the field, which a character taken out left, with what Delete or Backspace in
    /// insert mode took from the overflow buffer, or spaces if it is empty (BKCICIADISS043). Where it has more bytes,
    /// it takes the spaces before them too, as an insert leaves them where it pushes out all of a character which
    /// the end cuts in two; where there are no such spaces, the spaces stay.
    fn fill_end(&mut self, size: usize, taken: Option<Vec<u8>>) {
        let mut bytes = taken.unwrap_or_default();
        let length = self.content.len();
        let from = match length.checked_sub(bytes.len()) {
            _ if bytes.len() <= size => length - size,
            Some(from) if self.content[from..length - size].iter().all(|b| *b == b' ') => from,
            _ => return,
        };
        bytes.resize(length - from, b' ');
        self.content.splice(from..length, bytes);
    }

    /// Keeps `size` bytes of `bytes`, without a part of a character: one which the end cuts in two is
    /// left out, and spaces are put in its place. Also gives what was left out.
    fn cut_to(&self, mut bytes: Vec<u8>, size: usize) -> (Vec<u8>, Vec<u8>) {
        let mut out = Vec::new();
        if bytes.len() > size {
            let starts = self.starts_of(&bytes);
            let mut end = size;
            while end > 0 && !starts[end] {
                end -= 1;
            }
            out = bytes.split_off(end);
        }
        bytes.resize(size, b' ');
        (bytes, out)
    }

    /// The characters of the content from `from` on, each by itself.
    fn characters_from(&self, from: usize) -> Vec<Vec<u8>> {
        let starts = self.starts();
        let mut out: Vec<Vec<u8>> = Vec::new();
        for (i, b) in self.content.iter().enumerate().skip(from) {
            match out.last_mut() {
                Some(last) if !starts[i] => last.push(*b),
                _ => out.push(vec![*b]),
            }
        }
        out
    }

    /// The end of the character at `at`, or of those over which `at + length` reaches.
    fn character_end(&self, at: usize, length: usize) -> usize {
        let starts = self.starts();
        let mut end = (at + length).min(starts.len());
        while end < starts.len() && !starts[end] {
            end += 1;
        }
        end
    }

    /// The characters of the item. `None` if nothing was typed.
    pub fn changed(&self) -> Option<Vec<u8>> {
        self.is_changed.then(|| if self.is_blank() { vec![b' '; self.content.len()] } else { self.content.clone() })
    }

    /// Whether BLANK WHEN ZERO makes it blank when the cursor is not in it.
    fn is_blank(&self) -> bool {
        self.is_blank_when_zero && matches!(&self.shape, Shape::Number { before, after, .. } if before.iter().chain(after).all(|b| *b == b'0'))
    }

    pub fn size(&self) -> usize {
        self.content.len()
    }

    /// What is on the screen when the cursor is not in it.
    pub fn left(&self) -> Vec<u8> {
        if self.is_blank() { vec![b' '; self.content.len()] } else { self.shown() }
    }

    /// What is on the screen while it is edited.
    pub fn shown(&self) -> Vec<u8> {
        if self.options.is_secure {
            return vec![b' '; self.content.len()];
        }
        let mut out = shown(&self.kind, &self.content);
        if let (Some(prompt), Shape::Text) = (self.options.prompt, &self.shape) {
            let end = out.iter().rposition(|b| *b != b' ').map_or(0, |i| i + 1);
            out[end..].fill(prompt);
        }
        out
    }

    /// Where the cursor is in the field.
    pub fn cursor(&self) -> usize {
        let last = self.content.len().saturating_sub(1);
        // On the first byte of a character, also when the field is full.
        let Shape::Number { before, after, .. } = &self.shape else { return self.character_start(self.position.min(last)) };
        let digits: Vec<usize> = (0..self.content.len()).filter(|&i| shown(&self.kind, &self.content)[i].is_ascii_digit()).collect();
        // Counted from the last digit, as those before may not be shown.
        let behind = match self.is_after_point {
            true => after.len() - self.position.min(after.len()),
            false => after.len() + before.len() - self.position.min(before.len()),
        };
        match digits.len().checked_sub(behind) {
            Some(i) => digits.get(i).copied().unwrap_or(last),
            None => digits.first().copied().unwrap_or(last),
        }
    }

    /// Goes to the character which is so far into the field.
    pub fn go_to(&mut self, offset: usize) {
        (self.position, self.is_after_point) = (0, matches!(self.shape, Shape::Number { most: 0, .. }));
        while self.cursor() < offset && self.step(true) {}
    }

    /// Moves by one, if it can.
    fn step(&mut self, forward: bool) -> bool {
        let Shape::Number { before, after, most, .. } = &self.shape else {
            let starts = self.starts();
            let is_inside = |i: &usize| starts.get(*i).is_some_and(|s| *s);
            let next = match forward {
                true => (self.position + 1..self.content.len()).find(is_inside),
                false => (0..self.position).rev().find(is_inside),
            };
            self.position = next.unwrap_or(self.position);
            return next.is_some();
        };
        match (self.is_after_point, forward) {
            (false, true) if self.position < before.len() && (self.position + 1 < *most || !after.is_empty()) => self.position += 1,
            (false, true) if !after.is_empty() => (self.position, self.is_after_point) = (0, true),
            (true, true) if self.position + 1 < after.len() => self.position += 1,
            (true, false) if self.position == 0 && *most > 0 => (self.position, self.is_after_point) = (before.len().saturating_sub(1), false),
            (_, false) if self.position > 0 => self.position -= 1,
            _ => return false,
        }
        true
    }

    fn type_text(&mut self, c: char, inserts: bool, kept: &mut Buffers) -> bool {
        let c = match self.options.is_upper {
            Some(true) => c.to_ascii_uppercase(),
            Some(false) => c.to_ascii_lowercase(),
            None => c,
        };
        if c.is_control() {
            return false;
        }
        // One which the encoding of the source has no code for, or more than one, is not taken.
        let Some(new) = Encoding::typed(self.encoding.as_ref(), c) else { return false };
        let size = self.content.len();
        // The last one is typed over again and again, from where it starts.
        let at = self.character_start(self.position.min(size.saturating_sub(1)));
        if at + new.len() > size {
            return false;
        }
        let old = match inserts {
            true => 0,
            // As many columns, and no part of a character stays.
            false => self.character_end(at, new.len()) - at,
        };
        let spaces = old.saturating_sub(new.len());
        if !inserts {
            // What it types over goes into the restore buffer (BKCICIADCFS023).
            kept.push(false, Piece::Text(self.content[at..at + old].to_vec()));
        }
        let mut content = std::mem::take(&mut self.content);
        content.splice(at..at + old, new.iter().copied().chain(std::iter::repeat_n(b' ', spaces)));
        // What an insert pushes beyond the end goes into the overflow buffer, also all of a character which the end
        // cuts in two. The page says so of the key Insert Single Character (uikeyc of Server Express 4.0 SP2); that
        // typing in insert mode does the same is the reading taken.
        let (content, out) = self.cut_to(content, size);
        self.content = content;
        if !out.is_empty() {
            kept.push(true, Piece::Text(out));
        }
        self.position = at + new.len();
        self.is_changed = true;
        true
    }

    fn type_digit(&mut self, c: char, kept: &mut Buffers) -> bool {
        let Shape::Number { before, after, is_negative, shown, most, has_sign } = &mut self.shape else { return false };
        let point = if self.comma_is_point { ',' } else { '.' };
        match c {
            '+' | '-' if *has_sign => *is_negative = c == '-',
            '0'..='9' if !self.is_after_point && self.position < *most => {
                // What it types over goes into the restore buffer (BKCICIADCFS023).
                kept.push(false, Piece::Digit { old: before.get(self.position).copied(), place: Some((false, self.position)) });
                match before.get_mut(self.position) {
                    Some(digit) => *digit = c as u8,
                    None => before.push(c as u8),
                }
                self.position += 1;
                if self.position == *most && !after.is_empty() {
                    (self.position, self.is_after_point) = (0, true);
                }
            }
            // As in a text, the last one is typed over.
            '0'..='9' if !self.is_after_point => {
                let last = before.len() - 1;
                kept.push(false, Piece::Digit { old: Some(before[last]), place: Some((false, last)) });
                before[last] = c as u8;
            }
            '0'..='9' => {
                let at = self.position.min(after.len() - 1);
                kept.push(false, Piece::Digit { old: Some(after[at]), place: Some((true, at)) });
                after[at] = c as u8;
                self.position = at + 1;
            }
            _ if c == point && !self.is_after_point => {
                // What was typed are the last digits, and not the first ones.
                if self.position > 0 {
                    let typed = before[..self.position].to_vec();
                    *before = padded(typed, *shown);
                    // The digits which were typed over had other places.
                    kept.forget_places();
                }
                match after.is_empty() {
                    true => self.position = before.len(),
                    false => (self.position, self.is_after_point) = (0, true),
                }
            }
            _ => return false,
        }
        self.render();
        true
    }

    /// Puts the digits into the content.
    fn render(&mut self) {
        let Shape::Number { before, after, is_negative, .. } = &self.shape else { return };
        let digits: String = before.iter().chain(after).map(|b| *b as char).collect();
        let value: i128 = digits.parse().unwrap_or(0);
        let number = Decimal::new(if *is_negative { -value } else { value }, after.len() as i32);
        let count = digits.len().max(1) as u32;
        let _ = move_to(&self.kind, &mut self.content, Source::Literal(number, count));
        if let Kind::Number(n) = &self.kind {
            n.put(&mut self.content, number, false, false);
        }
        self.is_changed = true;
    }

    fn is_full(&self) -> bool {
        match &self.shape {
            Shape::Text => self.position >= self.content.len(),
            Shape::Number { most, after, .. } if after.is_empty() => self.position >= *most,
            Shape::Number { after, .. } => self.is_after_point && self.position >= after.len(),
        }
    }

    /// The keys which take characters away, with the restore and overflow buffers of Adis (BKCICIADISS043, Standard
    /// Adis Key Functions in uikeyc of Server Express 4.0 SP2). `Err` says why what they do cannot be known.
    fn erase(&mut self, key: Key, inserts: bool, kept: &mut Buffers) -> Result<bool, Adis> {
        // "Data entry of simple numeric and numeric-edited fields with no zero suppression is similar to that for
        // alphanumeric fields" (uiadis of Server Express 4.0 SP2).
        let is_simple = matches!(&self.shape, Shape::Number { shown, most, .. } if shown == most);
        // What a clear takes from a number, from the cursor or from the start, as it is shown.
        let cleared = {
            let all = shown(&self.kind, &self.content);
            let from = if key == Key::ClearField { 0 } else { self.cursor().min(all.len()) };
            all[from..].to_vec()
        };
        let (shape, content) = &self.original;
        let size = content.len();
        match (&mut self.shape, key) {
            (_, Key::Undo) => {
                (self.shape, self.content) = (shape.clone(), content.clone());
                (self.position, self.is_changed) = (0, false);
                self.is_after_point = matches!(self.shape, Shape::Number { most: 0, .. });
                // The page of Undo names no buffer; but the digits typed over had other places.
                kept.forget_places();
                return Ok(true);
            }
            (Shape::Text, Key::Backspace) => {
                if !self.step(false) {
                    return Ok(false);
                }
                let at = self.position;
                let length = self.character_end(at, 1) - at;
                match inserts {
                    // The rest moves along, and the overflow buffer fills the end.
                    true => {
                        self.content.drain(at..at + length);
                        self.content.resize(size, b' ');
                        let taken = text_of(kept.pop(true)?)?;
                        self.fill_end(length, taken);
                    }
                    // What the restore buffer has last is put there.
                    false => {
                        let taken = text_of(kept.pop(false)?)?;
                        self.put_back(at, length, taken);
                    }
                }
            }
            (Shape::Text, Key::Delete) => {
                let at = self.character_start(self.position.min(size - 1));
                let end = self.character_end(at, 1);
                kept.push(false, Piece::Text(self.content[at..end].to_vec()));
                self.content.drain(at..end);
                self.position = at;
                self.content.resize(size, b' ');
                let taken = text_of(kept.pop(true)?)?;
                self.fill_end(end - at, taken);
            }
            (Shape::Text, _) => {
                // From left to right, each character into the restore buffer.
                let from = if key == Key::ClearField { 0 } else { self.position.min(size) };
                self.characters_from(from).into_iter().for_each(|c| kept.push(false, Piece::Text(c)));
                self.content[from..].fill(b' ');
                if key == Key::ClearField {
                    self.position = 0;
                }
            }
            (Shape::Number { before, after, .. }, Key::Backspace) => {
                match (self.is_after_point, self.position) {
                    (true, 0) if before.is_empty() => return Ok(false),
                    (true, 0) => (self.position, self.is_after_point) = (before.len(), false),
                    (false, 0) => return Ok(false),
                    _ => {}
                }
                self.position -= 1;
                let i = self.position;
                let taken = kept.pop(false)?;
                match self.is_after_point {
                    // After the decimal point, and in a number without zero suppression, as in a text.
                    true => after[i] = digit_of(&taken)?,
                    false if is_simple => before[i] = digit_of(&taken)?,
                    // "Slightly different" to the left of the decimal point of a number with zero suppression: only
                    // taking back the digit which was typed there last.
                    false => match taken {
                        Some(Piece::Digit { old: Some(digit), place: Some((false, at)) }) if at == i => before[i] = digit,
                        Some(Piece::Digit { old: None, place: Some((false, at)) }) if at == i && i + 1 == before.len() => _ = before.pop(),
                        Some(Piece::Number) => return Err(Adis::Number),
                        _ => return Err(Adis::LeftOfPoint),
                    },
                }
                self.render();
            }
            (Shape::Number { before, after, shown, .. }, Key::Delete) => {
                // The digit is not put into the restore buffer. Numbers put nothing into the overflow buffer, so what
                // is there came from another field, which `pop` refuses, or gives as a space when it is spaces.
                let is_in = self.is_after_point || self.position < before.len();
                if is_in {
                    let taken = kept.pop(true)?;
                    debug_assert!(taken.is_none(), "a number has nothing of its own in the overflow buffer");
                }
                if self.is_after_point {
                    let at = self.position.min(after.len() - 1);
                    after.remove(at);
                    after.push(b'0');
                } else if self.position < before.len() {
                    before.remove(self.position);
                    while before.len() < *shown {
                        before.push(b'0');
                    }
                } else {
                    return Ok(false);
                }
                self.render();
            }
            (Shape::Number { before, after, shown, is_negative, .. }, key) => {
                // From left to right, the digits of a number without zero suppression as in a text; what else is
                // cleared cannot be taken back, see NUMBER.
                match is_simple && cleared.iter().all(u8::is_ascii_digit) {
                    true => cleared.iter().for_each(|d| kept.push(false, Piece::Text(vec![*d]))),
                    false => kept.push(false, Piece::Number),
                }
                let from = if key == Key::ClearField { (false, 0) } else { (self.is_after_point, self.position) };
                if !from.0 {
                    before.truncate(from.1);
                    while before.len() < *shown {
                        before.push(b'0');
                    }
                }
                after[if from.0 { from.1 } else { 0 }..].fill(b'0');
                if key == Key::ClearField {
                    *is_negative = false;
                    (self.position, self.is_after_point) = (0, before.is_empty() && !after.is_empty() && self.is_after_point);
                }
                self.render();
            }
        }
        self.is_changed = true;
        Ok(true)
    }

    /// Whether the field can be left as it is.
    fn is_complete(&self) -> bool {
        let is_empty = |b: u8| b == b' ';
        match &self.shape {
            Shape::Text => {
                let text = &self.content;
                let has_any = text.iter().any(|b| !is_empty(*b));
                let is_full = text.first().zip(text.last()).is_none_or(|(a, b)| !is_empty(*a) && !is_empty(*b));
                (has_any || !self.options.is_required) && (is_full || !has_any || !self.options.has_to_be_full)
            }
            Shape::Number { before, after, most, shown, .. } => {
                let is_zero = before.iter().chain(after).all(|b| *b == b'0');
                // Without zero suppression FULL has no effect.
                let is_full = shown == most || before.len() == *most;
                (!is_zero || !self.options.is_required) && (is_full || is_zero || !self.options.has_to_be_full)
            }
        }
    }

    /// What becomes of a text when the cursor leaves it.
    fn leave(&mut self) {
        if !self.is_changed || self.shape != Shape::Text {
            return;
        }
        let end = self.content.iter().rposition(|b| *b != b' ').map_or(0, |i| i + 1);
        let fill = if self.options.fills_with_zeros { b'0' } else { b' ' };
        let spaces = self.content.len() - end;
        match self.kind {
            Kind::RightText => {
                self.content.rotate_right(spaces);
                self.content[..spaces].fill(fill);
            }
            _ => self.content[end..].fill(fill),
        }
    }
}

fn padded(digits: Vec<u8>, least: usize) -> Vec<u8> {
    let mut out = vec![b'0'; least.saturating_sub(digits.len())];
    out.extend(digits);
    out
}

/// The restore buffer and the overflow buffer of Adis, which are filled as the fields of an ACCEPT are edited, the
/// last in first out (Standard Adis Key Functions in uikeyc of Server Express 4.0 SP2; 機能 14 in BKCICIADISS043 of
/// Visual COBOL 11.0).
/// - Typing over a character puts it into the restore buffer, as the default of the ADISCTRL option "Auto-restore
///   during backspace in replacement editing mode" restores "previously overtyped characters" (BKCICIADCFS023); so do
///   Delete (not in a number), Clear to End of Field and Clear Field. Backspace in replace mode takes from it.
/// - What Insert Single Character pushes beyond the end of a field goes into the overflow buffer, and so, as the reading
///   taken, does what typing in insert mode pushes out; Delete, and Backspace in insert
///   mode, fill the end of the field from it.
/// - The pages name no size, so none is taken. The retype buffer is not kept: only Retype Character reads it, and no
///   key here has that function.
/// - The pages tell neither whether moving to another field empties the buffers nor whether the end of an ACCEPT does
///   (only Clear Screen is said to): where the two readings give another character, the key is not supported.
#[derive(Clone, Debug, Default)]
struct Buffers {
    restore: Vec<Kept>,
    overflow: Vec<Kept>,
    /// How many things were put into them, in all, and how many when the cursor last came into another field.
    count: usize,
    entered: usize,
    /// Whether an earlier ACCEPT left in the restore buffer, and in the overflow buffer, what is not a space.
    earlier: [bool; 2],
}

#[derive(Clone, Debug)]
struct Kept {
    piece: Piece,
    /// The count of things put into the buffers when it was put there.
    when: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Piece {
    /// Characters of a text: one, or those which one character typed took the place of (two of one byte which a
    /// character of two bytes took, or what an insert pushed out), as they were.
    Text(Vec<u8>),
    /// The digit which a digit typed into a number took the place of, `None` where it made the number one digit
    /// longer, and its place: after the decimal point, and which digit there. The place is `None` once the decimal
    /// point moved the digits, or Undo brought the field back.
    Digit { old: Option<u8>, place: Option<(bool, usize)> },
    /// What Clear to End of Field or Clear Field took from a number with zero suppression, or from one where it took
    /// characters other than digits.
    Number,
}

impl Piece {
    fn is_spaces(&self) -> bool {
        matches!(self, Piece::Text(t) if t.iter().all(|b| *b == b' '))
    }
}

const ANOTHER_FIELD: &str = "Backspace or Delete taking back a character which went into the restore or overflow buffer of Adis before the cursor came into this field, as the pages (BKCICIADISS043 of Visual COBOL 11.0, uikeyc of Server Express 4.0 SP2) do not tell whether moving to another field empties these buffers; only Clear Screen is said to";
const EARLIER: &str = "Backspace or Delete with an empty restore or overflow buffer of Adis after an earlier ACCEPT left characters in it, as the pages (BKCICIADISS043 of Visual COBOL 11.0, uikeyc of Server Express 4.0 SP2) do not tell whether the end of an ACCEPT empties these buffers; only Clear Screen is said to";
const LEFT_OF_POINT: &str = "Backspace to the left of the decimal point of a numeric field with zero suppression other than right after a digit was typed there, as the pages (BKCICIADISS043 of Visual COBOL 11.0, uikeyc of Server Express 4.0 SP2) say only that it acts \"slightly different\" there, with the effect of \"reversing the effect of typing a character\"; only fields \"with no zero suppression\" are \"similar to that for alphanumeric fields\" (uiadis of Server Express 4.0 SP2)";
const NUMBER: &str = "Backspace taking back from the restore buffer of Adis what Clear to End of Field or Clear Field took from a numeric field with zero suppression, or from one where it took characters other than digits, as the pages (BKCICIADISS043 of Visual COBOL 11.0, uikeyc of Server Express 4.0 SP2) do not tell which of its characters (digits, suppressed positions, decimal point, editing symbols, sign) these put there";
const LENGTHENED: &str = "Backspace taking back from the restore buffer of Adis, at another place, a digit which made a numeric field with zero suppression one digit longer and so typed over no character, as the pages (BKCICIADISS043 of Visual COBOL 11.0, uikeyc of Server Express 4.0 SP2) do not tell what is put back for it";

/// What Backspace or Delete would do with the restore and overflow buffers of Adis where the pages do not settle it:
/// points of behaviour no manual settles (crates/cobaltite-rules/unspecified/screens.toml).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adis {
    /// USC031
    AnotherField,
    /// USC032
    Earlier,
    /// USC035
    LeftOfPoint,
    /// USC033
    Number,
    /// USC034
    Lengthened,
}

impl Adis {
    /// The text of the refusal under `policy`, see [`program::unsettled`].
    pub fn refusal(self, policy: &cobaltite_rules::unspecified::Policy) -> String {
        let all = cobaltite_rules::unspecified::registry();
        let (decision, why) = match self {
            Adis::AnotherField => (all.decide("USC031", policy), ANOTHER_FIELD),
            Adis::Earlier => (all.decide("USC032", policy), EARLIER),
            Adis::LeftOfPoint => (all.decide("USC035", policy), LEFT_OF_POINT),
            Adis::Number => (all.decide("USC033", policy), NUMBER),
            Adis::Lengthened => (all.decide("USC034", policy), LENGTHENED),
        };
        program::unsettled(decision, &format!("not supported: {why}"))
    }
}

impl Buffers {
    fn push(&mut self, overflow: bool, piece: Piece) {
        self.count += 1;
        let kept = Kept { piece, when: self.count };
        match overflow {
            true => self.overflow.push(kept),
            false => self.restore.push(kept),
        }
    }

    /// What Backspace or Delete takes from a buffer, `None` if it is empty. What went there before the cursor came
    /// into this field, or an empty buffer after an earlier ACCEPT, cannot be known; but spaces are spaces, or
    /// zeros, in both readings.
    fn pop(&mut self, overflow: bool) -> Result<Option<Piece>, Adis> {
        let (stack, earlier) = match overflow {
            true => (&mut self.overflow, self.earlier[1]),
            false => (&mut self.restore, self.earlier[0]),
        };
        match stack.last() {
            None if earlier => Err(Adis::Earlier),
            None => Ok(None),
            Some(kept) if kept.when <= self.entered && kept.piece.is_spaces() => {
                stack.pop();
                Ok(None)
            }
            Some(kept) if kept.when <= self.entered => Err(Adis::AnotherField),
            Some(_) => Ok(stack.pop().map(|kept| kept.piece)),
        }
    }

    fn forget_places(&mut self) {
        for kept in &mut self.restore {
            if let Piece::Digit { place, .. } = &mut kept.piece {
                *place = None;
            }
        }
    }
}

/// The digit which Backspace in a number puts back from what it took from the restore buffer: a zero for an empty
/// buffer or what is not a digit (BKCICIADISS043).
fn digit_of(taken: &Option<Piece>) -> Result<u8, Adis> {
    match taken {
        Some(Piece::Digit { old: Some(digit), .. }) => Ok(*digit),
        Some(Piece::Text(t)) if t.len() == 1 && t[0].is_ascii_digit() => Ok(t[0]),
        None | Some(Piece::Text(_)) => Ok(b'0'),
        Some(Piece::Digit { old: None, .. }) => Err(Adis::Lengthened),
        Some(Piece::Number) => Err(Adis::Number),
    }
}

/// The characters which Backspace or Delete in a text took from a buffer.
fn text_of(taken: Option<Piece>) -> Result<Option<Vec<u8>>, Adis> {
    match taken {
        None => Ok(None),
        Some(Piece::Text(t)) => Ok(Some(t)),
        Some(Piece::Digit { old: Some(digit), .. }) => Ok(Some(vec![digit])),
        // Only from another field, which `pop` does not give.
        Some(Piece::Digit { old: None, .. }) => Err(Adis::Lengthened),
        Some(Piece::Number) => Err(Adis::Number),
    }
}

/// What ended an ACCEPT.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    Enter,
    /// The last field was full, and has AUTO.
    Full,
    Function(u8),
}

/// What a key did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reaction {
    Done,
    Refused,
    Ended(Ended),
    /// What the key does is not settled by the manuals: a point of behaviour no manual settles.
    Unsettled(Adis),
}

/// The fields of one ACCEPT, in the order in which they are filled in.
pub struct Form {
    pub fields: Vec<Field>,
    pub current: usize,
    inserts: bool,
    /// Which function keys end it, by their numbers.
    functions: Vec<u8>,
    columns: usize,
    kept: Buffers,
}

impl Form {
    /// There has to be at least one field.
    pub fn new(fields: Vec<Field>, functions: Vec<u8>, columns: usize) -> Form {
        Form { fields, current: 0, inserts: false, functions, columns, kept: Buffers::default() }
    }

    /// After earlier ACCEPTs which left in the restore buffer, and in the overflow buffer, what is not a space, as
    /// [`Form::left`] tells.
    pub fn after(mut self, left: [bool; 2]) -> Form {
        self.kept.earlier = left;
        self
    }

    /// Whether this ACCEPT, or an earlier one, left in the restore buffer, and in the overflow buffer, what is not a
    /// space.
    pub fn left(&self) -> [bool; 2] {
        let has = |stack: &[Kept]| stack.iter().any(|k| !k.piece.is_spaces());
        [self.kept.earlier[0] || has(&self.kept.restore), self.kept.earlier[1] || has(&self.kept.overflow)]
    }

    /// Where the cursor is on the screen.
    pub fn cursor(&self) -> usize {
        let field = &self.fields[self.current];
        field.at + field.cursor()
    }

    /// Goes to this place, if a field is there.
    pub fn go_to(&mut self, place: usize) -> bool {
        let found = self.fields.iter().position(|f| (f.at..f.at + f.size()).contains(&place));
        if let Some(i) = found {
            if i != self.current {
                self.kept.entered = self.kept.count;
            }
            self.current = i;
            let offset = place - self.fields[i].at;
            self.fields[i].go_to(offset);
        }
        found.is_some()
    }

    fn select(&mut self, field: usize, at_end: bool) -> Reaction {
        if field != self.current {
            if !self.fields[self.current].is_complete() {
                return Reaction::Refused;
            }
            self.fields[self.current].leave();
            self.kept.entered = self.kept.count;
        }
        self.current = field;
        self.fields[field].go_to(if at_end { usize::MAX } else { 0 });
        Reaction::Done
    }

    /// The nearest field on another line.
    fn vertical(&self, down: bool) -> Option<usize> {
        let (line, column) = (self.cursor() / self.columns, self.cursor() % self.columns);
        let of = |f: &Field| (f.at / self.columns, f.at % self.columns);
        let others = self.fields.iter().enumerate().filter(|(_, f)| if down { of(f).0 > line } else { of(f).0 < line });
        others.min_by_key(|(_, f)| (of(f).0.abs_diff(line), of(f).1.abs_diff(column))).map(|(i, _)| i)
    }

    /// The end by TIME-OUT: what was typed stays as Enter would leave it, but FULL and REQUIRED are not asked
    /// (HRLHLHPDF801).
    pub fn time_is_over(&mut self) {
        self.fields[self.current].leave();
    }

    pub fn key(&mut self, key: Key) -> Reaction {
        let last = self.fields.len() - 1;
        let inserts = self.inserts;
        let field = &mut self.fields[self.current];
        let done = |did: bool| if did { Reaction::Done } else { Reaction::Refused };
        match key {
            Key::Character(c) => {
                let did = match field.shape {
                    Shape::Text => field.type_text(c, inserts, &mut self.kept),
                    Shape::Number { .. } => field.type_digit(c, &mut self.kept),
                };
                if !did || !field.is_full() || !field.options.skips || !field.is_complete() {
                    return done(did);
                }
                if self.current < last {
                    return self.select(self.current + 1, false);
                }
                field.leave();
                Reaction::Ended(Ended::Full)
            }
            Key::Enter if !field.is_complete() => {
                field.go_to(0);
                Reaction::Refused
            }
            Key::Enter => {
                field.leave();
                Reaction::Ended(Ended::Enter)
            }
            Key::Function(n) if self.functions.contains(&n) => {
                field.leave();
                Reaction::Ended(Ended::Function(n))
            }
            Key::Function(_) => Reaction::Refused,
            Key::Tab if self.current < last => self.select(self.current + 1, false),
            Key::BackTab if self.current > 0 => self.select(self.current - 1, false),
            Key::Tab | Key::BackTab => Reaction::Refused,
            Key::Right if field.step(true) => Reaction::Done,
            Key::Left if field.step(false) => Reaction::Done,
            Key::Right if self.current < last => self.select(self.current + 1, false),
            Key::Left if self.current > 0 => self.select(self.current - 1, true),
            Key::Left | Key::Right => Reaction::Refused,
            Key::Up | Key::Down => match self.vertical(key == Key::Down) {
                Some(i) => self.select(i, false),
                None => Reaction::Refused,
            },
            Key::Home => self.select(self.current, false),
            Key::End => self.select(self.current, true),
            Key::Insert => {
                // Numbers are only typed over.
                self.inserts = !self.inserts;
                Reaction::Done
            }
            Key::Backspace | Key::Delete | Key::ClearField | Key::ClearToEnd | Key::Undo => match field.erase(key, inserts, &mut self.kept) {
                Ok(did) => done(did),
                Err(why) => Reaction::Unsettled(why),
            },
        }
    }
}

/// The keys of one ACCEPT as they are in a description: characters as they are, and others
/// like `{Tab}`. `{{}` is a brace.
pub fn keys_of(text: &str) -> Result<Vec<Key>, String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        if c != '{' {
            out.push(Key::Character(c));
            continue;
        }
        let end = rest.find('}').ok_or_else(|| format!("there is a {{ without }} in {text:?}"))?;
        let name = &rest[..end];
        rest = &rest[end + 1..];
        out.push(match name.to_lowercase().as_str() {
            "{" => Key::Character('{'),
            "enter" => Key::Enter,
            "tab" => Key::Tab,
            "backtab" => Key::BackTab,
            "left" => Key::Left,
            "right" => Key::Right,
            "up" => Key::Up,
            "down" => Key::Down,
            "home" => Key::Home,
            "end" => Key::End,
            "backspace" => Key::Backspace,
            "delete" => Key::Delete,
            "insert" => Key::Insert,
            "clearfield" => Key::ClearField,
            "cleartoend" => Key::ClearToEnd,
            "undo" => Key::Undo,
            "esc" => Key::Function(0),
            "pgup" => Key::Function(53),
            "pgdn" => Key::Function(54),
            other => match other.strip_prefix('f').and_then(|n| n.parse().ok()) {
                Some(n @ 1..=10) => Key::Function(n),
                Some(n @ 11..=12) => Key::Function(n + 80),
                _ => return Err(format!("there is no key {{{name}}}")),
            },
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Editing, Number};

    fn zoned(digits: u32, scale: i32, signed: bool) -> Kind {
        Kind::Number(Number { repr: Repr::Zoned(SignPlace::Last), digits, scale, signed, signs: crate::Signs::Ascii })
    }

    fn field(kind: &Kind, content: &str, options: FieldOptions) -> Field {
        Field::new(0, kind, content.as_bytes(), options, Paint::default(), false)
    }

    fn content(f: &Form) -> String {
        String::from_utf8(f.fields[f.current].content.clone()).unwrap()
    }

    fn form(kind: &Kind, content: &str) -> Form {
        Form::new(vec![field(kind, content, FieldOptions::default())], Vec::new(), 80)
    }

    /// An item of the SCREEN SECTION with BLANK WHEN ZERO shows its zero only while the cursor is in it, and is moved as spaces
    /// (HRLHLHPDF506); one of the data, which has spaces, shows them.
    #[test]
    fn blank_when_zero_in_the_current_field_hrlhlhpdf506() {
        for (picture, shown) in [("99", "00"), ("ZZ9", "  0"), ("**9", "**0"), ("Z9.99", " 0.00")] {
            let scale = if picture.contains('.') { 2 } else { 0 };
            let digits = picture.bytes().filter(|b| *b != b'.').count() as u32;
            let kind = Kind::Edited(Editing::numeric(picture, digits, scale, false, true).unwrap());
            let blank = vec![b' '; picture.len()];
            let of = |f: Field| Form::new(vec![f.clone(), f], Vec::new(), 80);
            let mut f = of(Field::new(0, &kind, &blank, FieldOptions { shows_zero: true, ..FieldOptions::default() }, Paint::default(), false));
            assert_eq!((String::from_utf8(f.fields[0].shown()).unwrap().as_str(), f.fields[0].left()), (shown, blank.clone()), "{picture}");
            assert!(f.fields[0].changed().is_none(), "{picture}");
            f.key(Key::Character('0'));
            assert_eq!((f.fields[0].changed(), f.fields[0].left()), (Some(blank.clone()), blank.clone()), "{picture}");
            let f = of(Field::new(0, &kind, &blank, FieldOptions::default(), Paint::default(), false));
            assert_eq!((f.fields[0].shown(), f.fields[0].left()), (blank.clone(), blank), "{picture}");
        }
    }

    #[test]
    fn places() {
        let mut s = Screen::new(3, 10);
        let none = Paint::default();
        assert_eq!(s.place(Verb::Display, 1, 1), 0);
        s.write(Verb::Display, 8, b"ABC", &none);
        assert_eq!(s.text(), "        AB\nC\n");
        assert_eq!((s.place(Verb::Display, 0, 0), s.place(Verb::Accept, 0, 0)), (11, 0));
        assert_eq!((s.place(Verb::Display, 0, 3), s.place(Verb::Display, 1, 0)), (22, 1));
        assert_eq!(s.place(Verb::Display, 1, 25), 24);
        assert_eq!(s.place(Verb::Display, 9, 2), 21);
        assert_eq!(s.text(), "C\n");
        s.write(Verb::Display, 28, b"XYZ", &none);
        assert_eq!(s.text(), "C\n\n        XY\n");
        s.clear_to_end_of_line(29, &none);
        assert_eq!(s.text(), "C\n\n        X\n");
        s.cursor = 20;
        s.print(b"ab\ncd");
        assert_eq!(s.text(), "\nab      X\ncd\n");
    }

    #[test]
    fn looks() {
        let mut s = Screen::new(1, 4);
        s.clear_all(&Paint { foreground: Some(6), background: Some(1), ..Paint::default() });
        s.write(Verb::Display, 0, b"A", &Paint { is_bright: Some(true), ..Paint::default() });
        s.write(Verb::Display, 1, b"B", &Paint { background: Some(4), blinks: true, ..Paint::default() });
        let of = |i: usize| (s.cells[i].look.foreground, s.cells[i].look.background, s.cells[i].look.blinks);
        assert_eq!([of(0), of(1), of(2)], [(14, 1, false), (6, 4, true), (6, 1, false)]);
        s.clear_all(&Paint::default());
        assert_eq!((s.cells[0].look.foreground, s.cells[0].look.background), (7, 0));
    }

    /// The examples of the manual: what is there after each key.
    #[test]
    fn numbers() {
        let typed = |f: &mut Form, c: char| {
            let reaction = f.key(if c == '<' { Key::Backspace } else { Key::Character(c) });
            assert_eq!(reaction, Reaction::Done, "{c}");
            content(f)
        };
        let mut f = form(&zoned(5, 0, false), "00000");
        let all: Vec<String> = "124<.".chars().map(|c| typed(&mut f, c)).collect();
        assert_eq!(all, ["10000", "12000", "12400", "12000", "00012"]);

        let edited = Kind::Edited(Editing::numeric("ZZZ99.99", 7, 2, false, false).unwrap());
        let mut f = form(&edited, "   00.00");
        let all: Vec<String> = "123.4".chars().map(|c| typed(&mut f, c)).collect();
        assert_eq!(all, ["   10.00", "   12.00", "  123.00", "  123.00", "  123.40"]);
        // After five digits it goes to the decimals by itself.
        let mut f = form(&edited, "   00.00");
        "1234567".chars().for_each(|c| _ = typed(&mut f, c));
        assert_eq!(content(&f), "12345.67");
    }

    #[test]
    fn signs() {
        let mut f = form(&zoned(3, 1, true), "000");
        assert_eq!(f.key(Key::Character('x')), Reaction::Refused);
        "12-5".chars().for_each(|c| assert_eq!(f.key(Key::Character(c)), Reaction::Done));
        assert_eq!((content(&f), f.fields[0].shown()), ("12u".into(), b"125".to_vec()));
        let mut f = form(&zoned(3, 0, false), "000");
        assert_eq!(f.key(Key::Character('-')), Reaction::Refused);
        assert!(f.fields[0].changed().is_none());
    }

    #[test]
    fn texts() {
        let mut f = form(&Kind::Text, "ABCD");
        let mut go = |keys: &[Key]| {
            keys.iter().for_each(|k| _ = f.key(*k));
            (content(&f), f.cursor())
        };
        assert_eq!(go(&[Key::Character('x'), Key::Character('y')]), ("xyCD".into(), 2));
        assert_eq!(go(&[Key::Backspace]), ("xBCD".into(), 1));
        assert_eq!(go(&[Key::Insert, Key::Character('1')]), ("x1BC".into(), 2));
        // Backspace in insert mode fills the end with D, which the insert pushed out; Delete puts B into the restore
        // buffer and fills the end with a space, as the overflow buffer is empty (BKCICIADISS043).
        assert_eq!(go(&[Key::Backspace, Key::Delete]), ("xCD ".into(), 1));
        assert_eq!(go(&[Key::End, Key::Insert, Key::Character('7'), Key::Character('8')]), ("xCD8".into(), 3));
        assert_eq!(go(&[Key::ClearField]), ("    ".into(), 0));
        assert_eq!(go(&[Key::Undo]), ("ABCD".into(), 0));
        assert_eq!(go(&[Key::Character('é'), Key::Character('z')]), ("ézD".into(), 3));
    }

    /// A character typed into an item of a program whose source is in Shift_JIS or EUC-JP is the bytes of its code
    /// there, as the literals of the program have it (RUNTIME-ENCODING, GUID-12D27CD2); the cursor goes over its
    /// characters, also over 表, X'955C' in Shift_JIS, whose second byte is the backslash of ASCII. ∪, which Shift_JIS
    /// has two codes for (X'81BE', X'879B'), and 한, which neither has, are not taken.
    #[test]
    fn texts_in_the_encoding_of_the_source_guid_12d27cd2() {
        // As the executor of the program gives it, with the helpers of cobaltite-core.
        let of = |name: &str| Encoding {
            name: name.to_string(),
            starts: |b, e| cobaltite_core::util::character_starts_with(b, Some(e)),
            bytes_of: |c, e| cobaltite_core::util::encode_with(&c.to_string(), Some(e)).ok(),
        };
        for encoding in ["Shift_JIS", "EUC-JP"] {
            let bytes = |text: &str| cobaltite_core::util::encode_with(text, Some(encoding)).unwrap();
            let field = Field::new(0, &Kind::Text, b"ABCDEF", FieldOptions::default(), Paint::default(), false).in_encoding(Some(of(encoding)));
            let mut f = Form::new(vec![field], Vec::new(), 80);
            let mut go = |keys: &[Key]| {
                let reactions: Vec<Reaction> = keys.iter().map(|k| f.key(*k)).collect();
                (f.fields[0].content.clone(), f.cursor(), reactions)
            };
            let done = |n: usize| vec![Reaction::Done; n];
            assert_eq!(go(&[Key::Character('表')]), (bytes("表CDEF"), 2, done(1)), "{encoding}");
            let refused = if encoding == "Shift_JIS" { '∪' } else { '한' };
            assert_eq!(go(&[Key::Character(refused)]), (bytes("表CDEF"), 2, vec![Reaction::Refused]), "{encoding}");
            assert_eq!(go(&[Key::Left]), (bytes("表CDEF"), 0, done(1)), "{encoding}");
            assert_eq!(go(&[Key::Right, Key::Left, Key::Delete]), (bytes("CDEF  "), 0, done(3)), "{encoding}");
            assert_eq!(go(&[Key::Character('日'), Key::Left, Key::Character('z')]), (bytes("z EF  "), 1, done(3)), "{encoding}");
            assert_eq!(go(&[Key::End, Key::Left, Key::Character('表')]), (bytes("z EF表"), 4, done(3)), "{encoding}");
            // Backspace while typing over brings back the spaces which 表 was typed over, which Delete left, and not
            // EF, which ABCDEF had there at first (BKCICIADISS043).
            assert_eq!(go(&[Key::Backspace]), (bytes("z EF  "), 4, done(1)), "{encoding}");
        }
        let sjis = of("Shift_JIS");
        assert_eq!(Encoding::typed(Some(&sjis), '表'), Some(vec![0x95, 0x5C]));
        assert_eq!(Encoding::typed(Some(&sjis), '∪'), None);
        assert_eq!(Encoding::typed(None, '表'), Some("表".as_bytes().to_vec()));
    }

    /// No part of a character of Shift_JIS stays in an item (GUID-12D27CD2): Delete at the end of a full field takes
    /// all of its last character, where the cursor is, on its first byte; Backspace while typing over brings back all
    /// of 表 which x was typed over; an insert drops all of a character which it pushes beyond the end.
    #[test]
    fn no_part_of_a_character_stays_in_shift_jis_guid_12d27cd2() {
        let sjis = |text: &str| cobaltite_core::util::encode_with(text, Some("Shift_JIS")).unwrap();
        let encoding = || Encoding {
            name: "Shift_JIS".into(),
            starts: |b, e| cobaltite_core::util::character_starts_with(b, Some(e)),
            bytes_of: |c, e| cobaltite_core::util::encode_with(&c.to_string(), Some(e)).ok(),
        };
        let form = |content: &str| {
            let field = Field::new(0, &Kind::Text, &sjis(content), FieldOptions::default(), Paint::default(), false).in_encoding(Some(encoding()));
            Form::new(vec![field], Vec::new(), 80)
        };
        let typed = |f: &mut Form, keys: &[Key]| {
            keys.iter().for_each(|k| _ = f.key(*k));
            (f.fields[0].content.clone(), f.cursor())
        };
        // '日本{Delete}' into PIC X(4): X'93FA2020', not X'93FA9620'.
        let mut f = form("    ");
        assert_eq!(typed(&mut f, &[Key::Character('日'), Key::Character('本')]), (sjis("日本"), 2));
        assert_eq!(typed(&mut f, &[Key::Delete]), (sjis("日  "), 2));
        // {End} on a field which ends in 表: the cursor is on X'95', and Delete takes X'955C'.
        let mut f = form("AB表");
        assert_eq!(typed(&mut f, &[Key::End]), (sjis("AB表"), 2));
        assert_eq!(typed(&mut f, &[Key::Delete]), (sjis("AB  "), 2));
        // UPDATE of '表CD', x typed over 表, then Backspace: '表CD' again.
        let mut f = form("表CD");
        assert_eq!(typed(&mut f, &[Key::Character('x')]), (sjis("x CD"), 1));
        assert_eq!(typed(&mut f, &[Key::Backspace]), (sjis("表CD"), 0));
        // x and then y typed over 表: Backspace leaves the space which typing x left.
        assert_eq!(typed(&mut f, &[Key::Character('x'), Key::Character('y'), Key::Backspace]), (sjis("x CD"), 1));
        // 'ABCD表' in PIC X(6), Insert, x: 'xABCD ', not 'xABCD' X'95'.
        let mut f = form("ABCD表");
        assert_eq!(typed(&mut f, &[Key::Insert, Key::Character('x')]), (sjis("xABCD "), 1));
    }

    /// The keys of a field of one ACCEPT, and then its content, its cursor and what the last key did.
    fn after_keys(f: &mut Form, keys: &[Key]) -> (String, usize, Reaction) {
        let last = keys.iter().map(|k| f.key(*k)).last().expect("has keys");
        (content(f), f.cursor(), last)
    }

    /// Backspace in replace mode puts there what it takes from the restore buffer, the last first, and a space when
    /// it is empty: Standard Adis Key Functions, Backspace Character (uikeyc of Server Express 4.0 SP2; 機能 14 of
    /// BKCICIADISS043 of Visual COBOL 11.0). Typing over, Delete, Clear to End of Field and Clear Field fill it.
    #[test]
    fn backspace_takes_from_the_restore_buffer_bkciciadiss043() {
        use Key::*;
        // After Delete: B, which Delete took, and not A, which was there at first.
        let mut f = form(&Kind::Text, "ABCD");
        assert_eq!(after_keys(&mut f, &[Right, Delete]), ("ACD ".into(), 1, Reaction::Done));
        assert_eq!(after_keys(&mut f, &[Backspace]), ("BCD ".into(), 0, Reaction::Done));
        // After typing over at a place which the cursor keys went to: C, which was typed over last.
        let mut f = form(&Kind::Text, "ABCD");
        assert_eq!(after_keys(&mut f, &[Right, Right, Character('x'), Left, Left, Backspace]), ("CBxD".into(), 0, Reaction::Done));
        // After Clear to End of Field, which puts C and then D there: D first, then C.
        let mut f = form(&Kind::Text, "ABCD");
        assert_eq!(after_keys(&mut f, &[Right, Right, ClearToEnd]), ("AB  ".into(), 2, Reaction::Done));
        assert_eq!(after_keys(&mut f, &[Backspace]), ("AD  ".into(), 1, Reaction::Done));
        assert_eq!(after_keys(&mut f, &[Backspace]), ("CD  ".into(), 0, Reaction::Done));
        assert_eq!(after_keys(&mut f, &[Backspace]), ("CD  ".into(), 0, Reaction::Refused));
        // After Clear Field the characters are there to be taken back: D first.
        let mut f = form(&Kind::Text, "ABCD");
        assert_eq!(after_keys(&mut f, &[ClearField, Right, Backspace]), ("D   ".into(), 0, Reaction::Done));
        // An empty buffer gives a space.
        let mut f = form(&Kind::Text, "ABCD");
        assert_eq!(after_keys(&mut f, &[Right, Backspace]), (" BCD".into(), 0, Reaction::Done));
        // Where a character was typed into the last place, the cursor does not move first.
        let mut f = form(&Kind::Text, "ABC");
        assert_eq!(after_keys(&mut f, &[Character('x'), Character('y'), Character('z')]), ("xyz".into(), 2, Reaction::Done));
        assert_eq!(after_keys(&mut f, &[Backspace]), ("xyC".into(), 2, Reaction::Done));
    }

    /// Typing over a character puts it into the restore buffer, as the default of the ADISCTRL option "Auto-restore
    /// during backspace in replacement editing mode" restores "previously overtyped characters" (BKCICIADCFS023 of
    /// Visual COBOL 11.0, uiadcf of Server Express 4.0 SP2). The example of uiadis: 12400, Backspace, 12000.
    #[test]
    fn typing_over_fills_the_restore_buffer_bkciciadcfs023() {
        use Key::*;
        let mut f = form(&Kind::Text, "ABCD");
        assert_eq!(after_keys(&mut f, &[Character('w'), Character('x'), Character('y'), Backspace, Backspace]), ("wBCD".into(), 1, Reaction::Done));
        // What is left is told to the next ACCEPT; spaces are not, as they are what an empty buffer gives too.
        assert_eq!(f.left(), [true, false]);
        let mut f = form(&Kind::Text, "    ");
        after_keys(&mut f, &[Character('w'), Character('x')]);
        assert_eq!(f.left(), [false, false]);
        let mut f = form(&zoned(5, 0, false), "00000");
        assert_eq!(after_keys(&mut f, &[Character('1'), Character('2'), Character('4'), Backspace]), ("12000".into(), 2, Reaction::Done));
    }

    /// In insert mode Backspace moves the rest of the field along and fills the end from the overflow buffer, which an
    /// insert pushed characters into; Delete does so in both modes, and puts the character it takes into the restore
    /// buffer (BKCICIADISS043; Backspace Character, Delete Character, Insert Single Character in uikeyc).
    #[test]
    fn the_end_is_filled_from_the_overflow_buffer_bkciciadiss043() {
        use Key::*;
        let mut f = form(&Kind::Text, "ABCD");
        assert_eq!(after_keys(&mut f, &[Insert, Character('x'), Character('y')]), ("xyAB".into(), 2, Reaction::Done));
        assert_eq!(after_keys(&mut f, &[Backspace]), ("xABC".into(), 1, Reaction::Done));
        assert_eq!(after_keys(&mut f, &[Delete]), ("xBCD".into(), 1, Reaction::Done));
        assert_eq!(after_keys(&mut f, &[Delete]), ("xCD ".into(), 1, Reaction::Done));
        // Delete took A and then B: Backspace in replace mode puts B back.
        assert_eq!(after_keys(&mut f, &[Insert, Backspace]), ("BCD ".into(), 0, Reaction::Done));
        // Delete in replace mode.
        let mut f = form(&Kind::Text, "ABCD");
        assert_eq!(after_keys(&mut f, &[Insert, Character('x'), Insert, Delete]), ("xBCD".into(), 1, Reaction::Done));
        assert_eq!(f.left(), [true, false]);
    }

    /// In a number Backspace takes back what was typed: after the decimal point a digit from the restore buffer, or a
    /// zero when it is empty, and so to the left of it in a number without zero suppression, as "Data entry of simple
    /// numeric and numeric-edited fields with no zero suppression is similar to that for alphanumeric fields" (uiadis
    /// of Server Express 4.0 SP2). With zero suppression, where the pages say only that it acts "slightly different"
    /// to the left of the point, only the digit typed there last. Delete does not put the digit into the restore
    /// buffer (BKCICIADISS043, uikeyc).
    #[test]
    fn backspace_in_numbers_bkciciadiss043() {
        use Key::*;
        let mut f = form(&zoned(2, 2, false), "45");
        assert_eq!(after_keys(&mut f, &[Right, Backspace]), ("05".into(), 0, Reaction::Done));
        let mut f = form(&zoned(2, 2, false), "45");
        assert_eq!(after_keys(&mut f, &[Character('9'), Delete]), ("90".into(), 1, Reaction::Done));
        assert_eq!(after_keys(&mut f, &[Backspace]), ("40".into(), 0, Reaction::Done));
        let mut f = form(&zoned(3, 2, false), "345");
        assert_eq!(after_keys(&mut f, &[Character('1'), Character('9'), Backspace]), ("145".into(), 1, Reaction::Done));
        assert_eq!(after_keys(&mut f, &[Backspace]), ("345".into(), 0, Reaction::Done));
        // Without zero suppression, to the left of the point as in a text.
        let mut f = form(&zoned(5, 0, false), "34567");
        assert_eq!(after_keys(&mut f, &[Right, Backspace]), ("04567".into(), 0, Reaction::Done));
        let mut f = form(&zoned(5, 0, false), "34567");
        assert_eq!(after_keys(&mut f, &[Character('1'), Right, Backspace]), ("13567".into(), 1, Reaction::Done));
        // A clear which takes only digits puts them there, from left to right.
        let mut f = form(&zoned(2, 2, false), "45");
        assert_eq!(after_keys(&mut f, &[Right, ClearToEnd]), ("40".into(), 1, Reaction::Done));
        assert_eq!(after_keys(&mut f, &[Backspace]), ("50".into(), 0, Reaction::Done));
        let mut f = form(&zoned(4, 0, false), "1234");
        assert_eq!(after_keys(&mut f, &[Right, Right, ClearToEnd, Backspace]), ("1400".into(), 1, Reaction::Done));
        assert_eq!(after_keys(&mut f, &[Backspace]), ("3400".into(), 0, Reaction::Done));
        // One which takes the decimal point too cannot be taken back.
        let plain = Kind::Edited(Editing::numeric("999.99", 5, 2, false, false).unwrap());
        let mut f = form(&plain, "123.45");
        assert_eq!(after_keys(&mut f, &[ClearField, Right, Backspace]).2, Reaction::Unsettled(Adis::Number));
        // With zero suppression, to the left of the point, other than right after typing there.
        let suppressed = Kind::Edited(Editing::numeric("ZZZ99.99", 7, 2, false, false).unwrap());
        let mut f = form(&suppressed, "   12.34");
        assert_eq!(after_keys(&mut f, &[Right, Backspace]).2, Reaction::Unsettled(Adis::LeftOfPoint));
        let mut f = form(&suppressed, "   12.34");
        assert_eq!(after_keys(&mut f, &[Character('9'), Right, Backspace]).2, Reaction::Unsettled(Adis::LeftOfPoint));
        let mut f = form(&suppressed, "   12.34");
        assert_eq!(after_keys(&mut f, &[Right, Right, ClearToEnd, Backspace]).2, Reaction::Unsettled(Adis::Number));
        // A digit which made the number longer typed over nothing: elsewhere it has nothing to put back.
        let mut f = form(&suppressed, "   00.00");
        assert_eq!(after_keys(&mut f, &[Character('1'), Character('2'), Character('3')]).0, "  123.00");
        assert_eq!(after_keys(&mut f, &[Character('.'), Right, Backspace]).2, Reaction::Unsettled(Adis::Lengthened));
    }

    /// Undo brings the field back but leaves the buffers as they are: its page names none (uikeyc of Server Express
    /// 4.0 SP2; BKCICIADISS043). The places of digits typed into a number are forgotten.
    #[test]
    fn undo_and_then_backspace_bkciciadiss043() {
        use Key::*;
        let mut f = form(&Kind::Text, "ABCD");
        assert_eq!(after_keys(&mut f, &[Right, Right, Character('x'), Undo]), ("ABCD".into(), 0, Reaction::Done));
        assert_eq!(after_keys(&mut f, &[Right, Backspace]), ("CBCD".into(), 0, Reaction::Done));
        let suppressed = Kind::Edited(Editing::numeric("ZZZ99.99", 7, 2, false, false).unwrap());
        let mut f = form(&suppressed, "   12.34");
        assert_eq!(after_keys(&mut f, &[Character('9'), Undo, Right, Backspace]).2, Reaction::Unsettled(Adis::LeftOfPoint));
    }

    /// What a buffer gives does not always fit (BKCICIADISS043 speaks of a character "not valid for the field", which
    /// gives a space): one of more bytes than the character it takes the place of takes the spaces after it, or at the
    /// end of the field before it, and else spaces are put there.
    #[test]
    fn what_does_not_fit_gives_spaces_bkciciadiss043() {
        use Key::*;
        // 表 is three bytes in UTF-8: Backspace onto C, with D after it, has no room for it.
        let mut f = form(&Kind::Text, "表CD");
        assert_eq!(after_keys(&mut f, &[Delete]), ("CD   ".into(), 0, Reaction::Done));
        assert_eq!(after_keys(&mut f, &[Right, Backspace]), (" D   ".into(), 0, Reaction::Done));
        // In Shift_JIS an insert into 'ABCD表' pushes out all of 表 and leaves a space; Delete puts it back there.
        let sjis = |text: &str| cobaltite_core::util::encode_with(text, Some("Shift_JIS")).unwrap();
        let form = |content: &str| {
            let encoding = Encoding {
                name: "Shift_JIS".into(),
                starts: |b, e| cobaltite_core::util::character_starts_with(b, Some(e)),
                bytes_of: |c, e| cobaltite_core::util::encode_with(&c.to_string(), Some(e)).ok(),
            };
            let field = Field::new(0, &Kind::Text, &sjis(content), FieldOptions::default(), Paint::default(), false).in_encoding(Some(encoding));
            Form::new(vec![field], Vec::new(), 80)
        };
        let typed = |f: &mut Form, keys: &[Key]| {
            let last = keys.iter().map(|k| f.key(*k)).last();
            (f.fields[0].content.clone(), f.cursor(), last)
        };
        let mut f = form("ABCD表");
        assert_eq!(typed(&mut f, &[Insert, Character('x')]), (sjis("xABCD "), 1, Some(Reaction::Done)));
        assert_eq!(typed(&mut f, &[Left, Delete]), (sjis("ABCD表"), 0, Some(Reaction::Done)));
        // Where z was typed into that space, 表 does not fit, and the space stays.
        let mut f = form("ABCD表");
        assert_eq!(typed(&mut f, &[Insert, Character('x'), Insert, End, Character('z')]), (sjis("xABCDz"), 5, Some(Reaction::Done)));
        assert_eq!(typed(&mut f, &[Home, Delete]), (sjis("ABCDz "), 0, Some(Reaction::Done)));
    }

    /// The pages do not tell whether moving to another field, or the end of an ACCEPT, empties the buffers (only Clear
    /// Screen is said to, BKCICIADISS043): where the readings give another character, the key is not supported.
    #[test]
    fn other_fields_and_earlier_accepts_bkciciadiss043() {
        use Key::*;
        let two = |a: &str, b: &str| {
            let mut second = field(&Kind::Text, b, FieldOptions::default());
            second.at = 80;
            Form::new(vec![field(&Kind::Text, a, FieldOptions::default()), second], Vec::new(), 80)
        };
        let mut f = two("AB", "CD");
        assert_eq!(after_keys(&mut f, &[Character('x'), Tab, BackTab, Right, Backspace]).2, Reaction::Unsettled(Adis::AnotherField));
        // A space is a space in both readings.
        let mut f = two("  ", "CD");
        assert_eq!(after_keys(&mut f, &[Character('x'), Tab, BackTab, Right, Backspace]), ("  ".into(), 0, Reaction::Done));
        // Within the field which the cursor came back to.
        let mut f = two("AB", "CD");
        assert_eq!(after_keys(&mut f, &[Character('x'), Tab, BackTab, Character('y'), Backspace]), ("xB".into(), 0, Reaction::Done));
        // Delete in a number meets D, which an insert in the text before it pushed out.
        let mut second = field(&zoned(2, 2, false), "45", FieldOptions::default());
        second.at = 80;
        let mut f = Form::new(vec![field(&Kind::Text, "ABCD", FieldOptions::default()), second], Vec::new(), 80);
        assert_eq!(after_keys(&mut f, &[Insert, Character('x'), Tab, Delete]).2, Reaction::Unsettled(Adis::AnotherField));
        // An empty buffer after an earlier ACCEPT which left characters in it.
        let mut f = form(&Kind::Text, "AB").after([true, false]);
        assert_eq!(after_keys(&mut f, &[Right, Backspace]).2, Reaction::Unsettled(Adis::Earlier));
        let mut f = form(&Kind::Text, "AB").after([true, false]);
        assert_eq!(after_keys(&mut f, &[Right, Delete]), ("A ".into(), 1, Reaction::Done));
        let mut f = form(&Kind::Text, "AB").after([false, true]);
        assert_eq!(after_keys(&mut f, &[Delete]).2, Reaction::Unsettled(Adis::Earlier));
    }

    /// Each of these is a point of behaviour no manual settles (unspecified/screens.toml), refused at every
    /// level with the text of the place and its code (BKCICIADISS043, uikeyc of Server Express 4.0 SP2).
    #[test]
    fn adis_buffers_ask_the_registry_bkciciadiss043() {
        use cobaltite_rules::unspecified::Policy;
        let all = [(Adis::AnotherField, "USC031", ANOTHER_FIELD), (Adis::Earlier, "USC032", EARLIER), (Adis::Number, "USC033", NUMBER), (Adis::Lengthened, "USC034", LENGTHENED), (Adis::LeftOfPoint, "USC035", LEFT_OF_POINT)];
        for (adis, code, why) in all {
            for policy in [Policy::default(), Policy::all(cobaltite_rules::unspecified::Level::Unguaranteed)] {
                let text = adis.refusal(&policy);
                assert!(text.starts_with(&format!("not supported: {why} ({code} unspecified.screens.")) && text.ends_with("; no level accepts it)"), "{text}");
            }
        }
    }

    #[test]
    fn several_fields() {
        let skips = FieldOptions { skips: true, ..FieldOptions::default() };
        let mut second = field(&zoned(2, 0, false), "00", FieldOptions { is_required: true, ..skips });
        second.at = 80;
        let mut f = Form::new(vec![field(&Kind::Text, "  ", skips), second], vec![1], 80);
        f.key(Key::Character('A'));
        assert_eq!((f.current, f.key(Key::Character('B')), f.current), (0, Reaction::Done, 1));
        assert_eq!((f.key(Key::Enter), f.key(Key::Up)), (Reaction::Refused, Reaction::Refused));
        assert_eq!((f.key(Key::Function(1)), f.key(Key::Function(2))), (Reaction::Ended(Ended::Function(1)), Reaction::Refused));
        f.key(Key::Character('4'));
        assert_eq!(f.cursor(), 81);
        assert_eq!(f.key(Key::Character('2')), Reaction::Ended(Ended::Full));
        assert_eq!((f.key(Key::Up), f.current, f.key(Key::Enter)), (Reaction::Done, 0, Reaction::Ended(Ended::Enter)));
        assert!(f.go_to(81) && f.cursor() == 81 && !f.go_to(40));
    }
}
