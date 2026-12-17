//! [MF] "removeFirstandFinalize" and "removeLastandFinalize" of an OrderedCollection or a
//! SortedCollection in a compiled program, as the interpreter's `finalize_elements`: the
//! collection sends "finalize" to each element which it removed, as dynarray.cbl of Personal
//! COBOL for Windows 1.1 does (see `Left::Finalize` of the class library in cobaltite-runtime).
//!
//! For a method "finalize" written in COBOL, [`cbl_invoke`](super::cbl_invoke) gives
//! [`FINALIZE_CALL`] times the number of programs plus the method, which the program calls
//! without arguments; then it executes the INVOKE again, which goes on with the next element.

use std::collections::VecDeque;

use cobaltite_runtime::objects::{self as library, wrong};

use super::{Given, DONE, TO_OBJECT};
use crate::meta::UnitMeta;
use crate::Ctx;

/// The program calls method `id - FINALIZE_CALL * N`, of N programs, without arguments, and
/// executes the INVOKE again.
pub const FINALIZE_CALL: usize = 5;

/// A collection which sends "finalize" to the elements which it removed.
pub(super) struct Finalizing {
    /// How many callers the INVOKE had.
    depth: usize,
    pub(super) collection: usize,
    waiting: VecDeque<usize>,
    /// The INVOKE is to be executed again, after a method "finalize".
    is_waiting: bool,
}

impl Ctx {
    /// Sends "finalize" to the elements which "removeFirstandFinalize" or
    /// "removeLastandFinalize" of `collection` removed.
    pub(super) fn finalize_elements(&mut self, program: usize, collection: usize, elements: Vec<usize>, given: &Given) -> Result<i32, String> {
        let depth = self.callers.len();
        self.objects.finalizings.push(Finalizing { depth, collection, waiting: elements.into(), is_waiting: false });
        self.go_on_finalizing(program, given)
    }

    /// Whether this INVOKE is that of the last collection which sends "finalize" to its
    /// elements, executed again after a method came back: then where it goes on.
    pub(super) fn finalize_again(&mut self, program: usize, given: &Given) -> Option<i32> {
        let depth = self.callers.len();
        let f = self.objects.finalizings.last_mut().filter(|f| f.is_waiting && f.depth == depth)?;
        f.is_waiting = false;
        Some(self.go_on_finalizing(program, given).unwrap_or_else(|text| self.fail(&text)))
    }

    /// "finalize" to the elements which wait for it, until one has a method of it written in
    /// COBOL or none is left.
    fn go_on_finalizing(&mut self, program: usize, given: &Given) -> Result<i32, String> {
        loop {
            let f = self.objects.finalizings.last_mut().expect("elements wait for \"finalize\"");
            let Some(e) = f.waiting.pop_front() else {
                self.objects.finalizings.pop();
                return Ok(DONE);
            };
            let what = self.object_for_people(e);
            if self.objects.all[e].is_gone {
                return wrong(format!("a collection sends \"finalize\" to {what}, an element which it removed, which \"finalize\" destroyed (dynarray.cbl of Personal COBOL 1.1)"));
            }
            if self.objects.all[e].is_class {
                return wrong(library::finalize_class_refused(&what));
            }
            if self.objects.all[e].library.is_some() {
                // Destroyed, as by "finalize" of Base, see the interpreter's `go_on_finalizing`.
                library::Make::finalize(self, e);
                continue;
            }
            let class = self.objects.all[e].class.expect("objects of Micro Focus have a class");
            let classes = self.hierarchy(class);
            let Some(method) = self.method_by_name(&classes, false, "finalize") else {
                if !self.has_base(class) {
                    // SAFETY: no address is read for a message which the object does not understand.
                    unsafe { self.dispatch(program, e, classes, (TO_OBJECT, std::ptr::null(), 0, 0), "finalize", &[], given, &[]) };
                    unreachable!("an object which does not inherit from Base does not understand \"finalize\"");
                }
                // That of Base, as `of_library` has it.
                self.objects.all[e].is_gone = true;
                self.objects.dependents.forget(e);
                continue;
            };
            if let UnitMeta::Method { has_parameters: true, .. } = self.unit(method) {
                return wrong(format!("the method \"finalize\" of {what} has parameters, but a collection sends it without arguments to an element which it removed (dynarray.cbl of Personal COBOL 1.1)"));
            }
            self.objects.finalizings.last_mut().expect("elements wait for \"finalize\"").is_waiting = true;
            self.push_method(method, e);
            return Ok((FINALIZE_CALL * self.meta.programs.len() + method) as i32);
        }
    }
}
