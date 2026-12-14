//! The state of all queues, terminals and destinations, and what requests do
//! with it.

use std::collections::{HashMap, VecDeque};

use crate::config::{Configuration, Key, Route};
use crate::message::*;
use crate::{shown, MOST_MESSAGE, MOST_SEGMENTS, MOST_TEXT};

/// Who makes requests: a run unit, or somebody at a terminal. What it has not
/// finished belongs to it alone.
pub type Unit = u64;

/// Where a complete message is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Spot {
    /// At its terminal, as the way to the queue is disabled.
    BeforeQueue(Names),
    Queue(Names),
    Destination(String),
    /// The same for the messages from a terminal to programs with an
    /// input-output CD, and from these to it.
    BeforeTerminal(String),
    Terminal(String),
    ToTerminal(String),
}

/// What has to be kept, so that no message is lost.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// It is new.
    Put { id: u64, spot: Spot, message: Message },
    /// It is there now, after all others.
    Moved { id: u64, spot: Spot, source: String, arrived: Moment },
    Gone { id: u64 },
}

type Messages = VecDeque<(u64, Message)>;

/// What programs receive from.
struct Inbox {
    enabled: bool,
    /// Those which get in as soon as it and their terminal are enabled.
    before: Messages,
    messages: Messages,
}

impl Inbox {
    fn new(enabled: bool) -> Inbox {
        Inbox { enabled, before: Messages::new(), messages: Messages::new() }
    }

    fn all(&self) -> usize {
        self.before.len() + self.messages.len()
    }
}

struct Queue {
    names: Names,
    key: Option<Key>,
    inbox: Inbox,
}

struct Terminal {
    name: String,
    key: Option<Key>,
    /// As the source of messages for queues.
    enabled: bool,
    /// For programs with an input-output CD.
    inbox: Inbox,
    outgoing: Messages,
}

struct Destination {
    name: String,
    key: Option<Key>,
    enabled: bool,
    /// The queue which its messages go to, and what they have as their source.
    route: Option<(usize, String)>,
    outgoing: Messages,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Slot {
    Queue(usize),
    Terminal(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Exit {
    Destination(usize),
    Terminal(usize),
}

/// The rest of a message.
struct Reading {
    message: Message,
    /// The segments which are not finished.
    rest: VecDeque<Vec<u8>>,
}

/// A message which is not complete.
#[derive(Default)]
struct Partial {
    segments: Vec<Segment>,
    /// A segment without its end.
    open: Option<Vec<u8>>,
}

impl Partial {
    fn len(&self) -> usize {
        self.segments.iter().map(|s| s.text.len()).sum::<usize>() + self.open.as_ref().map_or(0, Vec::len)
    }
}

pub struct Engine {
    queues: Vec<Queue>,
    terminals: Vec<Terminal>,
    destinations: Vec<Destination>,
    /// The most messages in each.
    capacity: usize,
    readings: HashMap<(Unit, Slot), Reading>,
    partials: HashMap<(Unit, Exit), Partial>,
    last: u64,
    /// With `records`, what was done since it was last asked for.
    changes: Vec<Change>,
    records: bool,
}

const DISABLED: u8 = 10;
const ALREADY: u8 = 15;
const UNKNOWN: u8 = 20;
const UNKNOWN_SOURCE: u8 = 21;
const WRONG_COUNT: u8 = 30;
const WRONG_KEY: u8 = 40;
const TOO_LONG: u8 = 50;
const NOTHING_TO_SEND: u8 = 60;
const FULL: u8 = 65;
const NOT_STARTED: u8 = 70;
const SEVERAL: u8 = 80;

impl Engine {
    pub fn new(configuration: &Configuration) -> Engine {
        let queue = |q: &crate::config::Queue| Queue { names: q.names.clone(), key: q.key.clone(), inbox: Inbox::new(q.enabled) };
        let terminal = |t: &crate::config::Terminal| Terminal {
            name: t.name.clone(),
            key: t.key.clone(),
            enabled: t.enabled,
            inbox: Inbox::new(t.enabled),
            outgoing: Messages::new(),
        };
        let destination = |d: &crate::config::Destination| Destination {
            name: d.name.clone(),
            key: d.key.clone(),
            enabled: d.enabled,
            route: match &d.route {
                Route::Queue { queue, source } => Some((*queue, source.clone())),
                Route::File { .. } | Route::Reader => None,
            },
            outgoing: Messages::new(),
        };
        Engine {
            queues: configuration.queues.iter().map(queue).collect(),
            terminals: configuration.terminals.iter().map(terminal).collect(),
            destinations: configuration.destinations.iter().map(destination).collect(),
            capacity: configuration.capacity,
            readings: HashMap::new(),
            partials: HashMap::new(),
            last: 0,
            changes: Vec::new(),
            records: false,
        }
    }

    /// From now on [`changes`](Self::changes) has what happens.
    pub fn record(&mut self) {
        self.records = true;
    }

    pub fn changes(&mut self) -> Vec<Change> {
        std::mem::take(&mut self.changes)
    }

    fn note(&mut self, change: Change) {
        if self.records {
            self.changes.push(change);
        }
    }

    /// Puts a message where it was before, see [`Change`].
    pub fn restore(&mut self, id: u64, spot: &Spot, message: Message) -> Result<(), String> {
        self.last = self.last.max(id);
        let no = |what: String| Err(format!("there is a message for {what}, which the configuration does not have"));
        let queue = |e: &Self, names: &Names| e.queues.iter().position(|q| q.names == *names);
        let messages = match spot {
            Spot::BeforeQueue(n) | Spot::Queue(n) => {
                let Some(i) = queue(self, n) else { return no(format!("the queue {}", shown(n))) };
                let inbox = &mut self.queues[i].inbox;
                if matches!(spot, Spot::Queue(_)) { &mut inbox.messages } else { &mut inbox.before }
            }
            Spot::Destination(n) => match self.destinations.iter_mut().find(|d| d.name == *n) {
                Some(d) => &mut d.outgoing,
                None => return no(format!("the destination {n}")),
            },
            Spot::BeforeTerminal(n) | Spot::Terminal(n) | Spot::ToTerminal(n) => {
                let Some(t) = self.terminals.iter_mut().find(|t| t.name == *n) else { return no(format!("the terminal {n}")) };
                match spot {
                    Spot::BeforeTerminal(_) => &mut t.inbox.before,
                    Spot::Terminal(_) => &mut t.inbox.messages,
                    _ => &mut t.outgoing,
                }
            }
        };
        messages.push_back((id, message));
        Ok(())
    }

    /// All complete messages, and where they are. What somebody has begun to
    /// receive is no longer there.
    pub fn messages(&self) -> Vec<(u64, Spot, &Message)> {
        let mut out = Vec::new();
        for q in &self.queues {
            out.extend(q.inbox.before.iter().map(|(id, m)| (*id, Spot::BeforeQueue(q.names.clone()), m)));
            out.extend(q.inbox.messages.iter().map(|(id, m)| (*id, Spot::Queue(q.names.clone()), m)));
        }
        for d in &self.destinations {
            out.extend(d.outgoing.iter().map(|(id, m)| (*id, Spot::Destination(d.name.clone()), m)));
        }
        for t in &self.terminals {
            out.extend(t.inbox.before.iter().map(|(id, m)| (*id, Spot::BeforeTerminal(t.name.clone()), m)));
            out.extend(t.inbox.messages.iter().map(|(id, m)| (*id, Spot::Terminal(t.name.clone()), m)));
            out.extend(t.outgoing.iter().map(|(id, m)| (*id, Spot::ToTerminal(t.name.clone()), m)));
        }
        out
    }

    /// Somebody is gone. What it has not completed does not exist, and what
    /// it has not read to the end is lost, as nobody else may have it.
    pub fn leave(&mut self, unit: Unit) {
        self.readings.retain(|(u, _), _| *u != unit);
        self.partials.retain(|(u, _), _| *u != unit);
    }

    pub fn ask(&mut self, unit: Unit, request: &Request, now: Moment) -> Outcome {
        let answer = match request {
            Request::Receive { from, segment, size, waits } => match self.receive(unit, from, *segment, *size) {
                Some(answer) => answer,
                None if *waits => return Outcome::Waits,
                None => with(Data::NoData),
            },
            Request::Count { queue } => self.count(unit, queue),
            Request::Send { to, text, too_long, end, position } => self.send(unit, to, text.as_deref(), *too_long, *end, *position),
            Request::Purge { to } => self.purge(unit, to),
            Request::Switch { on, paths, key } => self.switch(*on, paths, key),
            Request::Put { to, source, segments, ends_group } => self.put(to, source, segments, *ends_group),
            Request::Take { from, waits } => match self.take(from) {
                Ok(Some(m)) => with(Data::Message(m)),
                Ok(None) if *waits => return Outcome::Waits,
                Ok(None) => with(Data::NoData),
                Err(why) => with(Data::Refused(why)),
            },
        };
        self.move_on(now);
        Outcome::Done(answer)
    }

    // -- what moves by itself ------------------------------------------------

    /// Messages go on from where they are, if the way is enabled.
    pub(crate) fn move_on(&mut self, now: Moment) {
        for i in 0..self.destinations.len() {
            let Some((queue, source)) = self.destinations[i].route.clone().filter(|_| self.destinations[i].enabled) else { continue };
            while let Some((id, message)) = self.destinations[i].outgoing.pop_front() {
                let message = Message { source: source.clone(), ..message };
                self.note_moved(id, Spot::BeforeQueue(self.queues[queue].names.clone()), &message);
                self.queues[queue].inbox.before.push_back((id, message));
            }
        }
        let disabled: Vec<String> = self.terminals.iter().filter(|t| !t.enabled).map(|t| t.name.clone()).collect();
        for i in 0..self.queues.len() {
            let q = &mut self.queues[i];
            let spot = Spot::Queue(q.names.clone());
            let arrived = let_in(&mut q.inbox, now, &disabled);
            arrived.into_iter().for_each(|(id, m)| self.note_moved(id, spot.clone(), &m));
        }
        for i in 0..self.terminals.len() {
            let t = &mut self.terminals[i];
            let spot = Spot::Terminal(t.name.clone());
            // What they are from is this terminal, and the flag is that for it.
            let arrived = let_in(&mut t.inbox, now, &[]);
            arrived.into_iter().for_each(|(id, m)| self.note_moved(id, spot.clone(), &m));
        }
    }

    fn note_put(&mut self, id: u64, spot: Spot, message: &Message) {
        if self.records {
            self.changes.push(Change::Put { id, spot, message: message.clone() });
        }
    }

    fn note_moved(&mut self, id: u64, spot: Spot, message: &Message) {
        self.note(Change::Moved { id, spot, source: message.source.clone(), arrived: message.arrived });
    }

    fn new_id(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    // -- RECEIVE and ACCEPT MESSAGE COUNT ------------------------------------

    /// The queues which names stand for, in the order of the configuration.
    /// Those further up have to be given.
    fn queues_of(&self, names: &Names) -> Vec<usize> {
        let given = names.iter().position(String::is_empty).unwrap_or(names.len());
        if given == 0 || names[given..].iter().any(|n| !n.is_empty()) {
            return Vec::new();
        }
        (0..self.queues.len()).filter(|&i| self.queues[i].names[..given] == names[..given]).collect()
    }

    fn terminal(&self, name: &str) -> Option<usize> {
        self.terminals.iter().position(|t| t.name == name && !name.is_empty())
    }

    fn inbox(&mut self, slot: Slot) -> &mut Inbox {
        match slot {
            Slot::Queue(i) => &mut self.queues[i].inbox,
            Slot::Terminal(i) => &mut self.terminals[i].inbox,
        }
    }

    /// `None` if there is no message.
    fn receive(&mut self, unit: Unit, from: &From, segment: bool, size: usize) -> Option<Answer> {
        let slots: Vec<Slot> = match from {
            From::Queue(names) => self.queues_of(names).into_iter().map(Slot::Queue).collect(),
            From::Terminal(name) => self.terminal(name).into_iter().map(Slot::Terminal).collect(),
        };
        if slots.is_empty() {
            return Some(status(if matches!(from, From::Queue(_)) { UNKNOWN } else { UNKNOWN_SOURCE }));
        }
        // The rest of a message comes before others.
        let begun = slots.iter().copied().find(|&s| self.readings.contains_key(&(unit, s)));
        let slot = match begun {
            Some(slot) => slot,
            None => {
                let slot = slots.into_iter().find(|&s| !self.inbox(s).messages.is_empty())?;
                let (id, message) = self.inbox(slot).messages.pop_front().expect("there is one");
                self.note(Change::Gone { id });
                let rest = message.segments.iter().map(|s| s.text.clone()).collect();
                self.readings.insert((unit, slot), Reading { message, rest });
                slot
            }
        };
        let queue = match slot {
            Slot::Queue(i) => self.queues[i].names.clone(),
            Slot::Terminal(_) => Names::default(),
        };
        let reading = self.readings.get_mut(&(unit, slot)).expect("it is begun");
        if !segment {
            // Where segments end does not matter.
            let all: Vec<u8> = reading.rest.drain(..).flatten().collect();
            reading.rest.push_back(all);
        }
        let first = reading.rest.front_mut().expect("a message has a segment");
        let n = first.len().min(size).min(MOST_TEXT);
        let text: Vec<u8> = first.drain(..n).collect();
        let end = match () {
            _ if !first.is_empty() => 0,
            _ if reading.rest.len() > 1 => 1,
            _ if reading.message.ends_group => 3,
            _ => 2,
        };
        let receipt = Receipt { queue, arrived: reading.message.arrived, source: reading.message.source.clone(), text, end };
        if end > 0 {
            reading.rest.pop_front();
        }
        if end > 1 {
            self.readings.remove(&(unit, slot));
        }
        Some(with(Data::Receipt(receipt)))
    }

    /// With the one of which this unit has a part.
    fn count(&self, unit: Unit, queue: &Names) -> Answer {
        let queues = self.queues_of(queue);
        if queues.is_empty() {
            return status(UNKNOWN);
        }
        let of = |&i: &usize| self.queues[i].inbox.messages.len() + self.readings.contains_key(&(unit, Slot::Queue(i))) as usize;
        with(Data::Count(queues.iter().map(of).sum::<usize>() as u32))
    }

    // -- SEND and PURGE ------------------------------------------------------

    /// `None` for those which are not known.
    fn exits(&self, names: &[String]) -> Vec<Option<usize>> {
        names.iter().map(|n| self.destinations.iter().position(|d| d.name == *n && !n.is_empty())).collect()
    }

    fn is_full(&self, exit: Exit) -> bool {
        let waiting = match exit {
            Exit::Destination(i) => {
                let d = &self.destinations[i];
                d.outgoing.len() + d.route.as_ref().map_or(0, |r| self.queues[r.0].inbox.all())
            }
            Exit::Terminal(i) => self.terminals[i].outgoing.len(),
        };
        waiting >= self.capacity
    }

    fn send(&mut self, unit: Unit, to: &To, text: Option<&[u8]>, too_long: bool, end: End, position: Position) -> Answer {
        let names: &[String] = match to {
            To::Destinations(names) => names,
            To::Terminal(_) => &[],
        };
        let untouched = |status| Answer { status, keys: vec![0; names.len()], data: Data::Nothing };
        if matches!(to, To::Destinations(_)) && names.is_empty() {
            return untouched(WRONG_COUNT);
        }
        if too_long {
            return untouched(TOO_LONG);
        }
        if end == End::Nothing && text.is_none_or(<[u8]>::is_empty) {
            return untouched(NOTHING_TO_SEND);
        }
        let text = text.unwrap_or_default();
        let exits = match to {
            To::Terminal(name) => {
                let Some(i) = self.terminal(name) else { return status(UNKNOWN) };
                if !self.terminals[i].inbox.enabled {
                    return status(DISABLED);
                }
                let accepted = self.add(unit, Exit::Terminal(i), text, end, position);
                return status(if accepted { 0 } else { FULL });
            }
            To::Destinations(_) => self.exits(names),
        };
        let mut keys = Vec::new();
        for (n, exit) in exits.iter().enumerate() {
            let before = exits[..n].iter().position(|e| e.is_some() && e == exit);
            keys.push(match (exit, before) {
                (None, _) => 1,
                // It is named twice, and gets it once.
                (_, Some(i)) => keys[i],
                (&Some(i), None) => match self.add(unit, Exit::Destination(i), text, end, position) {
                    false => 6,
                    true if !self.destinations[i].enabled => 2,
                    true => 0,
                },
            });
        }
        let status = if keys.contains(&6) { FULL } else { combined(&keys) };
        Answer { status, keys, data: Data::Nothing }
    }

    /// Adds to the message which a unit makes for somebody. Gives whether there
    /// is room for it.
    fn add(&mut self, unit: Unit, exit: Exit, text: &[u8], end: End, position: Position) -> bool {
        let partial = self.partials.entry((unit, exit)).or_default();
        if partial.len() + text.len() > MOST_MESSAGE || partial.segments.len() >= MOST_SEGMENTS || self.is_full(exit) {
            let is_new = self.partials[&(unit, exit)].len() == 0;
            if is_new {
                self.partials.remove(&(unit, exit));
            }
            return false;
        }
        let partial = self.partials.get_mut(&(unit, exit)).expect("it was added");
        if end == End::Nothing {
            partial.open.get_or_insert_default().extend(text);
            return true;
        }
        // An end alone after that of a segment is for what is there already, and
        // does not make another segment.
        let is_only_end = text.is_empty() && partial.open.is_none() && !partial.segments.is_empty();
        if !is_only_end {
            let mut whole = partial.open.take().unwrap_or_default();
            whole.extend(text);
            partial.segments.push(Segment { text: whole, position });
        }
        if end == End::Segment {
            return true;
        }
        let segments = self.partials.remove(&(unit, exit)).expect("it is there").segments;
        let message = Message { segments, ends_group: end == End::Group, ..Message::default() };
        let id = self.new_id();
        let spot = match exit {
            Exit::Destination(i) => Spot::Destination(self.destinations[i].name.clone()),
            Exit::Terminal(i) => Spot::ToTerminal(self.terminals[i].name.clone()),
        };
        self.note_put(id, spot, &message);
        match exit {
            Exit::Destination(i) => self.destinations[i].outgoing.push_back((id, message)),
            Exit::Terminal(i) => self.terminals[i].outgoing.push_back((id, message)),
        }
        true
    }

    fn purge(&mut self, unit: Unit, to: &To) -> Answer {
        let names = match to {
            To::Terminal(name) => {
                let Some(i) = self.terminal(name) else { return status(UNKNOWN) };
                let was_there = self.partials.remove(&(unit, Exit::Terminal(i))).is_some();
                return status(if was_there { 0 } else { NOT_STARTED });
            }
            To::Destinations(names) if names.is_empty() => return status(WRONG_COUNT),
            To::Destinations(names) => names,
        };
        let exits = self.exits(names);
        let mut keys = Vec::new();
        for (n, exit) in exits.iter().enumerate() {
            let before = exits[..n].iter().position(|e| e.is_some() && e == exit);
            keys.push(match (exit, before) {
                (None, _) => 1,
                (_, Some(i)) => keys[i],
                (&Some(i), None) => match self.partials.remove(&(unit, Exit::Destination(i))) {
                    None => 4,
                    Some(_) if !self.destinations[i].enabled => 2,
                    Some(_) => 0,
                },
            });
        }
        let status = if keys.contains(&4) { NOT_STARTED } else { combined(&keys) };
        Answer { status, keys, data: Data::Nothing }
    }

    // -- ENABLE and DISABLE --------------------------------------------------

    /// Nothing is changed if the key is wrong for one of them.
    fn switch(&mut self, on: bool, paths: &Paths, key: &str) -> Answer {
        let fits = |k: &Option<Key>| k.as_ref().is_none_or(|k| k.is(key));
        let once = |was: &mut bool| if std::mem::replace(was, on) == on { ALREADY } else { 0 };
        match paths {
            Paths::Queue(names) => {
                let queues = self.queues_of(names);
                if queues.is_empty() {
                    return status(UNKNOWN);
                }
                if !queues.iter().all(|&i| fits(&self.queues[i].key)) {
                    return status(WRONG_KEY);
                }
                // Those which are already so do not matter if there are others.
                let all = queues.into_iter().map(|i| once(&mut self.queues[i].inbox.enabled));
                status(all.collect::<Vec<_>>().into_iter().min().unwrap_or(0))
            }
            Paths::Source(name) | Paths::Terminal(name) => {
                let Some(i) = self.terminal(name) else { return status(UNKNOWN_SOURCE) };
                let t = &mut self.terminals[i];
                if !fits(&t.key) {
                    return status(WRONG_KEY);
                }
                status(once(if matches!(paths, Paths::Source(_)) { &mut t.enabled } else { &mut t.inbox.enabled }))
            }
            Paths::Destinations(names) => {
                if names.is_empty() {
                    return status(WRONG_COUNT);
                }
                let exits = self.exits(names);
                if !exits.iter().flatten().all(|&i| fits(&self.destinations[i].key)) {
                    return Answer { status: WRONG_KEY, keys: vec![0; names.len()], data: Data::Nothing };
                }
                let mut keys = Vec::new();
                for (n, exit) in exits.iter().enumerate() {
                    let before = exits[..n].iter().position(|e| e.is_some() && e == exit);
                    keys.push(match (exit, before) {
                        (None, _) => 1,
                        (_, Some(i)) => keys[i],
                        (&Some(i), None) => if once(&mut self.destinations[i].enabled) == ALREADY { 5 } else { 0 },
                    });
                }
                Answer { status: combined(&keys), keys, data: Data::Nothing }
            }
        }
    }

    // -- terminals -----------------------------------------------------------

    fn put(&mut self, to: &From, source: &str, segments: &[Vec<u8>], ends_group: bool) -> Answer {
        let refused = |why: String| with(Data::Refused(why));
        if !source.is_empty() && self.terminal(source).is_none() {
            return refused(format!("there is no terminal {source}"));
        }
        let (slot, spot) = match to {
            From::Queue(names) => match self.queues.iter().position(|q| q.names == *names) {
                Some(i) => (Slot::Queue(i), Spot::BeforeQueue(names.clone())),
                None => return refused(format!("there is no queue {}", shown(names))),
            },
            From::Terminal(name) => match self.terminal(name) {
                Some(i) => (Slot::Terminal(i), Spot::BeforeTerminal(name.clone())),
                None => return refused(format!("there is no terminal {name}")),
            },
        };
        let message = Message {
            source: source.to_string(),
            segments: segments.iter().map(|t| Segment { text: t.clone(), position: Position::default() }).collect(),
            ends_group,
            ..Message::default()
        };
        if message.segments.is_empty() {
            return refused("a message has at least one segment".into());
        }
        if message.segments.len() > MOST_SEGMENTS {
            return refused(format!("a message can have {MOST_SEGMENTS} segments at most"));
        }
        if message.len() > MOST_MESSAGE {
            return refused(format!("a message can have {MOST_MESSAGE} characters at most"));
        }
        if self.inbox(slot).all() >= self.capacity {
            return refused(format!("there are already {} messages", self.capacity));
        }
        let id = self.new_id();
        self.note_put(id, spot, &message);
        self.inbox(slot).before.push_back((id, message));
        status(0)
    }

    fn take(&mut self, from: &To) -> Result<Option<Message>, String> {
        let (enabled, messages) = match from {
            To::Destinations(names) => {
                let [name] = &names[..] else { return Err("messages are for one destination at a time".into()) };
                let Some(d) = self.destinations.iter_mut().find(|d| d.name == *name) else {
                    return Err(format!("there is no destination {name}"));
                };
                if d.route.is_some() {
                    return Err(format!("what is sent to {name} goes to a queue"));
                }
                (d.enabled, &mut d.outgoing)
            }
            To::Terminal(name) => {
                let Some(t) = self.terminals.iter_mut().find(|t| t.name == *name) else { return Err(format!("there is no terminal {name}")) };
                (t.inbox.enabled, &mut t.outgoing)
            }
        };
        let Some((id, message)) = (if enabled { messages.pop_front() } else { None }) else { return Ok(None) };
        self.note(Change::Gone { id });
        Ok(Some(message))
    }
}

/// Moves those on which can get in, in their order.
fn let_in(inbox: &mut Inbox, now: Moment, disabled: &[String]) -> Vec<(u64, Message)> {
    if !inbox.enabled || inbox.before.is_empty() {
        return Vec::new();
    }
    let (arrive, stay): (Messages, Messages) = std::mem::take(&mut inbox.before).into_iter().partition(|(_, m)| !disabled.contains(&m.source));
    inbox.before = stay;
    let arrived: Vec<(u64, Message)> = arrive.into_iter().map(|(id, m)| (id, Message { arrived: now, ..m })).collect();
    inbox.messages.extend(arrived.iter().cloned());
    arrived
}

fn status(status: u8) -> Answer {
    Answer { status, ..Answer::default() }
}

fn with(data: Data) -> Answer {
    Answer { data, ..Answer::default() }
}

/// The STATUS KEY for some ERROR KEYs.
fn combined(keys: &[u8]) -> u8 {
    let of = |key: u8, status: u8| keys.contains(&key).then_some(status);
    let all: Vec<u8> = [of(2, DISABLED), of(5, ALREADY), of(1, UNKNOWN)].into_iter().flatten().collect();
    match all[..] {
        [] => 0,
        [one] => one,
        _ => SEVERAL,
    }
}
