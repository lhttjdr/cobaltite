//! The communication module: what is in the area of a CD becomes a request to
//! the message control system, and its answer is put there.

use std::ops::Range;

use cobaltite_ir::{Advance, Communication, Direction, Ending, Operand, PathKind, Place};
use cobaltite_mcs as mcs;
use cobaltite_runtime::functions::Now;
use mcs::{Answer, Data, End, From, Names, Paths, Position, Request, Started, To};

use crate::{Machine, Outcome, Problem, Result1};

/// The most characters of a symbolic name.
const NAME: usize = 12;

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

pub fn moment(now: &Now) -> mcs::Moment {
    mcs::Moment { date: (now.date() % 1_000_000) as u32, time: now.time() as u32 }
}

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

impl Machine<'_> {
    fn described_area(&self, cd: usize) -> Result1<(Direction, Range<usize>)> {
        let c = &self.programs[self.current.program].communications[cd];
        Ok((c.direction, self.range(&c.area)?))
    }

    fn ask(&mut self, request: Request) -> Result1<Answer> {
        let now = match &self.mcs {
            Some(m) if m.needs_time() => Some(moment(&self.time_now()?)),
            _ => None,
        };
        let Some(m) = &mut self.mcs else { unreachable!("was there at the start") };
        now.into_iter().for_each(|now| m.set_time(now));
        // What was displayed before may be what somebody waits for.
        if matches!(&request, Request::Receive { waits: true, .. }) {
            self.out.flush()?;
        }
        m.ask(request).map_err(Problem::Text)
    }

    /// The area of a CD with INITIAL in the program which was started: what it was
    /// started for. Otherwise, and in programs which are called, there are spaces.
    pub(crate) fn set_initial(&mut self, id: usize) -> Result1<()> {
        let programs = self.programs;
        for c in programs[id].communications.iter().filter(|c| c.is_initial) {
            let start = self.loaded[id].as_ref().expect("it is called").base + c.area.address;
            let started = self.mcs.as_ref().filter(|_| id == 0 && self.callers.is_empty()).and_then(|m| m.started()).cloned();
            match (c.direction, started) {
                (Direction::Input, Some(Started::Queue(names))) => {
                    for (i, n) in names.iter().enumerate() {
                        put_text(&mut self.memory[start + i * NAME..start + (i + 1) * NAME], n);
                    }
                }
                (Direction::Input, _) => self.memory[start..start + 4 * NAME].fill(b' '),
                (Direction::Both, Some(Started::Terminal(n))) => {
                    put_text(&mut self.memory[start + TERMINAL..start + TERMINAL + NAME], &n);
                }
                (Direction::Both, _) => self.memory[start + TERMINAL..start + TERMINAL + NAME].fill(b' '),
                (Direction::Output { .. }, _) => unreachable!("only the others can have INITIAL"),
            }
        }
        Ok(())
    }

    /// The terminal in a CD for input and output. It must stay the same after the
    /// first statement which had it, so another one is as if it was not known.
    fn terminal(&self, cd: usize, area: &Range<usize>) -> String {
        let name = name(&self.memory[area.start + TERMINAL..area.start + TERMINAL + NAME]);
        match self.terminals.get(&(self.current.program, cd)) {
            Some(known) if *known != name => String::new(),
            _ => name,
        }
    }

    fn put_status(&mut self, at: usize, status: u8) {
        put_number(&mut self.memory[at..at + 2], status as u32);
    }

    pub(crate) fn receive(&mut self, cd: usize, into: &Place, segment: bool, waits: bool) -> Result1<()> {
        let (direction, area) = self.described_area(cd)?;
        let to = self.range(into)?;
        let (fields, from) = match direction {
            Direction::Input => (INPUT, From::Queue(names(&self.memory[area.clone()]))),
            _ => (BOTH, From::Terminal(self.terminal(cd, &area))),
        };
        let answer = self.ask(Request::Receive { from, segment, size: to.len(), waits })?;
        self.knows_terminal(cd, &area, direction, answer.status);
        self.outcome = if answer.data == Data::NoData { Outcome::Failed } else { Outcome::Succeeded };
        self.put_status(area.start + fields.status, answer.status);
        let Data::Receipt(r) = answer.data else { return Ok(()) };
        let memory = &mut self.memory[area];
        if direction == Direction::Input {
            r.queue.iter().enumerate().for_each(|(i, n)| put_text(&mut memory[i * NAME..(i + 1) * NAME], n));
            put_text(&mut memory[fields.source..fields.source + NAME], &r.source);
        }
        put_number(&mut memory[fields.date..fields.date + 6], r.arrived.date);
        put_number(&mut memory[fields.time..fields.time + 8], r.arrived.time);
        put_number(&mut memory[fields.length..fields.length + 4], r.text.len() as u32);
        put_number(&mut memory[fields.end..fields.end + 1], r.end as u32);
        // Nothing is put after it.
        self.memory[to.start..to.start + r.text.len()].copy_from_slice(&r.text);
        Ok(())
    }

    pub(crate) fn message_count(&mut self, cd: usize) -> Result1<()> {
        let (_, area) = self.described_area(cd)?;
        let answer = self.ask(Request::Count { queue: names(&self.memory[area.clone()]) })?;
        self.put_status(area.start + INPUT.status, answer.status);
        if let Data::Count(n) = answer.data {
            put_number(&mut self.memory[area.start + MESSAGES..area.start + MESSAGES + 6], n);
        }
        Ok(())
    }

    /// The destinations in an area for output. None if their count is not valid.
    fn destinations(&self, area: &Range<usize>, most: usize) -> Vec<String> {
        let memory = &self.memory[area.clone()];
        let count = number(&memory[..4]).filter(|n| (1..=most).contains(n)).unwrap_or(0);
        (0..count).map(|i| name(&memory[11 + 13 * i..11 + 13 * i + NAME])).collect()
    }

    fn to(&self, cd: usize, direction: Direction, area: &Range<usize>) -> To {
        match direction {
            Direction::Output { destinations } => To::Destinations(self.destinations(area, destinations)),
            _ => To::Terminal(self.terminal(cd, area)),
        }
    }

    /// The STATUS KEY, and the ERROR KEY of those which the count includes.
    fn put_keys(&mut self, direction: Direction, area: &Range<usize>, answer: &Answer) {
        let Direction::Output { .. } = direction else { return self.put_status(area.start + BOTH.status, answer.status) };
        self.put_status(area.start + 8, answer.status);
        for (i, key) in answer.keys.iter().enumerate() {
            self.memory[area.start + 10 + 13 * i] = b'0' + key;
        }
    }

    pub(crate) fn send(
        &mut self,
        cd: usize,
        from: Option<&Place>,
        end: &Ending,
        advance: Option<&Advance>,
        before: bool,
        replaces: bool,
    ) -> Result1<()> {
        let (direction, area) = self.described_area(cd)?;
        let end = match end {
            Ending::Nothing => End::Nothing,
            Ending::Segment => End::Segment,
            Ending::Message => End::Message,
            Ending::Group => End::Group,
            Ending::Item(p) => match self.memory[self.range(p)?][0] {
                b'1' => End::Segment,
                b'2' => End::Message,
                b'3' => End::Group,
                _ => End::Nothing,
            },
        };
        let mut position = Position::default();
        // They do not count for a text which goes on.
        if end != End::Nothing {
            position = Position { before, replaces, ..position };
            match advance {
                None => {}
                Some(Advance::Page) => position.advance = mcs::Advance::Page,
                Some(Advance::Lines(n)) => {
                    let n = self.evaluate(n)?.to_integer().and_then(|n| u32::try_from(n).ok()).filter(|n| *n <= MOST_LINES);
                    let lines = n.ok_or_else(|| Problem::Text(format!("SEND can advance by 0 to {MOST_LINES} lines, and not by what it has here")))?;
                    position.advance = mcs::Advance::Lines(lines);
                }
            }
        }
        let start = if let Direction::Output { .. } = direction { 4 } else { BOTH.length };
        let length = number(&self.memory[area.start + start..area.start + start + 4]);
        let (mut text, mut too_long) = (None, false);
        if let Some(from) = from {
            let range = self.range(from)?;
            match length.filter(|n| *n <= range.len()) {
                Some(n) => text = Some(self.memory[range.start..range.start + n].to_vec()),
                None => too_long = true,
            }
        }
        let to = self.to(cd, direction, &area);
        let answer = self.ask(Request::Send { to, text, too_long, end, position })?;
        self.knows_terminal(cd, &area, direction, answer.status);
        self.put_keys(direction, &area, &answer);
        Ok(())
    }

    pub(crate) fn purge(&mut self, cd: usize) -> Result1<()> {
        let (direction, area) = self.described_area(cd)?;
        let to = self.to(cd, direction, &area);
        let answer = self.ask(Request::Purge { to })?;
        self.knows_terminal(cd, &area, direction, answer.status);
        self.put_keys(direction, &area, &answer);
        Ok(())
    }

    pub(crate) fn switch_paths(&mut self, cd: usize, on: bool, paths: PathKind, key: &Operand) -> Result1<()> {
        let (direction, area) = self.described_area(cd)?;
        let key = String::from_utf8_lossy(&self.characters(key, 1)?).into_owned();
        let paths = match (paths, direction) {
            (PathKind::Queue, _) => Paths::Queue(names(&self.memory[area.clone()])),
            (PathKind::Source, _) => Paths::Source(name(&self.memory[area.start + INPUT.source..area.start + INPUT.source + NAME])),
            (PathKind::Terminal, _) => Paths::Terminal(self.terminal(cd, &area)),
            (PathKind::Destinations, Direction::Output { destinations }) => Paths::Destinations(self.destinations(&area, destinations)),
            (PathKind::Destinations, _) => unreachable!("OUTPUT is only for such a CD"),
        };
        let answer = self.ask(Request::Switch { on, paths, key })?;
        match direction {
            Direction::Input => self.put_status(area.start + INPUT.status, answer.status),
            _ => {
                self.knows_terminal(cd, &area, direction, answer.status);
                self.put_keys(direction, &area, &answer);
            }
        }
        Ok(())
    }

    /// After a statement with a terminal which is known, it is that of the CD.
    fn knows_terminal(&mut self, cd: usize, area: &Range<usize>, direction: Direction, status: u8) {
        if direction == Direction::Both && !matches!(status, 20 | 21) {
            let name = name(&self.memory[area.start + TERMINAL..area.start + TERMINAL + NAME]);
            self.terminals.entry((self.current.program, cd)).or_insert(name);
        }
    }
}

const MOST_LINES: u32 = 9999;

/// The message for a program with a CD, if there is nothing which takes its
/// messages.
pub(crate) fn needs_system(c: &Communication) -> String {
    format!("{} needs a message control system: --mcs, or `communication` in the description of the input", c.name)
}
