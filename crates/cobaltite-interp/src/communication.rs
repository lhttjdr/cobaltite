//! The communication module: what is in the area of a CD becomes a request to
//! the message control system, and its answer is put there, by
//! `cobaltite_mcs::cd`, which compiled programs use too. The names in the area
//! are in the encoding which the source of the program is read in.

use std::ops::Range;

use cobaltite_description::moment;
use cobaltite_ir::{Advance, Communication, Direction, Ending, Operand, PathKind, Place};
use cobaltite_mcs as mcs;
use mcs::cd::{self, Cd, Terminals};
use mcs::{Answer, End, Request};

use crate::memory::STORAGE;
use crate::{Machine, Outcome, Problem, Result1};

impl<'a> Machine<'a> {
    /// The CD `cd` of the program which runs, with its area, which the statement reads and
    /// puts its answer into: all of it has to be known.
    fn described_area(&self, cd: usize) -> Result1<(Direction, Range<usize>, Cd<'a>)> {
        let programs: &'a [cobaltite_ir::Program] = self.programs;
        let program = &programs[self.current.program];
        let c = &program.communications[cd];
        Ok((c.direction, self.known_range_at(&c.area, &[])?, Cd { name: &c.name, encoding: program.source_encoding.as_deref() }))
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
            let at = Cd { name: &c.name, encoding: programs[id].source_encoding.as_deref() };
            cd::put_initial(at, c.direction, &mut self.memory[start..start + c.direction.size()], started).map_err(Problem::Text)?;
        }
        Ok(())
    }

    fn key(&self, cd: usize) -> (usize, usize) {
        (self.current.program, cd)
    }

    pub(crate) fn receive(&mut self, cd: usize, into: &Place, segment: bool, waits: bool) -> Result1<()> {
        let (direction, area, at) = self.described_area(cd)?;
        let to = self.range(into)?;
        let request = self.terminals.receive(self.key(cd), at, direction, self.memory.during(STORAGE, || &self.memory[area.clone()]), to.len(), segment, waits).map_err(Problem::Text)?;
        let answer = self.ask(request)?;
        let (got, text) = self.terminals.received(self.key(cd), at, direction, &mut self.memory[area.clone()], answer).map_err(Problem::Text)?;
        self.defines(&area);
        self.outcome = if got { Outcome::Succeeded } else { Outcome::Failed };
        if let Some(text) = text {
            let to = to.start..to.start + text.len();
            self.defines(&to);
            self.memory[to].copy_from_slice(&text);
        }
        Ok(())
    }

    pub(crate) fn message_count(&mut self, cd: usize) -> Result1<()> {
        let (_, area, at) = self.described_area(cd)?;
        let answer = self.ask(Terminals::count(at, self.memory.during(STORAGE, || &self.memory[area.clone()])).map_err(Problem::Text)?)?;
        Terminals::counted(&mut self.memory[area.clone()], answer);
        self.defines(&area);
        Ok(())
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
        let (direction, area, at) = self.described_area(cd)?;
        let end = match end {
            Ending::Nothing => End::Nothing,
            Ending::Segment => End::Segment,
            Ending::Message => End::Message,
            Ending::Group => End::Group,
            Ending::Item(p) => cd::end_of(self.memory[self.range(p)?][0]),
        };
        // They do not count for a text which goes on.
        let advance = match advance.filter(|_| end != End::Nothing) {
            None => None,
            Some(Advance::Page) => Some(mcs::Advance::Page),
            Some(Advance::Lines(n)) => Some(mcs::Advance::Lines(cd::lines(self.evaluate(n)?.to_integer()).map_err(Problem::Text)?)),
        };
        let from = from.map(|p| self.range(p)).transpose()?;
        let request = self.terminals.send(self.key(cd), at, direction, self.memory.during(STORAGE, || &self.memory[area.clone()]), from.map(|r| &self.memory[r]), end, advance, before, replaces);
        let answer = self.ask(request.map_err(Problem::Text)?)?;
        self.terminals.sent(self.key(cd), at, direction, &mut self.memory[area.clone()], &answer).map_err(Problem::Text)?;
        self.defines(&area);
        Ok(())
    }

    pub(crate) fn purge(&mut self, cd: usize) -> Result1<()> {
        let (direction, area, at) = self.described_area(cd)?;
        let request = self.terminals.purge(self.key(cd), at, direction, self.memory.during(STORAGE, || &self.memory[area.clone()])).map_err(Problem::Text)?;
        let answer = self.ask(request)?;
        self.terminals.sent(self.key(cd), at, direction, &mut self.memory[area.clone()], &answer).map_err(Problem::Text)?;
        self.defines(&area);
        Ok(())
    }

    pub(crate) fn switch_paths(&mut self, cd: usize, on: bool, paths: PathKind, key: &Operand) -> Result1<()> {
        let (direction, area, at) = self.described_area(cd)?;
        // The password is in the characters of the source, as a name.
        let key = self.name_in_source(&self.characters(key, 1)?, "the KEY of ENABLE or DISABLE")?;
        let request = self.terminals.switch(self.key(cd), at, direction, self.memory.during(STORAGE, || &self.memory[area.clone()]), on, paths, key).map_err(Problem::Text)?;
        let answer = self.ask(request)?;
        self.terminals.switched(self.key(cd), at, direction, &mut self.memory[area.clone()], &answer).map_err(Problem::Text)?;
        self.defines(&area);
        Ok(())
    }
}

/// The message for a program with a CD, if there is nothing which takes its
/// messages.
pub(crate) fn needs_system(c: &Communication) -> String {
    cd::needs_system(&c.name)
}
