//! ACCEPT and DISPLAY on the screen.

use std::io;

use cobaltite_ir::{Blank, Colours, Corner, Erase, Expression, Operand, Operation, Piece, Place, ScreenCall, ScreenForm, ScreenInput, Showing, Spot, Step, What};
use cobaltite_runtime::screen::{shown, Ended, Field, FieldOptions, Form, Key, Paint, Reaction, Screen, Verb};
use cobaltite_runtime::{Decimal, Figurative, Kind};

use crate::{Machine, Outcome, Problem, Result1};

mod gnucobol;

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
    fn size(&self) -> io::Result<(usize, usize)>;
    /// Shows all of it, with the cursor.
    fn show(&mut self, screen: &Screen) -> io::Result<()>;
    fn bell(&mut self) -> io::Result<()>;
    /// Waits for a key. `None` if there will not be any more.
    fn key(&mut self) -> io::Result<Option<Key>>;
    /// Waits for a key at most so long, for TIMEOUT of GnuCOBOL.
    fn key_within(&mut self, limit: std::time::Duration) -> io::Result<Waited> {
        let _ = limit;
        Err(io::Error::new(io::ErrorKind::Unsupported, "this terminal cannot wait for a key for a limited time"))
    }
}

/// What an item is shown or typed with.
struct Controlled {
    colours: Colours,
    blank: Option<Blank>,
    erase: Option<Erase>,
    has_bell: bool,
    field: FieldOptions,
}

/// The size of the screen if the keys are in a description of the input.
const DESCRIBED_SIZE: (usize, usize) = (25, 80);

/// What is known of the screen while programs are executed.
#[derive(Default)]
pub(crate) struct OnScreen {
    /// `None` until a program uses it.
    screen: Option<Screen>,
    /// The keys which end ACCEPT, by their numbers.
    functions: Vec<u8>,
    accepted: usize,
    /// It is not what was last written.
    is_new: bool,
    /// For GnuCOBOL: the mode of inserting, which goes on from one ACCEPT to the next, and
    /// the CRT STATUS of the last one.
    inserts: bool,
    escape_key: u16,
}


impl Machine<'_> {
    fn has_described_keys(&self) -> bool {
        self.described.as_ref().is_some_and(|d| d.description().keys.is_some())
    }

    pub(crate) fn uses_screen(&self) -> bool {
        self.on_screen.screen.is_some()
    }

    /// Whether somebody types lines on the screen.
    pub(crate) fn types_on_screen(&self) -> bool {
        self.uses_screen() && !self.has_described_keys()
    }

    /// The screen, to be given back by [`put_screen`](Self::put_screen).
    fn take_screen(&mut self) -> Result1<Screen> {
        if let Some(screen) = self.on_screen.screen.take() {
            return Ok(screen);
        }
        let (lines, columns) = match &self.terminal {
            _ if self.has_described_keys() => DESCRIBED_SIZE,
            Some(t) => t.size()?,
            None => {
                return Err(Problem::Text(
                    "this needs a screen: a terminal, or `keys` in a description of the input".into(),
                ));
            }
        };
        // What was displayed before is above it.
        self.out.flush()?;
        Ok(Screen::new(lines, columns))
    }

    fn put_screen(&mut self, screen: Screen) -> Result1<()> {
        self.on_screen.is_new = true;
        let is_described = self.has_described_keys();
        if let Some(t) = self.terminal.as_mut().filter(|_| !is_described) {
            t.show(&screen)?;
        }
        self.on_screen.screen = Some(screen);
        Ok(())
    }

    fn bell(&mut self) -> Result1<()> {
        let is_described = self.has_described_keys();
        match self.terminal.as_mut().filter(|_| !is_described) {
            Some(t) => Ok(t.bell()?),
            None => Ok(()),
        }
    }

    /// Without a terminal the screen is written as text.
    fn write_screen(&mut self, when: &str) -> Result1<()> {
        if let (true, Some(screen)) = (self.has_described_keys(), &self.on_screen.screen) {
            let (line, column) = (screen.cursor / screen.columns() + 1, screen.cursor % screen.columns() + 1);
            write!(self.out, "--- screen {when}, cursor at {line},{column} ---\n{}---\n", screen.text())?;
            self.on_screen.is_new = false;
        }
        Ok(())
    }

    pub(crate) fn leave_screen(&mut self) -> Result1<()> {
        if self.on_screen.is_new { self.write_screen("at the end") } else { Ok(()) }
    }

    /// A DISPLAY on the console while the screen is used.
    pub(crate) fn print_on_screen(&mut self, text: &[u8]) -> Result1<()> {
        if self.has_screens_of_gnucobol() {
            return self.print_for_gnucobol(text);
        }
        let mut screen = self.take_screen()?;
        screen.print(text);
        self.put_screen(screen)
    }

    /// The same for ACCEPT: a line, up to Enter.
    pub(crate) fn line_on_screen(&mut self) -> Result1<Vec<u8>> {
        let mut line = String::new();
        let mut screen = self.take_screen()?;
        let start = screen.clone();
        loop {
            screen = start.clone();
            screen.print(line.as_bytes());
            self.put_screen(screen)?;
            match self.terminal_key()? {
                Key::Character(c) => line.push(c),
                Key::Backspace => _ = line.pop(),
                Key::Enter => break,
                _ => self.bell()?,
            }
        }
        self.print_on_screen(b"\n")?;
        Ok(line.into_bytes())
    }

    fn terminal_key(&mut self) -> Result1<Key> {
        let key = self.terminal.as_mut().expect("the screen is on it").key()?;
        key.ok_or_else(|| Problem::Text("there is nothing more to ACCEPT".into()))
    }

    /// What is typed next. `described` are the rest of the keys which are in a
    /// description for this ACCEPT.
    fn typed(&mut self, described: &mut Option<std::vec::IntoIter<Key>>) -> Result1<Key> {
        match described {
            None => self.terminal_key(),
            Some(keys) => keys.next().ok_or_else(|| {
                Problem::Text(format!("value {} of `keys` in the description of the input does not end this ACCEPT", self.on_screen.accepted))
            }),
        }
    }

    // -- places --------------------------------------------------------------

    fn not_negative(&self, e: &Expression, what: &str) -> Result1<usize> {
        let n = self.evaluate(e)?;
        let n = n.to_integer().and_then(|n| usize::try_from(n).ok()).filter(|n| *n < 1 << 16);
        n.ok_or_else(|| Problem::Text(format!("{what} is not a number from 0 on")))
    }

    /// The numbers in the two halves of an item, if it has only digits.
    fn halves(&self, place: &Place) -> Result1<Option<(usize, usize)>> {
        let text = match &*place.kind {
            Kind::Number(n) => format!("{:0width$}", self.number(place)?.value, width = n.digits as usize).into_bytes(),
            _ => self.memory[self.range(place)?].to_vec(),
        };
        let one = |t: &[u8]| t.iter().try_fold(0, |n, b| b.is_ascii_digit().then(|| n * 10 + (b - b'0') as usize));
        let (line, column) = text.split_at(text.len() / 2);
        Ok(one(line).zip(one(column)))
    }

    fn corner(&self, at: &Corner, verb: Verb, screen: &mut Screen, behind: usize) -> Result1<usize> {
        let (line, column) = match at {
            Corner::First => (1, 1),
            Corner::Behind => return Ok(behind),
            Corner::Numbers(line, column) => (self.not_negative(line, "the line")?, self.not_negative(column, "the column")?),
            Corner::Packed(p) => {
                self.halves(p)?.ok_or_else(|| Problem::Text(format!("{} has other characters than digits, so it is no place on the screen", p.name)))?
            }
        };
        Ok(screen.place(verb, line, column))
    }

    /// Where each of the pieces is.
    fn places(&self, pieces: &[Piece], start: usize, columns: usize) -> Result1<Vec<usize>> {
        let columns = columns as i128;
        let (first_line, first_column) = (start as i128 / columns, start as i128 % columns);
        // In the record, from 1 on; the column is the one behind the item before.
        let (mut line, mut column) = (1, 1);
        let mut out = Vec::new();
        for p in pieces {
            let (new_line, new_column) = match &p.spot {
                Spot::Offset(n) => {
                    out.push(start + n);
                    continue;
                }
                Spot::Grid { line, column } => (line, column),
            };
            let whole = |e: &Expression| self.evaluate(e).map(|n| n.to_integer().unwrap_or(0));
            let at_column = match new_column {
                Some(Step::To(e)) => whole(e)?,
                // PLUS 1 is the one behind it.
                Some(Step::By(e)) => column - 1 + whole(e)?,
                None if new_line.is_some() => 1,
                None => column,
            };
            let at_line = match new_line {
                Some(Step::To(e)) => whole(e)?,
                Some(Step::By(e)) => line + whole(e)?,
                None => line,
            };
            let place = (first_line + at_line - 1) * columns + first_column + at_column - 1;
            if at_line < 1 || at_column < 1 {
                return Err(Problem::Text(format!("line {at_line}, column {at_column} is not on the screen")));
            }
            let place = usize::try_from(place).expect("is after the start");
            out.push(place);
            (line, column) = (at_line, at_column);
            if p.size > 0 {
                let last = (place + p.size - 1) as i128;
                (line, column) = (last / columns - first_line + 1, last % columns - first_column + 2);
            }
        }
        Ok(out)
    }

    /// `is_item`: one of the SCREEN SECTION, which does not take the colours which are there.
    fn paint(&self, c: &Colours, screen: &Screen, is_item: bool) -> Result1<Paint> {
        let colour = |e: &Expression| -> Result1<(u8, bool)> {
            let n = self.not_negative(e, "the colour")?;
            let is_literal = matches!(e, Expression::Number(_));
            Ok(((n % 8) as u8, is_literal && n > 7))
        };
        let (foreground, background) = (c.foreground.as_ref().map(colour).transpose()?, c.background.as_ref().map(colour).transpose()?);
        let (usual_foreground, usual_background) = screen.colours();
        Ok(Paint {
            foreground: foreground.map(|(n, more)| if more { n | 8 } else { n }).or(is_item.then_some(usual_foreground)),
            background: background.map(|b| b.0).or(is_item.then_some(usual_background)),
            is_bright: c.is_bright,
            blinks: c.blinks || background.is_some_and(|b| b.1),
            is_reverse: c.is_reverse,
            is_underlined: c.is_underlined,
        })
    }

    /// What a piece is shown or typed with: that of its clauses, changed by the
    /// words in the item of its CONTROL clause (HRLHLHPDF509). Spaces leave the
    /// clauses as they are.
    fn controlled(&self, p: &Piece) -> Result1<Controlled> {
        let field = match &p.what {
            What::Field(input) => input.options,
            _ => FieldOptions::default(),
        };
        let mut l = Controlled { colours: p.colours.clone(), blank: p.blank, erase: p.erase, has_bell: p.has_bell, field };
        let Some(place) = &p.control else { return Ok(l) };
        let text = String::from_utf8_lossy(&self.memory[self.range(place)?]).replace('=', " ");
        let words: Vec<&str> = text.split_whitespace().collect();
        let wrong = |w: &str| Problem::Text(format!("{} of CONTROL has {w}, which is none of its words", place.name));
        let unsupported = |w: &str| Problem::Text(format!("not supported: {w} in {} of CONTROL", place.name));
        let mut i = 0;
        // The next word, if it is one of these.
        let take = |i: &mut usize, these: &[&str]| -> Option<&str> {
            let w = words.get(*i).copied().filter(|w| these.contains(w))?;
            *i += 1;
            Some(w)
        };
        while let Some(&first) = words.get(i) {
            i += 1;
            let on = first != "NO";
            let w = match on {
                true => first,
                false => {
                    i += 1;
                    *words.get(i - 1).ok_or_else(|| wrong("NO at its end"))?
                }
            };
            match w {
                "BELL" | "BEEP" => l.has_bell = on,
                "BLINK" => l.colours.blinks = on,
                "HIGHLIGHT" | "HIGH" => l.colours.is_bright = on.then_some(true),
                "LOWLIGHT" | "LOW" => l.colours.is_bright = on.then_some(false),
                "REVERSE-VIDEO" | "REVERSE" => l.colours.is_reverse = on,
                "UNDERLINE" => l.colours.is_underlined = on,
                "FOREGROUND-COLOR" | "FOREGROUND-COLOUR" | "FCOLOR" | "BACKGROUND-COLOR" | "BACKGROUND-COLOUR" | "BCOLOR" => {
                    if !on {
                        return Err(unsupported(&format!("NO {w}")));
                    }
                    take(&mut i, &["IS"]);
                    let value = words.get(i).copied().ok_or_else(|| wrong(&format!("{w} without a colour")))?;
                    i += 1;
                    const NAMES: [&str; 8] = ["BLACK", "BLUE", "GREEN", "CYAN", "RED", "MAGENTA", "BROWN", "WHITE"];
                    let n = match NAMES.iter().position(|c| *c == value) {
                        Some(n) => n,
                        None => value.parse().ok().filter(|n| *n <= 15).ok_or_else(|| wrong(&format!("{w} {value}")))?,
                    };
                    let colour = Some(Expression::Number(Decimal::new(n as i128, 0)));
                    match w.starts_with('F') {
                        true => l.colours.foreground = colour,
                        false => l.colours.background = colour,
                    }
                }
                "AUTO" | "AUTO-SKIP" => l.field.skips = on,
                "SECURE" | "OFF" | "NO-ECHO" => l.field.is_secure = on,
                "FULL" | "LENGTH-CHECK" => l.field.has_to_be_full = on,
                "REQUIRED" | "EMPTY-CHECK" => l.field.is_required = on,
                "ZERO-FILL" => l.field.fills_with_zeros = on,
                "UPPER" => l.field.is_upper = on.then_some(true),
                "LOWER" => l.field.is_upper = on.then_some(false),
                "PROMPT" if !on => l.field.prompt = None,
                "BLANK" => match take(&mut i, &["LINE", "SCREEN"]) {
                    Some("LINE") => l.blank = on.then_some(Blank::Line),
                    Some(_) => l.blank = on.then_some(Blank::Screen),
                    None => return Err(unsupported("BLANK without LINE or SCREEN")),
                },
                "ERASE" => match take(&mut i, &["EOL", "EOS"]) {
                    Some("EOL") => l.erase = on.then_some(Erase::Line),
                    Some(_) => l.erase = on.then_some(Erase::Screen),
                    None => return Err(unsupported("ERASE without EOL or EOS")),
                },
                // As the clauses: PROMPT without a character is shown as a space, what is in
                // the item is always shown first, and the others are only for numbers in the
                // free format.
                "PROMPT" | "UPDATE" | "RIGHT-JUSTIFY" | "JUSTIFY" | "JUST" | "TRAILING-SIGN" | "TRAILING" => {}
                "PROTECT" | "GRID" | "LEFTLINE" | "OVERLINE" | "TAB" | "ECHO" => return Err(unsupported(w)),
                _ => return Err(wrong(w)),
            }
        }
        Ok(l)
    }

    // -- statements ----------------------------------------------------------

    pub(crate) fn display_on_screen(&mut self, all: &[Showing]) -> Result1<()> {
        if self.has_screens_of_gnucobol() {
            return self.display_for_gnucobol(all);
        }
        let mut screen = self.take_screen()?;
        let mut behind = 0;
        let mut has_bell = false;
        for s in all {
            let start = self.corner(&s.at, Verb::Display, &mut screen, behind)?;
            let places = self.places(&s.pieces, start, screen.columns())?;
            // Where nothing is shown the next one starts there.
            let mut end = start;
            for (p, &at) in s.pieces.iter().zip(&places) {
                let look = self.controlled(p)?;
                end = self.show_piece(p, &look, at, &mut screen)?.unwrap_or(end);
                has_bell |= look.has_bell;
            }
            behind = end;
        }
        self.put_screen(screen)?;
        if has_bell { self.bell() } else { Ok(()) }
    }

    /// Gives where it ended, if it is something that has an end.
    fn show_piece(&self, p: &Piece, look: &Controlled, at: usize, screen: &mut Screen) -> Result1<Option<usize>> {
        // What is below the last line is left out.
        if at >= screen.size() {
            return Ok(None);
        }
        let paint = self.paint(&look.colours, screen, matches!(p.spot, Spot::Grid { .. }))?;
        match look.blank {
            Some(Blank::Screen) => screen.clear_all(&paint),
            Some(Blank::Line) => screen.clear_line(at, &paint),
            None => {}
        }
        match look.erase {
            Some(Erase::Screen) => screen.clear_to_end(at, &paint),
            Some(Erase::Line) => screen.clear_to_end_of_line(at, &paint),
            None => {}
        }
        match &p.what {
            What::Nothing if matches!(p.spot, Spot::Grid { .. }) => return Ok(None),
            // The manual does not tell where the cursor is after those which clear something.
            What::Nothing => {}
            What::ClearToEnd => screen.clear_to_end(at, &paint),
            What::ClearToEndOfLine => screen.clear_to_end_of_line(at, &paint),
            What::ClearAll => screen.clear_all(&paint),
            What::Field(_) => unreachable!("is only for ACCEPT"),
            What::Text { from, size } => {
                let size = size.as_ref().map(|e| self.not_negative(e, "SIZE")).transpose()?.filter(|n| *n > 0);
                let mut text = match from {
                    Operand::Item(place) => shown(&place.kind, &self.memory[self.range(place)?]),
                    Operand::Figurative(Figurative::All(t)) => match size {
                        // It starts again on the next line.
                        Some(size) => return Ok(Some(self.repeat(t, at, size, screen, &paint))),
                        None => t.clone(),
                    },
                    other => self.characters(other, size.unwrap_or(1))?,
                };
                if let Some(size) = size {
                    let is_right = matches!(from, Operand::Item(place) if matches!(&*place.kind, Kind::RightText));
                    if is_right && text.len() > size {
                        text.drain(..text.len() - size);
                    }
                    text.resize(size, b' ');
                }
                return Ok(Some(screen.write(Verb::Display, at, &text, &paint)));
            }
        }
        screen.ends_at(Verb::Display, at);
        Ok(Some(at))
    }

    fn repeat(&self, text: &[u8], at: usize, size: usize, screen: &mut Screen, paint: &Paint) -> usize {
        let columns = screen.columns();
        let all: Vec<u8> = (at..at + size).scan((0, at), |(i, start), place| {
            if place % columns == 0 {
                (*i, *start) = (0, place);
            }
            let b = text[*i % text.len()];
            *i += 1;
            Some(b)
        }).collect();
        screen.write(Verb::Display, at, &all, paint)
    }

    pub(crate) fn accept_on_screen(&mut self, form: &ScreenForm) -> Result1<()> {
        if self.has_screens_of_gnucobol() {
            return self.accept_for_gnucobol(form);
        }
        let mut screen = self.take_screen()?;
        self.on_screen.accepted += 1;
        let start = self.corner(&form.fields.at, Verb::Accept, &mut screen, 0)?;
        let places = self.places(&form.fields.pieces, start, screen.columns())?;
        let (mut fields, mut inputs): (Vec<Field>, Vec<&ScreenInput>) = (Vec::new(), Vec::new());
        let mut has_bell = false;
        for (p, &at) in form.fields.pieces.iter().zip(&places) {
            let What::Field(input) = &p.what else { continue };
            let range = self.range(&input.place)?;
            if at + range.len() > screen.size() {
                return Err(Problem::Text(format!("{} has no room on the screen", input.place.name)));
            }
            // As with the clauses, BELL, BLANK and ERASE do nothing here.
            has_bell |= p.has_bell;
            let look = self.controlled(p)?;
            let paint = self.paint(&look.colours, &screen, matches!(p.spot, Spot::Grid { .. }))?;
            fields.push(Field::new(at, &input.place.kind, &self.memory[range], look.field, paint, form.comma_is_point));
            inputs.push(input);
        }
        let mut typing = Form::new(fields, self.on_screen.functions.clone(), screen.columns());
        // An item for CURSOR which does not have a place is left alone.
        let wanted = match &form.cursor {
            Some(p) => self.halves(p)?.filter(|&(l, c)| l > 0 && (1..=screen.columns()).contains(&c) && l <= screen.size() / screen.columns()),
            None => None,
        };
        if let Some((line, column)) = wanted {
            let place = (line - 1) * screen.columns() + column - 1;
            if !typing.go_to(place) {
                // The next one, or else the first.
                let next = typing.fields.iter().map(|f| f.at).filter(|at| *at > place).min();
                next.map(|at| typing.go_to(at));
            }
        }
        let mut described = self.keys_for_accept()?.map(Vec::into_iter);
        if has_bell {
            self.bell()?;
        }
        let mut is_first = true;
        let ended = loop {
            draw(&typing, &mut screen);
            self.put_screen(screen)?;
            if std::mem::take(&mut is_first) {
                self.write_screen(&format!("for ACCEPT {}", self.on_screen.accepted))?;
            }
            let key = self.typed(&mut described)?;
            screen = self.take_screen()?;
            match typing.key(key) {
                Reaction::Done => {}
                Reaction::Refused => self.bell()?,
                Reaction::Ended(how) => break how,
            }
        };
        if described.is_some_and(|mut rest| rest.next().is_some()) {
            let text = format!("value {} of `keys` in the description of the input goes on after the end of this ACCEPT", self.on_screen.accepted);
            return Err(Problem::Text(text));
        }
        // The characters for PROMPT are gone then.
        typing.fields.iter_mut().for_each(|f| f.options.prompt = None);
        draw(&typing, &mut screen);
        let at = typing.cursor();
        let field = &typing.fields[typing.current];
        screen.ends_at(Verb::Accept, field.at + field.size());
        if let (Some(place), Some(_)) = (&form.cursor, wanted) {
            let (line, column) = (at / screen.columns() + 1, at % screen.columns() + 1);
            let half = place.size / 2;
            let text = format!("{line:0half$}{column:0half$}");
            let range = self.range(place)?;
            self.memory[range].copy_from_slice(text.as_bytes());
        }
        self.put_screen(screen)?;
        for (field, input) in typing.fields.iter().zip(inputs) {
            let Some(content) = field.changed() else { continue };
            let range = self.range(&input.place)?;
            self.memory[range].copy_from_slice(content);
            if !input.to.is_empty() {
                let store = Operation::Move { from: Operand::Item(input.place.clone()), to: input.to.clone() };
                self.operation(&store, &Default::default())?;
            }
        }
        self.outcome = if let Ended::Function(_) = ended { Outcome::Failed } else { Outcome::Succeeded };
        if let Some(status) = &form.status {
            let range = self.range(status)?;
            let target = &mut self.memory[range];
            // The last byte is only defined for Enter.
            match ended {
                Ended::Enter => target.copy_from_slice(&[b'0', b'0', 13]),
                Ended::Full => target[..2].copy_from_slice(b"01"),
                Ended::Function(n) => target[..2].copy_from_slice(&[b'1', n]),
            }
        }
        Ok(())
    }

    pub(crate) fn call_for_screen(&mut self, call: &ScreenCall) -> Result1<()> {
        let ScreenCall::Keys { function, group } = call;
        let function = self.memory[self.range(function)?][0];
        let range = self.range(group)?;
        let &[setting, section, first, count, ..] = &self.memory[range] else { unreachable!("it has four bytes") };
        match (function, section) {
            (1, b'1') if setting <= 1 => {
                let keys = (first as usize..first as usize + count as usize).filter_map(|n| u8::try_from(n).ok());
                let functions = &mut self.on_screen.functions;
                for k in keys {
                    functions.retain(|f| *f != k);
                    if setting == 1 {
                        functions.push(k);
                    }
                }
                Ok(())
            }
            _ => Err(Problem::Text(format!("not supported: function {function} of X\"AF\" for {:?}", section as char))),
        }
    }
}

fn draw(form: &Form, screen: &mut Screen) {
    for f in &form.fields {
        screen.write(Verb::Accept, f.at, &f.shown(), &f.paint);
    }
    screen.cursor = form.cursor();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys() {
        let all = cobaltite_runtime::screen::keys_of("a {{}{Tab}{f3}{F12}{Esc}").unwrap();
        let expected = [Key::Character('a'), Key::Character(' '), Key::Character('{'), Key::Tab, Key::Function(3), Key::Function(92), Key::Function(0)];
        assert_eq!(all, expected);
        assert!(cobaltite_runtime::screen::keys_of("{F13}").is_err() && cobaltite_runtime::screen::keys_of("{Tab").is_err());
    }
}
