//! ACCEPT and DISPLAY on the screen, which the interpreter and compiled programs share: as
//! Micro Focus has them, and in [`gnucobol`] as GnuCOBOL has them. What executes them gives
//! the items, the numbers, the terminal and the keys of a description of the input, by
//! [`Executes`].

use std::io::Write;
use std::time::{Duration, Instant};

use cobaltite_runtime::screen::program::{control_words, Blank, Clearing, Colours, Control, ControlProblem, Corner, Erase, Form as ScreenForm, Input, Levels, Parts, Piece, ScreenCall, Showing, Spot, Step, What, Window, unsettled, window_colour};
use cobaltite_rules::unspecified::registry;
use cobaltite_runtime::screen::{shown, Area, Doubt, Encoding, Ended, Field, FieldOptions, Form, Key, Marks, Paint, Reaction, Screen, Terminal, Verb, Waited};
use cobaltite_runtime::{Decimal, Kind};

use crate::executing::Problem;

mod gnucobol;

use gnucobol::GnuCobol;

type Done<T> = Result<T, Problem>;

/// What a key of a terminal is for this dialect and system, or `None` if it is passed over. Insert mode is Insert on Windows and Ctrl+T on UNIX,
/// where Insert is another key, Insert character (Adis keys 23 and 16: BKCICIADISS042, uiadis of Server Express 4.0 SP2), which is not there
/// yet; so are Clear screen and Clear to end of screen, [`Key::Unused`]. In cobc 3.2 Insert is the key, and what has no function rings the bell, so
/// GnuCOBOL gets every key. A description of the input has keys by their names, so it is not asked for one.
fn key_here(key: Key, is_gnucobol: bool, is_unix: bool) -> Option<Key> {
    match key {
        key if is_gnucobol => Some(key),
        Key::Unused => None,
        Key::Insert if is_unix => None,
        Key::InsertMode if !is_unix => None,
        key => Some(key),
    }
}

/// The parts of the statements of what executes them.
pub type Text<E> = <<E as Executes>::Parts as Parts>::Text;
pub type Number<E> = <<E as Executes>::Parts as Parts>::Number;
pub type Item<E> = <<E as Executes>::Parts as Parts>::Item;

/// What an item is.
pub struct ItemOf<'a> {
    pub name: &'a str,
    pub kind: &'a Kind,
    pub size: usize,
}

/// What DISPLAY shows: an item, a figurative constant with ALL, or another literal or
/// figurative constant, whose characters [`Executes::characters`] gives.
pub enum Source<'a, I> {
    Item(&'a I),
    All(&'a [u8]),
    Other,
}

/// What executes a program which uses the screen.
pub trait Executes {
    type Parts: Parts;

    /// What is known of the screen while programs are executed.
    fn on_screen(&self) -> &OnScreen;
    fn on_screen_mut(&mut self) -> &mut OnScreen;
    /// Whether the screen is as GnuCOBOL has it, else as Micro Focus has it.
    fn has_screens_of_gnucobol(&self) -> bool;
    fn terminal(&mut self) -> Option<&mut dyn Terminal>;
    fn out(&mut self) -> &mut dyn Write;
    /// The encoding in which the source of the program is read (`None`: UTF-8): a character typed into an item is
    /// the bytes of its code in it, as the literals of the program have it (RUNTIME-ENCODING, GUID-12D27CD2).
    fn screen_encoding(&self) -> Option<&str>;
    /// Whether the description of the input has the keys which are typed.
    fn has_described_keys(&self) -> bool;
    /// The keys of the description of the input for the next ACCEPT, if it has them.
    fn keys_for_accept(&mut self) -> Done<Option<Vec<Key>>>;
    fn item<'a>(&'a self, i: &'a Item<Self>) -> ItemOf<'a>;
    /// The bytes which an item has. They are used: undefined ones and those which are not known end the run.
    fn bytes(&self, i: &Item<Self>) -> Done<Vec<u8>>;
    /// The old contents of the item of an ACCEPT, which its field shows: the item gets a value, so undefined ones do not end the run.
    fn contents(&self, i: &Item<Self>) -> Done<Vec<u8>>;
    /// How many bytes it has, without a look at them.
    fn length_of(&self, i: &Item<Self>) -> Done<usize> {
        Ok(self.bytes(i)?.len())
    }
    /// Puts as many bytes into an item as it has.
    fn put_bytes(&mut self, i: &Item<Self>, bytes: &[u8]) -> Done<()>;
    /// Puts bytes at the start of an item: what is after them stays.
    fn put_first(&mut self, i: &Item<Self>, bytes: &[u8]) -> Done<()> {
        let mut all = self.bytes(i)?;
        all[..bytes.len()].copy_from_slice(bytes);
        self.put_bytes(i, &all)
    }
    /// The value of an item which is a number.
    fn number_in(&self, i: &Item<Self>) -> Done<Decimal>;
    fn number(&self, n: &Number<Self>) -> Done<Decimal>;
    /// Whether a number is a literal.
    fn is_literal(&self, n: &Number<Self>) -> bool;
    fn source<'a>(&'a self, t: &'a Text<Self>) -> Source<'a, Item<Self>>;
    /// The characters of a literal or a figurative constant, `length` of them for a figurative one.
    fn characters(&self, t: &Text<Self>, length: usize) -> Done<Vec<u8>>;
    /// MOVE of an item to others.
    fn move_item(&mut self, from: &Item<Self>, to: &[Item<Self>]) -> Done<()>;
    /// What the statement ended with, for ON EXCEPTION.
    fn set_failed(&mut self, failed: bool);
}

/// The encoding in which the source of the program is read, for what is typed into its items, `None` for UTF-8: a
/// character is the bytes of its code there, as the literals of the program have it (RUNTIME-ENCODING,
/// GUID-12D27CD2), with the character helpers of cobaltite-core, also for the second bytes of Shift_JIS which are
/// those of ASCII (表 is X'955C').
pub fn source_characters(encoding: Option<&str>) -> Option<Encoding> {
    let name = encoding.filter(|e| !cobaltite_core::util::is_utf8(Some(e)))?;
    Some(Encoding {
        name: name.to_string(),
        starts: |bytes, e| cobaltite_core::util::character_starts_with(bytes, Some(e)),
        bytes_of: |c, e| cobaltite_core::util::encode_with(&c.to_string(), Some(e)).ok(),
    })
}

/// Whether an encoding is ISO-2022-JP, whose escape sequences choose the set in which the bytes after them are read
/// (WHATWG Encoding Standard 12.2.1 "ISO-2022-JP decoder").
pub fn is_iso_2022_jp(encoding: &str) -> bool {
    encoding_rs::Encoding::for_label(encoding.trim().replace('_', "-").as_bytes()) == Some(encoding_rs::ISO_2022_JP)
}

/// What an item is shown or typed with.
struct Controlled<'a, N> {
    colours: Tint<'a, N>,
    blank: Option<Blank>,
    erase: Option<Erase>,
    has_bell: bool,
    field: FieldOptions,
}

/// The colours of a piece, as a word of CONTROL can change them.
struct Tint<'a, N> {
    foreground: Option<Colour<'a, N>>,
    background: Option<Colour<'a, N>>,
    is_bright: Option<bool>,
    blinks: bool,
    is_reverse: bool,
    is_underlined: bool,
}

enum Colour<'a, N> {
    Given(&'a N),
    /// Of a word of CONTROL.
    Literal(usize),
}

impl<'a, N> Tint<'a, N> {
    /// It tells nothing of the look.
    fn is_plain(&self) -> bool {
        self.foreground.is_none() && self.background.is_none() && self.is_bright.is_none() && !self.blinks && !self.is_reverse && !self.is_underlined
    }

    fn of<P: Parts<Number = N>>(c: &'a Colours<P>) -> Self {
        Tint {
            foreground: c.foreground.as_ref().map(Colour::Given),
            background: c.background.as_ref().map(Colour::Given),
            is_bright: c.is_bright,
            blinks: c.blinks,
            is_reverse: c.is_reverse,
            is_underlined: c.is_underlined,
        }
    }
}

/// The size of the screen if the keys are in a description of the input.
const DESCRIBED_SIZE: (usize, usize) = (25, 80);

/// What is known of the screen while programs are executed.
#[derive(Default)]
pub struct OnScreen {
    /// `None` until a program uses it.
    screen: Option<Screen>,
    /// The keys which end ACCEPT, by their numbers.
    functions: Vec<u8>,
    accepted: usize,
    /// For Micro Focus: TIME-OUT is in tenths of a second, and its time starts again with each character, as X"AF" sets
    /// it for the rest of the run (Select Time-out Units, Time-out Reset Control in uiadis of Server Express 4.0 SP2).
    has_tenths: bool,
    restarts: bool,
    /// It is not what was last written.
    is_new: bool,
    /// For GnuCOBOL: the mode of inserting, which goes on from one ACCEPT to the next, and
    /// the CRT STATUS of the last one.
    inserts: bool,
    escape_key: u16,
    /// The windows of DISPLAY WINDOW, in the order in which they were made, the one which is
    /// current, and whether there was one.
    windows: Vec<WindowState>,
    current: Option<usize>,
    had_windows: bool,
    /// For Micro Focus: whether ACCEPTs left in the restore buffer of Adis, and in its overflow buffer, what is not
    /// a space, see [`Form::left`].
    adis_left: [bool; 2],
    /// All of the screen while a statement uses the current window, see [`Shared::take_view`].
    base: Option<Screen>,
    /// The levels of the points of behaviour no manual settles of the statement which is executed, see [`Levels`].
    levels: Levels,
}

/// A window of the window syntax of ACUCOBOL-GT (BKUIUIWNSYS003F003 of Visual COBOL 11.0, uiwnsy
/// of Server Express 4.0 SP2): "a virtual terminal screen which occupies some area of your
/// physical screen".
struct WindowState {
    area: Area,
    marks: Marks,
    is_reversed: bool,
    /// Whether the colours of `marks`, exchanged if it `is_reversed`, are those which its ACCEPT and DISPLAY take
    /// where they give none: it or a window around it gave colours or REVERSED (ACUCOBOL-GT 8.1.3, pp. 6-148,
    /// 6-149). Else they keep the colours which are there, as on the screen.
    has_colours: bool,
    /// HIGHLIGHT or LOWLIGHT, of it or of a window around it, for ACCEPT and DISPLAY which give no intensity.
    is_bright: Option<bool>,
    /// The window which was current when it was made.
    parent: Option<usize>,
    /// With POP-UP AREA: what was put into the item, and what was under the window.
    pop_up: Option<(Vec<u8>, Screen)>,
    is_closed: bool,
}

/// Until when an ACCEPT of Micro Focus waits for keys.
enum Clock {
    /// There is no limit, or no longer one.
    Off,
    /// BEFORE TIME of the window syntax, up to the first key (BKUIUIWNSYS003F001).
    Before(Duration),
    /// TIME-OUT AFTER 0: "no timeout occurs if characters are waiting", else one at once (HRLHLHPDF801).
    Waiting,
    /// TIME-OUT AFTER: how long, and until when. `None` if the keys are in a description, as they take no time.
    TimeOut(Duration, Option<Instant>),
}

/// How many values of `keys` of a description of the input the run took.
#[derive(Default)]
pub struct Typed(usize);

impl Typed {
    /// The keys for the next ACCEPT on the screen, if the description has them.
    pub fn next(&mut self, d: &crate::Description) -> Done<Option<Vec<Key>>> {
        let Some(all) = &d.keys else { return Ok(None) };
        match all.get(self.0) {
            Some(keys) => {
                self.0 += 1;
                Ok(Some(keys.clone()))
            }
            None => Err(Problem::Text(format!("the description of the input has {} values of `keys`, but this ACCEPT is another one", all.len()))),
        }
    }

    /// The values which were not used.
    pub fn unused(&self, d: &crate::Description) -> Option<String> {
        let all = d.keys.as_ref().filter(|all| self.0 < all.len())?;
        Some(format!("{} of the {} values of keys", all.len() - self.0, all.len()))
    }
}

/// ACCEPT and DISPLAY on the screen, and what goes on the screen while it is used.
pub trait Screens: Executes {
    fn uses_screen(&self) -> bool {
        self.on_screen().screen.is_some()
    }

    /// Whether somebody types lines on the screen.
    fn types_on_screen(&self) -> bool {
        self.uses_screen() && !self.has_described_keys()
    }

    /// What ended the last ACCEPT, for ACCEPT FROM ESCAPE KEY of GnuCOBOL.
    fn escape_key(&self) -> i128 {
        self.on_screen().escape_key as i128
    }

    /// At the end of the run.
    fn leave_screen(&mut self) -> Done<()> {
        if self.on_screen().is_new { self.write_screen("at the end") } else { Ok(()) }
    }

    /// A DISPLAY on the console while the screen is used.
    fn print_on_screen(&mut self, text: &[u8]) -> Done<()> {
        if self.has_screens_of_gnucobol() {
            return self.print_for_gnucobol(text);
        }
        let mut screen = self.take_screen()?;
        screen.print(text);
        self.put_screen(screen)
    }

    /// The same for ACCEPT: a line, up to Enter. Each character typed is the bytes of its code in the encoding of the
    /// source (RUNTIME-ENCODING, GUID-12D27CD2; ACCEPT HRLHLHPDF801); one which has no code there, or more than one,
    /// rings the bell and is not taken.
    fn line_on_screen(&mut self) -> Done<Vec<u8>> {
        // The bytes of each character, so that Backspace takes away all of the last one.
        let mut line: Vec<Vec<u8>> = Vec::new();
        let mut screen = self.take_screen()?;
        let start = screen.clone();
        loop {
            screen = start.clone();
            screen.print(&line.concat());
            self.put_screen(screen)?;
            match self.terminal_key()? {
                Key::Character(c) => match Encoding::typed(source_characters(self.screen_encoding()).as_ref(), c) {
                    Some(bytes) => line.push(bytes),
                    None => self.bell()?,
                },
                Key::Backspace => _ = line.pop(),
                Key::Enter => break,
                _ => self.bell()?,
            }
        }
        self.print_on_screen(b"\n")?;
        Ok(line.concat())
    }

    fn display_on_screen(&mut self, all: &[Showing<Self::Parts>]) -> Done<()> {
        if self.has_screens_of_gnucobol() {
            return self.display_for_gnucobol(all);
        }
        self.on_screen_mut().levels = all.first().map(|s| s.levels.clone()).unwrap_or_default();
        let mut screen = self.take_view()?;
        let mut behind = 0;
        let mut has_bell = false;
        for s in all {
            // DISPLAY SPACES UPON CRT clears the window (uiwnsy).
            let clears = matches!(&s.pieces[..], [Piece { what: What::ClearToEnd, .. }]);
            if !clears {
                self.has_position_in_window(&s.at)?;
            }
            let start = self.corner(&s.at, Verb::Display, &mut screen, behind)?;
            let places = self.places(&s.pieces, start, screen.columns())?;
            // Where nothing is shown the next one starts there.
            let mut end = start;
            self.clear_first(&s.pieces, &mut screen)?;
            for (p, &at) in s.pieces.iter().zip(&places).filter(|(p, _)| p.clearing != Clearing::Around) {
                let mut look = self.controlled(p)?;
                if p.clearing != Clearing::InTurn && look.blank == Some(Blank::Screen) {
                    look.blank = None;
                }
                end = self.show_piece(p, &look, at, &mut screen)?.unwrap_or(end);
                has_bell |= look.has_bell;
            }
            behind = end;
        }
        self.put_view(screen)?;
        if has_bell { self.bell() } else { Ok(()) }
    }

    fn accept_on_screen(&mut self, form: &ScreenForm<Self::Parts>) -> Done<()> {
        if self.has_screens_of_gnucobol() {
            return self.accept_for_gnucobol(form);
        }
        // A character beyond ASCII of ISO-2022-JP is bytes of ASCII after an escape sequence (WHATWG Encoding Standard
        // 12.2.1). An item takes as many places on the screen as it has bytes, except in an encoding such as EUC whose
        // characters take another width, which BKCICIADISS008 does not describe; no page tells where the cursor goes
        // over an escape sequence or what typing over one does: the point USC047.
        if let Some(encoding) = self.screen_encoding().filter(|e| is_iso_2022_jp(e)) {
            let place = format!(
                "not supported: ACCEPT of fields on the screen, as the source of the program is read in {encoding}, whose escape \
                 sequences are bytes of the items: the pages do not tell where the cursor goes over an escape sequence or what \
                 typing over one does (BKCICIADISS008, GUID-12D27CD2)"
            );
            return Err(Problem::Text(unsettled(registry().decide("USC047", &form.fields.levels.policy()), &place)));
        }
        self.on_screen_mut().levels = form.fields.levels.clone();
        self.has_position_in_window(&form.fields.at)?;
        if form.cursor.is_some() && self.on_screen().current.is_some() {
            let why = "as the pages do not tell whether its line and column count from the corner of the window";
            let decision = registry().decide("USC003", &self.on_screen().levels.policy());
            return Err(Problem::Text(unsettled(decision, &format!("not supported: CURSOR for an ACCEPT in a window of the window syntax, {why}"))));
        }
        // BEFORE TIME: hundredths of a second (BKUIUIWNSYS003F001).
        let mut clock = match &form.timeout {
            Some(e) if form.is_time_out => self.time_out(e)?,
            Some(_) if self.has_described_keys() => return Err(Problem::Text("not supported: BEFORE TIME with keys in a description of the input".into())),
            Some(e) => Clock::Before(Duration::from_millis(10 * self.not_negative(self.number(e)?, "the time of BEFORE TIME")? as u64)),
            None => Clock::Off,
        };
        let mut screen = self.take_view()?;
        self.on_screen_mut().accepted += 1;
        let start = self.corner(&form.fields.at, Verb::Accept, &mut screen, 0)?;
        let places = self.places(&form.fields.pieces, start, screen.columns())?;
        let (mut fields, mut inputs): (Vec<Field>, Vec<&Input<Self::Parts>>) = (Vec::new(), Vec::new());
        let mut has_bell = false;
        for (p, &at) in form.fields.pieces.iter().zip(&places) {
            let What::Field(input) = &p.what else { continue };
            let length = self.length_of(&input.place)?;
            if at + length > screen.size() {
                return Err(Problem::Text(format!("{} has no room on the screen", self.item(&input.place).name)));
            }
            // As with the clauses, BELL, BLANK and ERASE do nothing here.
            has_bell |= p.has_bell;
            let look = self.controlled(p)?;
            let paint = self.paint(&look.colours, &screen, matches!(p.spot, Spot::Grid { .. }))?;
            // MS without UPDATE: only fields of characters, see the IR.
            let bytes = if look.field.starts_empty { vec![b' '; length] } else { self.contents(&input.place)? };
            fields.push(Field::new(at, self.item(&input.place).kind, &bytes, look.field, paint, form.comma_is_point).in_encoding(source_characters(self.screen_encoding())));
            inputs.push(input);
        }
        let functions = self.on_screen().functions.clone();
        let mut typing = Form::new(fields, functions, screen.columns()).after(self.on_screen().adis_left);
        // An item for CURSOR which does not have a place is left alone.
        let wanted = match &form.cursor {
            Some(p) => self.halves(p)?.filter(|&(l, c)| l > 0 && (1..=screen.columns()).contains(&c) && l <= screen.size() / screen.columns()),
            None => None,
        };
        if let Some((line, column)) = wanted {
            let place = (line - 1) * screen.columns() + column - 1;
            // The Language Reference puts the cursor in the next field, or else the first one
            // (HRLHLHPDF205 of Visual COBOL 11.0, lrpdf2 of Server Express 2.0), the book of Adis
            // at the start of the first field (BKCICIADISS018, uiadis of Object COBOL 4.1).
            if !typing.go_to(place) {
                let why = "as the Language Reference puts the cursor in the next field and the book of Adis in the first one";
                let decision = registry().decide("USC040", &self.on_screen().levels.policy());
                return Err(Problem::Text(unsettled(decision, &format!("not supported: CURSOR at line {line}, column {column}, which is in no field of this ACCEPT, {why}"))));
            }
            // On a character of a numeric edited field which cannot be typed: "the first available
            // character to the right. If there is no further data item, the cursor returns to the
            // first data item on the screen" (BKCICIADISS018, uiadis of Object COBOL 4.1).
            if typing.cursor() < place {
                let first = typing.fields.iter().map(|f| f.at).min().unwrap_or(0);
                let next = typing.fields.iter().map(|f| f.at).filter(|at| *at > place).min();
                typing.go_to(next.unwrap_or(first));
            }
        }
        let mut described = self.keys_for_accept()?.map(Vec::into_iter);
        if has_bell {
            self.bell()?;
        }
        let mut is_first = true;
        let mut is_time_out = false;
        let ended = loop {
            draw(&typing, Some(typing.current), &mut screen);
            self.put_view(screen)?;
            if std::mem::take(&mut is_first) {
                self.write_screen(&format!("for ACCEPT {}", self.on_screen().accepted))?;
            }
            let key = match self.waited(&clock, &mut described)? {
                Waited::Key(key) => key,
                // For BEFORE TIME nothing was typed, and CRT STATUS and ON EXCEPTION are refused in the IR.
                Waited::Late => {
                    // The end by the time is as Enter for the place which CURSOR gets.
                    self.take_place(typing.uses(Key::Enter, wanted.is_some()))?;
                    screen = self.take_view()?;
                    is_time_out = form.is_time_out;
                    if is_time_out {
                        typing.time_is_over();
                    }
                    break Ended::Enter;
                }
                Waited::Over => return Err(Problem::Text("there is nothing more to ACCEPT".into())),
            };
            // An item for CURSOR without a place gets none.
            self.take_place(typing.uses(key, wanted.is_some()))?;
            screen = self.take_view()?;
            let reaction = typing.key(key);
            match clock {
                // "As soon as the user starts entering data, the timer is canceled"; "If the user does
                // not enter any data before the timer elapses, then the ACCEPT statement terminates."
                Clock::Before(_) if !matches!(key, Key::Character(_)) && !matches!(reaction, Reaction::Ended(_)) => {
                    let why = "as the page does not tell whether a key which is no data stops the time";
                    let decision = registry().decide("USC004", &self.on_screen().levels.policy());
                    return Err(Problem::Text(unsettled(decision, &format!("not supported: {key:?} before the time of BEFORE TIME is over, {why}"))));
                }
                Clock::Before(_) | Clock::Waiting => clock = Clock::Off,
                // "The timer is reset each time a character is entered" (uiadis of Server Express 4.0 SP2, option 33 in
                // BKCICIADCFS023 of Visual COBOL 11.0), or "each time a new keyboard action is detected" (HRLHLHPDF801).
                Clock::TimeOut(length, end) if self.on_screen().restarts => match (key, reaction) {
                    (Key::Character(_), Reaction::Done) => {
                        if end.is_some() {
                            clock = Clock::TimeOut(length, Some(self.now() + length));
                        }
                    }
                    (_, Reaction::Ended(_) | Reaction::Unsettled(_)) => {}
                    _ => {
                        let why = "as one page has it for a new keyboard action and others for a character which is entered";
                        let decision = registry().decide("USC050", &self.on_screen().levels.policy());
                        let place = format!("not supported: {key:?} in an ACCEPT with TIME-OUT whose time starts again by X\"AF\", as it is not known whether this key starts it again, {why}");
                        return Err(Problem::Text(unsettled(decision, &place)));
                    }
                },
                Clock::TimeOut(..) | Clock::Off => {}
            }
            match reaction {
                Reaction::Done => {}
                Reaction::Refused => self.bell()?,
                Reaction::Ended(how) => break how,
                Reaction::Unsettled(adis) => return Err(Problem::Text(adis.refusal(&self.on_screen().levels.policy()))),
            }
        };
        self.on_screen_mut().adis_left = typing.left();
        if is_time_out && form.status.is_some() {
            let why = "as the pages tell that it is updated then, but not to which values";
            let decision = registry().decide("USC049", &self.on_screen().levels.policy());
            return Err(Problem::Text(unsettled(decision, &format!("not supported: CRT STATUS after the ACCEPT ended by TIME-OUT, {why}"))));
        }
        if described.is_some_and(|mut rest| rest.next().is_some()) {
            let text = format!("value {} of `keys` in the description of the input goes on after the end of this ACCEPT", self.on_screen().accepted);
            return Err(Problem::Text(text));
        }
        // The characters for PROMPT are gone then.
        typing.fields.iter_mut().for_each(|f| f.options.prompt = None);
        draw(&typing, None, &mut screen);
        let at = typing.cursor();
        let field = &typing.fields[typing.current];
        screen.ends_at(Verb::Accept, field.at + field.size());
        if let (Some(place), Some(_)) = (&form.cursor, wanted) {
            let (line, column) = (at / screen.columns() + 1, at % screen.columns() + 1);
            let half = self.item(place).size / 2;
            let text = format!("{line:0half$}{column:0half$}");
            self.put_bytes(place, text.as_bytes())?;
        }
        self.put_view(screen)?;
        for (field, input) in typing.fields.iter().zip(inputs) {
            let Some(content) = field.changed() else { continue };
            self.put_bytes(&input.place, &content)?;
            if !input.to.is_empty() {
                self.move_item(&input.place, &input.to)?;
            }
        }
        // "The ON EXCEPTION clause, if present, will be executed when a timeout occurs" (HRLHLHPDF801).
        self.set_failed(is_time_out || matches!(ended, Ended::Function(_)));
        if let Some(status) = &form.status {
            // The last byte is only defined for Enter.
            match ended {
                Ended::Enter => self.put_bytes(status, &[b'0', b'0', 13])?,
                // The second byte is "PIC 9 DISPLAY" 1 by the Language Reference (HRLHLHPDF205 of
                // Visual COBOL 11.0, lrpdf2 of Server Express 2.0), the number 1 in a PIC 9(2) COMP-X
                // by the book of Adis (BKCICIADISS031, 032).
                Ended::Full => {
                    let why = "as the Language Reference gives the character 1 for it and the book of Adis the number 1";
                    let decision = registry().decide("USC041", &self.on_screen().levels.policy());
                    return Err(Problem::Text(unsettled(decision, &format!("not supported: CRT STATUS after the ACCEPT ended by going on from its last field, {why}"))));
                }
                Ended::Function(n) => self.put_first(status, &[b'1', n])?,
            }
        }
        Ok(())
    }

    fn call_for_screen(&mut self, call: &ScreenCall<Self::Parts>) -> Done<()> {
        let (function, group) = match call {
            ScreenCall::Keys { function, group } => (function, group),
            ScreenCall::Window(w) => return self.open_window(w),
            ScreenCall::CloseWindow { area, levels } => {
                self.on_screen_mut().levels = levels.clone();
                return self.close_window(area);
            }
        };
        let function = self.bytes(function)?[0];
        let &[setting, section, first, count, ..] = &self.bytes(group)?[..] else { unreachable!("it has four bytes") };
        match (function, section) {
            (1, b'1') if setting <= 1 => {
                let keys = (first as usize..first as usize + count as usize).filter_map(|n| u8::try_from(n).ok());
                let functions = &mut self.on_screen_mut().functions;
                for k in keys {
                    functions.retain(|f| *f != k);
                    if setting == 1 {
                        functions.push(k);
                    }
                }
                Ok(())
            }
            // Select Time-out Units and Time-out Reset Control (uiadis of Server Express 4.0 SP2).
            (1, b'6') if matches!(first, 14 | 15) => {
                if setting > 1 || count != 1 {
                    let given = format!("the setting is {setting} and the last byte {count}, but they have to be 0 or 1, and 1");
                    return Err(Problem::Text(format!("not supported: X\"AF\" for '6' with the number {first}: {given} (uiadis of Server Express 4.0 SP2)")));
                }
                let on = self.on_screen_mut();
                *(if first == 14 { &mut on.has_tenths } else { &mut on.restarts }) = setting == 1;
                Ok(())
            }
            (_, b'6') => Err(Problem::Text(format!("not supported: function {function} of X\"AF\" for '6' with the number {first}"))),
            _ => Err(Problem::Text(format!("not supported: function {function} of X\"AF\" for {:?}", section as char))),
        }
    }

    /// ACCEPT of an item without a position while the screen is used, as GnuCOBOL has it.
    fn accept_plain(&mut self, to: &Item<Self>) -> Done<()> {
        self.accept_plain_for_gnucobol(to)
    }
}

impl<E: Executes + ?Sized> Screens for E {}

/// What the statements share.
trait Shared: Executes {
    /// The screen, to be given back by [`put_screen`](Self::put_screen).
    fn take_screen(&mut self) -> Done<Screen> {
        if let Some(screen) = self.on_screen_mut().screen.take() {
            return Ok(screen);
        }
        let is_described = self.has_described_keys();
        let (lines, columns) = match self.terminal() {
            _ if is_described => DESCRIBED_SIZE,
            Some(t) => t.size()?,
            None => {
                return Err(Problem::Text("this needs a screen: a terminal, or `keys` in a description of the input".into()));
            }
        };
        // What was displayed before is above it.
        self.out().flush()?;
        Ok(Screen::new(lines, columns))
    }

    /// The screen of ACCEPT and DISPLAY with a position, to be given back by
    /// [`put_view`](Self::put_view): the current window, or else all of it.
    fn take_view(&mut self) -> Done<Screen> {
        let screen = self.take_screen()?;
        let Some(w) = self.on_screen().current else { return Ok(screen) };
        let window = &self.on_screen().windows[w];
        let view = screen.part(window.area, window.marks);
        self.on_screen_mut().base = Some(screen);
        Ok(view)
    }

    fn put_view(&mut self, view: Screen) -> Done<()> {
        let Some(w) = self.on_screen().current else { return self.put_screen(view) };
        if view.scrolls() > 0 {
            let why = "as the pages do not tell whether the window goes up then, or the screen";
            let decision = registry().decide("USC005", &self.on_screen().levels.policy());
            return Err(Problem::Text(unsettled(decision, &format!("not supported: a place below the last line of a window of the window syntax, {why}"))));
        }
        let mut screen = self.on_screen_mut().base.take().expect("it was taken with the view");
        let window = &mut self.on_screen_mut().windows[w];
        window.marks = view.marks();
        screen.put_part(window.area, &view);
        self.put_screen(screen)
    }

    /// "When using the ACCEPT or DISPLAY statements with this windowing syntax, you must include
    /// the AT LINE NUMBER syntax ... or items do not appear in the windows" (uiwnsy).
    fn has_position_in_window(&self, at: &Corner<Self::Parts>) -> Done<()> {
        match at {
            Corner::First | Corner::Cursor if self.on_screen().current.is_some() => {
                let why = "as the pages tell only that its items do not appear in the window";
                let decision = registry().decide("USC042", &self.on_screen().levels.policy());
                Err(Problem::Text(unsettled(decision, &format!("not supported: ACCEPT or DISPLAY without a position in a window of the window syntax, {why}"))))
            }
            _ => Ok(()),
        }
    }

    /// DISPLAY WINDOW (BKUIUIWNSYS003F003 of Visual COBOL 11.0, uiwnsy of Server Express 4.0 SP2).
    fn open_window(&mut self, w: &Window<Self::Parts>) -> Done<()> {
        self.on_screen_mut().levels = w.levels.clone();
        let number = |n: &Option<Number<Self>>, what: &str| -> Done<usize> {
            n.as_ref().map(|e| self.number(e).and_then(|n| self.not_negative(n, what))).transpose().map(|n| n.unwrap_or(0))
        };
        let (line, column) = (number(&w.line, "the line")?, number(&w.column, "the column")?);
        let (columns, lines) = (number(&w.columns, "SIZE")?, number(&w.lines, "LINES")?);
        // FOREGROUND-COLOR and BACKGROUND-COLOR: 0 to 7. "If a COLOR phrase is present at the same time as
        // FOREGROUND-COLOR and/or BACKGROUND-COLOR, then the colors defined in the COLOR phrase are ignored, but any
        // non-color attributes are actioned" (BKUIUIWNSYS003F003).
        let colour = |n: &Option<Number<Self>>, what: &str| -> Done<Option<u8>> {
            let Some(e) = n else { return Ok(None) };
            match self.not_negative(self.number(e)?, what)? {
                n @ 0..=7 => Ok(Some(n as u8)),
                n => Err(Problem::Text(format!("{what} of DISPLAY WINDOW is {n}, but it has to be from 0 to 7"))),
            }
        };
        let (foreground, background) = (colour(&w.foreground, "FOREGROUND-COLOR")?, colour(&w.background, "BACKGROUND-COLOR")?);
        let with_colour = match &w.colour {
            Some(e) => Some(window_colour(self.not_negative(self.number(e)?, "the value of WITH COLOR")? as u64, &self.on_screen().levels.policy()).map_err(|p| match p {
                ControlProblem::Wrong(why) => Problem::Text(why),
                ControlProblem::Unsupported(why) => Problem::Text(format!("not supported: {why}")),
            })?),
            None => None,
        };
        let given = match with_colour {
            // "If the color value for either foreground or background is set to 0 in the COLOR field, then the
            // corresponding color of the default system attribute is used". "The default run-time system attribute is white
            // foreground on black background, unless defined otherwise in the terminfo database" (uidatt of Server Express
            // 4.0 SP2); there is no terminfo database here. This page of Micro Focus wins over p. 6-26 of ACUCOBOL-GT 8.1.3
            // (rule 3), where a missing colour is that of the current window.
            Some(c) if foreground.is_none() && background.is_none() => (Some(c.foreground.unwrap_or(7)), Some(c.background.unwrap_or(0))),
            _ => (foreground, background),
        };
        let is_bright = match (w.is_bright, with_colour.and_then(|c| c.is_bright)) {
            (Some(a), Some(b)) if a != b => {
                return Err(Problem::Text("HIGHLIGHT or LOWLIGHT of DISPLAY WINDOW is not the intensity which its WITH COLOR gives".into()));
            }
            (a, b) => a.or(b),
        };
        let parent = self.on_screen().current;
        // "If the foreground color is not specified, the new window inherits the current window's foreground color",
        // and so the background and the intensity (ACUCOBOL-GT 8.1.3, p. 6-149).
        let (had_colours, is_bright) = match parent {
            Some(p) => (self.on_screen().windows[p].has_colours, is_bright.or(self.on_screen().windows[p].is_bright)),
            None => (false, is_bright),
        };
        if w.is_reversed && is_bright.is_some() {
            let why = "as the pages tell only that REVERSED exchanges the foreground and the background of the window, and not whether the intensity goes with the foreground";
            let decision = registry().decide("USC043", &self.on_screen().levels.policy());
            return Err(Problem::Text(unsettled(decision, &format!("not supported: HIGHLIGHT or LOWLIGHT for a window with REVERSED, {why}"))));
        }
        let mut screen = self.take_screen()?;
        // Not given, zero or off the screen: the top line, the first column. SIZE and LINES not
        // given or zero: up to the edge of the screen.
        let top = if (1..=screen.lines()).contains(&line) { line - 1 } else { 0 };
        let left = if (1..=screen.columns()).contains(&column) { column - 1 } else { 0 };
        let columns = if columns == 0 { screen.columns() - left } else { columns };
        let lines = if lines == 0 { screen.lines() - top } else { lines };
        if left + columns > screen.columns() || top + lines > screen.lines() {
            self.put_screen(screen)?;
            let why = "as the pages tell only that it \"extends off the screen\"";
            let decision = registry().decide("USC044", &self.on_screen().levels.policy());
            return Err(Problem::Text(unsettled(decision, &format!("not supported: a window which goes past the edge of the screen, {why}"))));
        }
        let area = Area { top, left, lines, columns };
        let inherited = match parent {
            Some(p) => self.on_screen().windows[p].marks.colours,
            None => screen.colours(),
        };
        // "The COLOR phrase sets the window's foreground and background colors. These colors are used whenever the
        // window is erased and as default colors for future ACCEPT and DISPLAY statements" (ACUCOBOL-GT 8.1.3,
        // p. 6-148), where the pages of Micro Focus say nothing of it.
        let colours = (given.0.unwrap_or(inherited.0), given.1.unwrap_or(inherited.1));
        // "The REVERSED phrase exchanges the window's foreground and background colors. This affects every ACCEPT
        // and DISPLAY statement in the new window" (BKUIUIWNSYS003F003; p. 6-148).
        let colours = if w.is_reversed { (colours.1, colours.0) } else { colours };
        let has_colours = had_colours || w.is_reversed || given.0.is_some() || given.1.is_some();
        let marks = Marks { after_accept: 0, after_display: 0, cursor: 0, colours };
        let number = self.on_screen().windows.len() + 1;
        let pop_up = match &w.area {
            // "The save-area data item is filled in with system information."
            Some(item) => {
                let id = format!("{number:010}").into_bytes();
                self.put_bytes(item, &id)?;
                Some((id, screen.part(area, marks)))
            }
            None => None,
        };
        // "The REVERSED phrase implies the ERASE phrase"; "Clearing a window sets it to spaces."
        if w.erases || w.is_reversed {
            let mut part = screen.part(area, marks);
            part.clear_to_end(0, &Paint::default());
            let cursor = screen.cursor;
            screen.put_part(area, &part);
            screen.cursor = cursor;
        }
        let window = WindowState { area, marks, is_reversed: w.is_reversed, has_colours, is_bright, parent, pop_up, is_closed: false };
        let on = self.on_screen_mut();
        on.windows.push(window);
        on.current = Some(on.windows.len() - 1);
        on.had_windows = true;
        self.put_screen(screen)
    }

    /// CLOSE WINDOW (BKUIUIWNSYS003F002): what was under the window is shown again, and the
    /// window which was current when it was made is current again.
    fn close_window(&mut self, area: &Item<Self>) -> Done<()> {
        let id = self.bytes(area)?;
        let windows = &self.on_screen().windows;
        let Some(i) = windows.iter().position(|w| !w.is_closed && w.pop_up.as_ref().is_some_and(|(k, _)| *k == id)) else {
            let name = self.item(area).name;
            return Err(Problem::Text(format!("{name} of CLOSE WINDOW has not what DISPLAY WINDOW with POP-UP AREA put into it, or its window was closed")));
        };
        if windows[i + 1..].iter().any(|w| !w.is_closed) {
            let why = "as the pages tell which window is then current, but not what is shown then of the windows made after it";
            let decision = registry().decide("USC045", &self.on_screen().levels.policy());
            return Err(Problem::Text(unsettled(decision, &format!("not supported: CLOSE WINDOW of a window which is not the last one, {why}"))));
        }
        let mut screen = self.take_screen()?;
        let on = self.on_screen_mut();
        let window = &mut on.windows[i];
        window.is_closed = true;
        let (_, under) = window.pop_up.take().expect("it was found by it");
        let cursor = screen.cursor;
        screen.put_part(window.area, &under);
        screen.cursor = cursor;
        on.current = window.parent;
        self.put_screen(screen)
    }

    fn put_screen(&mut self, screen: Screen) -> Done<()> {
        self.on_screen_mut().is_new = true;
        let is_described = self.has_described_keys();
        if let Some(t) = self.terminal().filter(|_| !is_described) {
            t.show(&screen)?;
        }
        self.on_screen_mut().screen = Some(screen);
        Ok(())
    }

    fn bell(&mut self) -> Done<()> {
        let is_described = self.has_described_keys();
        match self.terminal().filter(|_| !is_described) {
            Some(t) => Ok(t.bell()?),
            None => Ok(()),
        }
    }

    /// Without a terminal the screen is written as text.
    fn write_screen(&mut self, when: &str) -> Done<()> {
        if !self.has_described_keys() {
            return Ok(());
        }
        let Some(screen) = &self.on_screen().screen else { return Ok(()) };
        let (line, column) = (screen.cursor / screen.columns() + 1, screen.cursor % screen.columns() + 1);
        let text = format!("--- screen {when}, cursor at {line},{column} ---\n{}---\n", screen.text());
        self.out().write_all(text.as_bytes())?;
        self.on_screen_mut().is_new = false;
        Ok(())
    }

    /// A place of the cursor which no page tells is used: the point is accepted, with a notice after the run, or the run ends.
    fn take_place(&self, doubt: Option<Doubt>) -> Done<()> {
        doubt.map_or(Ok(()), |d| d.decided(&self.on_screen().levels.policy()).map_err(Problem::Text))
    }

    fn terminal_key(&mut self) -> Done<Key> {
        loop {
            let key = self.terminal().expect("the screen is on it").key()?.ok_or_else(|| Problem::Text("there is nothing more to ACCEPT".into()))?;
            if let Some(key) = key_here(key, self.has_screens_of_gnucobol(), cfg!(unix)) {
                return Ok(key);
            }
        }
    }

    /// The next key of the terminal which comes within `limit`. Those which are passed over do not give more time.
    fn key_of_terminal(&mut self, limit: Duration) -> Done<Waited> {
        let start = self.now();
        let mut left = limit;
        loop {
            let waited = self.terminal().expect("the screen is on it").key_within(left)?;
            let Waited::Key(key) = waited else { return Ok(waited) };
            if let Some(key) = key_here(key, self.has_screens_of_gnucobol(), cfg!(unix)) {
                return Ok(Waited::Key(key));
            }
            left = limit.saturating_sub(self.now().saturating_duration_since(start));
            // With a limit of zero the keys which wait already are looked at.
            if left.is_zero() && !limit.is_zero() {
                return Ok(Waited::Late);
            }
        }
    }

    /// What is typed next. `described` are the rest of the keys which are in a
    /// description for this ACCEPT.
    /// A character of the description which the encoding of the source has no code for, or more than one, is refused,
    /// naming it: its bytes in the item would not be known.
    fn typed(&mut self, described: &mut Option<std::vec::IntoIter<Key>>) -> Done<Key> {
        match described {
            None => self.terminal_key(),
            Some(keys) => {
                let accepted = self.on_screen().accepted;
                let key = keys.next().ok_or_else(|| Problem::Text(format!("value {accepted} of `keys` in the description of the input does not end this ACCEPT")))?;
                if let Key::Character(c) = key {
                    crate::given::text_bytes(&format!("value {accepted} of `keys`"), &c.to_string(), self.screen_encoding()).map_err(Problem::Text)?;
                }
                Ok(key)
            }
        }
    }

    // -- the time of ACCEPT ---------------------------------------------------

    fn now(&mut self) -> Instant {
        self.terminal().map_or_else(Instant::now, |t| t.now())
    }

    /// The time of TIME-OUT AFTER, which counts from here on: "the number of seconds (or tenths of a second) after the
    /// ACCEPT statement begins processing" (HRLHLHPDF801).
    fn time_out(&mut self, n: &Number<Self>) -> Done<Clock> {
        /// Hundredths of a second: more are reset to this.
        const MOST: i128 = 2_147_483_647;
        let n = self.number(n)?.to_integer().ok_or_else(|| Problem::Text("the time of TIME-OUT is not an integer".into()))?;
        let unit = if self.on_screen().has_tenths { 10 } else { 100 };
        Ok(match n {
            // "no time-out \"exception\" should occur"
            i128::MIN..=-1 => Clock::Off,
            0 => Clock::Waiting,
            _ => {
                let length = Duration::from_millis(10 * n.saturating_mul(unit).min(MOST) as u64);
                let end = if self.has_described_keys() { None } else { Some(self.now() + length) };
                Clock::TimeOut(length, end)
            }
        })
    }

    /// The next key, or that the time is over. The keys of a description take no time: where they end, a TIME-OUT is
    /// what comes next.
    fn waited(&mut self, clock: &Clock, described: &mut Option<std::vec::IntoIter<Key>>) -> Done<Waited> {
        let left = described.as_ref().map(|keys| keys.len());
        let limit = match (clock, left) {
            (Clock::Waiting | Clock::TimeOut(..), Some(0)) => return Ok(Waited::Late),
            (Clock::Off, _) | (_, Some(_)) => return Ok(Waited::Key(self.typed(described)?)),
            (Clock::Before(limit), None) => *limit,
            (Clock::Waiting, None) => Duration::ZERO,
            (Clock::TimeOut(length, end), None) => {
                let left = end.map_or(*length, |end| end.saturating_duration_since(self.now()));
                // However many keys wait then.
                if left.is_zero() {
                    return Ok(Waited::Late);
                }
                left
            }
        };
        self.key_of_terminal(limit)
    }

    // -- places --------------------------------------------------------------

    fn not_negative(&self, n: Decimal, what: &str) -> Done<usize> {
        let n = n.to_integer().and_then(|n| usize::try_from(n).ok()).filter(|n| *n < 1 << 16);
        n.ok_or_else(|| Problem::Text(format!("{what} is not a number from 0 on")))
    }

    /// The numbers in the two halves of an item, if it has only digits.
    fn halves(&self, place: &Item<Self>) -> Done<Option<(usize, usize)>> {
        let text = match self.item(place).kind {
            Kind::Number(n) => format!("{:0width$}", self.number_in(place)?.value, width = n.digits as usize).into_bytes(),
            _ => self.bytes(place)?,
        };
        let one = |t: &[u8]| t.iter().try_fold(0, |n, b| b.is_ascii_digit().then(|| n * 10 + (b - b'0') as usize));
        let (line, column) = text.split_at(text.len() / 2);
        Ok(one(line).zip(one(column)))
    }

    fn corner(&self, at: &Corner<Self::Parts>, verb: Verb, screen: &mut Screen, behind: usize) -> Done<usize> {
        let (line, column) = match at {
            Corner::First => (1, 1),
            Corner::Behind => return Ok(behind),
            Corner::Cursor => return Ok(screen.cursor),
            Corner::Numbers(line, column) => (self.not_negative(self.number(line)?, "the line")?, self.not_negative(self.number(column)?, "the column")?),
            Corner::Packed(p) => {
                self.halves(p)?.ok_or_else(|| Problem::Text(format!("{} has other characters than digits, so it is no place on the screen", self.item(p).name)))?
            }
        };
        Ok(screen.place(verb, line, column))
    }

    /// Where each of the pieces is.
    fn places(&self, pieces: &[Piece<Self::Parts>], start: usize, columns: usize) -> Done<Vec<usize>> {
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
            let whole = |e: &Number<Self>| self.number(e).map(|n| n.to_integer().unwrap_or(0));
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
    /// In a window which gave colours, those of the window are taken where the statement gives none, and its
    /// intensity where it gives none (ACUCOBOL-GT 8.1.3, pp. 6-148, 6-149); in one with REVERSED the colours of
    /// the statement are exchanged too, as REVERSED "affects every ACCEPT and DISPLAY statement in the new window"
    /// (BKUIUIWNSYS003F003).
    fn paint(&self, c: &Tint<'_, Number<Self>>, screen: &Screen, is_item: bool) -> Done<Paint> {
        let window = self.on_screen().current.map(|w| &self.on_screen().windows[w]);
        let is_reversed = window.is_some_and(|w| w.is_reversed);
        if is_reversed && c.is_reverse {
            let why = "as the pages tell only that REVERSED of the window exchanges the colours of every ACCEPT and DISPLAY in it, and not whether REVERSE-VIDEO exchanges them back";
            let decision = registry().decide("USC046", &self.on_screen().levels.policy());
            return Err(Problem::Text(unsettled(decision, &format!("not supported: REVERSE-VIDEO in a window with REVERSED, {why}"))));
        }
        let colour = |c: &Colour<'_, Number<Self>>| -> Done<(u8, bool)> {
            let (n, is_literal) = match c {
                Colour::Given(e) => (self.not_negative(self.number(e)?, "the colour")?, self.is_literal(e)),
                Colour::Literal(n) => (*n, true),
            };
            Ok(((n % 8) as u8, is_literal && n > 7))
        };
        let (foreground, background) = (c.foreground.as_ref().map(colour).transpose()?, c.background.as_ref().map(colour).transpose()?);
        // A background from 8 on blinks.
        let blinks = background.is_some_and(|b| b.1);
        let is_brighter = foreground.is_some_and(|f| f.1) || blinks;
        if is_reversed && (c.is_bright.is_some() || is_brighter) {
            let why = "as the pages tell only that REVERSED exchanges the foreground and the background, and not whether the intensity goes with the foreground";
            let decision = registry().decide("USC043", &self.on_screen().levels.policy());
            return Err(Problem::Text(unsettled(decision, &format!("not supported: HIGHLIGHT, LOWLIGHT or a colour from 8 on in a window with REVERSED, {why}"))));
        }
        // The colours of the window, exchanged if it is reversed, or else those of the screen.
        let (usual_foreground, usual_background) = screen.colours();
        let given = (foreground.map(|(n, more)| if more { n | 8 } else { n }), background.map(|b| b.0));
        let (foreground, background) = match window {
            Some(w) if w.is_reversed => (given.1.or(Some(usual_foreground)), given.0.or(Some(usual_background))),
            Some(w) if w.has_colours => (given.0.or(Some(usual_foreground)), given.1.or(Some(usual_background))),
            _ => (given.0.or(is_item.then_some(usual_foreground)), given.1.or(is_item.then_some(usual_background))),
        };
        // A colour from 8 on gives its own intensity.
        let window_bright = window.and_then(|w| w.is_bright).filter(|_| !foreground.is_some_and(|f| f > 7));
        Ok(Paint {
            foreground,
            background,
            is_bright: c.is_bright.or(window_bright),
            blinks: c.blinks || blinks,
            is_reverse: c.is_reverse,
            is_underlined: c.is_underlined,
        })
    }

    /// [MF] "The BLANK SCREEN clause is executed before DISPLAY of a screen data item, no matter where it appears"
    /// (HRLHLHPDF505): once, if it takes effect for one of the elementary entries shown. For each of them the clause is its own or
    /// that of the nearest group (HRLHLHPDF501), and the words of its CONTROL "override any statically defined attributes"
    /// (HRLHLHPDF509). The colours are those of the entry which has the clause or the CONTROL, of the last one if there are
    /// several, as they stay the default "until either another screen item with this combination of options is displayed (whether
    /// in the same DISPLAY statement or another)" (HRLHLHPDF503, HRLHLHPDF50B).
    fn clear_first(&self, pieces: &[Piece<Self::Parts>], screen: &mut Screen) -> Done<()> {
        let mut last = None;
        for p in pieces {
            let Clearing::First { blank, control } = p.clearing else { continue };
            if self.controlled_from(p, blank.map(|_| Blank::Screen))?.blank == Some(Blank::Screen) {
                last = last.max(blank.or(control));
            }
        }
        if let Some(i) = last {
            self.can_clear()?;
            screen.clear_all(&self.paint(&self.controlled(&pieces[i])?.colours, screen, true)?);
        }
        Ok(())
    }

    fn can_clear(&self) -> Done<()> {
        if !self.on_screen().had_windows {
            return Ok(());
        }
        let why = "as the pages tell only that DISPLAY SPACES UPON CRT then sets the window to spaces and leaves how it looks";
        let decision = registry().decide("USC038", &self.on_screen().levels.policy());
        Err(Problem::Text(unsettled(decision, &format!("not supported: clearing a part of the screen when the window syntax was used, {why}"))))
    }

    /// What a piece is shown or typed with: that of its clauses, changed by the
    /// words in the item of its CONTROL clause (HRLHLHPDF509). Spaces leave the
    /// clauses as they are.
    fn controlled<'p>(&self, p: &'p Piece<Self::Parts>) -> Done<Controlled<'p, Number<Self>>> {
        self.controlled_from(p, p.blank)
    }

    /// With this BLANK clause in place of that of the piece.
    fn controlled_from<'p>(&self, p: &'p Piece<Self::Parts>, blank: Option<Blank>) -> Done<Controlled<'p, Number<Self>>> {
        let field = match &p.what {
            What::Field(input) => input.options,
            _ => FieldOptions::default(),
        };
        let mut l = Controlled { colours: Tint::of(&p.colours), blank, erase: p.erase, has_bell: p.has_bell, field };
        let Some(place) = &p.control else { return Ok(l) };
        let name = self.item(place).name;
        let text = String::from_utf8_lossy(&self.bytes(place)?).to_string();
        let words = control_words(&text).map_err(|p| match p {
            ControlProblem::Wrong(w) => Problem::Text(format!("{name} of CONTROL has {w}, which is none of its words")),
            ControlProblem::Unsupported(w) => Problem::Text(format!("not supported: {w} in {name} of CONTROL")),
        })?;
        for (on, control) in words {
            match control {
                Control::Bell => l.has_bell = on,
                Control::Blink => l.colours.blinks = on,
                Control::Bright(bright) => change(&mut l.colours.is_bright, bright, on),
                Control::Reverse => l.colours.is_reverse = on,
                Control::Underline => l.colours.is_underlined = on,
                Control::Colour(true, n) => l.colours.foreground = Some(Colour::Literal(n)),
                Control::Colour(false, n) => l.colours.background = Some(Colour::Literal(n)),
                Control::AutoSkip => l.field.skips = on,
                Control::Secure => l.field.is_secure = on,
                Control::Full => l.field.has_to_be_full = on,
                Control::Required => l.field.is_required = on,
                Control::ZeroFill => l.field.fills_with_zeros = on,
                Control::Upper(upper) => change(&mut l.field.is_upper, upper, on),
                Control::Prompt => (l.field.prompt, l.field.has_prompt) = (None, false),
                Control::Blank(b) => change(&mut l.blank, b, on),
                Control::Erase(e) => change(&mut l.erase, e, on),
                Control::Nothing => {}
            }
        }
        Ok(l)
    }

    /// Gives where it ended, if it is something that has an end.
    fn show_piece(&self, p: &Piece<Self::Parts>, look: &Controlled<'_, Number<Self>>, at: usize, screen: &mut Screen) -> Done<Option<usize>> {
        // What is below the last line is left out.
        if at >= screen.size() {
            return Ok(None);
        }
        let paint = self.paint(&look.colours, screen, matches!(p.spot, Spot::Grid { .. }))?;
        // "When a window is active, or has been active in the run unit, use of the DISPLAY SPACES
        // UPON CRT statement clears the window to spaces but leaves attributes unchanged" (uiwnsy).
        if self.on_screen().had_windows {
            let clears = look.blank.is_some() || look.erase.is_some() || matches!(p.what, What::ClearToEnd | What::ClearToEndOfLine | What::ClearAll);
            let is_spaces = matches!(p.what, What::ClearToEnd) && at == 0 && look.blank.is_none() && look.erase.is_none() && look.colours.is_plain() && !matches!(p.spot, Spot::Grid { .. });
            if is_spaces {
                screen.spaces(0);
                screen.ends_at(Verb::Display, 0);
                return Ok(Some(0));
            }
            if clears {
                self.can_clear()?;
            }
        }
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
                let size = size.as_ref().map(|e| self.number(e).and_then(|n| self.not_negative(n, "SIZE"))).transpose()?.filter(|n| *n > 0);
                let source = self.source(from);
                let mut text = match source {
                    Source::Item(place) => shown(self.item(place).kind, &self.bytes(place)?),
                    Source::All(t) => match size {
                        // It starts again on the next line.
                        Some(size) => return Ok(Some(repeat(t, at, size, screen, &paint))),
                        None => t.to_vec(),
                    },
                    Source::Other => self.characters(from, size.unwrap_or(1))?,
                };
                if let Some(size) = size {
                    let is_right = matches!(source, Source::Item(place) if matches!(self.item(place).kind, Kind::RightText));
                    if is_right && text.len() > size {
                        text.drain(..text.len() - size);
                    }
                    text.resize(size, b' ');
                }
                // A control code, below 32, in the data is shown as the character of that code, a diamond
                // for 7, or in some environments as a space (BKCICIADISS011).
                if let Some(b) = text.iter().find(|b| **b < b' ') {
                    let why = "as the book of Adis shows the character of the code, such as a diamond for 7, or in some environments a space";
                    let decision = registry().decide("USC039", &self.on_screen().levels.policy());
                    return Err(Problem::Text(unsettled(decision, &format!("not supported: DISPLAY of the control character {b} on the screen, {why}"))));
                }
                return Ok(Some(screen.write(Verb::Display, at, &text, &paint)));
            }
        }
        screen.ends_at(Verb::Display, at);
        Ok(Some(at))
    }
}

impl<E: Executes + ?Sized> Shared for E {}

/// What a word of CONTROL makes of a clause with two forms, as BLANK LINE and BLANK SCREEN or HIGHLIGHT and LOWLIGHT: the form it names,
/// and with NO only this form goes (HRLHLHPDF509).
fn change<T: PartialEq>(clause: &mut Option<T>, form: T, on: bool) {
    if on {
        *clause = Some(form);
    } else if clause.as_ref() == Some(&form) {
        *clause = None;
    }
}

fn repeat(text: &[u8], at: usize, size: usize, screen: &mut Screen, paint: &Paint) -> usize {
    let columns = screen.columns();
    let all: Vec<u8> = (at..at + size)
        .scan((0, at), |(i, start), place| {
            if place % columns == 0 {
                (*i, *start) = (0, place);
            }
            let b = text[*i % text.len()];
            *i += 1;
            Some(b)
        })
        .collect();
    screen.write(Verb::Display, at, &all, paint)
}

/// `current`: the field in which the cursor is, `None` at the end.
fn draw(form: &Form, current: Option<usize>, screen: &mut Screen) {
    for (i, f) in form.fields.iter().enumerate() {
        let text = if current == Some(i) { f.shown() } else { f.left() };
        screen.write(Verb::Accept, f.at, &text, &f.paint);
    }
    screen.cursor = form.cursor();
}

#[cfg(test)]
mod tests {
    use super::key_here;
    use cobaltite_runtime::screen::{keys_of, Key};

    /// Each cell of the table "Key of a terminal" in design/screens.md: Insert and Ctrl+T by dialect and system (BKCICIADISS042; uiadis of
    /// Server Express 4.0 SP2; cobc 3.2).
    #[test]
    fn insert_and_control_t_bkciciadiss042_uiadis() {
        let (insert, control_t) = (Key::Insert, Key::InsertMode);
        for (is_gnucobol, is_unix, of_insert, of_control_t) in [
            (false, true, None, Some(control_t)),
            (false, false, Some(insert), None),
            (true, true, Some(insert), Some(control_t)),
            (true, false, Some(insert), Some(control_t)),
        ] {
            assert_eq!((key_here(insert, is_gnucobol, is_unix), key_here(control_t, is_gnucobol, is_unix)), (of_insert, of_control_t), "{is_gnucobol} {is_unix}");
            assert_eq!(key_here(Key::Unused, is_gnucobol, is_unix), is_gnucobol.then_some(Key::Unused));
            for other in [Key::Character('t'), Key::Home, Key::Undo, Key::Function(3)] {
                assert_eq!(key_here(other, is_gnucobol, is_unix), Some(other));
            }
        }
    }

    #[test]
    fn keys() {
        let all = keys_of("a {{}{Tab}{f3}{F12}{Esc}").unwrap();
        let expected = [Key::Character('a'), Key::Character(' '), Key::Character('{'), Key::Tab, Key::Function(3), Key::Function(92), Key::Function(0)];
        assert_eq!(all, expected);
        assert!(keys_of("{F13}").is_err() && keys_of("{Tab").is_err());
    }
}
