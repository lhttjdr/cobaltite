//! [MF] SortedCollection of the class library, which "provides indexed storage of elements",
//! "stored in an order determined by a sort method" (clsrtd00 of Server Express 4.0 SP2).
//!
//! "The default sort method of a SortedCollection instance sends the "lessThanOrEqual" message
//! (if it is a collection "ofReferences") or the "lessThanOrEqualByLengthValue" message (if it
//! is a collection "ofValues") to all the elements in the collection" (opfwcl). The method of
//! "setSortMethod" "must compare two elements and return a value indicating which element
//! should appear before the other": in "pic x comp-5", 1 if the first, 0 if the second (opfwcl,
//! rhclex05).
//!
//! A method written in COBOL is entered as the INVOKE of the collection would enter its own, and
//! the INVOKE is executed again when it comes back, as after the initialization of a class
//! (11.4.2): then the sort goes on with its answer. Which elements are compared, and in which
//! order, no page tells; Cobaltite looks for the place of each element by halves. Neither do the
//! pages tell where an element goes beside one which the sort method puts neither before nor
//! after it, which also "lessThanOrEqual" does with equal objects, so that is refused: each
//! element is compared with those which come just before and after the place found for it.

use std::collections::VecDeque;
use std::ops::Range;

use cobaltite_ir::{Area, Argument, BlockId, Invoke, Invoked, Place, Returning};
use cobaltite_runtime::{Decimal, Kind};

use super::{raised, wrong, Intrinsic, Library, Template, Text};
use crate::{Machine, Result1};

/// [MF] The file of SortedCollection of the class library (clsrtd00).
pub(crate) const SORTED: &str = "srtdclln";

/// [MF] How a SortedCollection sorts its elements.
#[derive(Clone, Default)]
pub(crate) struct Sorted {
    /// The method of "setSortMethod": the object which gets it, and its name.
    method: Option<(usize, String)>,
    /// "addNoSort" added elements, which "reSort" did not sort yet.
    is_unsorted: bool,
}

/// [MF] The sorts which wait for methods written in COBOL, and storage to use again.
#[derive(Default)]
pub(crate) struct Sortings<'a> {
    waiting: Vec<Sorting<'a>>,
    spare: Vec<Storage<'a>>,
}

/// Storage for the two object references which a SortedCollection passes to a method, and for
/// the byte which the method gives back.
struct Storage<'a> {
    /// The size of an object reference.
    size: usize,
    parameters: Range<usize>,
    /// The address of the byte of the answer.
    answer: u64,
    /// The byte of the answer, as each method which was asked describes what it gives back.
    answers: Vec<&'a Returning>,
}

/// What the method which was entered was asked.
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
struct Sorting<'a> {
    invoke: &'a Invoke,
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
    asked: Option<(Ask, &'a Returning)>,
    storage: Storage<'a>,
}

impl<'a> Machine<'a> {
    /// [MF] A message to a SortedCollection, which "provides the same methods for accessing
    /// elements as an OrderedCollection" (clsrtd00).
    pub(super) fn to_sorted(&mut self, object: usize, invoke: &'a Invoke, arguments: &'a [Argument], name: &str) -> Result1<BlockId> {
        let Some(Library::Ordered { mut elements, capacity, values, sorted: Some(mut sorted) }) = self.objects[object].library.clone() else { unreachable!("it is a SortedCollection") };
        let which = "a SortedCollection";
        let is = |m: &str| name.eq_ignore_ascii_case(m);
        if self.sortings.waiting.iter().any(|s| s.collection == object) {
            return wrong(format!("not supported: {name:?} of a SortedCollection while it sorts its elements, as no page tells which elements it has then"));
        }
        // "As soon as you have finished adding elements you should invoke the resort method.
        // Invoking any other methods on the collection without doing the resort has undefined
        // behavior" (clsrtd03).
        if sorted.is_unsorted && !(is("addNoSort") || is("reSort") || is("finalize")) {
            return wrong(format!("{name:?} of a SortedCollection after \"addNoSort\" and before \"reSort\": \"Invoking any other methods on the collection without doing the resort has undefined behavior\" (clsrtd03)"));
        }
        let nothing_back = |m: &str| match &invoke.returning {
            Returning::Item(to) => wrong(format!("the method {m:?} gives nothing back, but INVOKE has {} after RETURNING", to.name)),
            Returning::Nothing => Ok(()),
        };
        let store = |this: &mut Self, elements: Vec<usize>, sorted: Sorted| {
            this.objects[object].library = Some(Library::Ordered { elements, capacity, values, sorted: Some(sorted) });
        };
        if is("add") {
            // "Store anElement within this SortedCollection. The position where this is stored
            // depends on anElement's relation to the other elements and the sort method"
            // (clsrtd01).
            let [e] = arguments else { return wrong("the method \"add\" has one parameter".into()) };
            nothing_back("add")?;
            let o = self.element_in("add", which, e, values)?;
            self.sort_into(object, invoke, elements, vec![o])
        } else if is("addAll") {
            // "Add all the elements of aCollection to this collection, and then resort"
            // (clsrtd02): as the elements are in order, each is put where it goes.
            let [c] = arguments else { return wrong("the method \"addAll\" has one parameter".into()) };
            nothing_back("addAll")?;
            let (members, _) = self.members_for_set("addAll", which, c, values)?;
            self.sort_into(object, invoke, elements, members)
        } else if is("addNoSort") {
            // "Add an element to a sorted collection without inserting it into the correct sort
            // order" (clsrtd03).
            let [e] = arguments else { return wrong("the method \"addNoSort\" has one parameter".into()) };
            nothing_back("addNoSort")?;
            let o = self.element_in("addNoSort", which, e, values)?;
            elements.push(o);
            sorted.is_unsorted = true;
            store(self, elements, sorted);
            Ok(invoke.then)
        } else if is("reSort") {
            // "Sorts the whole collection according to the sortBlock" (clsrtd0a).
            if !arguments.is_empty() {
                return wrong("the method \"reSort\" has no parameters, but INVOKE has USING".into());
            }
            nothing_back("reSort")?;
            self.sort_into(object, invoke, Vec::new(), elements)
        } else if is("setSortMethod") {
            // "Create a CallBack based on the parameters lnkReceiver and lnkSelector to represent
            // the method used to determine the sort order of the elements" (clsrtd0c). Whether
            // it sorts the elements which are there, the page does not tell; what the method
            // gets for intrinsic data, no page tells, as the interface has object references
            // (opfwcl, rhclex05).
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
            Ok(invoke.then)
        } else if is("setSortEntry") {
            wrong("not supported: \"setSortEntry\" of a SortedCollection, as its page tells of the parameter lnkReceiver, which it does not have, and not how the entry-point is called (clsrtd0b)".into())
        } else if is("atPut") || is("insertAllAfter") {
            // "Raise an exception as SortedCollections should not implement this method"
            // (clsrtd05, clsrtd08).
            raised(format!("SortedCollections should not implement {name:?}"))
        } else if ["after", "at", "before", "capacity", "clear", "first", "last", "remove", "removeAtIndex", "removeFirst", "removeLast", "size", "includes", "occurrencesOf", "isEmpty", "finalize"].iter().any(|m| is(m)) {
            // Those of OrderedCollection, which leave the elements in their order.
            self.to_ordered(object, invoke, arguments, name)
        } else {
            wrong(format!("not supported: the method {name:?} of a SortedCollection of the class library"))
        }
    }

    /// [MF] Puts elements where they go among those of a SortedCollection, which are in order.
    fn sort_into(&mut self, object: usize, invoke: &'a Invoke, elements: Vec<usize>, new: Vec<usize>) -> Result1<BlockId> {
        let Some(Library::Ordered { values, sorted: Some(sorted), .. }) = self.objects[object].library.clone() else { unreachable!("it is a SortedCollection") };
        if let Some(t) = values {
            let elements = self.sort_values(t, elements, new)?;
            self.sorted(object, elements);
            return Ok(invoke.then);
        }
        let Invoked::Object(reference) = &invoke.target else { unreachable!("a message to an object") };
        let size = reference.size;
        let storage = match self.sortings.spare.iter().position(|s| s.size == size) {
            Some(i) => self.sortings.spare.swap_remove(i),
            None => {
                let Some((block, address)) = self.new_storage(Decimal::new(2 * size as i128 + 1, 0)) else {
                    return wrong("there is no room for the storage which a SortedCollection needs to pass elements to a method".into());
                };
                Storage { size, parameters: block.start..block.start + 2 * size, answer: address + 2 * size as u64, answers: Vec::new() }
            }
        };
        let high = elements.len();
        self.sortings.waiting.push(Sorting {
            invoke,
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
            storage,
        });
        self.go_on_sorting()
    }

    /// [MF] The elements of a SortedCollection in order, which are not sorted any more.
    fn sorted(&mut self, object: usize, elements: Vec<usize>) {
        if self.objects[object].is_gone {
            return;
        }
        if let Some(Library::Ordered { elements: e, sorted: Some(s), .. }) = &mut self.objects[object].library {
            *e = elements;
            s.is_unsorted = false;
        }
    }

    /// [MF] Where the INVOKE goes on, if it is that of a sort which waits for a method which has
    /// come back.
    pub(super) fn sort_again(&mut self, invoke: &'a Invoke) -> Result1<Option<BlockId>> {
        match self.sortings.waiting.last() {
            Some(s) if std::ptr::eq(s.invoke, invoke) && s.depth == self.callers.len() => self.go_on_sorting().map(Some),
            _ => Ok(None),
        }
    }

    /// [MF] Goes on with the last sort: with the answer of the method which was asked, if one
    /// was, then until a method is to be asked or all elements are where they go.
    fn go_on_sorting(&mut self) -> Result1<BlockId> {
        loop {
            let s = self.sortings.waiting.last_mut().expect("a sort waits");
            if let Some((ask, answer)) = s.asked.take() {
                let Returning::Item(place) = answer else { unreachable!("the answer is an item") };
                let first = match self.integer(place)? {
                    1 => true,
                    0 => false,
                    n => {
                        let message = self.sort_message();
                        return wrong(format!("{message:?} gave back {n} to a SortedCollection, which takes 1 or 0 (opfwcl, rhclex05)"));
                    }
                };
                let s = self.sortings.waiting.last_mut().expect("a sort waits");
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
                let s = self.sortings.waiting.pop().expect("a sort waits");
                self.sorted(s.collection, s.sorted);
                self.sortings.spare.push(s.storage);
                return Ok(s.invoke.then);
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

    /// [MF] The name of the method which the last sort sends.
    fn sort_message(&self) -> String {
        match &self.sortings.waiting.last().expect("a sort waits").method {
            Some((_, m)) => m.clone(),
            None => "lessThanOrEqual".into(),
        }
    }

    /// [MF] An element which the sort method puts neither before nor after another one.
    fn tied(&self, element: usize, k: usize, both: bool) -> Result1<BlockId> {
        let s = self.sortings.waiting.last().expect("a sort waits");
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

    /// [MF] Asks the sort method whether `first` comes before `second`: "lessThanOrEqual" of
    /// `first` with `second`, or the method of "setSortMethod" with both.
    fn ask_to_sort(&mut self, ask: Ask, first: usize, second: usize) -> Result1<BlockId> {
        let s = self.sortings.waiting.last().expect("a sort waits");
        let invoke = s.invoke;
        let (receiver, message, passed) = match &s.method {
            None => (first, "lessThanOrEqual".to_string(), vec![second]),
            Some((r, m)) => (*r, m.clone(), vec![first, second]),
        };
        let what = self.object_for_people(receiver);
        match &self.objects[receiver].library {
            Some(Library::Characters(_, t)) => {
                return wrong(format!("not supported: a SortedCollection of {}, as no page tells how characters or bytes are ordered", t.name_plural()));
            }
            Some(_) => return wrong(format!("not supported: a SortedCollection which sends {message:?} to {what}, whose methods are not written in COBOL")),
            None => {}
        }
        if self.objects[receiver].is_gone {
            return wrong(format!("a SortedCollection sends {message:?} to {what}, which \"finalize\" destroyed"));
        }
        let class = self.objects[receiver].class.expect("objects of Micro Focus have a class");
        let classes = self.hierarchy(class)?;
        // The INVOKE is executed again after it, and asks again.
        let uninitialized = classes.iter().rev().find(|&&k| !self.initialized.contains(&k) && matches!(self.programs[k].unit, cobaltite_ir::Unit::Class { initializes: true, .. }));
        if let Some(&k) = uninitialized {
            return self.initialize(k, invoke);
        }
        let is_class = self.objects[receiver].is_class;
        let Some(method) = self.method_by_name(&classes, is_class, &message)? else {
            return match s.method {
                // "There is no default method for this in Base" (opfwcl).
                None => wrong(format!("{what} does not understand \"lessThanOrEqual\", which a SortedCollection sends to its elements and Base does not have (opfwcl), so Base stops the run")),
                Some(_) => wrong(format!("not supported: the sort method {message:?}, which {what} has no method of its own for: only methods written in COBOL are executed from a SortedCollection")),
            };
        };
        let program = &self.programs[method];
        if program.parameters.len() != passed.len() {
            return wrong(format!("a SortedCollection passes {} object references to {message:?}, but the method of {what} has {} parameters (opfwcl, rhclex05)", passed.len(), program.parameters.len()));
        }
        self.check_addresses(method, passed.len(), "a SortedCollection")?;
        let Some(given) = &program.returning else {
            return wrong(format!("{message:?} of {what} gives nothing back, but a SortedCollection takes 1 or 0 in PIC X COMP-5 (opfwcl, rhclex05)"));
        };
        if given.size != 1 || !matches!(&*given.kind, Kind::Number(_)) {
            return wrong(format!("{message:?} of {what} gives back {}, but a SortedCollection takes 1 or 0 in PIC X COMP-5 (opfwcl, rhclex05)", given.name));
        }
        let s = self.sortings.waiting.last_mut().expect("a sort waits");
        let answer = match s.storage.answers.iter().find(|a| matches!(a, Returning::Item(p) if p.kind == given.kind)) {
            Some(a) => *a,
            None => {
                let place = Place { name: format!("what {message:?} gives back to a SortedCollection"), area: Area::Address(s.storage.answer), address: 0, size: 1, kind: given.kind.clone(), subscripts: Vec::new(), cut: None, slides: None, part: None, item: None };
                // Kept for the run, as the frames of methods refer to what they give back into.
                let answer: &'a Returning = Box::leak(Box::new(Returning::Item(place)));
                s.storage.answers.push(answer);
                answer
            }
        };
        s.asked = Some((ask, answer));
        let size = s.storage.size;
        let start = s.storage.parameters.start;
        let mut parameters = Vec::new();
        for (i, &o) in passed.iter().enumerate() {
            let range = start + i * size..start + (i + 1) * size;
            self.put_object(range.clone(), Some(o));
            parameters.push(Some(range));
        }
        let entry = self.enter_method(method, receiver, invoke, parameters, Vec::new())?;
        self.current.returning = Some(answer);
        self.current.again = Some(invoke);
        Ok(entry)
    }

    /// [MF] Elements "ofValues" put in order: "lessThanOrEqualByLengthValue" of the intrinsic
    /// classes compares binary numbers, without a sign, as SignedCobolComp5 is the class for
    /// those with one; how characters are ordered no page tells. Elements of equal data are the
    /// same, wherever they go.
    fn sort_values(&self, t: Template, mut elements: Vec<usize>, new: Vec<usize>) -> Result1<Vec<usize>> {
        let number = |o: usize| -> Result1<u128> {
            let Some(Library::Value(_, bytes)) = &self.objects[o].library else { unreachable!("an element of a collection of values is one") };
            let is_little = match t.intrinsic {
                Intrinsic::Comp5 => self.rules().is_little_endian,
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

impl Text {
    /// The name of the class, for many of its objects.
    fn name_plural(self) -> &'static str {
        match self {
            Text::CharacterArray => "CharacterArrays",
            Text::ByteArray => "ByteArrays",
        }
    }
}
