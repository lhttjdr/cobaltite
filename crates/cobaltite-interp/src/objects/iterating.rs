//! [MF] The iterator methods of the collections of the class library, which pass each element to
//! the method of a Callback (see `iterating` of the class library in cobaltite-runtime).
//!
//! The method, written in COBOL, is entered as the INVOKE of the collection would enter its own,
//! and the INVOKE is executed again when it comes back, as after the initialization of a class
//! (11.4.2): then the iteration goes on with what the method gave back.

use std::ops::Range;

use cobaltite_ir::{Area, BlockId, Invoke, Invoked, Place, Returning, Unit};
use cobaltite_runtime::objects::{quit_elsewhere_refused, Answer, Answered, Iteration, IteratorCall, Library, Passed};
use cobaltite_runtime::{Decimal, Kind};

use super::{wrong, Call};
use crate::{Machine, Result1};

/// What the method of a Callback gives back to nothing: that of "do" has no RETURNING (opfwcl).
const NOTHING: &Returning = &Returning::Nothing;

/// [MF] The iterations which wait for methods written in COBOL.
#[derive(Default)]
pub(crate) struct Iterations<'a> {
    waiting: Vec<Iterating<'a>>,
}

/// An iteration, and the INVOKE of it, which is executed again after a method of its Callback.
struct Iterating<'a> {
    invoke: &'a Invoke,
    /// How many callers the INVOKE had.
    depth: usize,
    iteration: Iteration,
    /// Storage for what the method gets after the parameters which "new" of the Callback
    /// stored, each of `slot` bytes, and for what it gives back, after them.
    storage: Range<usize>,
    /// The address of the storage, which the item of what the method gives back has.
    address: u64,
    slot: usize,
    /// What the method gives back into, as each method which was called describes it.
    answers: Vec<&'a Returning>,
    /// What the method which was called gives back, and how the iteration takes it; `None`
    /// until a method is called, and after the INVOKE was executed again for the initialization
    /// of a class.
    called: Option<(Answer, Option<&'a Returning>)>,
    /// What the method which came back gave back, for the next call.
    answered: Option<Answered>,
}

impl<'a> Machine<'a> {
    /// [MF] Starts an iteration over a collection, which the INVOKE sent an iterator method.
    pub(super) fn iterate(&mut self, invoke: &'a Invoke, iteration: Iteration) -> Result1<BlockId> {
        let Invoked::Object(reference) = &invoke.target else { unreachable!("a message to an object") };
        // Room for two object references, the index of "keysAndDatado", or two elements of data.
        let size = match &self.objects[iteration.collection].library {
            Some(Library::Array { values: Some(t), .. } | Library::Ordered { values: Some(t), .. } | Library::Bag { values: Some(t), .. } | Library::Set { values: Some(t), .. }) => t.size,
            _ => 0,
        };
        let slot = size.max(reference.size).max(4);
        let Some((block, address)) = self.new_storage(Decimal::new(3 * slot as i128, 0)) else {
            return wrong("there is no room for the storage which an iterator method needs to pass elements to a method".into());
        };
        let storage = block.start..block.start + 3 * slot;
        self.iterations.waiting.push(Iterating { invoke, depth: self.callers.len(), iteration, storage, address, slot, answers: Vec::new(), called: None, answered: None });
        self.go_on_iterating()
    }

    /// [MF] Where the INVOKE goes on, if it is that of an iteration which waits for a method
    /// which has come back.
    pub(super) fn iterate_again(&mut self, invoke: &'a Invoke) -> Result1<Option<BlockId>> {
        let depth = self.callers.len();
        let Some(w) = self.iterations.waiting.last_mut().filter(|w| std::ptr::eq(w.invoke, invoke) && w.depth == depth) else { return Ok(None) };
        if let Some((answer, returning)) = w.called.take() {
            let at = w.storage.start + 2 * w.slot;
            let answered = match (answer, returning) {
                (Answer::Nothing, _) => Answered::Nothing,
                (_, Some(Returning::Item(place))) if matches!(&*place.kind, Kind::Object) => {
                    let place = place.clone();
                    Answered::Object(self.object_in(&place)?)
                }
                (_, Some(Returning::Item(place))) => Answered::Bytes(self.memory[at..at + place.size].to_vec()),
                _ => unreachable!("a method which gives something back has an item for it"),
            };
            self.iterations.waiting.last_mut().expect("an iteration waits").answered = Some(answered);
        }
        self.go_on_iterating().map(Some)
    }

    /// [MF] Calls the method of the Callback of the last iteration for the next element, or
    /// gives back what the iterator method gives back when none is left.
    fn go_on_iterating(&mut self) -> Result1<BlockId> {
        let w = self.iterations.waiting.last().expect("an iteration waits");
        let invoke = w.invoke;
        let receiver = w.iteration.receiver;
        if self.objects[receiver].is_gone {
            return wrong("an iterator method sends to the receiver of its Callback, which \"finalize\" destroyed".into());
        }
        let class = self.objects[receiver].class.expect("objects of Micro Focus have a class");
        let classes = self.hierarchy(class)?;
        // The INVOKE is executed again after it, and goes on.
        let uninitialized = classes.iter().rev().find(|&&k| !self.initialized.contains(&k) && matches!(self.programs[k].unit, Unit::Class { initializes: true, .. }));
        if let Some(&k) = uninitialized {
            return self.initialize(k, invoke);
        }
        // Out of the stack while the class library reads the objects.
        let mut w = self.iterations.waiting.pop().expect("an iteration waits");
        let answered = w.answered.take();
        let next = w.iteration.next(&mut Call { m: self, invoke }, answered);
        self.iterations.waiting.push(w);
        let Some(call) = next? else {
            let w = self.iterations.waiting.pop().expect("an iteration waits");
            w.iteration.finish(&mut Call { m: self, invoke })?;
            return Ok(invoke.then);
        };
        self.call_iterator_method(call, receiver, &classes, invoke)
    }

    /// [MF] Enters the method of the Callback with what the iteration passes to it.
    fn call_iterator_method(&mut self, call: IteratorCall, receiver: usize, classes: &[usize], invoke: &'a Invoke) -> Result1<BlockId> {
        let is_class = self.objects[receiver].is_class;
        let what = self.object_for_people(receiver);
        let w = self.iterations.waiting.last().expect("an iteration waits");
        let name = w.iteration.name.clone();
        let Some(method) = self.method_by_name(classes, is_class, &call.message)? else {
            return wrong(format!("not supported: {name:?} with a Callback for {:?}, which {what} has no method of its own for: only methods written in COBOL are executed from a Callback", call.message));
        };
        let program = &self.programs[method];
        let given = program.returning.as_ref().map(|g| (g.name.as_str(), g.size, matches!(&*g.kind, Kind::Object), matches!(&*g.kind, Kind::Number(_))));
        if let Some(why) = w.iteration.misfit(&call, &what, program.parameters.len(), given) {
            return wrong(why);
        }
        self.check_addresses(method, call.stored.len() + call.passed.len(), "a Callback")?;
        let (start, slot, address) = (w.storage.start, w.slot, w.address);
        let answer = match (call.answer, &program.returning) {
            (Answer::Nothing, _) | (_, None) => None,
            (_, Some(given)) => {
                let w = self.iterations.waiting.last_mut().expect("an iteration waits");
                Some(match w.answers.iter().find(|a| matches!(a, Returning::Item(p) if p.kind == given.kind && p.size == given.size)) {
                    Some(a) => *a,
                    None => {
                        let place = Place { name: format!("what {:?} gives back to {name:?}", call.message), area: Area::Address(address + 2 * slot as u64), address: 0, size: given.size, kind: given.kind.clone(), subscripts: Vec::new(), cut: None, slides: None, part: None, item: None };
                        // Kept for the run, as the frames of methods refer to what they give back into.
                        let answer: &'a Returning = Box::leak(Box::new(Returning::Item(place)));
                        w.answers.push(answer);
                        answer
                    }
                })
            }
        };
        let mut parameters: Vec<Option<Range<usize>>> = call.stored.iter().cloned().map(Some).collect();
        for (i, p) in call.passed.iter().enumerate() {
            let at = start + i * slot;
            let range = match p {
                Passed::Object(o) => {
                    let Invoked::Object(reference) = &invoke.target else { unreachable!("a message to an object") };
                    let range = at..at + reference.size;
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
        let w = self.iterations.waiting.last_mut().expect("an iteration waits");
        w.called = Some((call.answer, answer));
        let entry = self.enter_method(method, receiver, invoke, parameters, Vec::new(), false)?;
        self.current.returning = Some(answer.unwrap_or(NOTHING));
        self.current.again = Some(self.block);
        Ok(entry)
    }

    /// [MF] "quitIteration" of a collection: the last iteration, if it is over this one, passes
    /// no more elements (see `quits_iteration` of the class library in cobaltite-runtime).
    pub(super) fn quit_iteration(&mut self, collection: usize) -> Result1<()> {
        match self.iterations.waiting.last_mut() {
            Some(w) if w.iteration.collection == collection => w.iteration.quit = true,
            Some(_) => return wrong(quit_elsewhere_refused()),
            None => {}
        }
        Ok(())
    }
}
