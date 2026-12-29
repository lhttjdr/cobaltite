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
//! Which elements are compared, in which order, and where equal elements go, no page tells:
//! srtdclln.cbl of Personal COBOL for Windows 1.1 settles it, by [`Sorter`]. A method written in
//! COBOL is entered as the INVOKE of the collection would enter its own, and the INVOKE is
//! executed again when it comes back, as after the initialization of a class (11.4.2): then the
//! sort goes on with its answer. "lessThanOrEqual" of a CharacterArray or ByteArray the class
//! library answers itself.

use std::ops::Range;

use cobaltite_ir::{Area, Argument, BlockId, Invoke, Invoked, Place, Returning};
use cobaltite_runtime::objects::{characters_come_first, decide, element_in, members_for_set, value_comes_first, Objects, SortStep, Sorter, ORDER_KEPT};
use cobaltite_runtime::{Decimal, Kind};

use super::{raised, wrong, Call, Library, Sorted};
use crate::{Machine, Result1};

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

/// A sort of a SortedCollection.
struct Sorting<'a> {
    invoke: &'a Invoke,
    /// How many callers the INVOKE had.
    depth: usize,
    collection: usize,
    method: Option<(usize, String)>,
    sorter: Sorter,
    /// The two elements which the sort method is asked about, till it answers.
    question: Option<(usize, usize)>,
    /// What the method which was entered gives its answer back into.
    asked: Option<&'a Returning>,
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
            return wrong(decide("UOO001", Objects::unspecified(&*self), format!("{name:?} of a SortedCollection after \"addNoSort\" and before \"reSort\": \"Invoking any other methods on the collection without doing the resort has undefined behavior\" (clsrtd03)")));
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
            // (clsrtd01): after those which come before it, or tie with it (srtdclln.cbl).
            let [e] = arguments else { return wrong("the method \"add\" has one parameter".into()) };
            nothing_back("add")?;
            let o = element_in(&mut Call { m: self, invoke }, "add", which, e, values)?;
            self.sort_into(object, invoke, Sorter::inserting(elements, o))
        } else if is("addAll") {
            // "Add all the elements of aCollection to this collection, and then resort"
            // (clsrtd02): at its end, then all are sorted (srtdclln.cbl).
            let [c] = arguments else { return wrong("the method \"addAll\" has one parameter".into()) };
            nothing_back("addAll")?;
            let (members, _) = members_for_set(&*self, "addAll", which, c, values)?;
            elements.extend(members);
            self.sort_into(object, invoke, Sorter::sorting(elements))
        } else if is("addNoSort") {
            // "Add an element to a sorted collection without inserting it into the correct sort
            // order" (clsrtd03).
            let [e] = arguments else { return wrong("the method \"addNoSort\" has one parameter".into()) };
            nothing_back("addNoSort")?;
            let o = element_in(&mut Call { m: self, invoke }, "addNoSort", which, e, values)?;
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
            self.sort_into(object, invoke, Sorter::sorting(elements))
        } else if is("setSortMethod") {
            // "Create a CallBack based on the parameters lnkReceiver and lnkSelector to represent
            // the method used to determine the sort order of the elements" (clsrtd0c), and sort
            // the elements by it (srtdclln.cbl, where the page is silent). What the method gets
            // for intrinsic data, no page tells, as the interface has object references (opfwcl,
            // rhclex05).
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
            self.sort_into(object, invoke, Sorter::sorting(elements))
        } else if is("copyWith") {
            // "Return a new collection which is a copy of this sequenced collection with the
            // additional element anElement" (clseqn08, cldyar0f): "copy", which keeps the sort
            // method, and "add" to the copy (dynarray.cbl and srtdclln.cbl of Personal COBOL 1.1).
            let [e] = arguments else { return wrong("the method \"copyWith\" has one parameter".into()) };
            let o = element_in(&mut Call { m: self, invoke }, "copyWith", which, e, values)?;
            let made = super::Make::new_library(self, Library::Ordered { elements: elements.clone(), capacity, values, sorted: Some(sorted) }, false);
            self.give_object("copyWith", invoke, Some(made))?;
            self.sort_into(made, invoke, Sorter::inserting(elements, o))
        } else if is("setSortEntry") {
            wrong("not supported: \"setSortEntry\" of a SortedCollection, as its page tells of the parameter lnkReceiver, which it does not have, and not how the entry-point is called (clsrtd0b)".into())
        } else if is("atPut") || is("insertAllAfter") {
            // "Raise an exception as SortedCollections should not implement this method"
            // (clsrtd05, clsrtd08).
            raised(format!("SortedCollections should not implement {name:?}"))
        } else if ORDER_KEPT.iter().any(|m| is(m)) {
            // Those of OrderedCollection, which leave the elements in their order.
            self.to_ordered(object, invoke, arguments, name)
        } else {
            wrong(format!("not supported: the method {name:?} of a SortedCollection of the class library"))
        }
    }

    /// [MF] Puts the elements of a SortedCollection in order, as `sorter` does.
    pub(super) fn sort_into(&mut self, object: usize, invoke: &'a Invoke, sorter: Sorter) -> Result1<BlockId> {
        let Some(Library::Ordered { values, sorted: Some(sorted), .. }) = self.objects[object].library.clone() else { unreachable!("it is a SortedCollection") };
        if let Some(t) = values {
            let (is_little, environment) = (self.rules().is_little_endian, self.rules().dbcs_environment);
            let data = |o: usize| match &self.objects[o].library {
                Some(Library::Value(_, bytes)) => bytes,
                _ => unreachable!("an element of a collection of values is one"),
            };
            let elements = sorter.sorted_by(|a, b| value_comes_first(t, data(a), data(b), is_little, environment).or_else(wrong))?;
            self.sorted(object, elements);
            return Ok(invoke.then);
        }
        // The object references are of the size of the target of the INVOKE, or of the item which
        // gets the new collection of "withAll" and "withAllandSortMethod".
        let size = match (&invoke.target, &invoke.returning) {
            (Invoked::Object(reference), _) => reference.size,
            (_, Returning::Item(to)) => to.size,
            _ => unreachable!("a message to an object, or one which gives back a SortedCollection"),
        };
        let storage = match self.sortings.spare.iter().position(|s| s.size == size) {
            Some(i) => self.sortings.spare.swap_remove(i),
            None => {
                let Some((block, address)) = self.new_storage(Decimal::new(2 * size as i128 + 1, 0)) else {
                    return wrong("there is no room for the storage which a SortedCollection needs to pass elements to a method".into());
                };
                Storage { size, parameters: block.start..block.start + 2 * size, answer: address + 2 * size as u64, answers: Vec::new() }
            }
        };
        self.sortings.waiting.push(Sorting { invoke, depth: self.callers.len(), collection: object, method: sorted.method, sorter, question: None, asked: None, storage });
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

    /// [MF] Goes on with the last sort: with the answer of the method which was entered, if one
    /// was, or with the question again after the initialization of a class, then until a method
    /// is to be entered or all elements are in order.
    fn go_on_sorting(&mut self) -> Result1<BlockId> {
        let s = self.sortings.waiting.last_mut().expect("a sort waits");
        let mut answer = match s.asked.take() {
            Some(Returning::Item(place)) => match self.integer(place)? {
                1 => Some(true),
                0 => Some(false),
                n => {
                    let message = self.sort_message();
                    return wrong(format!("{message:?} gave back {n} to a SortedCollection, which takes 1 or 0 (opfwcl, rhclex05)"));
                }
            },
            Some(Returning::Nothing) => unreachable!("the answer is an item"),
            None => None,
        };
        loop {
            let s = self.sortings.waiting.last_mut().expect("a sort waits");
            let is_default = s.method.is_none();
            let (first, second) = match (answer.take(), s.question.take()) {
                (None, Some(question)) => question,
                (answer, _) => match s.sorter.next(answer) {
                    SortStep::Ask(first, second) => (first, second),
                    SortStep::Done(elements) => {
                        let s = self.sortings.waiting.pop().expect("a sort waits");
                        self.sorted(s.collection, elements);
                        self.sortings.spare.push(s.storage);
                        return Ok(s.invoke.then);
                    }
                },
            };
            if is_default && !self.objects[first].is_gone {
                if let Some(receiver) = &self.objects[first].library {
                    let other = self.objects[second].library.as_ref().filter(|_| !self.objects[second].is_gone);
                    if let Some(r) = characters_come_first(Objects::unspecified(&*self), receiver, other, &self.object_for_people(second)) {
                        answer = Some(r.or_else(wrong)?);
                        continue;
                    }
                }
            }
            self.sortings.waiting.last_mut().expect("a sort waits").question = Some((first, second));
            return self.ask_to_sort(first, second);
        }
    }

    /// [MF] The name of the method which the last sort sends.
    fn sort_message(&self) -> String {
        match &self.sortings.waiting.last().expect("a sort waits").method {
            Some((_, m)) => m.clone(),
            None => "lessThanOrEqual".into(),
        }
    }

    /// [MF] Asks the sort method whether `first` comes before `second`: "lessThanOrEqual" of
    /// `first` with `second`, or the method of "setSortMethod" with both.
    fn ask_to_sort(&mut self, first: usize, second: usize) -> Result1<BlockId> {
        let s = self.sortings.waiting.last().expect("a sort waits");
        let invoke = s.invoke;
        let (receiver, message, passed) = match &s.method {
            None => (first, "lessThanOrEqual".to_string(), vec![second]),
            Some((r, m)) => (*r, m.clone(), vec![first, second]),
        };
        let what = self.object_for_people(receiver);
        if self.objects[receiver].library.is_some() {
            return wrong(format!("not supported: a SortedCollection which sends {message:?} to {what}, whose methods are not written in COBOL"));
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
        s.asked = Some(answer);
        let size = s.storage.size;
        let start = s.storage.parameters.start;
        let mut parameters = Vec::new();
        for (i, &o) in passed.iter().enumerate() {
            let range = start + i * size..start + (i + 1) * size;
            self.put_object(range.clone(), Some(o));
            parameters.push(Some(range));
        }
        let entry = self.enter_method(method, receiver, invoke, parameters, Vec::new(), false)?;
        self.current.returning = Some(answer);
        self.current.again = Some(self.block);
        Ok(entry)
    }
}
