//! [MF] SortedCollection of the class library in a compiled program, as the interpreter's
//! `objects/sorted.rs`, with the same messages: "The default sort method of a SortedCollection
//! instance sends the "lessThanOrEqual" message" to its elements of objects, and the method of
//! "setSortMethod" gets two elements and gives back 1 if the first comes first, 0 if not, in
//! "pic x comp-5" (opfwcl, rhclex05).
//!
//! To ask a method written in COBOL, [`cbl_invoke`](super::cbl_invoke) gives [`SORT_CALL`] times
//! the number of programs plus the method, which the program calls with the two object
//! references which [`cbl_left_arguments`](super::cbl_left_arguments) gives; it gives the answer
//! to [`cbl_sort_answer`] and executes the INVOKE again, which goes on with the sort. Elements
//! are placed by halves, and an element which the sort method puts neither before nor after
//! another is refused, as in the interpreter.

use std::collections::VecDeque;

use cobaltite_runtime::objects::{element_in, members_for_set, raised, to_ordered, wrong, Intrinsic, Library, Sorted, Template};

use super::{put, Arg, Call, Given, DONE};
use crate::meta::UnitMeta;
use crate::Ctx;

/// The program calls method `id - SORT_CALL * N`, of N programs, with the addresses which
/// `cbl_left_arguments` gives, gives what it gives back to [`cbl_sort_answer`], and executes the
/// INVOKE again.
pub const SORT_CALL: usize = 4;

type Done = Result<i32, String>;

/// What the method which was called was asked.
#[derive(Clone, Copy)]
enum Ask {
    /// Whether the element comes before the one at this index.
    Search(usize),
    /// Whether the one at this index, where the element is to go, comes before it.
    Next(usize),
    /// Whether the one at this index, just before where the element is to go, comes before it.
    Previous(usize),
}

/// A sort of a SortedCollection: its elements in order, and those which are still to be put
/// among them.
pub(super) struct Sorting {
    /// How many callers the INVOKE had.
    depth: usize,
    collection: usize,
    method: Option<(usize, String)>,
    sorted: Vec<usize>,
    waiting: VecDeque<usize>,
    /// Where the first of `waiting` goes: from `low` to `high`.
    low: usize,
    high: usize,
    /// Whether the elements next to that place were compared with it.
    next_checked: bool,
    previous_checked: bool,
    asked: Option<Ask>,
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
            return wrong(format!("{name:?} of a SortedCollection after \"addNoSort\" and before \"reSort\": \"Invoking any other methods on the collection without doing the resort has undefined behavior\" (clsrtd03)"));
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
            // (clsrtd01).
            let [e] = arguments else { return wrong("the method \"add\" has one parameter".into()) };
            nothing_back("add")?;
            let o = element_in(&mut Call { ctx: self, program, given }, "add", which, e, values)?;
            self.sort_into(program, object, size, elements, vec![o])
        } else if is("addAll") {
            // "Add all the elements of aCollection to this collection, and then resort"
            // (clsrtd02): as the elements are in order, each is put where it goes.
            let [c] = arguments else { return wrong("the method \"addAll\" has one parameter".into()) };
            nothing_back("addAll")?;
            let (members, _) = members_for_set(&*self, "addAll", which, c, values)?;
            self.sort_into(program, object, size, elements, members)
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
            self.sort_into(program, object, size, Vec::new(), elements)
        } else if is("setSortMethod") {
            // "Create a CallBack based on the parameters lnkReceiver and lnkSelector to represent
            // the method used to determine the sort order of the elements" (clsrtd0c).
            let [receiver, selector] = arguments else { return wrong("the method \"setSortMethod\" has two parameters".into()) };
            nothing_back("setSortMethod")?;
            if values.is_some() {
                return wrong("not supported: \"setSortMethod\" of a SortedCollection \"ofValues\", as the method gets object references (opfwcl, rhclex05) and no page tells what it gets for intrinsic data".into());
            }
            if !elements.is_empty() {
                return wrong("not supported: \"setSortMethod\" of a SortedCollection which has elements, as its page does not tell whether it sorts them again (clsrtd0c)".into());
            }
            let of = "the method \"setSortMethod\" of a SortedCollection";
            let r = self.receiver_of(of, receiver)?;
            let m = self.message_of(which, of, selector)?;
            sorted.method = Some((r, m));
            store(self, elements, sorted);
            Ok(DONE)
        } else if is("setSortEntry") {
            wrong("not supported: \"setSortEntry\" of a SortedCollection, as its page tells of the parameter lnkReceiver, which it does not have, and not how the entry-point is called (clsrtd0b)".into())
        } else if is("atPut") || is("insertAllAfter") {
            // "Raise an exception as SortedCollections should not implement this method"
            // (clsrtd05, clsrtd08).
            raised(format!("SortedCollections should not implement {name:?}"))
        } else if ["after", "at", "before", "capacity", "clear", "first", "last", "remove", "removeAtIndex", "removeFirst", "removeLast", "size", "includes", "occurrencesOf", "isEmpty", "finalize"].iter().any(|m| is(m)) {
            // Those of OrderedCollection, which leave the elements in their order.
            to_ordered(&mut Call { ctx: self, program, given }, object, arguments, name)?;
            Ok(DONE)
        } else {
            wrong(format!("not supported: the method {name:?} of a SortedCollection of the class library"))
        }
    }

    /// Puts elements where they go among those of a SortedCollection, which are in order.
    fn sort_into(&mut self, program: usize, object: usize, size: u64, elements: Vec<usize>, new: Vec<usize>) -> Done {
        let Some(Library::Ordered { values, sorted: Some(sorted), .. }) = self.objects.all[object].library.clone() else { unreachable!("it is a SortedCollection") };
        if let Some(t) = values {
            let elements = self.sort_values(program, t, elements, new)?;
            self.sorted(object, elements);
            return Ok(DONE);
        }
        let size = size as usize;
        let high = elements.len();
        self.objects.sortings.push(Sorting {
            depth: self.callers.len(),
            collection: object,
            method: sorted.method,
            sorted: elements,
            waiting: new.into(),
            low: 0,
            high,
            next_checked: false,
            previous_checked: false,
            asked: None,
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

    /// Goes on with the last sort: with the answer of the method which was asked, if one was,
    /// then until a method is to be asked or all elements are where they go.
    fn go_on_sorting(&mut self) -> Done {
        loop {
            let s = self.objects.sortings.last_mut().expect("a sort waits");
            if let Some(ask) = s.asked.take() {
                let first = match s.answer.take().expect("the method gave back its answer") {
                    1 => true,
                    0 => false,
                    n => {
                        let message = self.sort_message();
                        return wrong(format!("{message:?} gave back {n} to a SortedCollection, which takes 1 or 0 (opfwcl, rhclex05)"));
                    }
                };
                let e = *s.waiting.front().expect("an element is put");
                match ask {
                    Ask::Search(mid) if first => s.high = mid,
                    Ask::Search(mid) => s.low = mid + 1,
                    Ask::Next(k) if first => return self.tied(e, k, true),
                    Ask::Next(_) => s.next_checked = true,
                    Ask::Previous(k) if !first => return self.tied(e, k, false),
                    Ask::Previous(_) => s.previous_checked = true,
                }
                continue;
            }
            let Some(&e) = s.waiting.front() else {
                let s = self.objects.sortings.pop().expect("a sort waits");
                self.sorted(s.collection, s.sorted);
                return Ok(DONE);
            };
            if s.low < s.high {
                let mid = (s.low + s.high) / 2;
                let other = s.sorted[mid];
                return self.ask_to_sort(Ask::Search(mid), e, other);
            }
            let p = s.low;
            if !s.next_checked && p < s.sorted.len() && s.sorted[p] != e {
                let other = s.sorted[p];
                return self.ask_to_sort(Ask::Next(p), other, e);
            }
            if !s.previous_checked && p > 0 && s.sorted[p - 1] != e {
                let other = s.sorted[p - 1];
                return self.ask_to_sort(Ask::Previous(p - 1), other, e);
            }
            s.sorted.insert(p, e);
            s.waiting.pop_front();
            (s.low, s.high, s.next_checked, s.previous_checked) = (0, s.sorted.len(), false, false);
        }
    }

    /// The name of the method which the last sort sends.
    fn sort_message(&self) -> String {
        match &self.objects.sortings.last().expect("a sort waits").method {
            Some((_, m)) => m.clone(),
            None => "lessThanOrEqual".into(),
        }
    }

    /// An element which the sort method puts neither before nor after another one.
    fn tied(&self, element: usize, k: usize, both: bool) -> Done {
        let s = self.objects.sortings.last().expect("a sort waits");
        let other = s.sorted[k];
        let (a, b) = (self.object_for_people(element), self.object_for_people(other));
        let how = match (&s.method, both) {
            (None, true) => "\"lessThanOrEqual\" finds each less than or equal to the other".to_string(),
            (None, false) => "\"lessThanOrEqual\" finds neither less than or equal to the other".to_string(),
            (Some((_, m)), true) => format!("the sort method {m:?} puts each before the other"),
            (Some((_, m)), false) => format!("the sort method {m:?} puts neither before the other"),
        };
        wrong(format!("not supported: a SortedCollection with {a} and {b}, which {how}, as no page tells which of them comes first"))
    }

    /// Asks the sort method whether `first` comes before `second`: "lessThanOrEqual" of
    /// `first` with `second`, or the method of "setSortMethod" with both.
    fn ask_to_sort(&mut self, ask: Ask, first: usize, second: usize) -> Done {
        let s = self.objects.sortings.last().expect("a sort waits");
        let is_default = s.method.is_none();
        let (receiver, message, passed) = match &s.method {
            None => (first, "lessThanOrEqual".to_string(), vec![second]),
            Some((r, m)) => (*r, m.clone(), vec![first, second]),
        };
        let what = self.object_for_people(receiver);
        match &self.objects.all[receiver].library {
            Some(Library::Characters(_, t)) => {
                return wrong(format!("not supported: a SortedCollection of {}, as no page tells how characters or bytes are ordered", t.name_plural()));
            }
            Some(_) => return wrong(format!("not supported: a SortedCollection which sends {message:?} to {what}, whose methods are not written in COBOL")),
            None => {}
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
        s.asked = Some(ask);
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

    /// Elements "ofValues" put in order, as the interpreter's `sort_values`: binary numbers,
    /// without a sign; how characters are ordered no page tells.
    fn sort_values(&self, program: usize, t: Template, mut elements: Vec<usize>, new: Vec<usize>) -> Result<Vec<usize>, String> {
        let number = |o: usize| -> Result<u128, String> {
            let Some(Library::Value(_, bytes)) = &self.objects.all[o].library else { unreachable!("an element of a collection of values is one") };
            let is_little = match t.intrinsic {
                Intrinsic::Comp5 => self.meta.programs[program].rules.is_little_endian,
                Intrinsic::CompX => false,
                Intrinsic::PicX => return wrong("not supported: a SortedCollection of values of cobolpicx, as no page tells how characters are ordered".into()),
            };
            if bytes.len() > 16 {
                return wrong(format!("not supported: a SortedCollection of values of {} bytes, more than 16", bytes.len()));
            }
            let mut ordered = bytes.clone();
            if is_little {
                ordered.reverse();
            }
            Ok(ordered.iter().fold(0u128, |n, &b| n << 8 | b as u128))
        };
        for e in new {
            let (mut low, mut high) = (0, elements.len());
            if high > 0 {
                let value = number(e)?;
                while low < high {
                    let mid = (low + high) / 2;
                    if value < number(elements[mid])? {
                        high = mid;
                    } else {
                        low = mid + 1;
                    }
                }
            }
            elements.insert(low, e);
        }
        Ok(elements)
    }
}

/// What the method of a SortedCollection gave back, as a number in eight bytes of big-endian
/// binary, see [`SORT_CALL`].
#[no_mangle]
pub unsafe extern "C" fn cbl_sort_answer(ctx: &mut Ctx, answer: *const u8) {
    let bytes: [u8; 8] = crate::bytes(answer, 8).try_into().expect("eight bytes");
    ctx.objects.sortings.last_mut().expect("a sort waits").answer = Some(i64::from_be_bytes(bytes));
}
