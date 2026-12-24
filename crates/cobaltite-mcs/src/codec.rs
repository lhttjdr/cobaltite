//! Requests, answers and messages as bytes, for the connection to a service
//! and for its journal: numbers with the highest byte first, and texts and
//! lists with their length in front, in four bytes. docs/execution/communication.md has
//! the values which tell one kind from another.

use crate::engine::{Change, Spot};
use crate::message::*;

/// What is wrong with bytes which cannot be read.
pub type Wrong = &'static str;

pub trait Coded: Sized {
    fn put(&self, out: &mut Vec<u8>);
    fn get(from: &mut Bytes) -> Result<Self, Wrong>;
}

pub fn encoded(value: &impl Coded) -> Vec<u8> {
    let mut out = Vec::new();
    value.put(&mut out);
    out
}

/// Reads something which has to be all of the bytes.
pub fn decoded<T: Coded>(bytes: &[u8]) -> Result<T, Wrong> {
    let mut from = Bytes(bytes);
    let value = T::get(&mut from)?;
    if from.0.is_empty() { Ok(value) } else { Err("there is more than expected") }
}

/// What is left to read.
pub struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], Wrong> {
        let (taken, rest) = self.0.split_at_checked(n).ok_or("it ends too early")?;
        self.0 = rest;
        Ok(taken)
    }
}

impl Coded for u8 {
    fn put(&self, out: &mut Vec<u8>) {
        out.push(*self);
    }
    fn get(from: &mut Bytes) -> Result<u8, Wrong> {
        Ok(from.take(1)?[0])
    }
}

impl Coded for u32 {
    fn put(&self, out: &mut Vec<u8>) {
        out.extend(self.to_be_bytes());
    }
    fn get(from: &mut Bytes) -> Result<u32, Wrong> {
        Ok(u32::from_be_bytes(from.take(4)?.try_into().expect("four bytes")))
    }
}

impl Coded for u64 {
    fn put(&self, out: &mut Vec<u8>) {
        out.extend(self.to_be_bytes());
    }
    fn get(from: &mut Bytes) -> Result<u64, Wrong> {
        Ok(u64::from_be_bytes(from.take(8)?.try_into().expect("eight bytes")))
    }
}

impl Coded for bool {
    fn put(&self, out: &mut Vec<u8>) {
        out.push(*self as u8);
    }
    fn get(from: &mut Bytes) -> Result<bool, Wrong> {
        match u8::get(from)? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err("something is neither yes nor no"),
        }
    }
}

fn put_length(n: usize, out: &mut Vec<u8>) {
    u32::try_from(n).expect("texts are much shorter").put(out);
}

fn put_bytes(bytes: &[u8], out: &mut Vec<u8>) {
    put_length(bytes.len(), out);
    out.extend(bytes);
}

/// The characters of a message. Other lists would be slower.
struct Text(Vec<u8>);

impl Coded for Text {
    fn put(&self, out: &mut Vec<u8>) {
        put_bytes(&self.0, out);
    }
    fn get(from: &mut Bytes) -> Result<Text, Wrong> {
        let n = u32::get(from)? as usize;
        Ok(Text(from.take(n)?.to_vec()))
    }
}

impl Coded for String {
    fn put(&self, out: &mut Vec<u8>) {
        put_bytes(self.as_bytes(), out);
    }
    fn get(from: &mut Bytes) -> Result<String, Wrong> {
        String::from_utf8(Text::get(from)?.0).map_err(|_| "a name is not in UTF-8")
    }
}

impl<T: Coded> Coded for Vec<T> {
    fn put(&self, out: &mut Vec<u8>) {
        put_length(self.len(), out);
        self.iter().for_each(|v| v.put(out));
    }
    fn get(from: &mut Bytes) -> Result<Vec<T>, Wrong> {
        // No room is made for a number which somebody only claims.
        (0..u32::get(from)?).map(|_| T::get(from)).collect()
    }
}

impl Coded for Names {
    fn put(&self, out: &mut Vec<u8>) {
        self.iter().for_each(|n| n.put(out));
    }
    fn get(from: &mut Bytes) -> Result<Names, Wrong> {
        Ok([String::get(from)?, String::get(from)?, String::get(from)?, String::get(from)?])
    }
}

impl Coded for Moment {
    fn put(&self, out: &mut Vec<u8>) {
        self.date.put(out);
        self.time.put(out);
    }
    fn get(from: &mut Bytes) -> Result<Moment, Wrong> {
        let (date, time) = (u32::get(from)?, u32::get(from)?);
        if date > 991231 || time > 23595999 { Err("there is no such date or time") } else { Ok(Moment { date, time }) }
    }
}

impl Coded for Position {
    fn put(&self, out: &mut Vec<u8>) {
        self.before.put(out);
        self.replaces.put(out);
        match self.advance {
            Advance::Lines(n) => {
                0u8.put(out);
                n.put(out);
            }
            Advance::Page => 1u8.put(out),
        }
    }
    fn get(from: &mut Bytes) -> Result<Position, Wrong> {
        let (before, replaces) = (bool::get(from)?, bool::get(from)?);
        let advance = match u8::get(from)? {
            0 => Advance::Lines(Some(u32::get(from)?).filter(|n| *n <= MOST_LINES).ok_or("it advances too far")?),
            1 => Advance::Page,
            _ => return Err("it advances in a way which is not known"),
        };
        Ok(Position { before, advance, replaces })
    }
}

impl Coded for Segment {
    fn put(&self, out: &mut Vec<u8>) {
        put_bytes(&self.text, out);
        self.position.put(out);
    }
    fn get(from: &mut Bytes) -> Result<Segment, Wrong> {
        Ok(Segment { text: Text::get(from)?.0, position: Position::get(from)? })
    }
}

impl Coded for Message {
    fn put(&self, out: &mut Vec<u8>) {
        self.source.put(out);
        self.arrived.put(out);
        self.segments.put(out);
        self.ends_group.put(out);
    }
    fn get(from: &mut Bytes) -> Result<Message, Wrong> {
        let message = Message { source: String::get(from)?, arrived: Moment::get(from)?, segments: Vec::get(from)?, ends_group: bool::get(from)? };
        if message.segments.is_empty() { Err("a message has no segment") } else { Ok(message) }
    }
}

impl Coded for End {
    fn put(&self, out: &mut Vec<u8>) {
        (*self as u8).put(out);
    }
    fn get(from: &mut Bytes) -> Result<End, Wrong> {
        [End::Nothing, End::Segment, End::Message, End::Group].get(u8::get(from)? as usize).copied().ok_or("there is no such end")
    }
}

impl Coded for From {
    fn put(&self, out: &mut Vec<u8>) {
        match self {
            From::Queue(names) => {
                0u8.put(out);
                names.put(out);
            }
            From::Terminal(name) => {
                1u8.put(out);
                name.put(out);
            }
        }
    }
    fn get(from: &mut Bytes) -> Result<From, Wrong> {
        match u8::get(from)? {
            0 => Ok(From::Queue(Names::get(from)?)),
            1 => Ok(From::Terminal(String::get(from)?)),
            _ => Err("it is neither from a queue nor a terminal"),
        }
    }
}

impl Coded for To {
    fn put(&self, out: &mut Vec<u8>) {
        match self {
            To::Destinations(names) => {
                0u8.put(out);
                names.put(out);
            }
            To::Terminal(name) => {
                1u8.put(out);
                name.put(out);
            }
        }
    }
    fn get(from: &mut Bytes) -> Result<To, Wrong> {
        match u8::get(from)? {
            0 => Ok(To::Destinations(Vec::get(from)?)),
            1 => Ok(To::Terminal(String::get(from)?)),
            _ => Err("it is neither to destinations nor a terminal"),
        }
    }
}

impl Coded for Paths {
    fn put(&self, out: &mut Vec<u8>) {
        match self {
            Paths::Queue(names) => {
                0u8.put(out);
                names.put(out);
            }
            Paths::Source(name) => {
                1u8.put(out);
                name.put(out);
            }
            Paths::Terminal(name) => {
                2u8.put(out);
                name.put(out);
            }
            Paths::Destinations(names) => {
                3u8.put(out);
                names.put(out);
            }
        }
    }
    fn get(from: &mut Bytes) -> Result<Paths, Wrong> {
        match u8::get(from)? {
            0 => Ok(Paths::Queue(Names::get(from)?)),
            1 => Ok(Paths::Source(String::get(from)?)),
            2 => Ok(Paths::Terminal(String::get(from)?)),
            3 => Ok(Paths::Destinations(Vec::get(from)?)),
            _ => Err("there is nothing like that to enable"),
        }
    }
}

impl Coded for Request {
    fn put(&self, out: &mut Vec<u8>) {
        match self {
            Request::Receive { from, segment, size, waits } => {
                0u8.put(out);
                from.put(out);
                segment.put(out);
                // One gets no more than that in any case.
                put_length((*size).min(crate::MOST_TEXT), out);
                waits.put(out);
            }
            Request::Count { queue } => {
                1u8.put(out);
                queue.put(out);
            }
            Request::Send { to, text, too_long, end, position } => {
                2u8.put(out);
                to.put(out);
                text.is_some().put(out);
                text.iter().for_each(|t| put_bytes(t, out));
                too_long.put(out);
                end.put(out);
                position.put(out);
            }
            Request::Purge { to } => {
                3u8.put(out);
                to.put(out);
            }
            Request::Switch { on, paths, key } => {
                4u8.put(out);
                on.put(out);
                paths.put(out);
                key.put(out);
            }
            Request::Put { to, source, segments, ends_group } => {
                5u8.put(out);
                to.put(out);
                source.put(out);
                put_length(segments.len(), out);
                segments.iter().for_each(|s| put_bytes(s, out));
                ends_group.put(out);
            }
            Request::Take { from, waits } => {
                6u8.put(out);
                from.put(out);
                waits.put(out);
            }
        }
    }
    fn get(b: &mut Bytes) -> Result<Request, Wrong> {
        Ok(match u8::get(b)? {
            0 => Request::Receive { from: From::get(b)?, segment: bool::get(b)?, size: u32::get(b)? as usize, waits: bool::get(b)? },
            1 => Request::Count { queue: Names::get(b)? },
            2 => Request::Send {
                to: To::get(b)?,
                text: if bool::get(b)? { Some(Text::get(b)?.0) } else { None },
                too_long: bool::get(b)?,
                end: End::get(b)?,
                position: Position::get(b)?,
            },
            3 => Request::Purge { to: To::get(b)? },
            4 => Request::Switch { on: bool::get(b)?, paths: Paths::get(b)?, key: String::get(b)? },
            5 => Request::Put {
                to: From::get(b)?,
                source: String::get(b)?,
                segments: Vec::<Text>::get(b)?.into_iter().map(|t| t.0).collect(),
                ends_group: bool::get(b)?,
            },
            6 => Request::Take { from: To::get(b)?, waits: bool::get(b)? },
            _ => return Err("there is no such request"),
        })
    }
}

impl Coded for Data {
    fn put(&self, out: &mut Vec<u8>) {
        match self {
            Data::Nothing => 0u8.put(out),
            Data::NoData => 1u8.put(out),
            Data::Receipt(r) => {
                2u8.put(out);
                r.queue.put(out);
                r.arrived.put(out);
                r.source.put(out);
                put_bytes(&r.text, out);
                r.end.put(out);
            }
            Data::Count(n) => {
                3u8.put(out);
                n.put(out);
            }
            Data::Message(m) => {
                4u8.put(out);
                m.put(out);
            }
            Data::Refused(why) => {
                5u8.put(out);
                why.put(out);
            }
        }
    }
    fn get(b: &mut Bytes) -> Result<Data, Wrong> {
        Ok(match u8::get(b)? {
            0 => Data::Nothing,
            1 => Data::NoData,
            2 => Data::Receipt(Receipt {
                queue: Names::get(b)?,
                arrived: Moment::get(b)?,
                source: String::get(b)?,
                text: Text::get(b)?.0,
                end: Some(u8::get(b)?).filter(|e| *e <= 3).ok_or("there is no such end")?,
            }),
            3 => Data::Count(u32::get(b)?),
            4 => Data::Message(Message::get(b)?),
            5 => Data::Refused(String::get(b)?),
            _ => return Err("there is no such answer"),
        })
    }
}

impl Coded for Answer {
    fn put(&self, out: &mut Vec<u8>) {
        self.status.put(out);
        self.keys.put(out);
        self.data.put(out);
    }
    fn get(b: &mut Bytes) -> Result<Answer, Wrong> {
        let status = Some(u8::get(b)?).filter(|s| *s <= 99).ok_or("there is no such status")?;
        let keys: Vec<u8> = Vec::get(b)?;
        if keys.iter().any(|k| *k > 9) {
            return Err("there is no such key");
        }
        Ok(Answer { status, keys, data: Data::get(b)? })
    }
}

/// What a service answers: an error ends the connection.
impl Coded for Result<Answer, String> {
    fn put(&self, out: &mut Vec<u8>) {
        self.is_ok().put(out);
        match self {
            Ok(answer) => answer.put(out),
            Err(why) => why.put(out),
        }
    }
    fn get(b: &mut Bytes) -> Result<Self, Wrong> {
        Ok(if bool::get(b)? { Ok(Answer::get(b)?) } else { Err(String::get(b)?) })
    }
}

impl Coded for Spot {
    fn put(&self, out: &mut Vec<u8>) {
        let (kind, name): (u8, _) = match self {
            Spot::BeforeQueue(names) | Spot::Queue(names) => {
                matches!(self, Spot::Queue(_)).put(out);
                return names.put(out);
            }
            Spot::Destination(n) => (2, n),
            Spot::BeforeTerminal(n) => (3, n),
            Spot::Terminal(n) => (4, n),
            Spot::ToTerminal(n) => (5, n),
        };
        kind.put(out);
        name.put(out);
    }
    fn get(b: &mut Bytes) -> Result<Spot, Wrong> {
        Ok(match u8::get(b)? {
            0 => Spot::BeforeQueue(Names::get(b)?),
            1 => Spot::Queue(Names::get(b)?),
            2 => Spot::Destination(String::get(b)?),
            3 => Spot::BeforeTerminal(String::get(b)?),
            4 => Spot::Terminal(String::get(b)?),
            5 => Spot::ToTerminal(String::get(b)?),
            _ => return Err("there is no such place for a message"),
        })
    }
}

impl Coded for Change {
    fn put(&self, out: &mut Vec<u8>) {
        match self {
            Change::Put { id, spot, message } => {
                0u8.put(out);
                id.put(out);
                spot.put(out);
                message.put(out);
            }
            Change::Moved { id, spot, source, arrived } => {
                1u8.put(out);
                id.put(out);
                spot.put(out);
                source.put(out);
                arrived.put(out);
            }
            Change::Gone { id } => {
                2u8.put(out);
                id.put(out);
            }
        }
    }
    fn get(b: &mut Bytes) -> Result<Change, Wrong> {
        Ok(match u8::get(b)? {
            0 => Change::Put { id: u64::get(b)?, spot: Spot::get(b)?, message: Message::get(b)? },
            1 => Change::Moved { id: u64::get(b)?, spot: Spot::get(b)?, source: String::get(b)?, arrived: Moment::get(b)? },
            2 => Change::Gone { id: u64::get(b)? },
            _ => return Err("there is no such change"),
        })
    }
}
