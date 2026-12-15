//! ACCEPT and DISPLAY on the screen as GnuCOBOL 3.2 has them, as `tools/screens` measured
//! them with cobc. See [`cobaltite_runtime::screen::gnucobol`].

use std::time::Duration;

use cobaltite_ir::{Blank, Colours, Corner, Erase, Expression, Operand, Operation, Piece, Place, ScreenForm, Showing, Spot, Step, What};
use cobaltite_runtime::screen::gnucobol::{key_alone, Field, Form, Reaction, Shape, ENTER, NO_FIELDS, PLAIN, TIMED_OUT};
use cobaltite_runtime::screen::{Key, Look, Screen, Verb};
use cobaltite_runtime::{move_to, Figurative, Kind, Source};

use super::Waited;
use crate::{Machine, Outcome, Problem, Result1};

fn refused<T>(what: &str) -> Result1<T> {
    Err(Problem::Text(format!("not supported: {what}")))
}

/// Whether cobc shows the byte as it is.
fn is_shown(b: u8) -> bool {
    (b' '..=b'~').contains(&b)
}

impl Machine<'_> {
    pub(crate) fn has_screens_of_gnucobol(&self) -> bool {
        self.rules().screens == cobaltite_ir::Screens::GnuCobol
    }

    pub(crate) fn escape_key(&self) -> i128 {
        self.on_screen.escape_key as i128
    }

    fn whole_for_screen(&self, e: &Expression) -> Result1<i128> {
        Ok(self.evaluate(e)?.to_integer().unwrap_or(-1))
    }

    /// Where an operand starts, if that is on the screen.
    fn corner_for_gnucobol(&self, at: &Corner, verb: Verb, screen: &Screen, behind: usize) -> Result1<Option<usize>> {
        Ok(match at {
            Corner::First => Some(0),
            Corner::Behind => Some(behind),
            Corner::Numbers(line, column) => screen.place_of(verb, self.whole_for_screen(line)?, self.whole_for_screen(column)?),
            Corner::Packed(p) => self.halves(p)?.and_then(|(l, c)| screen.place_of(verb, l as i128, c as i128)),
        })
    }

    /// The look of what a statement or an entry tells, and nothing else.
    fn look(&self, c: &Colours) -> Result1<Look> {
        let mut look = PLAIN;
        if let Some(e) = &c.foreground {
            match self.whole_for_screen(e)? {
                n @ 0..=7 => look.foreground = n as u8,
                n @ 8..=15 => (look.foreground, look.is_bold) = (n as u8 - 8, true),
                _ => {}
            }
        }
        if let Some(e) = &c.background {
            match self.whole_for_screen(e)? {
                n @ 0..=7 => look.background = n as u8,
                n @ 8..=15 => (look.background, look.blinks) = (n as u8 - 8, true),
                _ => {}
            }
        }
        match c.is_bright {
            Some(true) => look.is_bold = true,
            Some(false) => look.is_dim = true,
            None => {}
        }
        look.blinks |= c.blinks;
        look.is_reverse = c.is_reverse;
        look.is_underlined = c.is_underlined;
        Ok(look)
    }

    /// Where each piece is: those of the SCREEN SECTION by their lines and columns, from
    /// the start. Where that is not on the screen, the piece goes behind the one before.
    fn places_for_gnucobol(&self, pieces: &[Piece], start: usize, screen: &Screen) -> Result1<Vec<usize>> {
        let (lines, columns) = (screen.lines() as i128, screen.columns() as i128);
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
            let at_column = match new_column {
                Some(Step::To(e)) => self.whole_for_screen(e)?,
                Some(Step::By(e)) => column - 1 + self.whole_for_screen(e)?,
                None if new_line.is_some() => 1,
                None => column,
            };
            let at_line = match new_line {
                Some(Step::To(e)) => self.whole_for_screen(e)?,
                Some(Step::By(e)) => line + self.whole_for_screen(e)?,
                None => line,
            };
            let (l, c) = (first_line + at_line - 1, first_column + at_column - 1);
            let (at_line, at_column) = match (0..lines).contains(&l) && (0..columns).contains(&c) {
                true => (at_line, at_column),
                false => (line, column),
            };
            let place = ((first_line + at_line - 1) * columns + first_column + at_column - 1).clamp(0, lines * columns - 1) as usize;
            out.push(place);
            (line, column) = (at_line, at_column);
            if p.size > 0 {
                let last = (place + p.size - 1).min(screen.size() - 1) as i128;
                (line, column) = (last / columns - first_line + 1, last % columns - first_column + 2);
            }
        }
        Ok(out)
    }

    /// The characters of what DISPLAY shows.
    fn text_for_gnucobol(&self, from: &Operand, size: &Option<Expression>) -> Result1<Vec<u8>> {
        let size = match size {
            Some(e) => Some(self.whole_for_screen(e)?).filter(|n| *n > 0).map(|n| n.min(1 << 16) as usize),
            None => None,
        };
        let mut text = match from {
            Operand::Item(place) => self.memory[self.range(place)?].to_vec(),
            Operand::Figurative(Figurative::All(t)) => match size {
                Some(size) => t.iter().copied().cycle().take(size).collect(),
                None => t.clone(),
            },
            other => self.characters(other, size.unwrap_or(1))?,
        };
        if let Some(size) = size {
            text.resize(size, b' ');
        }
        if !text.iter().all(|b| is_shown(*b)) {
            return refused("characters on the screen other than those of ASCII which are shown, as cobc does other things with them");
        }
        Ok(text)
    }

    /// Clears what BLANK and ERASE tell, and gives where it ends, if it is something that
    /// has an end.
    fn show_for_gnucobol(&self, p: &Piece, at: usize, screen: &mut Screen) -> Result1<Option<usize>> {
        let look = self.look(&p.colours)?;
        let colours = (look.foreground, look.background);
        match p.blank {
            Some(Blank::Screen) => screen.fill(0, screen.size(), colours),
            Some(Blank::Line) => {
                let (start, end) = screen.line_around(at);
                screen.fill(start, end, colours);
            }
            None => {}
        }
        match p.erase {
            Some(Erase::Screen) => screen.fill(at, screen.size(), colours),
            Some(Erase::Line) => screen.fill(at, screen.line_around(at).1, colours),
            None => {}
        }
        match &p.what {
            What::Nothing if matches!(p.spot, Spot::Grid { .. }) => Ok(None),
            // LOW-VALUE
            What::Nothing => {
                screen.end_at(Verb::Display, at);
                Ok(Some(at))
            }
            What::Text { from, size } => {
                let text = self.text_for_gnucobol(from, size)?;
                Ok(Some(screen.put(Verb::Display, at, &text, look)))
            }
            _ => unreachable!("is not lowered for GnuCOBOL"),
        }
    }

    pub(crate) fn display_for_gnucobol(&mut self, all: &[Showing]) -> Result1<()> {
        let mut screen = self.take_screen()?;
        let mut behind = screen.end_of(Verb::Display);
        let mut has_bell = false;
        for s in all {
            let start = self.corner_for_gnucobol(&s.at, Verb::Display, &screen, behind)?.unwrap_or(screen.end_of(Verb::Display));
            let places = self.places_for_gnucobol(&s.pieces, start, &screen)?;
            let mut end = None;
            for (p, &at) in s.pieces.iter().zip(&places) {
                end = self.show_for_gnucobol(p, at, &mut screen)?.or(end);
                has_bell |= p.has_bell;
            }
            behind = end.unwrap_or(start);
        }
        self.put_screen(screen)?;
        if has_bell { self.bell() } else { Ok(()) }
    }

    /// A DISPLAY on the console while the screen is used: it is in the first line.
    pub(crate) fn print_for_gnucobol(&mut self, text: &[u8]) -> Result1<()> {
        let mut screen = self.take_screen()?;
        let (text, is_line) = match text.strip_suffix(b"\n") {
            Some(t) => (t, true),
            None => (text, false),
        };
        if !text.iter().all(|b| is_shown(*b)) {
            return refused("characters on the screen other than those of ASCII which are shown, as cobc does other things with them");
        }
        let end = screen.put(Verb::Display, 0, text, PLAIN);
        if is_line {
            screen.cursor = screen.line_around(end).1.min(screen.size() - 1);
        }
        self.put_screen(screen)
    }

    // -- ACCEPT --------------------------------------------------------------

    /// What is typed next: `None` if the time went by first.
    fn typed_for_gnucobol(&mut self, described: &mut Option<std::vec::IntoIter<Key>>, seconds: Option<u64>) -> Result1<Option<Key>> {
        let Some(seconds) = seconds.filter(|_| described.is_none()) else { return self.typed(described).map(Some) };
        let terminal = self.terminal.as_mut().expect("the screen is on it");
        match terminal.key_within(Duration::from_secs(seconds))? {
            Waited::Key(key) => Ok(Some(key)),
            Waited::Late => Ok(None),
            Waited::Over => Err(Problem::Text("there is nothing more to ACCEPT".into())),
        }
    }

    fn timeout_seconds(&self, form: &ScreenForm) -> Result1<Option<u64>> {
        let Some(e) = &form.timeout else { return Ok(None) };
        if self.has_described_keys() {
            return refused("TIMEOUT with keys in a description of the input");
        }
        match self.whole_for_screen(e)? {
            n @ 1..=86400 => Ok(Some(n as u64)),
            _ => refused("TIMEOUT which is not from 1 to 86400 seconds"),
        }
    }

    /// CURSOR at the start: the place, if it is on the screen.
    fn wanted_place(&self, form: &ScreenForm, screen: &Screen) -> Result1<Option<usize>> {
        let Some(p) = &form.cursor else { return Ok(None) };
        let place = self.halves(p)?.filter(|&(l, c)| (1..=screen.lines()).contains(&l) && (1..=screen.columns()).contains(&c));
        Ok(place.map(|(l, c)| (l - 1) * screen.columns() + c - 1))
    }

    /// What ended an ACCEPT goes into CRT STATUS and CURSOR.
    fn ended_for_gnucobol(&mut self, form: &ScreenForm, status: u16, cursor: usize, columns: usize) -> Result1<()> {
        self.on_screen.escape_key = status;
        self.outcome = if status == ENTER { Outcome::Succeeded } else { Outcome::Failed };
        if let Some(place) = &form.status {
            let range = self.range(place)?;
            let digits = format!("{status:04}");
            match (&*place.kind, range.len()) {
                (Kind::Number(_), _) => move_to(&place.kind, &mut self.memory[range], Source::Literal(cobaltite_runtime::Decimal::new(status as i128, 0), 4))?,
                (_, 4) => self.memory[range].copy_from_slice(digits.as_bytes()),
                // As measured for Enter and the function keys.
                (_, _) if status == ENTER => self.memory[range].copy_from_slice(b"00\0"),
                (_, _) if status / 100 == 10 => self.memory[range].copy_from_slice(&[b'1', (status % 100) as u8, 0]),
                _ => return refused("this CRT STATUS in 3 bytes, as it was not measured"),
            }
        }
        if let Some(place) = &form.cursor {
            let (line, column) = (cursor / columns + 1, cursor % columns + 1);
            let half = place.size / 2;
            let text = format!("{line:0half$}{column:0half$}");
            let range = self.range(place)?;
            match &*place.kind {
                Kind::Number(_) => move_to(&place.kind, &mut self.memory[range], Source::Text(text.as_bytes()))?,
                _ => self.memory[range].copy_from_slice(text.as_bytes()),
            }
        }
        Ok(())
    }

    pub(crate) fn accept_for_gnucobol(&mut self, form: &ScreenForm) -> Result1<()> {
        match form.fields.pieces.iter().any(|p| matches!(p.spot, Spot::Grid { .. })) {
            true => self.accept_screen_for_gnucobol(form),
            false => self.accept_item_for_gnucobol(form),
        }
    }

    /// The shape of what is typed for an item, and how many columns it has.
    fn shape_of(place: &Place, comma_is_point: bool) -> (Shape, usize) {
        match &*place.kind {
            Kind::Number(n) => (Shape::Digits { signed: n.signed }, n.digits as usize),
            Kind::Edited(e) if e.is_numeric => (Shape::Edited { point: if comma_is_point { b',' } else { b'.' } }, place.size),
            _ => (Shape::Text, place.size),
        }
    }

    fn accept_item_for_gnucobol(&mut self, form: &ScreenForm) -> Result1<()> {
        let mut screen = self.take_screen()?;
        self.on_screen.accepted += 1;
        let [piece] = &form.fields.pieces[..] else { unreachable!("an item is one field") };
        let What::Field(input) = &piece.what else { unreachable!("it is a field") };
        let Some(start) = self.corner_for_gnucobol(&form.fields.at, Verb::Accept, &screen, 0)? else {
            return refused("ACCEPT at a place which is not on the screen, as cobc then puts the field elsewhere");
        };
        let place = &input.place;
        let (shape, width) = Self::shape_of(place, form.comma_is_point);
        // A part of the item, by reference modification.
        let width = if let Shape::Digits { .. } = shape { width } else { self.range(place)?.len() };
        let width = input.options.size.unwrap_or(width);
        if start % screen.columns() + width > screen.columns() {
            return refused(&format!("ACCEPT of {}, which does not end on the line where it starts, as cobc then shows it elsewhere", place.name));
        }
        let bytes = self.memory[self.range(place)?].to_vec();
        let content = match (input.options.updates, &*place.kind) {
            (false, _) => vec![b' '; width],
            (true, Kind::Number(_)) => cobaltite_runtime::screen::shown(&place.kind, &bytes),
            (true, _) => bytes.clone(),
        };
        let mut content = content;
        content.resize(width, b' ');
        if !content.iter().all(|b| is_shown(*b)) {
            return refused("characters other than those of ASCII which are shown, in fields on the screen");
        }
        let backdrop = match (shape, input.options.updates) {
            (Shape::Digits { .. }, false) => Some(vec![b'0'; width]),
            _ => None,
        };
        let look = self.look(&piece.colours)?;
        let mut field = Field::new(start, content, backdrop, shape, (*place.kind).clone(), look, input.options);
        if let Some(wanted) = self.wanted_place(form, &screen)? {
            if (start + 1..start + width).contains(&wanted) {
                return refused("CURSOR inside a field, as cobc then stores what is typed elsewhere");
            }
        }
        let seconds = self.timeout_seconds(form)?;
        let mut described = self.keys_for_accept()?.map(Vec::into_iter);
        if piece.has_bell {
            self.bell()?;
        }
        let mut is_first = true;
        let status = loop {
            if let Some(shown) = field.shown_alone() {
                screen.paint_field(start, &shown, look);
            }
            screen.cursor = field.cursor();
            self.put_screen(screen)?;
            if std::mem::take(&mut is_first) {
                self.write_screen(&format!("for ACCEPT {}", self.on_screen.accepted))?;
            }
            let key = self.typed_for_gnucobol(&mut described, seconds)?;
            screen = self.take_screen()?;
            let Some(key) = key else { break TIMED_OUT };
            match key_alone(&mut field, key, &mut self.on_screen.inserts) {
                Reaction::Done => {}
                Reaction::Rings => self.bell()?,
                Reaction::Ended(status) => break status,
                Reaction::Unsupported(text) => return Err(Problem::Text(text)),
            }
        };
        self.no_more_keys(described)?;
        if let Some(shown) = field.shown_alone() {
            screen.paint_field(start, &shown, look);
        }
        let cursor = field.cursor();
        screen.end_at(Verb::Accept, start + width);
        self.put_screen(screen)?;
        let range = self.range(place)?;
        match shape {
            Shape::Text => move_to(&place.kind, &mut self.memory[range], Source::Text(&field.content))?,
            _ => {
                let Some(number) = field.number_alone() else {
                    return refused(&format!("what was typed for {}, as it is not known what cobc stores then", place.name));
                };
                let digits = field.content.iter().filter(|b| b.is_ascii_digit()).count().max(1) as u32;
                move_to(&place.kind, &mut self.memory[range], Source::Literal(number, digits))?;
            }
        }
        self.ended_for_gnucobol(form, status, cursor, self.on_screen_columns())
    }

    fn on_screen_columns(&self) -> usize {
        self.on_screen.screen.as_ref().map_or(80, |s| s.columns())
    }

    fn no_more_keys(&self, described: Option<std::vec::IntoIter<Key>>) -> Result1<()> {
        if described.is_some_and(|mut rest| rest.next().is_some()) {
            let text = format!("value {} of `keys` in the description of the input goes on after the end of this ACCEPT", self.on_screen.accepted);
            return Err(Problem::Text(text));
        }
        Ok(())
    }

    /// ACCEPT of an item without a position while the screen is used: a field in the
    /// upper left corner, with `_` for what is not typed.
    pub(crate) fn accept_plain_for_gnucobol(&mut self, to: &Place) -> Result1<()> {
        if !matches!(&*to.kind, Kind::Text | Kind::RightText) {
            return refused(&format!("ACCEPT of {} without a position while the screen is used, as it is not alphanumeric", to.name));
        }
        let options = cobaltite_runtime::screen::FieldOptions { prompt: Some(b'_'), ..Default::default() };
        let input = cobaltite_ir::ScreenInput { place: to.clone(), to: Vec::new(), options };
        let piece = Piece { spot: Spot::Offset(0), size: 0, what: What::Field(Box::new(input)), colours: Colours::default(), blank: None, erase: None, has_bell: false, control: None };
        let form = ScreenForm {
            fields: Showing { at: Corner::First, pieces: vec![piece] },
            status: None,
            cursor: None,
            comma_is_point: false,
            timeout: None,
        };
        self.accept_item_for_gnucobol(&form)
    }

    // -- SCREEN SECTION ------------------------------------------------------

    fn accept_screen_for_gnucobol(&mut self, form: &ScreenForm) -> Result1<()> {
        let mut screen = self.take_screen()?;
        self.on_screen.accepted += 1;
        let start = self.corner_for_gnucobol(&form.fields.at, Verb::Accept, &screen, 0)?.unwrap_or(0);
        let places = self.places_for_gnucobol(&form.fields.pieces, start, &screen)?;
        let columns = screen.columns();
        // What is shown does not change where the last DISPLAY ended.
        let display_end = screen.end_of(Verb::Display);
        let mut fields = Vec::new();
        let mut inputs = Vec::new();
        for (p, &at) in form.fields.pieces.iter().zip(&places) {
            let What::Field(input) = &p.what else {
                self.show_for_gnucobol(p, at, &mut screen)?;
                continue;
            };
            let place = &input.place;
            let (shape, width) = (Self::shape_of(place, false).0, place.size);
            if at % screen.columns() + width > screen.columns() {
                return refused("an item of the screen which does not end on the line where it starts, as cobc then shows it elsewhere");
            }
            let content = self.memory[self.range(place)?].to_vec();
            if !content.iter().all(|b| is_shown(*b)) {
                return refused("characters other than those of ASCII which are shown, in fields on the screen");
            }
            let look = self.look(&p.colours)?;
            fields.push(Field::new(at, content, None, shape, (*place.kind).clone(), look, input.options));
            inputs.push(input);
        }
        let shown_cursor = screen.cursor;
        screen.end_at(Verb::Display, display_end);
        screen.cursor = shown_cursor;
        if fields.is_empty() {
            self.put_screen(screen)?;
            return self.ended_for_gnucobol(form, NO_FIELDS, shown_cursor, columns);
        }
        let mut typing = Form::new(fields, screen.columns());
        if let Some(wanted) = self.wanted_place(form, &screen)? {
            if typing.is_inside(wanted) {
                return refused("CURSOR inside a field, as cobc then stores what is typed elsewhere");
            }
            if let Some(i) = typing.starting_at(wanted) {
                typing.current = i;
            }
        }
        let seconds = self.timeout_seconds(form)?;
        let mut described = self.keys_for_accept()?.map(Vec::into_iter);
        let mut is_first = true;
        let status = loop {
            for f in &typing.fields {
                screen.paint_field(f.at, &f.shown_in_screen(), f.look);
            }
            screen.cursor = typing.cursor();
            self.put_screen(screen)?;
            if std::mem::take(&mut is_first) {
                self.write_screen(&format!("for ACCEPT {}", self.on_screen.accepted))?;
            }
            let key = self.typed_for_gnucobol(&mut described, seconds)?;
            screen = self.take_screen()?;
            let Some(key) = key else { break TIMED_OUT };
            match typing.key(key, &mut self.on_screen.inserts) {
                Reaction::Done => {}
                Reaction::Rings => self.bell()?,
                Reaction::Ended(status) => break status,
                Reaction::Unsupported(text) => return Err(Problem::Text(text)),
            }
        };
        self.no_more_keys(described)?;
        // Each field gets what was typed, numbers as they are stored.
        for (f, input) in typing.fields.iter_mut().zip(&inputs) {
            if let Shape::Digits { .. } = f.shape {
                match f.as_stored() {
                    Some(bytes) => f.content = bytes,
                    None => return refused(&format!("what was typed for {}, as it is not known what cobc stores then", input.place.name)),
                }
            }
            let range = self.range(&input.place)?;
            self.memory[range].copy_from_slice(&f.content);
            screen.paint_field(f.at, &f.shown_in_screen(), f.look);
        }
        let cursor = typing.cursor();
        let field = &typing.fields[typing.current];
        screen.end_at(Verb::Accept, field.at + field.width());
        screen.cursor = cursor;
        self.put_screen(screen)?;
        // The first which goes to an item wins.
        for input in inputs.iter().rev() {
            let store = Operation::Move { from: Operand::Item(input.place.clone()), to: input.to.clone() };
            self.operation(&store, &Default::default())?;
        }
        self.ended_for_gnucobol(form, status, cursor, columns)
    }
}
