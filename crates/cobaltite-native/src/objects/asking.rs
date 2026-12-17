//! [MF] Messages which the class library sends to objects whose methods are written in COBOL, in
//! a compiled program, as the interpreter's `objects/asking.rs` (see `asking` of the class library
//! in cobaltite-runtime).
//!
//! To call the method, [`cbl_invoke`](super::cbl_invoke) gives [`ASK_CALL`] times the number of
//! programs plus the method, which the program calls with the addresses which
//! [`cbl_left_arguments`](super::cbl_left_arguments) gives; it gives the bytes of what the method
//! gives back to [`cbl_ask_answer`] and executes the INVOKE again, whose method of the class
//! library starts again with one more answer.

use std::cell::{Cell, RefCell};

use cobaltite_runtime::objects::{wrong, Answered, Ask, Passed, Takes};

use super::put;
use crate::meta::UnitMeta;
use crate::Ctx;

/// The program calls method `id - ASK_CALL * N`, of N programs, with the addresses which
/// `cbl_left_arguments` gives, gives what it gives back to [`cbl_ask_answer`], and executes the
/// INVOKE again.
pub const ASK_CALL: usize = 8;

/// [MF] The INVOKEs whose methods of the class library wait for methods written in COBOL.
#[derive(Default)]
pub(super) struct Askings {
    waiting: Vec<Asking>,
    /// The question at which the method of the class library stopped.
    asked: RefCell<Option<Ask>>,
    /// How many of the answers of the last INVOKE the method of the class library got since the
    /// INVOKE was executed again.
    given: Cell<usize>,
}

/// An INVOKE of a method of the class library, which is executed again after each method which it
/// asked.
struct Asking {
    /// How many callers the INVOKE had.
    depth: usize,
    /// The questions which it asked, in order, with their answers.
    answers: Vec<(Ask, Answered)>,
    /// The parameters of the method, each of `slot` bytes.
    parameters: Box<[u8]>,
    slot: usize,
    /// The INVOKE is to be executed again, after a method or the PROCEDURE DIVISION of a class.
    is_waiting: bool,
    /// The question whose method was called, and the bytes which it gave back.
    called: Option<Ask>,
    bytes: Option<Vec<u8>>,
}

impl Ctx {
    /// [MF] Whether this INVOKE is executed again after a method which its method of the class
    /// library asked came back: then what it gave back is the answer, and the method of the class
    /// library gets the answers from the first again.
    pub(super) fn ask_again(&mut self) {
        let depth = self.callers.len();
        let Some(w) = self.objects.askings.waiting.last_mut().filter(|w| w.is_waiting && w.depth == depth) else { return };
        w.is_waiting = false;
        if let Some(ask) = w.called.take() {
            let bytes = w.bytes.take();
            let answered = match (ask.takes, bytes) {
                (Takes::Nothing, _) => Answered::Nothing,
                (Takes::Object, Some(b)) => {
                    let n = b.iter().fold(0u64, |n, x| n << 8 | *x as u64);
                    match usize::try_from(n) {
                        Ok(0) => Answered::Object(None),
                        Ok(n) if n <= self.objects.all.len() => Answered::Object(Some(n - 1)),
                        _ => self.fail(&format!("{:?} gave back to {} an object reference which does not refer to an object", ask.message, ask.by)),
                    }
                }
                (_, Some(b)) => Answered::Bytes(b),
                (_, None) => unreachable!("the method gave back its answer"),
            };
            self.objects.askings.waiting.last_mut().expect("an INVOKE asks").answers.push((ask, answered));
        }
        self.objects.askings.given.set(0);
    }

    /// [MF] The answer which the method of the class library got before to this question, or an
    /// error which stops it, after which [`Ctx::asked`] gives the method to call.
    pub(super) fn answer_to(&self, ask: Ask) -> Result<Answered, String> {
        let depth = self.callers.len();
        let askings = &self.objects.askings;
        if let Some(w) = askings.waiting.last().filter(|w| w.depth == depth) {
            let i = askings.given.get();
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
                askings.given.set(i + 1);
                return Ok(answered.clone());
            }
        }
        let text = format!("{} waits for {:?} of {}", ask.by, ask.message, self.object_for_people(ask.receiver));
        *askings.asked.borrow_mut() = Some(ask);
        wrong(text)
    }

    /// [MF] After the method of the class library of an INVOKE with an object reference of `size`
    /// bytes, whose method `name` it was: if it stopped at a question, the method which it asks,
    /// for the program to call; otherwise what it did.
    pub(super) fn asked(&mut self, done: Result<i32, String>, size: u64, name: &str) -> Result<i32, String> {
        let asked = self.objects.askings.asked.borrow_mut().take();
        let depth = self.callers.len();
        let is_waiting = self.objects.askings.waiting.last().is_some_and(|w| w.depth == depth && w.called.is_none() && !w.is_waiting);
        let Some(ask) = asked else {
            if is_waiting {
                self.objects.askings.waiting.pop();
            }
            return done;
        };
        if done.is_ok() {
            return wrong(format!("{} went on after it asked {:?}, which it has to wait for", ask.by, ask.message));
        }
        if !cobaltite_runtime::objects::ASKING.iter().any(|m| m.eq_ignore_ascii_case(name)) {
            return wrong(format!("{name:?}, which is not one of ASKING, asks {:?} of {}", ask.message, self.object_for_people(ask.receiver)));
        }
        if !is_waiting {
            self.objects.askings.waiting.push(Asking { depth, answers: Vec::new(), parameters: Box::new([]), slot: 0, is_waiting: false, called: None, bytes: None });
        }
        self.call_asked(ask, size as usize)
    }

    /// Gives the program the method which the class library asks, with the parameters of the
    /// question.
    fn call_asked(&mut self, ask: Ask, reference: usize) -> Result<i32, String> {
        let receiver = ask.receiver;
        let what = self.object_for_people(receiver);
        if self.objects.all[receiver].is_gone {
            return wrong(format!("{} sends {:?} to {what}, which \"finalize\" destroyed", ask.by, ask.message));
        }
        let class = self.objects.all[receiver].class.expect("the class library asks only objects written in COBOL");
        let classes = self.hierarchy_of(class)?;
        // The INVOKE is executed again after it, and asks again.
        let uninitialized = classes.iter().rev().find(|&&k| !self.objects.initialized.contains(&k) && matches!(self.unit(k), UnitMeta::Class { initializes: true, .. }));
        if let Some(&k) = uninitialized {
            self.objects.initialized.push(k);
            self.load(k);
            self.objects.askings.waiting.last_mut().expect("an INVOKE asks").is_waiting = true;
            return Ok((2 * self.meta.programs.len() + k) as i32);
        }
        let is_class = self.objects.all[receiver].is_class;
        let Some(method) = self.method_named(&classes, is_class, &ask.message)? else {
            return wrong(format!("not supported: {} which sends {:?} to {what}, which has no method of it written in COBOL", ask.by, ask.message));
        };
        let count = self.meta.programs[method].parameters.len();
        let UnitMeta::Method { given, gives_object, .. } = self.unit(method).clone() else { unreachable!("it is a method") };
        let fit = given.as_ref().map(|(n, size, is_number)| (n.as_str(), *size as usize, gives_object, *is_number));
        if let Some(why) = ask.misfit(&what, count, fit) {
            return wrong(why);
        }
        self.check_addresses(method, ask.passed.len(), &ask.by)?;
        let longest = ask.passed.iter().map(|p| if let Passed::Bytes(b) = p { b.len() } else { 0 }).max().unwrap_or(0);
        let slot = longest.max(reference).max(4);
        let w = self.objects.askings.waiting.last_mut().expect("an INVOKE asks");
        // A new place for each call, as the last one may still be where a method keeps an address.
        w.parameters = vec![0; ask.passed.len().max(1) * slot].into();
        w.slot = slot;
        let mut parameters = Vec::new();
        for (i, p) in ask.passed.iter().enumerate() {
            let at = w.parameters[i * slot..].as_mut_ptr();
            let len = match p {
                Passed::Object(o) => {
                    put(at, reference as u64, *o);
                    reference
                }
                Passed::Bytes(bytes) => {
                    // SAFETY: a slot is as long as the longest parameter.
                    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), at, bytes.len()) };
                    bytes.len()
                }
            };
            parameters.push(at as usize..at as usize + len);
        }
        w.called = Some(ask);
        w.bytes = None;
        w.is_waiting = true;
        self.objects.left = parameters;
        self.push_method(method, receiver);
        Ok((ASK_CALL * self.meta.programs.len() + method) as i32)
    }
}

/// What the method which the class library asked gave back: the bytes of the item after its
/// RETURNING, see [`ASK_CALL`].
///
/// # Safety
///
/// `answer` points at `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn cbl_ask_answer(ctx: &mut Ctx, answer: *const u8, len: u64) {
    let bytes = crate::bytes(answer, len).to_vec();
    ctx.objects.askings.waiting.last_mut().expect("an INVOKE asks").bytes = Some(bytes);
}
