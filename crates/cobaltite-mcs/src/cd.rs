//! The areas of communication descriptions (CD): what a statement of the communication module
//! asks the message control system with what a CD has, and what it puts there from the answer.
//! The interpreter and compiled programs both do it with these, on the bytes of the area.

use std::collections::HashMap;

use crate::{Advance, Answer, Data, End, From, Names, Paths, Position, Request, Started, To, MOST_LINES};

/// The most characters of a symbolic name.
const NAME: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Direction {
    Input,
    /// With room for so many destinations.
    Output { destinations: usize },
    Both,
}

impl Direction {
    /// The characters of the area.
    pub fn size(self) -> usize {
        match self {
            Direction::Input => 87,
            Direction::Output { destinations } => 10 + 13 * destinations,
            Direction::Both => 33,
        }
    }
}

/// What ENABLE and DISABLE are for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PathKind {
    /// INPUT: all ways to a queue.
    Queue,
    /// INPUT TERMINAL: the ways from a terminal.
    Source,
    /// I-O TERMINAL
    Terminal,
    /// OUTPUT
    Destinations,
}

/// Where the fields are which both CDs to receive with have.
struct Fields {
    date: usize,
    time: usize,
    source: usize,
    length: usize,
    end: usize,
    status: usize,
}

const INPUT: Fields = Fields { date: 48, time: 54, source: 62, length: 74, end: 78, status: 79 };
const BOTH: Fields = Fields { date: 0, time: 6, source: 14, length: 26, end: 30, status: 31 };
/// The number of messages, in the area for input.
const MESSAGES: usize = 81;
/// The terminal, in that for both.
const TERMINAL: usize = BOTH.source;

/// A name without the spaces at its end.
fn name(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).trim_end_matches(' ').to_string()
}

/// The names of a queue, which an area for input starts with.
fn names(area: &[u8]) -> Names {
    std::array::from_fn(|i| name(&area[i * NAME..(i + 1) * NAME]))
}

/// A number without a sign, if there is one.
fn number(bytes: &[u8]) -> Option<usize> {
    let digit = |n: usize, b: &u8| b.is_ascii_digit().then(|| n * 10 + (b - b'0') as usize);
    bytes.iter().try_fold(0, digit)
}

fn put_number(to: &mut [u8], n: u32) {
    let text = format!("{n:0width$}", width = to.len());
    to.copy_from_slice(&text.as_bytes()[text.len() - to.len()..]);
}

fn put_text(to: &mut [u8], text: &str) {
    to.fill(b' ');
    to.iter_mut().zip(text.bytes()).for_each(|(a, b)| *a = b);
}

fn put_status(area: &mut [u8], at: usize, status: u8) {
    put_number(&mut area[at..at + 2], status as u32);
}

/// The message for a program with a CD, if there is nothing which takes its messages.
pub fn needs_system(cd: &str) -> String {
    format!("{cd} needs a message control system: --mcs, or `communication` in the description of the input")
}

/// The end of a text which SEND sends, as the digit in an item says: 1 to 3 for a segment, a
/// message and a group, and else nothing.
pub fn end_of(digit: u8) -> End {
    match digit {
        b'1' => End::Segment,
        b'2' => End::Message,
        b'3' => End::Group,
        _ => End::Nothing,
    }
}

/// SEND can advance by so many lines, if it can.
pub fn lines(n: Option<i128>) -> Result<u32, String> {
    let n = n.and_then(|n| u32::try_from(n).ok()).filter(|n| *n <= MOST_LINES);
    n.ok_or_else(|| format!("SEND can advance by 0 to {MOST_LINES} lines, and not by what it has here"))
}

/// The area of a CD with INITIAL in the program which was started: what it was started for,
/// which is `started` there. Otherwise, and in programs which are called, there are spaces.
pub fn put_initial(direction: Direction, area: &mut [u8], started: Option<Started>) {
    match (direction, started) {
        (Direction::Input, Some(Started::Queue(names))) => {
            for (i, n) in names.iter().enumerate() {
                put_text(&mut area[i * NAME..(i + 1) * NAME], n);
            }
        }
        (Direction::Input, _) => area[..4 * NAME].fill(b' '),
        (Direction::Both, Some(Started::Terminal(n))) => put_text(&mut area[TERMINAL..TERMINAL + NAME], &n),
        (Direction::Both, _) => area[TERMINAL..TERMINAL + NAME].fill(b' '),
        (Direction::Output { .. }, _) => unreachable!("only the others can have INITIAL"),
    }
}

/// The terminals which the CDs for input and output have had, by the program and the CD.
#[derive(Default)]
pub struct Terminals(HashMap<(usize, usize), String>);

impl Terminals {
    /// The terminal in a CD for input and output. It must stay the same after the first
    /// statement which had it, so another one is as if it was not known.
    fn terminal(&self, cd: (usize, usize), area: &[u8]) -> String {
        let name = name(&area[TERMINAL..TERMINAL + NAME]);
        match self.0.get(&cd) {
            Some(known) if *known != name => String::new(),
            _ => name,
        }
    }

    /// After a statement with a terminal which is known, it is that of the CD.
    fn knows(&mut self, cd: (usize, usize), area: &[u8], direction: Direction, status: u8) {
        if direction == Direction::Both && !matches!(status, 20 | 21) {
            let name = name(&area[TERMINAL..TERMINAL + NAME]);
            self.0.entry(cd).or_insert(name);
        }
    }

    /// The destinations in an area for output. None if their count is not valid.
    fn destinations(area: &[u8], most: usize) -> Vec<String> {
        let count = number(&area[..4]).filter(|n| (1..=most).contains(n)).unwrap_or(0);
        (0..count).map(|i| name(&area[11 + 13 * i..11 + 13 * i + NAME])).collect()
    }

    fn to(&self, cd: (usize, usize), direction: Direction, area: &[u8]) -> To {
        match direction {
            Direction::Output { destinations } => To::Destinations(Self::destinations(area, destinations)),
            _ => To::Terminal(self.terminal(cd, area)),
        }
    }

    /// The STATUS KEY, and the ERROR KEY of those which the count includes.
    fn put_keys(direction: Direction, area: &mut [u8], answer: &Answer) {
        let Direction::Output { .. } = direction else { return put_status(area, BOTH.status, answer.status) };
        put_status(area, 8, answer.status);
        for (i, key) in answer.keys.iter().enumerate() {
            area[10 + 13 * i] = b'0' + key;
        }
    }

    /// RECEIVE into an item of `size` characters.
    pub fn receive(&self, cd: (usize, usize), direction: Direction, area: &[u8], size: usize, segment: bool, waits: bool) -> Request {
        let from = match direction {
            Direction::Input => From::Queue(names(area)),
            _ => From::Terminal(self.terminal(cd, area)),
        };
        Request::Receive { from, segment, size, waits }
    }

    /// What RECEIVE got: whether it got something, and the text to put at the start of the
    /// item, after which nothing is put.
    pub fn received(&mut self, cd: (usize, usize), direction: Direction, area: &mut [u8], answer: Answer) -> (bool, Option<Vec<u8>>) {
        let fields = if direction == Direction::Input { INPUT } else { BOTH };
        self.knows(cd, area, direction, answer.status);
        let got = answer.data != Data::NoData;
        put_status(area, fields.status, answer.status);
        let Data::Receipt(r) = answer.data else { return (got, None) };
        if direction == Direction::Input {
            r.queue.iter().enumerate().for_each(|(i, n)| put_text(&mut area[i * NAME..(i + 1) * NAME], n));
            put_text(&mut area[fields.source..fields.source + NAME], &r.source);
        }
        put_number(&mut area[fields.date..fields.date + 6], r.arrived.date);
        put_number(&mut area[fields.time..fields.time + 8], r.arrived.time);
        put_number(&mut area[fields.length..fields.length + 4], r.text.len() as u32);
        put_number(&mut area[fields.end..fields.end + 1], r.end as u32);
        (got, Some(r.text))
    }

    /// ACCEPT MESSAGE COUNT.
    pub fn count(area: &[u8]) -> Request {
        Request::Count { queue: names(area) }
    }

    pub fn counted(area: &mut [u8], answer: Answer) {
        put_status(area, INPUT.status, answer.status);
        if let Data::Count(n) = answer.data {
            put_number(&mut area[MESSAGES..MESSAGES + 6], n);
        }
    }

    /// The length of the text which SEND sends, as the area has it, if it is a number.
    pub fn length(direction: Direction, area: &[u8]) -> Option<usize> {
        let start = if let Direction::Output { .. } = direction { 4 } else { BOTH.length };
        number(&area[start..start + 4])
    }

    /// SEND, of the bytes of the item `from` if it has one. `advance` is with the lines which
    /// [`lines`] gave; it does not count for a text which goes on.
    #[allow(clippy::too_many_arguments)]
    pub fn send(&self, cd: (usize, usize), direction: Direction, area: &[u8], from: Option<&[u8]>, end: End, advance: Option<Advance>, before: bool, replaces: bool) -> Request {
        let mut position = Position::default();
        if end != End::Nothing {
            position = Position { before, replaces, ..position };
            if let Some(advance) = advance {
                position.advance = advance;
            }
        }
        let (mut text, mut too_long) = (None, false);
        if let Some(from) = from {
            match Self::length(direction, area).filter(|n| *n <= from.len()) {
                Some(n) => text = Some(from[..n].to_vec()),
                None => too_long = true,
            }
        }
        Request::Send { to: self.to(cd, direction, area), text, too_long, end, position }
    }

    /// After SEND and PURGE.
    pub fn sent(&mut self, cd: (usize, usize), direction: Direction, area: &mut [u8], answer: &Answer) {
        self.knows(cd, area, direction, answer.status);
        Self::put_keys(direction, area, answer);
    }

    /// PURGE.
    pub fn purge(&self, cd: (usize, usize), direction: Direction, area: &[u8]) -> Request {
        Request::Purge { to: self.to(cd, direction, area) }
    }

    /// ENABLE and DISABLE.
    pub fn switch(&self, cd: (usize, usize), direction: Direction, area: &[u8], on: bool, paths: PathKind, key: String) -> Request {
        let paths = match (paths, direction) {
            (PathKind::Queue, _) => Paths::Queue(names(area)),
            (PathKind::Source, _) => Paths::Source(name(&area[INPUT.source..INPUT.source + NAME])),
            (PathKind::Terminal, _) => Paths::Terminal(self.terminal(cd, area)),
            (PathKind::Destinations, Direction::Output { destinations }) => Paths::Destinations(Self::destinations(area, destinations)),
            (PathKind::Destinations, _) => unreachable!("OUTPUT is only for such a CD"),
        };
        Request::Switch { on, paths, key }
    }

    pub fn switched(&mut self, cd: (usize, usize), direction: Direction, area: &mut [u8], answer: &Answer) {
        match direction {
            Direction::Input => put_status(area, INPUT.status, answer.status),
            _ => self.sent(cd, direction, area, answer),
        }
    }
}
