//! The terminal as the screen of ACCEPT and DISPLAY of Micro Focus and of GnuCOBOL, for
//! `cobaltite run` and for compiled programs. It is not in `cobaltite-runtime`, so that
//! what does not use a terminal does not need crossterm.

use std::io::{self, Write};

use std::time::{Duration, Instant};

use cobaltite_runtime::screen::{Cell, Key, Look, Screen, Terminal, Waited};
use crossterm::event::{poll, read, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::style::{Attribute, Color, Print, SetAttribute, SetBackgroundColor, SetForegroundColor};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, size, Clear, ClearType, DisableLineWrap, EnableLineWrap};
use crossterm::{cursor, execute, queue};

/// It is only changed once a program uses it, and is as before when this is dropped.
#[derive(Default)]
pub struct Console {
    is_used: bool,
}

/// By their numbers.
const COLOURS: [Color; 16] = [
    Color::Black,
    Color::DarkBlue,
    Color::DarkGreen,
    Color::DarkCyan,
    Color::DarkRed,
    Color::DarkMagenta,
    Color::DarkYellow,
    Color::Grey,
    Color::DarkGrey,
    Color::Blue,
    Color::Green,
    Color::Cyan,
    Color::Red,
    Color::Magenta,
    Color::Yellow,
    Color::White,
];

impl Console {
    fn start(&mut self) -> io::Result<()> {
        if !std::mem::replace(&mut self.is_used, true) {
            enable_raw_mode()?;
            execute!(io::stdout(), DisableLineWrap, Clear(ClearType::All))?;
        }
        Ok(())
    }
}

impl Drop for Console {
    fn drop(&mut self) {
        if self.is_used {
            // What is on the screen stays there, and the shell goes on below it.
            let last = size().map_or(0, |s| s.1.saturating_sub(1));
            let _ = execute!(io::stdout(), SetAttribute(Attribute::Reset), cursor::MoveTo(0, last), EnableLineWrap, Print("\r\n"));
            let _ = disable_raw_mode();
        }
    }
}

fn look(out: &mut impl Write, l: Look) -> io::Result<()> {
    queue!(out, SetAttribute(Attribute::Reset))?;
    queue!(out, SetForegroundColor(COLOURS[l.foreground as usize % 16]), SetBackgroundColor(COLOURS[l.background as usize % 16]))?;
    let attributes = [
        (l.blinks, Attribute::SlowBlink),
        (l.is_reverse, Attribute::Reverse),
        (l.is_underlined, Attribute::Underlined),
        (l.is_bold, Attribute::Bold),
        (l.is_dim, Attribute::Dim),
    ];
    for (is_on, attribute) in attributes {
        if is_on {
            queue!(out, SetAttribute(attribute))?;
        }
    }
    Ok(())
}

/// One byte is one column. A character with several of them leaves the rest empty.
fn row(out: &mut impl Write, line: u16, cells: &[Cell]) -> io::Result<()> {
    let bytes: Vec<u8> = cells.iter().map(|c| c.byte).collect();
    let mut at = 0;
    queue!(out, cursor::MoveTo(0, line))?;
    for run in cells.chunk_by(|a, b| a.look == b.look) {
        look(out, run[0].look)?;
        let text = &bytes[at..at + run.len()];
        if text.is_ascii() {
            queue!(out, Print(String::from_utf8_lossy(text)))?;
        } else {
            queue!(out, Print(" ".repeat(run.len())))?;
            let mut column = at;
            for part in text.utf8_chunks() {
                for c in part.valid().chars() {
                    queue!(out, cursor::MoveTo(column as u16, line), Print(c))?;
                    column += c.len_utf8();
                }
                column += part.invalid().len();
            }
            queue!(out, cursor::MoveTo((at + run.len()) as u16, line))?;
        }
        at += run.len();
    }
    Ok(())
}

impl Terminal for Console {
    fn size(&self) -> io::Result<(usize, usize)> {
        let (columns, lines) = size()?;
        Ok((lines as usize, columns as usize))
    }

    fn show(&mut self, screen: &Screen) -> io::Result<()> {
        self.start()?;
        let mut out = Vec::new();
        queue!(out, cursor::Hide)?;
        for (i, cells) in screen.rows().enumerate() {
            row(&mut out, i as u16, cells)?;
        }
        let (line, column) = (screen.cursor / screen.columns(), screen.cursor % screen.columns());
        queue!(out, SetAttribute(Attribute::Reset), cursor::MoveTo(column as u16, line as u16), cursor::Show)?;
        let mut stdout = io::stdout();
        stdout.write_all(&out)?;
        stdout.flush()
    }

    fn bell(&mut self) -> io::Result<()> {
        let mut out = io::stdout();
        out.write_all(b"\x07")?;
        out.flush()
    }

    fn key(&mut self) -> io::Result<Option<Key>> {
        match self.key_within(Duration::MAX)? {
            Waited::Key(key) => Ok(Some(key)),
            _ => Ok(None),
        }
    }

    fn key_within(&mut self, limit: Duration) -> io::Result<Waited> {
        first_key(limit, poll, read)
    }
}

/// The first key which comes within `limit`, or which waits already. `poll` tells whether there is an event within a
/// time and `read` gives it: also with no time left the events which wait are looked at, as a key which was typed before
/// counts (TIME-OUT AFTER 0 of HRLHLHPDF801), and those which are no key are passed over.
fn first_key(limit: Duration, mut poll: impl FnMut(Duration) -> io::Result<bool>, mut read: impl FnMut() -> io::Result<Event>) -> io::Result<Waited> {
    let end = Instant::now().checked_add(limit);
    loop {
        if let Some(end) = end {
            if !poll(end.saturating_duration_since(Instant::now()))? {
                return Ok(Waited::Late);
            }
        }
        let Event::Key(k) = read()? else { continue };
        if k.kind == KeyEventKind::Release {
            continue;
        }
        if k.code == KeyCode::Char('c') && k.modifiers == KeyModifiers::CONTROL {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "ended by Ctrl+C"));
        }
        if let Some(key) = key_of(&k) {
            return Ok(Waited::Key(key));
        }
    }
}

/// Which key of a terminal is which key, for all dialects and systems: what Insert and Ctrl+T do differs, see `key_here` of
/// `cobaltite_description::screens`. Ctrl+Home and Ctrl+End are not Home and End: with Micro Focus they are Clear screen and Clear to end of
/// screen (Adis keys 22 and 21, BKCICIADISS042), which are not there yet, and in cobc 3.2 they only ring the bell. The numbers of function keys
/// are those of Micro Focus.
fn key_of(k: &KeyEvent) -> Option<Key> {
    let (has_control, has_alt) = (k.modifiers.contains(KeyModifiers::CONTROL), k.modifiers.contains(KeyModifiers::ALT));
    let has_shift = k.modifiers.contains(KeyModifiers::SHIFT);
    // Some keyboards have characters on AltGr, which comes as both.
    let is_plain = has_control == has_alt;
    Some(match k.code {
        KeyCode::Char(c) if is_plain => Key::Character(c),
        KeyCode::Char('z') if has_control => Key::ClearToEnd,
        KeyCode::Char('x') if has_control => Key::ClearField,
        KeyCode::Char('a') if has_control => Key::Undo,
        // Adis key 23 at a terminal of UNIX (uiadis of Server Express 4.0 SP2).
        KeyCode::Char('t') if has_control => Key::InsertMode,
        // That is what Backspace sends in some terminals.
        KeyCode::Char('h') if has_control => Key::Backspace,
        KeyCode::Char(c @ 'a'..='z') if has_alt => Key::Function(c.to_ascii_uppercase() as u8),
        KeyCode::Char('0') if has_alt => Key::Function(50),
        KeyCode::Char(c @ '1'..='9') if has_alt => Key::Function(40 + c as u8 - b'0'),
        KeyCode::Enter => Key::Enter,
        KeyCode::Tab => Key::Tab,
        KeyCode::BackTab => Key::BackTab,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        KeyCode::Home | KeyCode::End if has_control => Key::Unused,
        KeyCode::Home => Key::Home,
        KeyCode::End => Key::End,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Delete => Key::Delete,
        KeyCode::Insert => Key::Insert,
        KeyCode::Esc => Key::Function(0),
        KeyCode::PageUp => Key::Function(if has_control { 55 } else { 53 }),
        KeyCode::PageDown => Key::Function(if has_control { 56 } else { 54 }),
        KeyCode::F(n @ 1..=10) => Key::Function(n + if has_shift { 10 } else if has_control { 20 } else if has_alt { 30 } else { 0 }),
        KeyCode::F(n @ 11..=12) => Key::Function(n + 80 + if has_shift { 2 } else if has_control { 4 } else if has_alt { 6 } else { 0 }),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_of_keys() {
        let of = |code, modifiers| key_of(&KeyEvent::new(code, modifiers));
        let none = KeyModifiers::NONE;
        assert_eq!(of(KeyCode::F(3), none), Some(Key::Function(3)));
        assert_eq!(of(KeyCode::F(10), KeyModifiers::SHIFT), Some(Key::Function(20)));
        assert_eq!(of(KeyCode::F(12), none), Some(Key::Function(92)));
        assert_eq!(of(KeyCode::F(11), KeyModifiers::ALT), Some(Key::Function(97)));
        assert_eq!(of(KeyCode::Char('b'), KeyModifiers::ALT), Some(Key::Function(66)));
        assert_eq!(of(KeyCode::Char('@'), KeyModifiers::CONTROL | KeyModifiers::ALT), Some(Key::Character('@')));
    }

    /// The keys which go from field to field, bring back and clear (BKCICIADISS042), and those which are none: Ctrl+Home and Ctrl+End, and the keystrokes of functions which are not there yet or are Undefined, on Windows (BKCICIADISS042)
    /// and on UNIX (uiadis of Server Express 4.0 SP2).
    #[test]
    fn keys_of_adis_bkciciadiss042_uiadis() {
        let of = |code, modifiers| key_of(&KeyEvent::new(code, modifiers));
        let (none, control) = (KeyModifiers::NONE, KeyModifiers::CONTROL);
        let plain = [
            (KeyCode::Up, Key::Up), (KeyCode::Down, Key::Down), (KeyCode::Left, Key::Left), (KeyCode::Right, Key::Right), (KeyCode::Tab, Key::Tab),
            (KeyCode::BackTab, Key::BackTab), (KeyCode::Home, Key::Home), (KeyCode::End, Key::End), (KeyCode::Enter, Key::Enter),
            (KeyCode::Backspace, Key::Backspace), (KeyCode::Delete, Key::Delete), (KeyCode::Insert, Key::Insert),
        ];
        for (code, key) in plain {
            let modifiers = if code == KeyCode::BackTab { KeyModifiers::SHIFT } else { none };
            assert_eq!(of(code, modifiers), Some(key), "{code:?}");
        }
        let with_control = [('a', Key::Undo), ('x', Key::ClearField), ('z', Key::ClearToEnd), ('t', Key::InsertMode), ('h', Key::Backspace)];
        for c in 'a'..='z' {
            assert_eq!(of(KeyCode::Char(c), control), with_control.iter().find(|w| w.0 == c).map(|w| w.1), "Ctrl+{c}");
        }
        assert_eq!((of(KeyCode::Home, control), of(KeyCode::End, control)), (Some(Key::Unused), Some(Key::Unused)));
        // Without Ctrl it is a character, and with AltGr too.
        assert_eq!((of(KeyCode::Char('t'), none), of(KeyCode::Char('t'), control | KeyModifiers::ALT)), (Some(Key::Character('t')), Some(Key::Character('t'))));
    }

    /// A key which waits is given also with a limit of zero, behind a release and a change of the size, which are no
    /// keys; without one the time is over (TIME-OUT AFTER 0, HRLHLHPDF801; BEFORE TIME 0, ours:
    /// a reading of BKUIUIWNSYS003F001, which speaks neither of 0 nor of keys typed before).
    #[test]
    fn a_waiting_key_with_no_time_hrlhlhpdf801() {
        let press = |c| Event::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
        let release = Event::Key(KeyEvent::new_with_kind(KeyCode::Char('x'), KeyModifiers::NONE, KeyEventKind::Release));
        let first = |events: Vec<Event>| {
            let waiting = std::cell::RefCell::new(std::collections::VecDeque::from(events));
            first_key(Duration::ZERO, |_| Ok(!waiting.borrow().is_empty()), || Ok(waiting.borrow_mut().pop_front().expect("poll told so"))).unwrap()
        };
        assert_eq!(first(vec![press('a')]), Waited::Key(Key::Character('a')));
        assert_eq!(first(vec![release.clone(), Event::Resize(80, 25), press('a')]), Waited::Key(Key::Character('a')));
        assert_eq!(first(vec![release, Event::Resize(80, 25)]), Waited::Late);
        assert_eq!(first(Vec::new()), Waited::Late);
    }

    #[test]
    fn characters_of_several_bytes() {
        let mut screen = Screen::new(1, 6);
        screen.write(cobaltite_runtime::screen::Verb::Display, 0, "aéb".as_bytes(), &Default::default());
        let mut out = Vec::new();
        row(&mut out, 0, screen.rows().next().unwrap()).unwrap();
        let text = String::from_utf8(out).unwrap();
        // The b is in the fourth column, which is the fourth byte.
        assert!(text.contains("\x1b[1;2Hé\x1b[1;4Hb"), "{text:?}");
    }
}
