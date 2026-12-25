//! [MF] The iterator methods of the collections of the class library, which pass each element to
//! a Callback: "To use any of the iterator methods you need to provide a Callback object. The
//! Callback is passed each element of the collection as a parameter in turn" (opfwcl, "Iterator
//! Methods" of the Object-Oriented Programming guide of Server Express 4.0 SP2), and those which
//! the pages of the classes add: "reverseDo", "withDo", "keysAndDatado", "findFirst", "findLast",
//! "detect" and "removeAllSuchThat".
//!
//! The method of the Callback is written in COBOL, so the interpreter and compiled programs call
//! it, each in its own way, as a SortedCollection calls its sort method: [`iteration`] makes an
//! [`Iteration`] of the message, [`Iteration::next`] tells which call comes next, with what the
//! last one gave back, and [`Iteration::finish`] gives back what the method gives back. The
//! method gets, after the parameters which "new" of the Callback stored (clcalb05), the element:
//! an object reference, or for a collection "ofValues" its data, as the class library of
//! Personal COBOL for Windows 1.1 (1996) passes "anelement", of "collectionstride" bytes, to
//! "invoke" of the Callback (collectn.cbl, sequence.cbl).
//!
//! Where the pages are silent, the iterators do what that class library does: "do",
//! "reverseDo", "keysAndDatado", "withDo", "collect" and "detect" pass the elements of a copy,
//! made before the first call, so that the method can change the collection; "doWithOutCopy",
//! "findFirst", "findLast" and the "select" and "reject" of an Array read the collection itself
//! at each element (sequence.cbl), so one which the method changed is refused, as no page tells
//! which elements are passed then; "removeAllSuchThat" removes each element as soon as the
//! method gives back 1 for it (dynarray.cbl). "quitIteration" "quits the lowest level of
//! iteration over this collection" (clcoll0v): the iteration passes no more elements, and gives
//! back what it has, as the loops of those sources end with "ooquit"; "findFirst", "findLast" and
//! "removeAllSuchThat" do not look at it there, so neither do they here.
//!
//! A Dictionary or IdentityDictionary has iterators of its own (dictinry.cbl), which pass the data,
//! the key, the two, or the association of each entry; as it is a ValueSet, which "stores
//! non-ordered elements" (cldict00, clvalu00), only those whose order cannot be seen are
//! executed: of a single entry or none, or passing data which are all the same.

use std::ops::Range;

use super::{decide, equality_in, first_of, give_copy, give_element, raised, wrong, Given, Host, Library, Species, Template, SHAPE_BINARY, SHAPE_OBJECT, SHAPE_SIGNED};

/// [MF] The names of the iterator methods which [`iteration`] executes.
pub const ITERATORS: &[&str] = &[
    "do", "doWithOutCopy", "reverseDo", "withDo", "keysAndDatado", "findFirst", "findLast", "select", "reject", "collect", "detect", "removeAllSuchThat", "keysdo",
    "associationsDo", "associationsDoWithOutCopy",
];

/// [MF] The iterator methods of Dictionary and IdentityDictionary, which dictinry.cbl of Personal
/// COBOL 1.1 has of its own (cldict04, cldict0e, cldict0f, cldict0m, cldict0n, cldict0w, cldict11,
/// cldict12).
const OF_DICTIONARY: &[&str] = &["do", "doWithOutCopy", "keysdo", "keysAndDatado", "associationsDo", "associationsDoWithOutCopy", "select", "reject"];

/// [MF] What an iterator of a Dictionary passes of an entry (dictinry.cbl).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Part {
    /// "each data item associated with the association" (cldict0e, cldict0f, cldict11, cldict0w).
    Data,
    /// "each key item" (cldict0n).
    Key,
    /// "the key and the data" (cldict0m).
    KeyAndData,
    /// "each association" (cldict04, cldict12).
    Association,
}

/// [MF] Which iterator method it is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum How {
    /// "do", "doWithOutCopy" and "reverseDo": the method gives nothing back.
    Do,
    /// "keysAndDatado": the index in PIC S9(9) COMP-5, then the element (clseqn0n).
    KeysAndData,
    /// "withDo": the element, then that of the other collection at the same index (clseqn12).
    WithDo,
    Select,
    Reject,
    Collect,
    Detect,
    FindFirst,
    FindLast,
    RemoveAllSuchThat,
}

/// [MF] What the method of the Callback gives back.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer {
    /// Nothing: "procedure division using lnkElement" (opfwcl).
    Nothing,
    /// "a pic x comp-5", 1 for true and 0 for false (clcoll11, clcoll0w, clcoll0h, clseqn0e).
    Boolean,
    /// "an element of the same type as the elements in this collection" (clseqn03): an object
    /// reference, or data as long as the template.
    Element,
}

/// [MF] An argument which the method of the Callback gets after those which "new" stored.
#[derive(Clone, PartialEq, Debug)]
pub enum Passed {
    /// An object reference to this object, or null.
    Object(Option<usize>),
    /// Data: of an element "ofValues", or the index of "keysAndDatado" in PIC S9(9) COMP-5.
    Bytes(Vec<u8>),
}

/// [MF] What the method of the Callback gave back, as the interpreter or compiled program read
/// it: the object of an object reference, or the bytes of data.
#[derive(Clone, Debug)]
pub enum Answered {
    Nothing,
    Object(Option<usize>),
    Bytes(Vec<u8>),
}

/// [MF] A call of the method of the Callback.
#[derive(Clone, Debug)]
pub struct Call {
    /// The receiver of the Callback, which has the method.
    pub receiver: usize,
    pub message: String,
    /// Where the parameters are which "new" of the Callback stored (clcalb06).
    pub stored: Vec<Range<usize>>,
    pub passed: Vec<Passed>,
    pub answer: Answer,
}

/// [MF] An iteration over a collection, which waits for the method of its Callback.
#[derive(Clone, Debug)]
pub struct Iteration {
    pub collection: usize,
    /// The name of the iterator method, for messages.
    pub name: String,
    pub how: How,
    /// The Callback.
    pub callback: usize,
    pub receiver: usize,
    message: String,
    stored: Vec<Range<usize>>,
    values: Option<Template>,
    /// The elements in the order in which they are passed, with their indices from 1; `None`
    /// where "atPut" did not store one of an Array.
    order: Vec<(usize, Option<usize>)>,
    /// The elements of the other collection of "withDo", by index.
    others: Vec<usize>,
    /// The next of `order`.
    next: usize,
    /// The elements which the collection is to have, for the iterators which read it itself.
    expected: Option<Vec<Option<usize>>>,
    /// The elements of the new collection of "select", "reject" and "collect", by index of the
    /// new collection for "collect" of an Array.
    kept: Vec<Kept>,
    /// The index of the element which the method gave back 1 for.
    found: Option<(usize, Option<usize>)>,
    /// The element whose call waits for its answer.
    asked: Option<(usize, Option<usize>)>,
    /// How many elements "removeAllSuchThat" removed.
    removed: usize,
    /// "quitIteration" was sent to the collection while this was its lowest level of iteration.
    pub quit: bool,
    /// Of a Dictionary: what is passed of each entry, and the key and data of each, as they were
    /// before the first call, by index of `order`.
    part: Option<Part>,
    entries: Vec<(Option<usize>, Option<usize>)>,
}

/// [MF] An element of the new collection of "select", "reject" or "collect": one of this one,
/// or none where "collect" of an Array did not get to it, or what "collect" got: an object or
/// null, or data, which becomes an element at the end.
#[derive(Clone, Debug)]
enum Kept {
    Element(Option<usize>),
    Data(Vec<u8>),
}

/// [MF] The kind of collection, for what the iterators may do with it.
enum Kind {
    Array,
    Ordered { is_sorted: bool },
    Bag,
    Set { identity: bool },
    /// A Dictionary or IdentityDictionary, "ofValues", whose elements here are the keys, or
    /// "ofAssociations", whose elements are the associations.
    Dictionary { associations: bool, identity: bool },
}

/// [MF] The elements of a collection, which is not a SortedCollection after "addNoSort" (which
/// the callers refuse), and its kind and template.
fn elements_of(library: &Library) -> Option<(Vec<Option<usize>>, Kind, Option<Template>)> {
    match library {
        Library::Array { elements, values } => Some((elements.clone(), Kind::Array, *values)),
        Library::Ordered { elements, values, sorted, .. } => Some((elements.iter().map(|&e| Some(e)).collect(), Kind::Ordered { is_sorted: sorted.is_some() }, *values)),
        Library::Bag { elements, counts, values, .. } => {
            // Each element as many times as it holds it, as "do" passes them.
            let mut expanded = Vec::new();
            for (&e, &c) in elements.iter().zip(counts.iter()) {
                expanded.extend(std::iter::repeat(Some(e)).take(c.max(0) as usize));
            }
            Some((expanded, Kind::Bag, *values))
        }
        Library::Set { elements, identity, values, .. } => Some((elements.iter().map(|&e| Some(e)).collect(), Kind::Set { identity: *identity }, *values)),
        Library::Dictionary { entries, identity, .. } => Some((entries.iter().map(|&(k, _)| Some(k)).collect(), Kind::Dictionary { associations: false, identity: *identity }, None)),
        Library::Associations { pairs, identity, .. } => Some((pairs.iter().map(|&p| Some(p)).collect(), Kind::Dictionary { associations: true, identity: *identity }, None)),
        _ => None,
    }
}

/// [MF] The key and data of each entry of a Dictionary: each an object, null, or an instance of
/// `Library::Value` of the template of the part.
fn entries_of<H: Host + ?Sized>(h: &H, object: usize) -> Vec<(Option<usize>, Option<usize>)> {
    match h.library(object) {
        Some(Library::Dictionary { entries, .. }) => entries.iter().map(|&(k, d)| (Some(k), d)).collect(),
        Some(Library::Associations { pairs, .. }) => pairs
            .iter()
            .map(|&p| match h.library(p) {
                Some(Library::Pair { key, data, .. }) => (*key, *data),
                _ => (None, None),
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// [MF] An argument for a part of an entry of a Dictionary: an object reference, or the data of
/// a template.
fn part_passed<H: Host + ?Sized>(h: &H, part: Option<usize>) -> Passed {
    match part.and_then(|p| h.library(p)) {
        Some(Library::Value(_, bytes)) => Passed::Bytes(bytes.clone()),
        _ => Passed::Object(part),
    }
}

/// [MF] Which collection it is, for messages.
fn which_of(kind: &Kind) -> &'static str {
    match kind {
        Kind::Array => "an Array",
        Kind::Ordered { is_sorted: false, .. } => "an OrderedCollection",
        Kind::Ordered { is_sorted: true, .. } => "a SortedCollection",
        Kind::Bag => "a Bag",
        Kind::Set { identity: false, .. } => "a ValueSet",
        Kind::Set { identity: true, .. } => "an IdentitySet",
        Kind::Dictionary { identity: false, .. } => "a Dictionary",
        Kind::Dictionary { identity: true, .. } => "an IdentityDictionary",
    }
}

/// [MF] An iterator method of an Array, OrderedCollection, SortedCollection, Bag, ValueSet or
/// IdentitySet, or `None` if it is not one: then the other methods of the collection.
pub fn iteration<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg], name: &str) -> Result<Option<Iteration>, H::Error> {
    let Some(&method) = ITERATORS.iter().find(|m| m.eq_ignore_ascii_case(name)) else { return Ok(None) };
    let Some((elements, kind, values)) = h.library(object).and_then(elements_of) else { return Ok(None) };
    let which = which_of(&kind);
    let is_sequenced = matches!(kind, Kind::Array | Kind::Ordered { .. });
    let is_dictionary = matches!(kind, Kind::Dictionary { .. });
    let how = match method {
        "do" | "doWithOutCopy" | "reverseDo" | "keysdo" | "associationsDo" | "associationsDoWithOutCopy" => How::Do,
        "keysAndDatado" => How::KeysAndData,
        "withDo" => How::WithDo,
        "findFirst" => How::FindFirst,
        "findLast" => How::FindLast,
        "select" => How::Select,
        "reject" => How::Reject,
        "collect" => How::Collect,
        "detect" => How::Detect,
        _ => How::RemoveAllSuchThat,
    };
    // "reverseDo" of SequencedCollection (clseqn0y) and ValueSet (clvalu0g); "withDo",
    // "keysAndDatado", "findFirst" and "findLast" of SequencedCollection (clseqn12, clseqn0n,
    // clseqn0e, clseqn0f); "removeAllSuchThat" of dynamicArrayedCollection (cldyar0m). A Bag has
    // only those of Collection and "doWithOutCopy" (clbagg05).
    let has_it = match method {
        "reverseDo" => is_sequenced || matches!(kind, Kind::Set { .. }),
        "withDo" | "keysAndDatado" | "findFirst" | "findLast" => is_sequenced,
        "removeAllSuchThat" => matches!(kind, Kind::Ordered { .. }),
        "keysdo" | "associationsDo" | "associationsDoWithOutCopy" => false,
        _ => true,
    };
    if is_dictionary && !OF_DICTIONARY.contains(&method) {
        // A Dictionary is a ValueSet (cldict00): dictinry.cbl does not have "reverseDo",
        // "collect" and "detect" of its own, and those of valueset.cbl and collectn.cbl would pass
        // an entry as the dictionary stores it, the key and the data together.
        return wrong(format!(
            "not supported: the method {method:?} of {which}, which inherits it from ValueSet (cldict00), as dictinry.cbl of Personal COBOL 1.1 does not have it and that of ValueSet would pass an entry as the dictionary stores it, which no page tells of"
        ));
    }
    if !has_it && !is_dictionary {
        return wrong(format!("not supported: the method {method:?} of {which}, which its class does not have: of the iterator methods it has those of Collection (clcoll00) and of its own class"));
    }
    let (message_arg, other) = match (how, arguments) {
        (How::WithDo, [c, m]) => (m, Some(c)),
        (How::WithDo, _) => return wrong("the method \"withDo\" has two parameters, the collection and the Callback (clseqn12)".into()),
        (_, [m]) => (m, None),
        _ => return wrong(format!("the method {method:?} has one parameter, the Callback")),
    };
    let returning = h.returning();
    let gives = match how {
        How::Do | How::KeysAndData | How::WithDo | How::RemoveAllSuchThat => None,
        How::Select | How::Reject | How::Collect => Some("the new collection"),
        How::Detect => Some("the element"),
        How::FindFirst | How::FindLast => Some("the index in PIC S9(9) COMP-5"),
    };
    match (gives, &returning) {
        (None, Some(Given { name: to, .. })) => return wrong(format!("the method {method:?} gives nothing back, but INVOKE has {to} after RETURNING")),
        (Some(what), None) => return wrong(format!("the method {method:?} gives back {what}, but INVOKE has no RETURNING")),
        _ => {}
    }
    if let (How::Select | How::Reject | How::Collect, Some(Given { name: to, shape, .. })) = (how, &returning) {
        if shape & SHAPE_OBJECT == 0 {
            return wrong(format!("the method {method:?} gives back a new collection, but {to} is not an object reference"));
        }
    }
    if let (How::FindFirst | How::FindLast, Some(Given { name: to, size, shape })) = (how, &returning) {
        if *size != 4 || shape & (SHAPE_BINARY | SHAPE_SIGNED) != SHAPE_BINARY | SHAPE_SIGNED {
            return wrong(format!("the method {method:?} gives back PIC S9(9) COMP-5 (clseqn0e, clseqn0f), but {to} is not described so"));
        }
    }
    // "aMessage is a Callback pointing to a method" (clcoll0k).
    if !h.is_object(message_arg) {
        return wrong(format!("the method {method:?} takes a Callback, but {} is not an object reference", h.name_of(message_arg)));
    }
    let callback = match h.object_in(message_arg)? {
        Some(c) if h.is_gone(c) => return wrong(format!("{} refers to a Callback which \"finalize\" destroyed", h.name_of(message_arg))),
        Some(c) => c,
        None => return wrong(format!("the method {method:?} takes a Callback, but {} is null", h.name_of(message_arg))),
    };
    let (receiver, message, stored) = match h.library(callback) {
        Some(Library::Callback { receiver, message, parameters, .. }) => (*receiver, message.clone(), parameters.clone()),
        Some(Library::EntryCallback { .. }) => {
            return wrong(format!("not supported: an entryCallback for {method:?}, as its pages tell of \"a Callback pointing to a method\" (clcoll0k, opfwcl), which an entryCallback is not"));
        }
        _ => return wrong(format!("not supported: {method:?} with {}, which is not a Callback, as its pages tell only of \"a Callback pointing to a method\" (clcoll0k, opfwcl)", h.name_of(message_arg))),
    };
    if let Some(Library::Ordered { sorted: Some(s), .. }) = h.library(object) {
        if s.is_unsorted {
            return wrong(decide("UOO001", h.unspecified(), format!("{method:?} of a SortedCollection after \"addNoSort\" and before \"reSort\": \"Invoking any other methods on the collection without doing the resort has undefined behavior\" (clsrtd03)")));
        }
    }
    // A Bag or ValueSet "stores non-ordered elements" (clbagg00, clvalu00): with two which are
    // not equal, the order in which they are passed could be seen, which no page tells.
    if matches!(kind, Kind::Bag | Kind::Set { .. }) {
        let identity = matches!(kind, Kind::Set { identity: true, .. });
        let equal = equality_in(&*h, method, identity, values);
        let present: Vec<usize> = elements.iter().flatten().copied().collect();
        if let Some(&first) = present.first() {
            for &e in &present[1..] {
                if first_of(&[first], Some(e), &equal)?.is_none() {
                    return wrong(format!("not supported: {method:?} of {which} with elements which are not equal, as it \"stores non-ordered elements\" (clbagg00, clvalu00) and no page tells in which order it passes them"));
                }
            }
        }
    }
    // The entries of a Dictionary are passed in their order, which no page tells (see
    // `UNSEEN_ORDER`), so only where it cannot be seen: one entry or none, or the data of entries
    // whose data are all the same, as "do", "doWithOutCopy", "select" and "reject" pass them; the
    // new dictionary of "select" and "reject" is checked at the end (see `Iteration::finish`).
    // Their keys and associations are never the same.
    let (part, entries) = if is_dictionary {
        let part = match method {
            "keysdo" => Part::Key,
            "keysAndDatado" => Part::KeyAndData,
            "associationsDo" | "associationsDoWithOutCopy" => Part::Association,
            _ => Part::Data,
        };
        if elements.len() > 1 && (part != Part::Data || !super::all_the_same(&*h, entries_of(&*h, object).into_iter().map(|(_, d)| d))) {
            let what = if part == Part::Data { " whose data are not all the same" } else { "" };
            return wrong(format!("not supported: {method:?} of {which} of more than one entry{what}, as it passes them in the order of the entries, {}", super::UNSEEN_ORDER));
        }
        if part == Part::Association && !elements.is_empty() && matches!(kind, Kind::Dictionary { associations: false, .. }) {
            // "passing each association as a parameter" (cldict04, cldict12): associationsDo of
            // dictinry.cbl sends "doWithOutCopy" of ValueSet, which passes the key and the data of
            // a dictionary "ofValues" as it stores them, not an instance of Association.
            return wrong(format!(
                "not supported: {method:?} of {which} \"ofValues\", which holds no instances of Association: its page passes \"each association\" (cldict04, cldict12), but dictinry.cbl of Personal COBOL 1.1 passes the key and the data as the dictionary stores them"
            ));
        }
        (Some(part), entries_of(&*h, object))
    } else {
        (None, Vec::new())
    };
    let mut order: Vec<(usize, Option<usize>)> = elements.iter().enumerate().map(|(i, &e)| (i + 1, e)).collect();
    if method == "reverseDo" && is_sequenced || how == How::FindLast {
        order.reverse();
    }
    let others = match other {
        Some(c) => {
            // "If acollection is of different size to this collection then raise an exception"
            // (clseqn12): exception 6 of sequence.cbl, "Collections are of differing sizes"
            // (oocobol.err of Personal COBOL 1.1). Its elements come by "at", so it is one
            // which has indices.
            let Some(o) = (if h.is_object(c) { h.object_in(c)? } else { None }) else {
                return wrong(format!("the method \"withDo\" takes a collection, but {} is not an object reference to one", h.name_of(c)));
            };
            let Some((theirs, their_kind, _)) = h.library(o).and_then(elements_of) else {
                return wrong(format!("not supported: \"withDo\" with {}, which is not an Array, OrderedCollection or SortedCollection", h.name_of(c)));
            };
            if !matches!(their_kind, Kind::Array | Kind::Ordered { .. }) {
                return wrong(format!("not supported: \"withDo\" with {}, which is not an Array, OrderedCollection or SortedCollection, as sequence.cbl of Personal COBOL 1.1 sends \"at\" to it", h.name_of(c)));
            }
            if theirs.len() != elements.len() {
                return raised(format!("Collections are of differing sizes, for \"withDo\" of {which} of {} elements with {}, which has {}", elements.len(), h.name_of(c), theirs.len()));
            }
            if values.is_some() || h.library(o).and_then(elements_of).is_some_and(|(_, _, v)| v.is_some()) {
                return wrong(decide("UOO033", h.unspecified(), "not supported: \"withDo\" with collections \"ofValues\", as sequence.cbl of Personal COBOL 1.1 passes the data of the other collection with the length of the elements of this one, which the pages do not tell of".into()));
            }
            let Some(theirs) = theirs.into_iter().collect::<Option<Vec<_>>>() else {
                return wrong(decide("UOO026", h.unspecified(), format!("not supported: \"withDo\" with {}, an Array with an element which \"atPut\" did not store, as the class library reference does not tell what it holds", h.name_of(c))));
            };
            theirs
        }
        None => Vec::new(),
    };
    // Those which sequence.cbl and valueset.cbl have read the collection itself; "select" and
    // "reject" of an OrderedCollection or SortedCollection are those of dynarray.cbl, which
    // reads the copy; those of a Bag and ValueSet are those of collectn.cbl, which sends "do".
    // Of a Dictionary, "associationsDo" makes a copy but sends "associationsDoWithOutCopy" to
    // the dictionary itself (dictinry.cbl).
    let reads_itself = method == "doWithOutCopy"
        || matches!(how, How::FindFirst | How::FindLast | How::RemoveAllSuchThat)
        || (matches!(how, How::Select | How::Reject) && matches!(kind, Kind::Array))
        || part == Some(Part::Association);
    Ok(Some(Iteration {
        collection: object,
        name: method.to_string(),
        how,
        callback,
        receiver,
        message,
        stored,
        values,
        order,
        others,
        next: 0,
        expected: reads_itself.then_some(elements),
        kept: Vec::new(),
        found: None,
        asked: None,
        removed: 0,
        quit: false,
        part,
        entries,
    }))
}

impl Iteration {
    /// [MF] The call which comes next, with what the last one gave back, or `None` if the
    /// elements have all been passed: then [`Iteration::finish`].
    pub fn next<H: Host + ?Sized>(&mut self, h: &mut H, answered: Option<Answered>) -> Result<Option<Call>, H::Error> {
        if let Some((index, element)) = self.asked.take() {
            let answered = answered.expect("the method gave back its answer");
            match self.how {
                How::Do | How::KeysAndData | How::WithDo => {}
                How::Select | How::Reject | How::Detect | How::FindFirst | How::FindLast | How::RemoveAllSuchThat => {
                    let Answered::Bytes(bytes) = answered else { unreachable!("a pic x comp-5 is data") };
                    let is_true = match bytes[..] {
                        [1] => true,
                        [0] => false,
                        _ => {
                            return wrong(format!(
                                "the method {:?} gave back {} to {:?}, which takes 1 or 0 in a pic x comp-5 (clcoll11, clcoll0w, clcoll0h, clseqn0e, cldyar0m)",
                                self.message, bytes.first().copied().unwrap_or(0), self.name
                            ));
                        }
                    };
                    match self.how {
                        How::Select if is_true => self.kept.push(Kept::Element(element)),
                        How::Reject if !is_true => self.kept.push(Kept::Element(element)),
                        How::Detect | How::FindFirst | How::FindLast if is_true => {
                            self.found = Some((index, element));
                            self.next = self.order.len();
                        }
                        How::RemoveAllSuchThat if is_true => {
                            let at = index - 1 - self.removed;
                            // As "removeAtIndex" (dynarray.cbl), before the next element.
                            self.expected.as_mut().expect("it reads the collection itself").remove(at);
                            self.removed += 1;
                            if let Some(Library::Ordered { mut elements, capacity, values, sorted }) = h.library(self.collection).cloned() {
                                if at < elements.len() {
                                    elements.remove(at);
                                }
                                h.set_library(self.collection, Library::Ordered { elements, capacity, values, sorted });
                            }
                        }
                        _ => {}
                    }
                }
                How::Collect => {
                    match (answered, self.values) {
                        (Answered::Object(Some(o)), None) => self.kept.push(Kept::Element(Some(o))),
                        (Answered::Object(None), None) => {
                            return wrong(format!("not supported: \"collect\" whose method {:?} gave back null, as no page tells whether the new collection stores it", self.message));
                        }
                        (Answered::Bytes(bytes), Some(_)) => self.kept.push(Kept::Data(bytes)),
                        _ => unreachable!("the method gives back an element of the kind of the collection"),
                    }
                }
            }
        }
        if let Some(expected) = &self.expected {
            let now = match h.library(self.collection).filter(|_| !h.is_gone(self.collection)) {
                Some(l) => elements_of(l).map(|(e, ..)| e),
                None => None,
            };
            if now.as_ref() != Some(expected) {
                return wrong(format!(
                    "not supported: {:?} of a collection which the method {:?} changed, as it reads the collection itself at each element (sequence.cbl, dynarray.cbl, valueset.cbl of Personal COBOL 1.1) and no page tells which elements it passes then",
                    self.name, self.message
                ));
            }
        }
        let quits = self.quit && !matches!(self.how, How::FindFirst | How::FindLast | How::RemoveAllSuchThat);
        if quits || self.next >= self.order.len() {
            return Ok(None);
        }
        let (index, element) = self.order[self.next];
        self.next += 1;
        let Some(e) = element else {
            return wrong(decide("UOO026", h.unspecified(), format!("not supported: {:?} of an Array with an element which \"atPut\" did not store, as the class library reference does not tell what it holds", self.name)));
        };
        let passed = match self.part {
            // dictinry.cbl: the data, the key, the two, or the association, of the copy which
            // "do" and the others made, or of the dictionary itself.
            Some(part) => {
                let (key, data) = self.entries[index - 1];
                match part {
                    Part::Data => vec![part_passed(&*h, data)],
                    Part::Key => vec![part_passed(&*h, key)],
                    Part::KeyAndData => vec![part_passed(&*h, key), part_passed(&*h, data)],
                    Part::Association => vec![Passed::Object(Some(e))],
                }
            }
            None => self.passed_of_collection(h, index, e),
        };
        let answer = match self.how {
            How::Do | How::KeysAndData | How::WithDo => Answer::Nothing,
            How::Collect => Answer::Element,
            _ => Answer::Boolean,
        };
        self.asked = Some((index, element));
        Ok(Some(Call { receiver: self.receiver, message: self.message.clone(), stored: self.stored.clone(), passed, answer }))
    }

    /// [MF] What an iterator of a collection which is not a Dictionary passes of an element.
    fn passed_of_collection<H: Host + ?Sized>(&self, h: &H, index: usize, e: usize) -> Vec<Passed> {
        let passed_element = match self.values {
            None => Passed::Object(Some(e)),
            Some(_) => {
                let Some(Library::Value(_, bytes)) = h.library(e) else { unreachable!("an element of a collection of values is one") };
                Passed::Bytes(bytes.clone())
            }
        };
        match self.how {
            How::KeysAndData => {
                let i = index as i32;
                vec![Passed::Bytes(if h.is_little_endian() { i.to_le_bytes() } else { i.to_be_bytes() }.to_vec()), passed_element]
            }
            How::WithDo => vec![passed_element, Passed::Object(Some(self.others[index - 1]))],
            _ => vec![passed_element],
        }
    }

    /// [MF] Why the method of the Callback does not fit what the iterator passes and takes:
    /// `parameters` is how many it has, `given` what it gives back: its name, size, and whether
    /// it is an object reference or a number.
    pub fn misfit(&self, call: &Call, what: &str, parameters: usize, given: Option<(&str, usize, bool, bool)>) -> Option<String> {
        let count = call.stored.len() + call.passed.len();
        let (message, name) = (&self.message, &self.name);
        if parameters != count {
            return Some(format!("the Callback passes {count} parameters to {message:?} for {name:?}, {} which \"new\" stored and {} of {name:?}, but the method of {what} has {parameters} (clcalb05, opfwcl)", call.stored.len(), call.passed.len()));
        }
        match (call.answer, given) {
            (Answer::Nothing, None) => None,
            (Answer::Nothing, Some((g, ..))) => Some(format!("not supported: the method {message:?} of {what} gives back {g}, but the method of {name:?} gives nothing back in its interface (opfwcl), and no page tells what is done with it")),
            (Answer::Boolean, Some((_, 1, false, true))) => None,
            (Answer::Boolean, Some((g, ..))) => Some(format!("the method {message:?} of {what} gives back {g}, but {name:?} takes 1 or 0 in a pic x comp-5 (clcoll11, clcoll0w, clcoll0h, clseqn0e, cldyar0m)")),
            (Answer::Boolean, None) => Some(format!("the method {message:?} of {what} gives nothing back, but {name:?} takes 1 or 0 in a pic x comp-5 (clcoll11, clcoll0w, clcoll0h, clseqn0e, cldyar0m)")),
            (Answer::Element, Some((g, size, is_object, _))) => match self.values {
                None if is_object => None,
                None => Some(format!("the method {message:?} of {what} gives back {g}, but \"collect\" of a collection of objects takes an object reference (opfwcl, clcoll0b)")),
                Some(t) if !is_object && size == t.size => None,
                Some(t) => Some(format!("the method {message:?} of {what} gives back {g}, but \"collect\" of a collection of values takes data of {} bytes, \"an element of the same type as the elements in this collection\" (clseqn03)", t.size)),
            },
            (Answer::Element, None) => Some(format!("the method {message:?} of {what} gives nothing back, but \"collect\" takes \"an element of the same type as the elements in this collection\" (clseqn03)")),
        }
    }

    /// [MF] What the iterator method gives back, when the elements have all been passed or
    /// "quitIteration" quit, and what "removeAllSuchThat" leaves of the collection.
    pub fn finish<H: Host>(self, h: &mut H) -> Result<(), H::Error> {
        let name = self.name.as_str();
        let Some((elements, kind, values)) = h.library(self.collection).and_then(elements_of) else {
            return wrong(format!("not supported: {name:?} of a collection which the method {:?} destroyed, as no page tells what it gives back then", self.message));
        };
        match self.how {
            How::Do | How::KeysAndData | How::WithDo | How::RemoveAllSuchThat => Ok(()),
            How::FindFirst | How::FindLast => h.give_integer(name, self.found.map_or(0, |(i, _)| i as i32)),
            How::Detect => match self.found {
                Some((_, e)) => give_element(h, name, e, values),
                // "If no element causes lnkMessage to return true then an exception is raised"
                // (clcoll0h): exception 12 of collectn.cbl, "The element searched for does not
                // exist" (oocobol.err of Personal COBOL 1.1).
                None => raised(format!("The element searched for does not exist, for \"detect\" of {}, as {:?} gave back 1 for none of its elements", which_of(&kind), self.message)),
            },
            How::Select | How::Reject | How::Collect => {
                // "Returns a new collection of the same species as this collection" (clcoll11,
                // clcoll0w, clcoll0b): by "copyEmpty", and "add" of each element, but for an
                // Array "copyEmptyWithSize" of as many as "select" or "reject" found, and
                // "atPut" at the index of each which "collect" passed (sequence.cbl).
                let len = elements.len();
                let mut kept: Vec<Option<usize>> = Vec::new();
                for k in self.kept {
                    kept.push(match (k, values) {
                        (Kept::Element(e), _) => e,
                        (Kept::Data(bytes), Some(t)) => Some(h.new_library(Library::Value(t, bytes), false)),
                        (Kept::Data(_), None) => unreachable!("data is kept of a collection of values"),
                    });
                }
                match kind {
                    Kind::Dictionary { .. } => {
                        // Of more than one entry, whose data are all the same: which entries it
                        // holds can be seen unless it holds all or none.
                        if self.order.len() > 1 && !kept.is_empty() && kept.len() < self.order.len() {
                            return wrong(format!(
                                "not supported: {name:?} of {} of more than one entry whose method {:?} gave back 1 for some of them but not for all, as which entries the new dictionary holds depends on the order in which it passed them, {}",
                                which_of(&kind),
                                self.message,
                                super::UNSEEN_ORDER
                            ));
                        }
                        // "A new dictionary is created and returned in anewdictionary" (cldict11,
                        // cldict0w): "copyEmpty" and "add" of each entry (dictinry.cbl), the key
                        // and data of one "ofValues", or the association itself of one
                        // "ofAssociations", whose "add" stores its handle.
                        // "add" sends "hash" and "equal" to keys which have them (see `hashing`),
                        // which is not executed here.
                        let held = match h.library(self.collection) {
                            Some(Library::Associations { identity, keys, .. }) => (!*identity && keys.is_none()).then(|| kept.iter().flatten().map(|&p| match h.library(p) {
                                Some(Library::Pair { key, .. }) => *key,
                                _ => None,
                            }).collect::<Vec<_>>()),
                            Some(Library::Dictionary { identity, keys, .. }) => (!*identity && keys.is_none()).then(|| kept.clone()),
                            _ => None,
                        };
                        for k in held.into_iter().flatten().flatten() {
                            if h.library(k).is_some() {
                                continue;
                            }
                            for own in ["hash", "equal"] {
                                if let Some(class) = h.own_method(k, own)? {
                                    return wrong(format!("not supported: {name:?} of a Dictionary which holds a key of {class}, which has a method {own:?} of its own, which \"add\" of the new dictionary sends"));
                                }
                            }
                        }
                        let table = super::hashing::copied(len, kept.iter().flatten().count());
                        let made = match h.library(self.collection).cloned() {
                            Some(Library::Associations { identity, keys, data, .. }) => Library::Associations { pairs: kept.into_iter().flatten().collect(), identity, keys, data, table },
                            Some(Library::Dictionary { identity, keys, data, .. }) => {
                                let mut entries = Vec::new();
                                for k in kept.into_iter().flatten() {
                                    let at = self.order.iter().position(|&(_, e)| e == Some(k)).expect("a kept entry was passed");
                                    let (_, d) = self.entries[at];
                                    // The data of a template are copied, as "add" moves them.
                                    let copy = |h: &mut H, p: Option<usize>| match p.and_then(|p| h.library(p)).cloned() {
                                        Some(Library::Value(t, bytes)) => Some(h.new_library(Library::Value(t, bytes), false)),
                                        _ => p,
                                    };
                                    let key = copy(h, Some(k)).expect("a key");
                                    let d = copy(h, d);
                                    entries.push((key, d));
                                }
                                Library::Dictionary { entries, identity, keys, data, table }
                            }
                            _ => unreachable!("it is a Dictionary"),
                        };
                        let made = h.new_library(made, false);
                        h.give_object(name, Some(made))
                    }
                    Kind::Array => {
                        if self.how == How::Collect {
                            kept.resize(len, None);
                        }
                        let n = kept.len();
                        give_copy(h, name, Species::Array, kept, n, values)
                    }
                    Kind::Ordered { is_sorted, .. } => {
                        // That of a SortedCollection is an OrderedCollection, "the species of
                        // SortedCollections" (clsrtd0d), of the size of this one.
                        give_copy(h, name, Species::Ordered { capacity: len, is_sorted }, kept, len, values)
                    }
                    Kind::Bag => {
                        // "select" and "reject" of collectn.cbl: "copyEmpty" of the size of this
                        // one, then "add" of each element which it keeps.
                        let mut made_elements = Vec::new();
                        let mut counts = Vec::new();
                        let mut table = super::Table::new(len);
                        for e in kept.into_iter().map(|e| e.expect("an element")) {
                            super::bag_add(&*h, name, &mut table, &mut made_elements, &mut counts, e, 1, "a Bag")?;
                        }
                        let made = h.new_library(Library::Bag { elements: made_elements, counts, values, table }, false);
                        h.give_object(name, Some(made))
                    }
                    Kind::Set { identity } => {
                        // "add" of an element which is there leaves the set as it is.
                        let which = if identity { "an IdentitySet" } else { "a ValueSet" };
                        let mut members: Vec<usize> = Vec::new();
                        let mut table = super::Table::new(len);
                        for e in kept.into_iter().flatten() {
                            super::set_insert(&*h, name, &mut table, &mut members, e, identity, which)?;
                        }
                        let made = h.new_library(Library::Set { elements: members, identity, values, table }, false);
                        h.give_object(name, Some(made))
                    }
                }
            }
        }
    }
}

/// [MF] Whether it is "quitIteration" of an Array, OrderedCollection, SortedCollection, Bag,
/// ValueSet or IdentitySet, which "quits the lowest level of iteration over this collection"
/// (clcoll0v): the interpreter or compiled program marks it on the last [`Iteration`], if that
/// is one over this collection. With none, it does nothing, as "quitIteration" of collectn.cbl
/// of Personal COBOL 1.1 sets "ooquit", which each iteration sets back before it starts.
pub fn quits_iteration<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg], name: &str) -> Result<bool, H::Error> {
    if !name.eq_ignore_ascii_case("quitIteration") || h.library(object).and_then(elements_of).is_none() {
        return Ok(false);
    }
    if !arguments.is_empty() {
        return wrong("the method \"quitIteration\" has no parameters, but INVOKE has USING".into());
    }
    if let Some(Given { name: to, .. }) = h.returning() {
        return wrong(format!("the method \"quitIteration\" gives nothing back, but INVOKE has {to} after RETURNING"));
    }
    Ok(true)
}

/// [MF] Why "quitIteration" of this collection is refused while the last iteration is over
/// another one: the page tells of "the lowest level of iteration over this collection"
/// (clcoll0v), but "ooquit" of collectn.cbl of Personal COBOL 1.1 quits the lowest level of
/// any.
pub fn quit_elsewhere_refused() -> String {
    "not supported: \"quitIteration\" of a collection while the lowest level of iteration is over another one, as its page tells of \"the lowest level of iteration over this collection\" (clcoll0v), but collectn.cbl of Personal COBOL 1.1 quits the lowest level of any".into()
}

impl Iteration {
    /// [MF] The template of the collection, if it is one "ofValues".
    pub fn values(&self) -> Option<Template> {
        self.values
    }
}
