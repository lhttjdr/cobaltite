//! The communication module: communication descriptions (CD), and the
//! statements which exchange messages by them.

use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_runtime::{Kind, Repr};
use cobaltite_semantics as sem;
use sem::{Definition, ItemId, Section, Target};

use crate::lower::Lowerer;
use crate::operands::as_number;
use crate::statements::Context;
use crate::syntax::{below, error, nodes, parts, position, unsupported, upper, Part, Result};
use crate::*;

/// A communication description.
#[derive(Clone, Debug)]
pub struct Communication {
    pub name: String,
    pub direction: Direction,
    /// The area with its fields, as the standard describes it.
    pub area: Place,
    /// INITIAL: a program which was started for a message gets its queue there.
    pub is_initial: bool,
    pub position: Position,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

/// What comes at the end of a text which SEND sends.
#[derive(Clone, Debug)]
pub enum Ending {
    Nothing,
    Segment,
    Message,
    Group,
    /// As the digit in an item says: 1 to 3 for the last three, and else nothing.
    Item(Place),
}

/// What ENABLE and DISABLE are for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

const NONE: &str = "this compiler does not have the communication module of COBOL 85, by the rule run.communication";

impl Lowerer<'_> {
    /// The CDs of the program.
    pub fn describe_communications(&mut self) {
        let Some(section) = below(&self.program.node, "dataDivision").and_then(|d| below(&d, "communicationSection")) else { return };
        for entry in nodes(&section).into_iter().filter(|n| n.is_node_named("communicationDescriptionEntry")) {
            match self.communication_description(&entry) {
                Ok(c) => self.communications.push(c),
                Err(e) => self.fail(e),
            }
        }
        let mut initial = self.communications.iter().filter(|c| c.is_initial);
        let (first, second) = (initial.next().cloned(), initial.next().cloned());
        if let Some(c) = second {
            self.fail(Error { position: c.position, text: "only one CD of a program can have INITIAL".into() });
        }
        if let Some(c) = first.filter(|_| !self.parameters().is_empty()) {
            self.fail(Error { position: c.position, text: "a program with INITIAL in a CD cannot have USING".into() });
        }
    }

    fn communication_description(&self, entry: &Rc<Tree>) -> Result<Communication> {
        if !self.rules.has_communication {
            return error(entry, NONE);
        }
        let other = |o: &sem::OtherName| below(entry, "cdName").is_some_and(|n| Rc::ptr_eq(&n, &o.name_node));
        let area = self.program.others.iter().position(other).and_then(|i| self.program.communication_area(i));
        let Some(area) = area else { return unsupported(entry) };
        let items = &self.program.items;
        let format = items[area].node.clone();
        let says = |word: &str| parts(&format).iter().any(|p| matches!(p, Part::Word(w) if w == word));
        let layout = self.layout(area, entry)?;
        let direction = match () {
            _ if says("INPUT") => Direction::Input,
            _ if says("OUTPUT") => Direction::Output { destinations: (layout.size as usize - 10) / 13 },
            _ => Direction::Both,
        };
        if direction == (Direction::Output { destinations: 0 }) || layout.size as usize != direction.size() {
            return error(entry, "DESTINATION TABLE needs the number of its occurrences");
        }
        if let Direction::Output { destinations } = direction {
            if destinations > MOST_DESTINATIONS {
                return error(entry, "DESTINATION TABLE can have 9999 occurrences at most, as their number has four digits");
            }
        }
        let name = items[area].name.clone().unwrap_or_default();
        let records: Vec<ItemId> = (0..items.len()).filter(|&i| items[i].redefines == Some(area)).collect();
        let has_names = items.iter().any(|i| i.section == Section::Communication && i.name.is_some() && i.parent.is_some() && self.is_in(i, area));
        if records.is_empty() && !has_names && !matches!(direction, Direction::Output { .. }) {
            return error(entry, format!("{name} needs names for its fields, or a record after it"));
        }
        for (n, &record) in records.iter().enumerate() {
            let size = self.layout(record, &items[record].node)?.total() as usize;
            if size != direction.size() {
                let text = format!("the record for {name} has {size} characters, but must have {}", direction.size());
                return error(&items[record].node, text);
            }
            let with_value = (0..items.len()).find(|&i| items[i].value.is_some() && self.program.record_of(i) == record);
            if let Some(i) = with_value.filter(|_| n > 0) {
                return error(&items[i].node, format!("only the first record for {name} can have a VALUE"));
            }
        }
        let area = self.record(area, entry)?;
        Ok(Communication { name, direction, area, is_initial: says("INITIAL"), position: position(entry) })
    }

    fn is_in(&self, item: &sem::DataItem, area: ItemId) -> bool {
        item.parent.is_some_and(|p| p == area || self.program.items[p].parent == Some(area))
    }

    /// The place of a CD in `communications`. `None` if the name is for something
    /// else.
    pub fn described_communication(&self, other: usize, name: &Rc<Tree>) -> Result<Option<usize>> {
        let Some(area) = self.program.communication_area(other) else { return Ok(None) };
        let at = self.record_at(area).and_then(|(_, start)| self.communications.iter().position(|c| c.area.address == start));
        match at {
            Some(at) => Ok(Some(at)),
            // What is wrong with it was told there.
            None => error(name, format!("the description of {} is not usable", upper(name))),
        }
    }

    /// The CD which a statement names, if it is for what the statement does.
    fn communication(&self, name: &Rc<Tree>, fits: impl Fn(Direction) -> bool, needed: &str) -> Result<usize> {
        if !self.rules.has_communication {
            return error(name, NONE);
        }
        let Some(Target { program, definition: Definition::Other(i) }) = self.resolved(name)? else {
            return error(name, format!("{} is not a CD", upper(name)));
        };
        if program != self.id {
            return error(name, format!("not supported: {}, which belongs to another program", upper(name)));
        }
        match self.described_communication(i, name)? {
            None => error(name, format!("{} is not a CD", upper(name))),
            Some(c) if !fits(self.communications[c].direction) => error(name, format!("{} is not a CD for {needed}", upper(name))),
            Some(c) => Ok(c),
        }
    }

    /// `name`: a node with the name of a CD after ACCEPT.
    pub fn message_count(&mut self, name: &Rc<Tree>, s: &Rc<Tree>) -> Result<()> {
        let name = self.name(name)?;
        if !name.subscripts.is_empty() || name.modifier.is_some() {
            return unsupported(s);
        }
        let cd = self.communication(&name.node, |d| d == Direction::Input, "INPUT")?;
        self.add(Operation::MessageCount { cd }, s);
        self.debug_communication(cd, false, s);
        Ok(())
    }

    /// An item whose characters are sent or received.
    fn with_characters(&self, node: &Rc<Tree>, place: Place) -> Result<Place> {
        match &*place.kind {
            Kind::Text | Kind::RightText | Kind::Edited(_) => Ok(place),
            Kind::Number(n) if matches!(n.repr, Repr::Zoned(_)) => Ok(place),
            _ => error(node, format!("{} has no characters, as its USAGE is not DISPLAY", place.name)),
        }
    }

    pub fn receive(&mut self, s: &Rc<Tree>, context: Context) -> Result<()> {
        let (mut cd, mut segment, mut into) = (None, None, None);
        for p in parts(s) {
            match p {
                Part::Word(w) => match w.as_str() {
                    "RECEIVE" | "INTO" => {}
                    "MESSAGE" | "SEGMENT" if segment.is_none() => segment = Some(w == "SEGMENT"),
                    _ => return unsupported(s),
                },
                Part::Node(n) => match n.name().unwrap_or_default() {
                    "cdName" => cd = Some(self.communication(&n, |d| !matches!(d, Direction::Output { .. }), "INPUT or I-O")),
                    "identifier" => into = Some(n),
                    "noData" | "withData" | "end" => {}
                    _ => return unsupported(s),
                },
            }
        }
        // To find everything which is not supported.
        let cd = cd.unwrap_or_else(|| unsupported(s));
        if let (Ok(cd), Some(segment), Some(into)) = (&cd, segment, into) {
            let place = self.changed(&into)?;
            let into = self.with_characters(&into, place)?;
            self.add(Operation::Receive { cd: *cd, into, segment, waits: !s.has_child("noData") }, s);
            self.debug_communication(*cd, true, s);
        }
        self.phrases(s, "noData", "withData", context);
        cd.map(|_| ())
    }

    pub fn send(&mut self, s: &Rc<Tree>) -> Result<()> {
        let (mut cd, mut from, mut end, mut advance, mut before, mut replacing) = (None, None, None, None, None, false);
        let mut last = String::new();
        for p in parts(s) {
            match p {
                Part::Word(w) => {
                    match w.as_str() {
                        "SEND" | "FROM" | "WITH" | "ADVANCING" | "LINE" | "LINES" => {}
                        "ESI" => end = Some(Ending::Segment),
                        "EMI" => end = Some(Ending::Message),
                        "EGI" => end = Some(Ending::Group),
                        "BEFORE" | "AFTER" => before = Some(w == "BEFORE"),
                        "PAGE" => advance = Some(Advance::Page),
                        "REPLACING" => replacing = true,
                        _ => return unsupported(s),
                    }
                    last = w;
                }
                Part::Node(n) => {
                    match n.name().unwrap_or_default() {
                        "cdName" => cd = Some(self.communication(&n, |d| d != Direction::Input, "OUTPUT or I-O")?),
                        "identifier" if last == "FROM" => {
                            let place = self.place(&n)?;
                            from = Some(self.with_characters(&n, place)?);
                        }
                        "identifier" | "mnemonicName" | "integer" | "zero" if before.is_some() => {
                            advance = Some(match self.channel(&n)? {
                                Some(advance) => advance,
                                None => Advance::Lines(as_number(self.value(&n)?, &n)?),
                            });
                        }
                        "identifier" if end.is_none() => {
                            let place = self.place(&n)?;
                            let is_digit = matches!(&*place.kind, Kind::Number(n) if matches!(n.repr, Repr::Zoned(_)) && n.scale == 0 && !n.signed);
                            if place.size != 1 || !is_digit {
                                return error(&n, format!("{} must be an integer of one digit without a sign", place.name));
                            }
                            end = Some(Ending::Item(place));
                        }
                        _ => return unsupported(s),
                    }
                    last.clear();
                }
            }
        }
        let Some(cd) = cd.filter(|_| before.is_some() == advance.is_some()) else { return unsupported(s) };
        if from.is_none() && end.is_none() {
            return error(s, "SEND needs FROM, or WITH and what ends here");
        }
        self.add(Operation::Send { cd, from, end: end.unwrap_or(Ending::Nothing), advance, before: before == Some(true), replacing }, s);
        self.debug_communication(cd, false, s);
        Ok(())
    }

    pub fn purge(&mut self, s: &Rc<Tree>) -> Result<()> {
        let name = crate::syntax::only(s)?;
        let cd = self.communication(&name, |d| d != Direction::Input, "OUTPUT or I-O")?;
        self.add(Operation::Purge { cd }, s);
        self.debug_communication(cd, false, s);
        Ok(())
    }

    /// ENABLE and DISABLE
    pub fn switch_paths(&mut self, s: &Rc<Tree>, on: bool) -> Result<()> {
        let (mut words, mut cd, mut key) = (Vec::new(), None, None);
        for p in parts(s) {
            match p {
                Part::Word(w) => words.push(w),
                Part::Node(n) if n.is_node_named("cdName") => cd = Some(n),
                Part::Node(n) => key = Some(n),
            }
        }
        let words: Vec<&str> = words.iter().map(String::as_str).filter(|w| !matches!(*w, "ENABLE" | "DISABLE" | "WITH" | "KEY")).collect();
        let (paths, direction, needed) = match words[..] {
            ["INPUT"] => (PathKind::Queue, 1, "INPUT"),
            ["INPUT", "TERMINAL"] => (PathKind::Source, 1, "INPUT"),
            ["I-O", "TERMINAL"] => (PathKind::Terminal, 3, "I-O"),
            ["OUTPUT"] => (PathKind::Destinations, 2, "OUTPUT"),
            _ => return unsupported(s),
        };
        let (Some(cd), Some(key)) = (cd, key) else { return unsupported(s) };
        let number = |d: Direction| match d {
            Direction::Input => 1,
            Direction::Output { .. } => 2,
            Direction::Both => 3,
        };
        let cd = self.communication(&cd, |d| number(d) == direction, needed)?;
        let key = match self.operand(&key)? {
            Operand::Item(p) => Operand::Item(self.with_characters(&key, p)?),
            Operand::Text(t) => Operand::Text(t),
            _ => return error(&key, "a key must have characters"),
        };
        self.add(Operation::SwitchPaths { cd, on, paths, key }, s);
        self.debug_communication(cd, false, s);
        Ok(())
    }
}

const MOST_DESTINATIONS: usize = 9999;
