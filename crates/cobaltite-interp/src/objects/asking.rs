//! [MF] Messages which the class library sends to objects whose methods are written in COBOL
//! (see `asking` of the class library in cobaltite-runtime).
//!
//! The method of the class library stops at a question which it did not ask before; the method
//! written in COBOL is entered as the INVOKE would enter its own, and the INVOKE is executed
//! again when it comes back, as after the initialization of a class (11.4.2): the method of the
//! class library starts again, and gets the answers which came back, in order.

use std::cell::{Cell, RefCell};
use std::ops::Range;

use cobaltite_ir::{Area, BlockId, Invoke, Invoked, Place, Returning, Unit};
use cobaltite_runtime::objects::{Ask, Answered, Passed, Takes};
use cobaltite_runtime::{Decimal, Kind};

use super::wrong;
use crate::{Machine, Result1};

/// What a method gives back to nothing.
const NOTHING: &Returning = &Returning::Nothing;

/// [MF] The INVOKEs whose methods of the class library wait for methods written in COBOL.
#[derive(Default)]
pub(crate) struct Askings<'a> {
    waiting: Vec<Asking<'a>>,
    /// The question at which the method of the class library stopped.
    asked: RefCell<Option<Ask>>,
    /// How many of the answers of the last INVOKE the method of the class library got since the
    /// INVOKE was executed again.
    given: Cell<usize>,
}

/// An INVOKE of a method of the class library, which is executed again after each method which it
/// asked.
struct Asking<'a> {
    invoke: &'a Invoke,
    /// How many callers the INVOKE had.
    depth: usize,
    /// The questions which it asked, in order, with their answers.
    answers: Vec<(Ask, Answered)>,
    /// Storage for the parameters of the method, each of `slot` bytes, and for what it gives back,
    /// after them, at `address`.
    storage: Range<usize>,
    address: u64,
    slot: usize,
    /// What the method gives back into, as each method which was called describes it.
    kept: Vec<&'a Returning>,
    /// The question whose method was called, and what it gives back into.
    called: Option<(Ask, Option<&'a Returning>)>,
}

impl<'a> Machine<'a> {
    /// [MF] The INVOKE is executed again, after a method which its method of the class library
    /// asked came back: what it gave back is the answer, and the method of the class library gets
    /// the answers from the first again.
    pub(super) fn ask_again(&mut self, invoke: &'a Invoke) -> Result1<()> {
        let depth = self.callers.len();
        let Some(w) = self.askings.waiting.last_mut().filter(|w| std::ptr::eq(w.invoke, invoke) && w.depth == depth) else { return Ok(()) };
        if let Some((ask, returning)) = w.called.take() {
            let answered = match (ask.takes, returning) {
                (Takes::Nothing, _) => Answered::Nothing,
                (_, Some(Returning::Item(place))) if matches!(&*place.kind, Kind::Object) => {
                    let place = place.clone();
                    Answered::Object(self.object_in(&place)?)
                }
                (_, Some(Returning::Item(place))) => {
                    let range = self.range(place)?;
                    Answered::Bytes(self.memory[range].to_vec())
                }
                _ => unreachable!("a method which gives something back has an item for it"),
            };
            self.askings.waiting.last_mut().expect("an INVOKE asks").answers.push((ask, answered));
        }
        self.askings.given.set(0);
        Ok(())
    }

    /// [MF] The answer which the method of the class library got before to this question, or an
    /// error which stops it, after which [`Machine::asked`] calls the method.
    pub(super) fn answer_to(&self, invoke: &Invoke, ask: Ask) -> Result1<Answered> {
        let depth = self.callers.len();
        if let Some(w) = self.askings.waiting.last().filter(|w| std::ptr::eq(w.invoke, invoke) && w.depth == depth) {
            let i = self.askings.given.get();
            if let Some((before, answered)) = w.answers.get(i) {
                if *before != ask {
                    return wrong(format!(
                        "not supported: {} which asks {:?} of {} where it asked {:?} of {} before the method came back, as the method written in COBOL changed what the class library reads",
                        ask.by,
                        ask.message,
                        self.object_for_people(ask.receiver),
                        before.message,
                        self.object_for_people(before.receiver)
                    ));
                }
                self.askings.given.set(i + 1);
                return Ok(answered.clone());
            }
        }
        let text = format!("{} waits for {:?} of {}", ask.by, ask.message, self.object_for_people(ask.receiver));
        *self.askings.asked.borrow_mut() = Some(ask);
        wrong(text)
    }

    /// [MF] After the method of the class library of an INVOKE: if it stopped at a question, the
    /// method which it asks is entered, and the INVOKE is executed again when it comes back.
    pub(super) fn asked(&mut self, invoke: &'a Invoke, done: Result1<BlockId>) -> Result1<BlockId> {
        let asked = self.askings.asked.borrow_mut().take();
        let depth = self.callers.len();
        let is_waiting = self.askings.waiting.last().is_some_and(|w| std::ptr::eq(w.invoke, invoke) && w.depth == depth);
        let Some(ask) = asked else {
            if is_waiting {
                self.askings.waiting.pop();
            }
            return done;
        };
        if done.is_ok() {
            return wrong(format!("{} went on after it asked {:?}, which it has to wait for", ask.by, ask.message));
        }
        if !is_waiting {
            self.askings.waiting.push(Asking { invoke, depth, answers: Vec::new(), storage: 0..0, address: 0, slot: 0, kept: Vec::new(), called: None });
        }
        self.call_asked(ask, invoke)
    }

    /// [MF] Enters the method which the class library asks, with the parameters of the question.
    fn call_asked(&mut self, ask: Ask, invoke: &'a Invoke) -> Result1<BlockId> {
        let receiver = ask.receiver;
        let what = self.object_for_people(receiver);
        if self.objects[receiver].is_gone {
            return wrong(format!("{} sends {:?} to {what}, which \"finalize\" destroyed", ask.by, ask.message));
        }
        let class = self.objects[receiver].class.expect("the class library asks only objects written in COBOL");
        let classes = self.hierarchy(class)?;
        // The INVOKE is executed again after it, and asks again.
        let uninitialized = classes.iter().rev().find(|&&k| !self.initialized.contains(&k) && matches!(self.programs[k].unit, Unit::Class { initializes: true, .. }));
        if let Some(&k) = uninitialized {
            return self.initialize(k, invoke);
        }
        let is_class = self.objects[receiver].is_class;
        let Some(method) = self.method_by_name(&classes, is_class, &ask.message)? else {
            return wrong(format!("not supported: {} which sends {:?} to {what}, which has no method of it written in COBOL", ask.by, ask.message));
        };
        let program = &self.programs[method];
        let given = program.returning.as_ref().map(|g| (g.name.as_str(), g.size, matches!(&*g.kind, Kind::Object), matches!(&*g.kind, Kind::Number(_))));
        if let Some(why) = ask.misfit(&what, program.parameters.len(), given) {
            return wrong(why);
        }
        let given = program.returning.clone();
        self.check_addresses(method, ask.passed.len(), &ask.by)?;
        let reference = match &invoke.target {
            Invoked::Object(reference) => reference.size,
            _ => 4,
        };
        let longest = ask.passed.iter().map(|p| if let Passed::Bytes(b) = p { b.len() } else { 0 }).max().unwrap_or(0);
        let slot = longest.max(reference).max(given.as_ref().map_or(0, |g| g.size)).max(4);
        let size = (ask.passed.len() + 1) * slot;
        let w = self.askings.waiting.last().expect("an INVOKE asks");
        if w.storage.len() < size || w.slot < slot {
            let Some((block, address)) = self.new_storage(Decimal::new(size as i128, 0)) else {
                return wrong(format!("there is no room for the storage which {} needs to pass parameters to a method", ask.by));
            };
            let w = self.askings.waiting.last_mut().expect("an INVOKE asks");
            (w.storage, w.address, w.slot) = (block.start..block.start + size, address, slot);
        }
        let w = self.askings.waiting.last_mut().expect("an INVOKE asks");
        let (start, slot, address) = (w.storage.start, w.slot, w.address);
        let at_answer = (ask.passed.len() * slot) as u64;
        let answer = match (ask.takes, &given) {
            (Takes::Nothing, _) | (_, None) => None,
            (_, Some(given)) => Some(match w.kept.iter().find(|a| matches!(a, Returning::Item(p) if p.kind == given.kind && p.size == given.size && p.area == Area::Address(address + at_answer))) {
                Some(a) => *a,
                None => {
                    let place = Place { name: format!("what {:?} gives back to {}", ask.message, ask.by), area: Area::Address(address + at_answer), address: 0, size: given.size, kind: given.kind.clone(), subscripts: Vec::new(), cut: None, slides: None, part: None, item: None };
                    // Kept for the run, as the frames of methods refer to what they give back into.
                    let answer: &'a Returning = Box::leak(Box::new(Returning::Item(place)));
                    w.kept.push(answer);
                    answer
                }
            }),
        };
        let mut parameters: Vec<Option<Range<usize>>> = Vec::new();
        for (i, p) in ask.passed.iter().enumerate() {
            let at = start + i * slot;
            let range = match p {
                Passed::Object(o) => {
                    let range = at..at + reference;
                    self.put_object(range.clone(), *o);
                    range
                }
                Passed::Bytes(bytes) => {
                    self.memory[at..at + bytes.len()].copy_from_slice(bytes);
                    at..at + bytes.len()
                }
            };
            parameters.push(Some(range));
        }
        self.askings.waiting.last_mut().expect("an INVOKE asks").called = Some((ask, answer));
        let entry = self.enter_method(method, receiver, invoke, parameters, Vec::new(), false)?;
        self.current.returning = Some(answer.unwrap_or(NOTHING));
        self.current.again = Some(self.block);
        Ok(entry)
    }
}
