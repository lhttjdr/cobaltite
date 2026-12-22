//! The areas of communication descriptions (CD): what a statement of the communication module
//! asks the message control system with what a CD has, and what it puts there from the answer.
//! The interpreter and compiled programs both do it with these, on the bytes of the area.
//!
//! The symbolic names in an area are alphanumeric items of 12 character positions (`PIC X(12)`,
//! atcomm of Server Express 4.0 SP2): the bytes of the characters of the name in the encoding
//! which the source is read in, as a literal moved there has them. They are read and written in
//! it, as [`Cd`] says; bytes which are no character of it, and a name which it cannot hold in 12
//! bytes, are refused, as a name with U+FFFD or cut short would be that of another queue,
//! terminal or destination, or of none.

use std::collections::HashMap;

use crate::{Advance, Answer, Data, End, From, Names, Paths, Position, Request, Started, To, MOST_LINES};

/// The most characters of a symbolic name: the character positions of its item.
const NAME: usize = 12;

/// The fields of the names of a queue, at the start of an area for input.
const QUEUE: [&str; 4] = ["SYMBOLIC QUEUE", "SYMBOLIC SUB-QUEUE-1", "SYMBOLIC SUB-QUEUE-2", "SYMBOLIC SUB-QUEUE-3"];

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

/// A CD of a program, for the names in its area: its name, for messages, and the encoding which
/// the source of the program is read in (`None` for UTF-8), in which the names are.
#[derive(Clone, Copy, Debug)]
pub struct Cd<'a> {
    pub name: &'a str,
    pub encoding: Option<&'a str>,
}

impl Cd<'_> {
    /// The name in the item `field`, without the spaces at its end. Bytes which are no character
    /// of the encoding are refused.
    fn name(self, field: &str, bytes: &[u8]) -> Result<String, String> {
        match cobaltite_core::util::decode_strict_with(bytes, self.encoding) {
            Ok(text) => Ok(text.trim_end_matches(' ').to_string()),
            Err(why) => Err(format!("not supported: the {field} of {}: {why}, the encoding in which the source is read", self.name)),
        }
    }

    /// The names of a queue, which an area for input starts with.
    fn queue(self, area: &[u8]) -> Result<Names, String> {
        let mut out = Names::default();
        for (i, to) in out.iter_mut().enumerate() {
            *to = self.name(QUEUE[i], &area[i * NAME..(i + 1) * NAME])?;
        }
        Ok(out)
    }

    /// A name put in the item `field`, `to`, with spaces after it. A character which the encoding
    /// does not have, or more bytes than the item has, are refused.
    fn put_name(self, field: &str, to: &mut [u8], text: &str) -> Result<(), String> {
        let label = self.encoding.map(str::trim).filter(|e| !e.is_empty()).unwrap_or("UTF-8");
        let refused = |why: String| format!("not supported: the {field} of {}: {why}", self.name);
        let bytes = cobaltite_core::util::encode_with(text, self.encoding)
            .map_err(|c| refused(format!("{text} has {c}, which is no character of {label}, the encoding in which the source is read")))?;
        if bytes.len() > to.len() {
            return Err(refused(format!("{text} has {} bytes in {label}, the encoding in which the source is read, and the item {}", bytes.len(), to.len())));
        }
        to.fill(b' ');
        to[..bytes.len()].copy_from_slice(&bytes);
        Ok(())
    }

    /// The names of a queue, put at the start of an area for input.
    fn put_queue(self, area: &mut [u8], names: &Names) -> Result<(), String> {
        for (i, n) in names.iter().enumerate() {
            self.put_name(QUEUE[i], &mut area[i * NAME..(i + 1) * NAME], n)?;
        }
        Ok(())
    }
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

/// A number without a sign, if there is one.
fn number(bytes: &[u8]) -> Option<usize> {
    let digit = |n: usize, b: &u8| b.is_ascii_digit().then(|| n * 10 + (b - b'0') as usize);
    bytes.iter().try_fold(0, digit)
}

fn put_number(to: &mut [u8], n: u32) {
    let text = format!("{n:0width$}", width = to.len());
    to.copy_from_slice(&text.as_bytes()[text.len() - to.len()..]);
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
/// which is `started` there, in the encoding of the source. Otherwise, and in programs which are
/// called, there are spaces.
pub fn put_initial(cd: Cd, direction: Direction, area: &mut [u8], started: Option<Started>) -> Result<(), String> {
    match (direction, started) {
        (Direction::Input, Some(Started::Queue(names))) => cd.put_queue(area, &names)?,
        (Direction::Input, _) => area[..4 * NAME].fill(b' '),
        (Direction::Both, Some(Started::Terminal(n))) => cd.put_name("SYMBOLIC TERMINAL", &mut area[TERMINAL..TERMINAL + NAME], &n)?,
        (Direction::Both, _) => area[TERMINAL..TERMINAL + NAME].fill(b' '),
        (Direction::Output { .. }, _) => unreachable!("only the others can have INITIAL"),
    }
    Ok(())
}

/// The terminals which the CDs for input and output have had, by the program and the CD.
#[derive(Default)]
pub struct Terminals(HashMap<(usize, usize), String>);

impl Terminals {
    /// The terminal in a CD for input and output. It must stay the same after the first
    /// statement which had it, so another one is as if it was not known.
    fn terminal(&self, at: (usize, usize), cd: Cd, area: &[u8]) -> Result<String, String> {
        let name = cd.name("SYMBOLIC TERMINAL", &area[TERMINAL..TERMINAL + NAME])?;
        Ok(match self.0.get(&at) {
            Some(known) if *known != name => String::new(),
            _ => name,
        })
    }

    /// After a statement with a terminal which is known, it is that of the CD.
    fn knows(&mut self, at: (usize, usize), cd: Cd, area: &[u8], direction: Direction, status: u8) -> Result<(), String> {
        if direction == Direction::Both && !matches!(status, 20 | 21) {
            let name = cd.name("SYMBOLIC TERMINAL", &area[TERMINAL..TERMINAL + NAME])?;
            self.0.entry(at).or_insert(name);
        }
        Ok(())
    }

    /// The destinations in an area for output. None if their count is not valid.
    fn destinations(cd: Cd, area: &[u8], most: usize) -> Result<Vec<String>, String> {
        let count = number(&area[..4]).filter(|n| (1..=most).contains(n)).unwrap_or(0);
        (0..count).map(|i| cd.name("SYMBOLIC DESTINATION", &area[11 + 13 * i..11 + 13 * i + NAME])).collect()
    }

    fn to(&self, at: (usize, usize), cd: Cd, direction: Direction, area: &[u8]) -> Result<To, String> {
        Ok(match direction {
            Direction::Output { destinations } => To::Destinations(Self::destinations(cd, area, destinations)?),
            _ => To::Terminal(self.terminal(at, cd, area)?),
        })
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
    #[allow(clippy::too_many_arguments)]
    pub fn receive(&self, at: (usize, usize), cd: Cd, direction: Direction, area: &[u8], size: usize, segment: bool, waits: bool) -> Result<Request, String> {
        let from = match direction {
            Direction::Input => From::Queue(cd.queue(area)?),
            _ => From::Terminal(self.terminal(at, cd, area)?),
        };
        Ok(Request::Receive { from, segment, size, waits })
    }

    /// What RECEIVE got: whether it got something, and the text to put at the start of the
    /// item, after which nothing is put.
    pub fn received(&mut self, at: (usize, usize), cd: Cd, direction: Direction, area: &mut [u8], answer: Answer) -> Result<(bool, Option<Vec<u8>>), String> {
        let fields = if direction == Direction::Input { INPUT } else { BOTH };
        self.knows(at, cd, area, direction, answer.status)?;
        let got = answer.data != Data::NoData;
        put_status(area, fields.status, answer.status);
        let Data::Receipt(r) = answer.data else { return Ok((got, None)) };
        if direction == Direction::Input {
            cd.put_queue(area, &r.queue)?;
            cd.put_name("SYMBOLIC SOURCE", &mut area[fields.source..fields.source + NAME], &r.source)?;
        }
        put_number(&mut area[fields.date..fields.date + 6], r.arrived.date);
        put_number(&mut area[fields.time..fields.time + 8], r.arrived.time);
        put_number(&mut area[fields.length..fields.length + 4], r.text.len() as u32);
        put_number(&mut area[fields.end..fields.end + 1], r.end as u32);
        Ok((got, Some(r.text)))
    }

    /// ACCEPT MESSAGE COUNT.
    pub fn count(cd: Cd, area: &[u8]) -> Result<Request, String> {
        Ok(Request::Count { queue: cd.queue(area)? })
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
    pub fn send(
        &self,
        at: (usize, usize),
        cd: Cd,
        direction: Direction,
        area: &[u8],
        from: Option<&[u8]>,
        end: End,
        advance: Option<Advance>,
        before: bool,
        replaces: bool,
    ) -> Result<Request, String> {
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
        Ok(Request::Send { to: self.to(at, cd, direction, area)?, text, too_long, end, position })
    }

    /// After SEND and PURGE.
    pub fn sent(&mut self, at: (usize, usize), cd: Cd, direction: Direction, area: &mut [u8], answer: &Answer) -> Result<(), String> {
        self.knows(at, cd, area, direction, answer.status)?;
        Self::put_keys(direction, area, answer);
        Ok(())
    }

    /// PURGE.
    pub fn purge(&self, at: (usize, usize), cd: Cd, direction: Direction, area: &[u8]) -> Result<Request, String> {
        Ok(Request::Purge { to: self.to(at, cd, direction, area)? })
    }

    /// ENABLE and DISABLE.
    #[allow(clippy::too_many_arguments)]
    pub fn switch(&self, at: (usize, usize), cd: Cd, direction: Direction, area: &[u8], on: bool, paths: PathKind, key: String) -> Result<Request, String> {
        let paths = match (paths, direction) {
            (PathKind::Queue, _) => Paths::Queue(cd.queue(area)?),
            (PathKind::Source, _) => Paths::Source(cd.name("SYMBOLIC SOURCE", &area[INPUT.source..INPUT.source + NAME])?),
            (PathKind::Terminal, _) => Paths::Terminal(self.terminal(at, cd, area)?),
            (PathKind::Destinations, Direction::Output { destinations }) => Paths::Destinations(Self::destinations(cd, area, destinations)?),
            (PathKind::Destinations, _) => unreachable!("OUTPUT is only for such a CD"),
        };
        Ok(Request::Switch { on, paths, key })
    }

    pub fn switched(&mut self, at: (usize, usize), cd: Cd, direction: Direction, area: &mut [u8], answer: &Answer) -> Result<(), String> {
        match direction {
            Direction::Input => put_status(area, INPUT.status, answer.status),
            _ => self.sent(at, cd, direction, area, answer)?,
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SJIS: Cd = Cd { name: "I", encoding: Some("Shift_JIS") };
    const EUC: Cd = Cd { name: "I", encoding: Some("EUC-JP") };

    fn area(names: &[&[u8]]) -> Vec<u8> {
        let mut area = vec![b' '; Direction::Input.size()];
        for (i, n) in names.iter().enumerate() {
            area[i * NAME..i * NAME + n.len()].copy_from_slice(n);
        }
        area
    }

    /// atcomm (Server Express 4.0 SP2): SYMBOLIC QUEUE and its sub-queues are PIC X(12), so the
    /// name is the bytes of its characters in the encoding of the source: 受注 is X'8EF3928D' in
    /// Shift_JIS and X'BCF5C3ED' in EUC-JP.
    #[test]
    fn names_of_a_queue_in_the_encoding_of_the_source_atcomm() {
        let queue = |cd: Cd, bytes: &[u8]| match Terminals::count(cd, &area(&[bytes, b"EAST"])) {
            Ok(Request::Count { queue }) => queue,
            _ => panic!("no count"),
        };
        let expected = Names::from(["受注", "EAST", "", ""].map(String::from));
        assert_eq!(queue(SJIS, b"\x8E\xF3\x92\x8D"), expected);
        assert_eq!(queue(EUC, b"\xBC\xF5\xC3\xED"), expected);
        // A trail byte of Shift_JIS which is ASCII: 表 is X'955C'.
        assert_eq!(queue(SJIS, b"\x95\x5C")[0], "表");
    }

    /// Bytes which are no character of the encoding are refused, with the field, the CD and the bytes.
    #[test]
    fn names_with_bytes_of_no_character_are_refused_atcomm() {
        let refused = Terminals::count(SJIS, &area(&[b"Q", b"\x81\xFD"])).err().unwrap();
        assert_eq!(refused, "not supported: the SYMBOLIC SUB-QUEUE-1 of I: bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read");
        assert!(Terminals::default().receive((0, 0), EUC, Direction::Both, &[b' '; 33], 10, false, false).is_ok());
        let mut both = [b' '; 33];
        both[TERMINAL] = 0x8E;
        both[TERMINAL + 1] = 0xFF;
        let refused = Terminals::default().receive((0, 0), EUC, Direction::Both, &both, 10, false, false).err().unwrap();
        assert_eq!(refused, "not supported: the SYMBOLIC TERMINAL of I: bytes X'8EFF' at offset 0 are no character of EUC-JP, the encoding in which the source is read");
    }

    /// What the program was started for is put in the encoding of the source; a name which does
    /// not fit in the 12 bytes of the item, or has a character which the encoding does not have,
    /// is refused rather than cut or replaced.
    #[test]
    fn names_put_in_the_encoding_of_the_source_atcomm() {
        let mut area = vec![0; Direction::Both.size()];
        put_initial(SJIS, Direction::Both, &mut area, Some(Started::Terminal("端末".to_string()))).unwrap();
        assert_eq!(&area[TERMINAL..TERMINAL + NAME], b"\x92\x5B\x96\x96        ");
        put_initial(EUC, Direction::Both, &mut area, Some(Started::Terminal("端末".to_string()))).unwrap();
        assert_eq!(&area[TERMINAL..TERMINAL + NAME], b"\xC3\xBC\xCB\xF6        ");
        let long = Started::Terminal("日本語の端末名".to_string());
        assert_eq!(
            put_initial(SJIS, Direction::Both, &mut area, Some(long)).unwrap_err(),
            "not supported: the SYMBOLIC TERMINAL of I: 日本語の端末名 has 14 bytes in Shift_JIS, the encoding in which the source is read, and the item 12"
        );
        let other = Started::Queue(Names::from(["한국", "", "", ""].map(String::from)));
        let mut input = vec![0; Direction::Input.size()];
        assert_eq!(
            put_initial(SJIS, Direction::Input, &mut input, Some(other)).unwrap_err(),
            "not supported: the SYMBOLIC QUEUE of I: 한국 has 한, which is no character of Shift_JIS, the encoding in which the source is read"
        );
    }
}
