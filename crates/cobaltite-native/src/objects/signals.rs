//! [MF] The component framework of Base in a compiled program, as the interpreter's
//! `to_component`, with `components` of cobaltite-runtime: "signal" invokes the methods of the
//! input components one after the other. For each, [`cbl_invoke`](super::cbl_invoke) gives
//! [`SIGNAL_CALL`] times the number of programs plus the method, which the program calls with the
//! addresses which [`cbl_left_arguments`](super::cbl_left_arguments) gives, and then executes the
//! INVOKE of "signal" again, which goes on with the next.

use std::collections::VecDeque;

use cobaltite_runtime::components::{check_delivery, to_component, Delivery, Done as Answer};
use cobaltite_runtime::objects::wrong;

use super::{Arg, Given, DONE};
use crate::meta::UnitMeta;
use crate::Ctx;

/// The program calls method `id - SIGNAL_CALL * N`, of N programs, with the addresses which
/// `cbl_left_arguments` gives, and executes the INVOKE again.
pub const SIGNAL_CALL: usize = 5;

type Done = Result<i32, String>;

/// A signal which is being sent, by the INVOKE of "signal" at this number of callers.
pub(super) struct Signalling {
    depth: usize,
    waiting: VecDeque<Delivery>,
    is_waiting: bool,
}

impl Ctx {
    /// A message of the component framework, as the interpreter's `to_component`.
    pub(super) fn to_component(&mut self, program: usize, method: &str, object: usize, arguments: &[Arg], given: &Given) -> Done {
        let depth = self.callers.len();
        let is_going_on = method == "signal" && self.objects.signalling.last().is_some_and(|s| s.depth == depth && s.is_waiting);
        if !is_going_on {
            let mut components = std::mem::take(&mut self.objects.components);
            let done = to_component(&mut components, &*self, object, method, arguments, !given.ptr.is_null());
            self.objects.components = components;
            match done? {
                Answer::Nothing => return Ok(DONE),
                Answer::Boolean(b) => {
                    self.give_boolean(program, method, given, b, "PIC 99 COMP-5");
                    return Ok(DONE);
                }
                Answer::Deliver(d) => self.objects.signalling.push(Signalling { depth, waiting: d.into(), is_waiting: false }),
            }
        }
        let s = self.objects.signalling.last_mut().expect("a signal is being sent");
        s.is_waiting = false;
        let Some(d) = s.waiting.pop_front() else {
            self.objects.signalling.pop();
            return Ok(DONE);
        };
        let class = self.objects.all[d.receiver].class.expect("components are objects of classes written in COBOL");
        let classes = self.hierarchy_of(class)?;
        // As INVOKE does, the class is initialized first, and then the INVOKE executed again.
        let uninitialized = classes.iter().rev().find(|&&k| !self.objects.initialized.contains(&k) && matches!(self.unit(k), UnitMeta::Class { initializes: true, .. }));
        if let Some(&k) = uninitialized {
            let s = self.objects.signalling.last_mut().expect("a signal is being sent");
            s.waiting.push_front(d);
            s.is_waiting = true;
            self.objects.initialized.push(k);
            self.load(k);
            return Ok((2 * self.meta.programs.len() + k) as i32);
        }
        let is_class = self.objects.all[d.receiver].is_class;
        let Some(m) = self.method_named(&classes, is_class, &d.method)? else {
            let what = if is_class { "the class object of" } else { "an object of" };
            return wrong(format!("not supported: the signal to {:?}, which {what} {} has no method of its own for, as no page tells whether it is then sent \"doesNotUnderstand\"", d.method, self.class_name(class)));
        };
        check_delivery(&d, self.meta.programs[m].parameters.len(), &d.method)?;
        if let UnitMeta::Method { returns: true, .. } = self.unit(m) {
            return wrong(format!("not supported: the signal to the method {:?}, which has RETURNING, as no page tells what becomes of what it gives back", d.method));
        }
        let parameters = match d.with_data {
            true => vec![self.address_of("a signal", "signal", &arguments[1])?],
            false => Vec::new(),
        };
        self.check_addresses(m, parameters.len(), "a signal")?;
        self.objects.signalling.last_mut().expect("a signal is being sent").is_waiting = true;
        self.objects.left = parameters;
        self.push_method(m, d.receiver);
        Ok((SIGNAL_CALL * self.meta.programs.len() + m) as i32)
    }
}
