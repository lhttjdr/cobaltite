//! [MF] SortedCollection of the class library in a compiled program, as the interpreter's
//! `objects/sorted.rs`, with the same messages: "The default sort method of a SortedCollection
//! instance sends the "lessThanOrEqual" message" to its elements of objects, and the method of
//! "setSortMethod" gets two elements and gives back 1 if the first comes first, 0 if not, in
//! "pic x comp-5" (opfwcl, rhclex05). Which elements are compared, in which order, and where
//! equal elements go, srtdclln.cbl of Personal COBOL for Windows 1.1 settles, by [`Sorter`].
//!
//! To ask a method written in COBOL, [`cbl_invoke`](super::cbl_invoke) gives [`SORT_CALL`] times
//! the number of programs plus the method, which the program calls with the two object
//! references which [`cbl_left_arguments`](super::cbl_left_arguments) gives; it gives the answer
//! to [`cbl_sort_answer`] and executes the INVOKE again, which goes on with the sort.

use cobaltite_runtime::objects::{characters_come_first, decide, element_in, members_for_set, raised, to_ordered, value_comes_first, wrong, Host, Library, Make, Objects, SortStep, Sorted, Sorter, ORDER_KEPT};

use super::{put, Arg, Call, Given, DONE};
use crate::meta::UnitMeta;
use crate::Ctx;

/// The program calls method `id - SORT_CALL * N`, of N programs, with the addresses which
/// `cbl_left_arguments` gives, gives what it gives back to [`cbl_sort_answer`], and executes the
/// INVOKE again.
pub const SORT_CALL: usize = 4;

type Done = Result<i32, String>;

/// A sort of a SortedCollection.
pub(super) struct Sorting {
    /// How many callers the INVOKE had.
    depth: usize,
    collection: usize,
    method: Option<(usize, String)>,
    sorter: Sorter,
    /// The two elements which the sort method is asked about, till it answers.
    question: Option<(usize, usize)>,
    /// A method was called, which gives its answer to [`cbl_sort_answer`].
    is_asked: bool,
    /// The INVOKE is to be executed again, after a method or the PROCEDURE DIVISION of a class.
    is_waiting: bool,
    /// The two object references which the method gets, of the size of the reference of the
    /// INVOKE, and what it gave back.
    parameters: Box<[u8]>,
    size: usize,
    answer: Option<i64>,
}

impl Ctx {
    /// A message to a SortedCollection, which "provides the same methods for accessing
    /// elements as an OrderedCollection" (clsrtd00). `size` is that of the object reference of
    /// the INVOKE.
    pub(super) fn to_sorted(&mut self, program: usize, object: usize, size: u64, arguments: &[Arg], name: &str, given: &Given) -> Done {
        let Some(Library::Ordered { mut elements, capacity, values, sorted: Some(mut sorted) }) = self.objects.all[object].library.clone() else { unreachable!("it is a SortedCollection") };
        let which = "a SortedCollection";
        let is = |m: &str| name.eq_ignore_ascii_case(m);
        if self.objects.sortings.iter().any(|s| s.collection == object) {
            return wrong(format!("not supported: {name:?} of a SortedCollection while it sorts its elements, as no page tells which elements it has then"));
        }
        // "As soon as you have finished adding elements you should invoke the resort method.
        // Invoking any other methods on the collection without doing the resort has undefined
        // behavior" (clsrtd03).
        if sorted.is_unsorted && !(is("addNoSort") || is("reSort") || is("finalize")) {
            return wrong(decide("UOO001", Objects::unspecified(&*self), format!("{name:?} of a SortedCollection after \"addNoSort\" and before \"reSort\": \"Invoking any other methods on the collection without doing the resort has undefined behavior\" (clsrtd03)")));
        }
        let given_name = (!given.ptr.is_null()).then(|| self.text(given.name).to_string());
        let nothing_back = |m: &str| -> Result<(), String> {
            match &given_name {
                Some(to) => wrong(format!("the method {m:?} gives nothing back, but INVOKE has {to} after RETURNING")),
                None => Ok(()),
            }
        };
        let store = |this: &mut Self, elements: Vec<usize>, sorted: Sorted| {
            this.objects.all[object].library = Some(Library::Ordered { elements, capacity, values, sorted: Some(sorted) });
        };
        if is("add") {
            // "Store anElement within this SortedCollection. The position where this is stored
            // depends on anElement's relation to the other elements and the sort method"
            // (clsrtd01): after those which come before it, or tie with it (srtdclln.cbl).
            let [e] = arguments else { return wrong("the method \"add\" has one parameter".into()) };
            nothing_back("add")?;
            let o = element_in(&mut Call { ctx: self, program, given }, "add", which, e, values)?;
            self.sort_into(program, object, size, Sorter::inserting(elements, o))
        } else if is("addAll") {
            // "Add all the elements of aCollection to this collection, and then resort"
            // (clsrtd02): at its end, then all are sorted (srtdclln.cbl).
            let [c] = arguments else { return wrong("the method \"addAll\" has one parameter".into()) };
            nothing_back("addAll")?;
            let (members, _) = members_for_set(&*self, "addAll", which, c, values)?;
            elements.extend(members);
            self.sort_into(program, object, size, Sorter::sorting(elements))
        } else if is("addNoSort") {
            // "Add an element to a sorted collection without inserting it into the correct sort
            // order" (clsrtd03).
            let [e] = arguments else { return wrong("the method \"addNoSort\" has one parameter".into()) };
            nothing_back("addNoSort")?;
            let o = element_in(&mut Call { ctx: self, program, given }, "addNoSort", which, e, values)?;
            elements.push(o);
            sorted.is_unsorted = true;
            store(self, elements, sorted);
            Ok(DONE)
        } else if is("reSort") {
            // "Sorts the whole collection according to the sortBlock" (clsrtd0a).
            if !arguments.is_empty() {
                return wrong("the method \"reSort\" has no parameters, but INVOKE has USING".into());
            }
            nothing_back("reSort")?;
            self.sort_into(program, object, size, Sorter::sorting(elements))
        } else if is("setSortMethod") {
            // "Create a CallBack based on the parameters lnkReceiver and lnkSelector to represent
            // the method used to determine the sort order of the elements" (clsrtd0c), and sort
            // the elements by it (srtdclln.cbl, where the page is silent).
            let [receiver, selector] = arguments else { return wrong("the method \"setSortMethod\" has two parameters".into()) };
            nothing_back("setSortMethod")?;
            if values.is_some() {
                return wrong("not supported: \"setSortMethod\" of a SortedCollection \"ofValues\", as the method gets object references (opfwcl, rhclex05) and no page tells what it gets for intrinsic data".into());
            }
            let of = "the method \"setSortMethod\" of a SortedCollection";
            let r = self.receiver_of(of, receiver)?;
            let m = self.message_of(which, of, selector)?;
            sorted.method = Some((r, m));
            store(self, elements.clone(), sorted);
            self.sort_into(program, object, size, Sorter::sorting(elements))
        } else if is("copyWith") {
            // "Return a new collection which is a copy of this sequenced collection with the
            // additional element anElement" (clseqn08, cldyar0f): "copy", which keeps the sort
            // method, and "add" to the copy (dynarray.cbl and srtdclln.cbl of Personal COBOL 1.1).
            let [e] = arguments else { return wrong("the method \"copyWith\" has one parameter".into()) };
            let o = element_in(&mut Call { ctx: self, program, given }, "copyWith", which, e, values)?;
            let made = Make::new_library(self, Library::Ordered { elements: elements.clone(), capacity, values, sorted: Some(sorted) }, false);
            Host::give_object(&mut Call { ctx: self, program, given }, "copyWith", Some(made))?;
            self.sort_into(program, made, size, Sorter::inserting(elements, o))
        } else if is("setSortEntry") {
            wrong("not supported: \"setSortEntry\" of a SortedCollection, as its page tells of the parameter lnkReceiver, which it does not have, and not how the entry-point is called (clsrtd0b)".into())
        } else if is("atPut") || is("insertAllAfter") {
            // "Raise an exception as SortedCollections should not implement this method"
            // (clsrtd05, clsrtd08).
            raised(format!("SortedCollections should not implement {name:?}"))
        } else if ORDER_KEPT.iter().any(|m| is(m)) {
            // Those of OrderedCollection, which leave the elements in their order.
            to_ordered(&mut Call { ctx: self, program, given }, object, arguments, name)?;
            Ok(DONE)
        } else {
            wrong(format!("not supported: the method {name:?} of a SortedCollection of the class library"))
        }
    }

    /// Puts the elements of a SortedCollection in order, as `sorter` does.
    pub(super) fn sort_into(&mut self, program: usize, object: usize, size: u64, sorter: Sorter) -> Done {
        let Some(Library::Ordered { values, sorted: Some(sorted), .. }) = self.objects.all[object].library.clone() else { unreachable!("it is a SortedCollection") };
        if let Some(t) = values {
            let rules = &self.meta.programs[program].rules;
            let (is_little, environment) = (rules.is_little_endian, rules.dbcs_environment);
            let data = |o: usize| match &self.objects.all[o].library {
                Some(Library::Value(_, bytes)) => bytes,
                _ => unreachable!("an element of a collection of values is one"),
            };
            let elements = sorter.sorted_by(|a, b| value_comes_first(t, data(a), data(b), is_little, environment))?;
            self.sorted(object, elements);
            return Ok(DONE);
        }
        let size = size as usize;
        self.objects.sortings.push(Sorting {
            depth: self.callers.len(),
            collection: object,
            method: sorted.method,
            sorter,
            question: None,
            is_asked: false,
            is_waiting: false,
            parameters: vec![0; 2 * size].into(),
            size,
            answer: None,
        });
        self.go_on_sorting()
    }

    /// The elements of a SortedCollection in order, which are not sorted any more.
    fn sorted(&mut self, object: usize, elements: Vec<usize>) {
        if self.objects.all[object].is_gone {
            return;
        }
        if let Some(Library::Ordered { elements: e, sorted: Some(s), .. }) = &mut self.objects.all[object].library {
            *e = elements;
            s.is_unsorted = false;
        }
    }

    /// Whether this INVOKE is that of the last sort, executed again after a method came back:
    /// then where it goes on.
    pub(super) fn sort_again(&mut self) -> Option<i32> {
        let depth = self.callers.len();
        let s = self.objects.sortings.last_mut().filter(|s| s.is_waiting && s.depth == depth)?;
        s.is_waiting = false;
        Some(self.go_on_sorting().unwrap_or_else(|text| self.fail(&text)))
    }

    /// Goes on with the last sort: with the answer of the method which was called, if one was,
    /// or with the question again after the initialization of a class, then until a method is
    /// to be called or all elements are in order.
    fn go_on_sorting(&mut self) -> Done {
        let s = self.objects.sortings.last_mut().expect("a sort waits");
        let given = match std::mem::take(&mut s.is_asked) {
            true => Some(s.answer.take().expect("the method gave back its answer")),
            false => None,
        };
        let mut answer = match given {
            Some(1) => Some(true),
            Some(0) => Some(false),
            Some(n) => {
                let message = self.sort_message();
                return wrong(format!("{message:?} gave back {n} to a SortedCollection, which takes 1 or 0 (opfwcl, rhclex05)"));
            }
            None => None,
        };
        loop {
            let s = self.objects.sortings.last_mut().expect("a sort waits");
            let is_default = s.method.is_none();
            let (first, second) = match (answer.take(), s.question.take()) {
                (None, Some(question)) => question,
                (answer, _) => match s.sorter.next(answer) {
                    SortStep::Ask(first, second) => (first, second),
                    SortStep::Done(elements) => {
                        let s = self.objects.sortings.pop().expect("a sort waits");
                        self.sorted(s.collection, elements);
                        return Ok(DONE);
                    }
                },
            };
            let all = &self.objects.all;
            if is_default && !all[first].is_gone {
                if let Some(receiver) = &all[first].library {
                    let other = all[second].library.as_ref().filter(|_| !all[second].is_gone);
                    if let Some(r) = characters_come_first(Objects::unspecified(&*self), receiver, other, &self.object_for_people(second)) {
                        answer = Some(r?);
                        continue;
                    }
                }
            }
            self.objects.sortings.last_mut().expect("a sort waits").question = Some((first, second));
            return self.ask_to_sort(first, second);
        }
    }

    /// The name of the method which the last sort sends.
    fn sort_message(&self) -> String {
        match &self.objects.sortings.last().expect("a sort waits").method {
            Some((_, m)) => m.clone(),
            None => "lessThanOrEqual".into(),
        }
    }

    /// Asks the sort method whether `first` comes before `second`: "lessThanOrEqual" of
    /// `first` with `second`, or the method of "setSortMethod" with both.
    fn ask_to_sort(&mut self, first: usize, second: usize) -> Done {
        let s = self.objects.sortings.last().expect("a sort waits");
        let is_default = s.method.is_none();
        let (receiver, message, passed) = match &s.method {
            None => (first, "lessThanOrEqual".to_string(), vec![second]),
            Some((r, m)) => (*r, m.clone(), vec![first, second]),
        };
        let what = self.object_for_people(receiver);
        if self.objects.all[receiver].library.is_some() {
            return wrong(format!("not supported: a SortedCollection which sends {message:?} to {what}, whose methods are not written in COBOL"));
        }
        if self.objects.all[receiver].is_gone {
            return wrong(format!("a SortedCollection sends {message:?} to {what}, which \"finalize\" destroyed"));
        }
        let class = self.objects.all[receiver].class.expect("objects of Micro Focus have a class");
        let classes = self.hierarchy_of(class)?;
        // The INVOKE is executed again after it, and asks again.
        let uninitialized = classes.iter().rev().find(|&&k| !self.objects.initialized.contains(&k) && matches!(self.unit(k), UnitMeta::Class { initializes: true, .. }));
        if let Some(&k) = uninitialized {
            self.objects.initialized.push(k);
            self.load(k);
            self.objects.sortings.last_mut().expect("a sort waits").is_waiting = true;
            return Ok((2 * self.meta.programs.len() + k) as i32);
        }
        let is_class = self.objects.all[receiver].is_class;
        let Some(method) = self.method_named(&classes, is_class, &message)? else {
            return match is_default {
                // "There is no default method for this in Base" (opfwcl).
                true => wrong(format!("{what} does not understand \"lessThanOrEqual\", which a SortedCollection sends to its elements and Base does not have (opfwcl), so Base stops the run")),
                false => wrong(format!("not supported: the sort method {message:?}, which {what} has no method of its own for: only methods written in COBOL are executed from a SortedCollection")),
            };
        };
        let count = self.meta.programs[method].parameters.len();
        if count != passed.len() {
            return wrong(format!("a SortedCollection passes {} object references to {message:?}, but the method of {what} has {count} parameters (opfwcl, rhclex05)", passed.len()));
        }
        self.check_addresses(method, passed.len(), "a SortedCollection")?;
        let UnitMeta::Method { given, .. } = self.unit(method) else { unreachable!("it is a method") };
        match given {
            None => return wrong(format!("{message:?} of {what} gives nothing back, but a SortedCollection takes 1 or 0 in PIC X COMP-5 (opfwcl, rhclex05)")),
            Some((name, size, is_number)) if *size != 1 || !is_number => {
                return wrong(format!("{message:?} of {what} gives back {name}, but a SortedCollection takes 1 or 0 in PIC X COMP-5 (opfwcl, rhclex05)"));
            }
            Some(_) => {}
        }
        let s = self.objects.sortings.last_mut().expect("a sort waits");
        s.is_asked = true;
        s.is_waiting = true;
        let size = s.size;
        let mut parameters = Vec::new();
        for (i, &o) in passed.iter().enumerate() {
            let at = s.parameters[i * size..].as_mut_ptr();
            put(at, size as u64, Some(o));
            parameters.push(at as usize..at as usize + size);
        }
        self.objects.left = parameters;
        self.push_method(method, receiver);
        Ok((SORT_CALL * self.meta.programs.len() + method) as i32)
    }
}

/// What the method of a SortedCollection gave back, as a number in eight bytes of big-endian
/// binary, see [`SORT_CALL`].
#[no_mangle]
pub unsafe extern "C" fn cbl_sort_answer(ctx: &mut Ctx, answer: *const u8) {
    let bytes: [u8; 8] = crate::bytes(answer, 8).try_into().expect("eight bytes");
    ctx.objects.sortings.last_mut().expect("a sort waits").answer = Some(i64::from_be_bytes(bytes));
}
