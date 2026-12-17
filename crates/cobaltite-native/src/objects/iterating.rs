//! [MF] The iterator methods of the collections of the class library in a compiled program, as
//! the interpreter's `objects/iterating.rs` (see `iterating` of the class library in
//! cobaltite-runtime): each element is passed to the method of a Callback.
//!
//! To call the method, [`cbl_invoke`](super::cbl_invoke) gives [`ITERATE_CALL`] times the number
//! of programs plus the method, which the program calls with the addresses which
//! [`cbl_left_arguments`](super::cbl_left_arguments) gives; it gives the bytes of what the
//! method gives back to [`cbl_iterate_answer`] and executes the INVOKE again, which goes on with
//! the next element.

use cobaltite_runtime::objects::{quit_elsewhere_refused, wrong, Answer, Answered, Iteration, IteratorCall, Library, Passed};

use super::{put, Call, Given, DONE};
use crate::meta::UnitMeta;
use crate::Ctx;

/// The program calls method `id - ITERATE_CALL * N`, of N programs, with the addresses which
/// `cbl_left_arguments` gives, gives what it gives back to [`cbl_iterate_answer`], and executes
/// the INVOKE again.
pub const ITERATE_CALL: usize = 7;

type Done = Result<i32, String>;

/// An iteration which waits for the method of its Callback.
pub(super) struct Iterating {
    /// How many callers the INVOKE had.
    depth: usize,
    iteration: Iteration,
    /// What the method gets after the parameters which "new" of the Callback stored, each of
    /// `slot` bytes.
    parameters: Box<[u8]>,
    slot: usize,
    /// The size of the object reference of the INVOKE, which the method gets for an element.
    size: usize,
    /// The INVOKE is to be executed again, after a method or the PROCEDURE DIVISION of a class.
    is_waiting: bool,
    /// How the iteration takes what the method which was called gives back.
    called: Option<Answer>,
    /// The bytes which the method gave back.
    bytes: Option<Vec<u8>>,
    /// What it gave back, for the next call.
    answered: Option<Answered>,
}

impl Ctx {
    /// Starts an iteration over a collection, which an INVOKE with an object reference of `size`
    /// bytes sent an iterator method.
    pub(super) fn iterate(&mut self, program: usize, size: u64, iteration: Iteration, given: &Given) -> Done {
        let size = size as usize;
        let data = match &self.objects.all[iteration.collection].library {
            Some(Library::Array { values: Some(t), .. } | Library::Ordered { values: Some(t), .. } | Library::Bag { values: Some(t), .. } | Library::Set { values: Some(t), .. }) => t.size,
            _ => 0,
        };
        let slot = data.max(size).max(4);
        let depth = self.callers.len();
        self.objects.iterations.push(Iterating { depth, iteration, parameters: vec![0; 2 * slot].into(), slot, size, is_waiting: false, called: None, bytes: None, answered: None });
        self.go_on_iterating(program, given)
    }

    /// Whether this INVOKE is that of the last iteration, executed again after a method came
    /// back: then where it goes on.
    pub(super) fn iterate_again(&mut self, program: usize, given: &Given) -> Option<i32> {
        let depth = self.callers.len();
        let w = self.objects.iterations.last_mut().filter(|w| w.is_waiting && w.depth == depth)?;
        w.is_waiting = false;
        if let Some(answer) = w.called.take() {
            let bytes = w.bytes.take();
            w.answered = Some(match (answer, bytes) {
                (Answer::Nothing, _) => Answered::Nothing,
                (Answer::Element, Some(b)) if w.iteration.values().is_none() => {
                    let n = b.iter().fold(0u64, |n, x| n << 8 | *x as u64);
                    match usize::try_from(n) {
                        Ok(0) => Answered::Object(None),
                        Ok(n) if n <= self.objects.all.len() => Answered::Object(Some(n - 1)),
                        _ => self.fail("the method of a Callback gave back an object reference which does not refer to an object"),
                    }
                }
                (_, Some(b)) => Answered::Bytes(b),
                (_, None) => unreachable!("the method gave back its answer"),
            });
        }
        Some(self.go_on_iterating(program, given).unwrap_or_else(|text| self.fail(&text)))
    }

    /// Calls the method of the Callback of the last iteration for the next element, or gives
    /// back what the iterator method gives back when none is left.
    fn go_on_iterating(&mut self, program: usize, given: &Given) -> Done {
        let receiver = self.objects.iterations.last().expect("an iteration waits").iteration.receiver;
        if self.objects.all[receiver].is_gone {
            return wrong("an iterator method sends to the receiver of its Callback, which \"finalize\" destroyed".into());
        }
        let class = self.objects.all[receiver].class.expect("objects of Micro Focus have a class");
        let classes = self.hierarchy_of(class)?;
        // The INVOKE is executed again after it, and goes on.
        let uninitialized = classes.iter().rev().find(|&&k| !self.objects.initialized.contains(&k) && matches!(self.unit(k), UnitMeta::Class { initializes: true, .. }));
        if let Some(&k) = uninitialized {
            self.objects.initialized.push(k);
            self.load(k);
            self.objects.iterations.last_mut().expect("an iteration waits").is_waiting = true;
            return Ok((2 * self.meta.programs.len() + k) as i32);
        }
        // Out of the stack while the class library reads the objects.
        let mut w = self.objects.iterations.pop().expect("an iteration waits");
        let answered = w.answered.take();
        let next = w.iteration.next(&mut Call { ctx: self, program, given }, answered);
        self.objects.iterations.push(w);
        let Some(call) = next? else {
            let w = self.objects.iterations.pop().expect("an iteration waits");
            w.iteration.finish(&mut Call { ctx: self, program, given })?;
            return Ok(DONE);
        };
        self.call_iterator_method(call, receiver, &classes)
    }

    /// Gives the program the method of the Callback to call, with what the iteration passes.
    fn call_iterator_method(&mut self, call: IteratorCall, receiver: usize, classes: &[usize]) -> Done {
        let is_class = self.objects.all[receiver].is_class;
        let what = self.object_for_people(receiver);
        let name = self.objects.iterations.last().expect("an iteration waits").iteration.name.clone();
        let Some(method) = self.method_named(classes, is_class, &call.message)? else {
            return wrong(format!("not supported: {name:?} with a Callback for {:?}, which {what} has no method of its own for: only methods written in COBOL are executed from a Callback", call.message));
        };
        let count = self.meta.programs[method].parameters.len();
        let UnitMeta::Method { given, gives_object, .. } = self.unit(method).clone() else { unreachable!("it is a method") };
        let given = given.as_ref().map(|(n, size, is_number)| (n.as_str(), *size as usize, gives_object, *is_number));
        let w = self.objects.iterations.last().expect("an iteration waits");
        if let Some(why) = w.iteration.misfit(&call, &what, count, given) {
            return wrong(why);
        }
        self.check_addresses(method, call.stored.len() + call.passed.len(), "a Callback")?;
        let w = self.objects.iterations.last_mut().expect("an iteration waits");
        let mut parameters = call.stored.clone();
        for (i, p) in call.passed.iter().enumerate() {
            let at = w.parameters[i * w.slot..].as_mut_ptr();
            let len = match p {
                Passed::Object(o) => {
                    put(at, w.size as u64, *o);
                    w.size
                }
                Passed::Bytes(bytes) => {
                    // SAFETY: a slot is as long as the data of an element and the index.
                    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), at, bytes.len()) };
                    bytes.len()
                }
            };
            parameters.push(at as usize..at as usize + len);
        }
        w.called = Some(call.answer);
        w.bytes = None;
        w.is_waiting = true;
        self.objects.left = parameters;
        self.push_method(method, receiver);
        Ok((ITERATE_CALL * self.meta.programs.len() + method) as i32)
    }

    /// "quitIteration" of a collection: the last iteration, if it is over this one, passes no
    /// more elements, as in the interpreter.
    pub(super) fn quit_iteration(&mut self, collection: usize) -> Done {
        match self.objects.iterations.last_mut() {
            Some(w) if w.iteration.collection == collection => w.iteration.quit = true,
            Some(_) => return wrong(quit_elsewhere_refused()),
            None => {}
        }
        Ok(DONE)
    }
}

/// What the method of a Callback which an iteration called gave back: the bytes of the item after
/// its RETURNING, see [`ITERATE_CALL`].
#[no_mangle]
pub unsafe extern "C" fn cbl_iterate_answer(ctx: &mut Ctx, answer: *const u8, len: u64) {
    let bytes = crate::bytes(answer, len).to_vec();
    ctx.objects.iterations.last_mut().expect("an iteration waits").bytes = Some(bytes);
}
