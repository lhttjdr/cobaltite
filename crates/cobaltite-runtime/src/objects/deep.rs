//! [MF] The methods of Collection which make a SortedCollection of the elements, copy them or
//! destroy them, and "displayKeysAndData": "asSortedCollection", "asDefaultSortedCollection",
//! "asSortedCollectionWithSort" (clcoll07, clcoll10, clcoll13), "deepCopy" (clcoll0g, clseqn0a,
//! cldyar0h), "deepFinalizeWithDepth" (clcoll0m, clbagg0e) and "displayKeysAndData" (clcoll0j),
//! of an Array, OrderedCollection, SortedCollection, Bag, ValueSet or IdentitySet.
//!
//! A new SortedCollection sorts its elements as "addAll" does, as collectn.cbl of Personal COBOL
//! for Windows 1.1 (1996) sends "withAll" to SortedCollection, which sends "addAll"; the sort
//! method can be written in COBOL, so that is left to the interpreter and compiled programs
//! ([`Left::Sort`]). "deepCopy" sends "copy" to each element, as collectn.cbl, sequence.cbl and
//! dynarray.cbl do, of a collection of objects; of one "ofValues" it gives back a "copy". Of the
//! class library it copies the elements whose "copy" it has: CharacterArrays, Bags, ValueSets,
//! IdentitySets and Filenames; of an object written in COBOL it asks its own "copy", or makes
//! that of Base. "deepFinalizeWithDepth" sends "finalize" to the elements, then to
//! the collection, as "deepfinalize" of collectn.cbl does, which the interpreter and compiled
//! programs do as for "removeFirstandFinalize" ([`Left::Finalize`]).
//!
//! And the class methods "withAll" of those collections and "withAllandSortMethod" of
//! SortedCollection ([`with_all`]).

use super::{decide, members_for_set, object_of, sequence_in, wrong, Ask, Host, Left, Library, Policy, Sorted, Takes, Template, Text, ARRAY, BAG, IDENTITY_SET, ORDERED, SHAPE_TEXT, SORTED, VALUE_SET};

/// [MF] The names of the methods which [`whole`] executes or refuses.
pub const WHOLES: &[&str] = &["asSortedCollection", "asDefaultSortedCollection", "asSortedCollectionWithSort", "deepCopy", "deepFinalizeWithDepth", "displayKeysAndData"];

/// [MF] The elements of a collection, `None` where "atPut" did not store one of an Array, its
/// template, and which collection it is, for messages.
fn collection(library: &Library) -> Option<(Vec<Option<usize>>, Option<Template>, &'static str)> {
    let all = |elements: &[usize]| elements.iter().map(|&e| Some(e)).collect();
    match library {
        Library::Array { elements, values } => Some((elements.clone(), *values, "an Array")),
        Library::Ordered { elements, values, sorted: None, .. } => Some((all(elements), *values, "an OrderedCollection")),
        Library::Ordered { elements, values, sorted: Some(_), .. } => Some((all(elements), *values, "a SortedCollection")),
        Library::Bag { elements, counts, values, .. } => {
            // Each element as many times as it holds it, as "do" passes them.
            let mut expanded = Vec::new();
            for (&e, &c) in elements.iter().zip(counts.iter()) {
                expanded.extend(std::iter::repeat(Some(e)).take(c.max(0) as usize));
            }
            Some((expanded, *values, "a Bag"))
        }
        Library::Set { elements, identity: false, values, .. } => Some((all(elements), *values, "a ValueSet")),
        Library::Set { elements, identity: true, values, .. } => Some((all(elements), *values, "an IdentitySet")),
        _ => None,
    }
}

/// [MF] "Invoking any other methods on the collection without doing the resort has undefined
/// behavior" (clsrtd03).
fn unsorted<E: From<String>>(policy: &Policy, library: &Library, name: &str) -> Result<(), E> {
    match library {
        Library::Ordered { sorted: Some(s), .. } if s.is_unsorted => wrong(decide("UOO001", policy, format!(
            "{name:?} of a SortedCollection after \"addNoSort\" and before \"reSort\": \"Invoking any other methods on the collection without doing the resort has undefined behavior\" (clsrtd03)"
        ))),
        _ => Ok(()),
    }
}

/// [MF] An object, for messages.
pub(crate) fn described<H: Host + ?Sized>(h: &H, object: usize) -> String {
    match h.library(object) {
        Some(l) => match (collection(l), l) {
            (Some((_, _, which)), _) => which.to_string(),
            (None, Library::Characters(_, t)) => t.a(),
            (None, Library::Filename(_)) => "a Filename".into(),
            (None, l) => format!("an object of the class library of the file {:?}", l.class()),
        },
        None if h.is_class(object) => "a class object".into(),
        None => "an object of a class written in COBOL".into(),
    }
}

/// [MF] One of the methods of [`WHOLES`] sent to a collection: `None` if it is another method or
/// another object; else what is left to the interpreter or compiled program, if anything.
pub fn whole<H: Host>(h: &mut H, object: usize, arguments: &[H::Arg], name: &str) -> Result<Option<Option<Left>>, H::Error> {
    let Some(&method) = WHOLES.iter().find(|m| m.eq_ignore_ascii_case(name)) else { return Ok(None) };
    let Some(library) = h.library(object).cloned() else { return Ok(None) };
    let Some((elements, values, which)) = collection(&library) else { return Ok(None) };
    unsorted::<H::Error>(h.unspecified(), &library, method)?;
    let no_arguments = || -> Result<(), H::Error> {
        match arguments.is_empty() {
            true => Ok(()),
            false => wrong(format!("the method {method:?} has no parameters, but INVOKE has USING")),
        }
    };
    match method {
        "displayKeysAndData" => {
            // "Display the keys and the values of this collection on the screen" (clcoll0j):
            // collectn.cbl sends "keysAndDatado", whose method displays each index with
            // "invoke lnkIndex as cobolcomp5 "display"", then "->" and the element.
            wrong(format!("not supported: \"displayKeysAndData\" of {which}, as Collection displays each index with \"display\" of COBOLComp5 (collectn.cbl of Personal COBOL 1.1), which comp5.cbl does not have, so that of Base would display data, which no page tells"))
        }
        "deepCopy" => {
            no_arguments()?;
            let made = deep_copy(h, &library, &elements, which)?;
            let made = h.new_library(made, false);
            h.give_object(method, Some(made))?;
            Ok(Some(None))
        }
        "deepFinalizeWithDepth" => {
            // "Destroys this collection, and all the elements in it, going down lnkDepth levels.
            // For example, with lnkDepth set to 1, the collection is finalized, and all the
            // elements in it are finalized. With lnkDepth set to 2, any elements in the
            // collection which were themselves collections, also deepFinalize those elements"
            // (clcoll0m); "Destroy this object, and all the elements in it up to a depth
            // lnkDepth" (clbagg0e).
            let [depth] = arguments else { return wrong("the method \"deepFinalizeWithDepth\" has one parameter".into()) };
            let Some(depth) = h.word_in(depth)? else {
                return wrong(format!("the method \"deepFinalizeWithDepth\" takes lnkDepth in PIC 9(9) COMP-5, but {} is not described so", h.name_of(depth)));
            };
            if depth < 1 {
                return wrong(format!("not supported: \"deepFinalizeWithDepth\" with lnkDepth {depth}, as its page tells what 1 and 2 do, going down lnkDepth levels (clcoll0m)"));
            }
            let mut all = Vec::new();
            gathered(h, object, depth, &mut all)?;
            h.give_object(method, None)?;
            Ok(Some(Some(Left::Finalize { elements: all, removed: false })))
        }
        _ => {
            // "Return an instance of SortedCollection with the same elements as this collection.
            // The sort order is determined by the default sort method" (clcoll07, clcoll10); "by
            // the sort method identified by lnkReceiver and lnkMessage" (clcoll13).
            let sort = if method == "asSortedCollectionWithSort" {
                let [receiver, message] = arguments else { return wrong("the method \"asSortedCollectionWithSort\" has two parameters".into()) };
                if values.is_some() {
                    return wrong(format!("not supported: \"asSortedCollectionWithSort\" of {which} \"ofValues\", as the sort method gets object references (opfwcl, rhclex05) and no page tells what it gets for intrinsic data"));
                }
                Some((sort_receiver(h, method, receiver)?, sort_message(h, method, message)?))
            } else {
                no_arguments()?;
                None
            };
            let Some(stored) = elements.iter().copied().collect::<Option<Vec<usize>>>() else {
                return wrong(decide("UOO026", h.unspecified(), format!("not supported: {method:?} of an Array with an element which \"atPut\" did not store, as the class library reference does not tell what it holds")));
            };
            // "withAll" makes it with the template and the size of this one (collectn.cbl).
            let sorted = Sorted { method: sort, is_unsorted: false };
            let made = h.new_library(Library::Ordered { elements: Vec::new(), capacity: stored.len(), values, sorted: Some(sorted) }, false);
            h.give_object(method, Some(made))?;
            Ok(Some(Some(Left::Sort { collection: made, elements: stored })))
        }
    }
}

/// [MF] The receiver of the sort method of "asSortedCollectionWithSort" or
/// "withAllandSortMethod", `method`, which "setSortMethod" also takes (clsrtd0c): an object
/// written in COBOL.
fn sort_receiver<H: Host>(h: &H, method: &str, argument: &H::Arg) -> Result<usize, H::Error> {
    let of = format!("the method {method:?}");
    if !h.is_object(argument) {
        return wrong(format!("{of} takes the receiver in an object reference, but {} is not one", h.name_of(argument)));
    }
    match h.object_in(argument)? {
        Some(o) if h.is_gone(o) => wrong(format!("{} refers to an object which \"finalize\" destroyed", h.name_of(argument))),
        Some(o) if h.library(o).is_none() => Ok(o),
        Some(_) => wrong(format!("not supported: a Callback whose receiver {} is an object of the class library, whose methods are not written in COBOL", h.name_of(argument))),
        None => wrong(format!("not supported: a Callback whose receiver {} is null, the NilObject, whose methods are not written in COBOL", h.name_of(argument))),
    }
}

/// [MF] The name of the sort method in the PIC X(80) lnkMessage, which ends at a space, as for
/// a Callback: "The maximum message length is 30 characters" (clcalb00), and what happens to a
/// longer one the pages do not tell.
fn sort_message<H: Host>(h: &H, method: &str, argument: &H::Arg) -> Result<String, H::Error> {
    let of = format!("the method {method:?}");
    if h.shape(argument) & SHAPE_TEXT == 0 {
        return wrong(format!("{of} takes the name in PIC X(80), but {} is not alphanumeric", h.name_of(argument)));
    }
    let bytes = h.bytes_of(argument)?;
    let name = &bytes[..bytes.iter().position(|&b| b == b' ').unwrap_or(bytes.len())];
    if name.is_empty() {
        return wrong(format!("{of} takes a name, but {} starts with a space", h.name_of(argument)));
    }
    if name.contains(&0) {
        return wrong("not supported: a name with x\"00\" in it for a SortedCollection, as its pages tell only of a space after it".into());
    }
    if name.len() > 30 {
        return wrong(decide("UOO007", h.unspecified(), format!("not supported: a name of {} characters for a SortedCollection, as \"the maximum message length is 30 characters\" and the pages do not tell what happens to a longer one", name.len())));
    }
    h.name_in(name, &format!("the name which {} gives to {of}", h.name_of(argument)))
}

/// [MF] What "deepCopy" makes: "a copy of this collection, with a copy of all the elements in
/// the collection" (clcoll0g); "a new collection of the same species and size as this
/// collection, containing fresh copies of its elements" (clseqn0a, cldyar0h). That is, as
/// collectn.cbl, sequence.cbl and dynarray.cbl have it, "copyEmpty", which makes one of the
/// species of this one with its size, and the copies in the order of the elements, which "add"
/// adds, so a ValueSet keeps one of equal copies; and for a collection "ofValues" a "copy"
/// (clcoll0d, clbagg04, clvalu05). The "copy" of each element written in COBOL with a "copy" of
/// its own is asked before anything is made (see `asking`).
fn deep_copy<H: Host>(h: &mut H, library: &Library, elements: &[Option<usize>], which: &str) -> Result<Library, H::Error> {
    match library {
        // "Return OrderedCollection as the species of SortedCollections" (clsrtd0d), but of one
        // "ofValues" dynarray.cbl gives back a "copy", a SortedCollection.
        Library::Ordered { values: Some(_), sorted: Some(_), .. } => {
            return wrong("not supported: \"deepCopy\" of a SortedCollection \"ofValues\", as its page tells of a new collection of the same species, an OrderedCollection (cldyar0h, clsrtd0d), but dynarray.cbl of Personal COBOL 1.1 gives back a \"copy\" of it, a SortedCollection".into());
        }
        Library::Set { elements, identity, values: Some(t), table, .. } => return Ok(Library::Set { elements: elements.clone(), identity: *identity, values: Some(*t), table: table.clone() }),
        Library::Array { values: Some(_), .. } | Library::Ordered { values: Some(_), .. } | Library::Bag { values: Some(_), .. } => return Ok(library.clone()),
        _ => {}
    }
    let by = format!("\"deepCopy\" of {which}");
    let mut asked = Vec::new();
    for &e in elements.iter().flatten() {
        if copied(h, which, e)? {
            match h.ask_object(Ask::new(e, "copy", Vec::new(), Takes::Object, &by))? {
                Some(made) => asked.push(made),
                None => {
                    let what = h.object_for_people(e);
                    return wrong(format!("not supported: {by}, to which \"copy\" of {what} gives back null, which it adds to the copy (collectn.cbl, sequence.cbl and dynarray.cbl of Personal COBOL 1.1), as a collection holds no null element"));
                }
            }
        }
    }
    let mut asked = asked.into_iter();
    let mut copies = Vec::new();
    for e in elements {
        copies.push(match e {
            Some(e) => Some(copy_of(h, *e, &mut asked)?),
            None => None,
        });
    }
    let stored = |all: Vec<Option<usize>>| -> Vec<usize> { all.into_iter().map(|e| e.expect("an element of a collection which is not an Array")).collect() };
    Ok(match library {
        Library::Array { .. } => Library::Array { elements: copies, values: None },
        Library::Ordered { .. } => Library::Ordered { elements: stored(copies), capacity: elements.len(), values: None, sorted: None },
        Library::Bag { .. } => {
            // "copyEmpty" of the size of this one, then "add" with each copy ("deepcopyBM" of
            // collectn.cbl), as `bag_add` does.
            let copies = stored(copies);
            let mut made_elements = Vec::new();
            let mut counts = Vec::new();
            let mut table = super::Table::new(copies.len());
            for c in copies {
                super::bag_add(&*h, "deepCopy", &mut table, &mut made_elements, &mut counts, c, 1, "a Bag")?;
            }
            Library::Bag { elements: made_elements, counts, values: None, table }
        }
        Library::Set { identity, .. } => {
            let copies = stored(copies);
            let which = if *identity { "an IdentitySet" } else { "a ValueSet" };
            let mut all = Vec::new();
            let mut table = super::Table::new(copies.len());
            for c in copies {
                super::set_insert(&*h, "deepCopy", &mut table, &mut all, c, *identity, which)?;
            }
            Library::Set { elements: all, identity: *identity, values: None, table }
        }
        _ => unreachable!("a collection"),
    })
}

/// [MF] Whether "deepCopy" of `which` asks the "copy" of an element: one written in COBOL with
/// a "copy" of its own. Before any is asked, what it cannot copy: an element which "finalize"
/// destroyed, has dependents or is one, a class object, one with a delegate, which "copy" of Base
/// would copy, and an object of the class library whose "copy" it does not have.
fn copied<H: Host>(h: &H, which: &str, element: usize) -> Result<bool, H::Error> {
    if h.is_gone(element) {
        return wrong(format!("\"deepCopy\" of {which} sends \"copy\" to an element which \"finalize\" destroyed"));
    }
    let what = described(h, element);
    if h.has_dependents(element) {
        let how = "\"deepCopy\" sends it \"copy\" (collectn.cbl, sequence.cbl and dynarray.cbl of Personal COBOL 1.1)";
        return wrong(super::copied_with_dependents("deepCopy", &format!("{which} with {what}"), how));
    }
    if h.is_class(element) {
        return wrong(format!("not supported: \"deepCopy\" of {which} with a class object, which it sends \"copy\" (collectn.cbl, sequence.cbl and dynarray.cbl of Personal COBOL 1.1), as no page tells what \"copy\" of a class object makes"));
    }
    match h.library(element) {
        None if h.own_method(element, "copy")?.is_some() => Ok(true),
        None if h.has_delegate(element) => wrong(format!(
            "not supported: \"deepCopy\" of {which} with an object which has a delegate, which it sends \"copy\" (collectn.cbl, sequence.cbl and dynarray.cbl of Personal COBOL 1.1), as no page tells whether the copy has it too"
        )),
        None => Ok(false),
        Some(Library::Characters(_, Text::CharacterArray) | Library::Bag { .. } | Library::Filename(_) | Library::Set { .. }) => Ok(false),
        Some(_) => wrong(format!(
            "not supported: \"deepCopy\" of {which} with {what}, which it sends \"copy\" (collectn.cbl, sequence.cbl and dynarray.cbl of Personal COBOL 1.1), as of the class library it copies only CharacterArrays, Bags, ValueSets, IdentitySets and Filenames, whose \"copy\" the class library has"
        )),
    }
}

/// [MF] A copy of an element of "deepCopy", which sends it "copy": "Return a copy of this bag"
/// (clbagg04), "a shallow copy of the receiver" (clvalu05), "Returns a copy of this filename"
/// (clflnm09), and of a CharacterArray "basicCopy" of Base (chararry.cbl of Personal COBOL 1.1),
/// which makes "a shallow copy of the receiver" (clbase03), with its characters; of an object
/// written in COBOL what its own "copy" gave back, the next of `asked`, or else "copy" of Base,
/// "a shallow copy of the receiver" (clbase0d).
fn copy_of<H: Host>(h: &mut H, element: usize, asked: &mut impl Iterator<Item = usize>) -> Result<usize, H::Error> {
    let copy = match h.library(element).cloned() {
        Some(Library::Characters(bytes, Text::CharacterArray)) => Library::Characters(bytes, Text::CharacterArray),
        Some(l @ (Library::Bag { .. } | Library::Filename(_))) => l,
        Some(Library::Set { elements, identity, values, table, .. }) => Library::Set { elements, identity, values, table },
        Some(_) => unreachable!("`copied` refused it"),
        None if h.own_method(element, "copy")?.is_some() => return Ok(asked.next().expect("its \"copy\" was asked")),
        None => return h.shallow_copy(element),
    };
    Ok(h.new_library(copy, false))
}

/// [MF] The objects which "deepFinalizeWithDepth" of `of` sends "finalize", in order:
/// the elements of a collection of objects, as "deepfinalize" of collectn.cbl sends "finalize"
/// to each with "do", then the collection; within `depth` levels, a collection among them gets
/// "deepFinalizeWithDepth" with one level less, so its elements come before it.
fn gathered<H: Host>(h: &H, of: usize, depth: i128, all: &mut Vec<usize>) -> Result<(), H::Error> {
    let library = h.library(of).cloned().expect("a collection");
    let (elements, values, which) = collection(&library).expect("a collection");
    unsorted::<H::Error>(h.unspecified(), &library, "deepFinalizeWithDepth")?;
    if values.is_none() {
        for e in elements.into_iter().flatten() {
            if h.is_gone(e) {
                return wrong(format!("\"deepFinalizeWithDepth\" of {which} sends \"finalize\" to an element which \"finalize\" destroyed"));
            }
            if h.is_class(e) {
                return wrong(format!("not supported: \"deepFinalizeWithDepth\" of {which} with a class object, as no page tells what \"finalize\" does to a class object"));
            }
            match h.library(e) {
                Some(l) if depth > 1 && collection(l).is_some() => {
                    gathered(h, e, depth - 1, all)?;
                    continue;
                }
                Some(Library::Dictionary { .. } | Library::Associations { .. }) if depth > 1 => {
                    return wrong(format!("not supported: \"deepFinalizeWithDepth\" of {which} with a Dictionary or an IdentityDictionary, within lnkDepth levels, as here it goes down only into an Array, OrderedCollection, SortedCollection, Bag, ValueSet or IdentitySet"));
                }
                _ => {}
            }
            once(h, which, e, all)?;
        }
    }
    once(h, which, of, all)
}

/// [MF] An object which "deepFinalizeWithDepth" destroys, which it does not destroy twice.
fn once<H: Host>(h: &H, which: &str, object: usize, all: &mut Vec<usize>) -> Result<(), H::Error> {
    if all.contains(&object) {
        let what = described(h, object);
        return wrong(format!(
            "not supported: \"deepFinalizeWithDepth\" of {which}, which would send \"finalize\" twice to {what}, which it holds more than once, as its page tells that it destroys the elements and not that it destroys one again (clcoll0m)"
        ));
    }
    all.push(object);
    Ok(())
}

/// [MF] "withAll" of Bag, ValueSet, IdentitySet, Array, OrderedCollection and SortedCollection:
/// "Creates a new instance of a collection with the same members as aCollection" (clcoll14,
/// clarrd03); and "withAllandSortMethod" of SortedCollection: "Returns an instance of a
/// SortedCollection containing the elements of aCollection in an order defined by the default
/// sort method (lnkreceiver / lnkSelector)" (clsrtd0e). Where the pages are silent, the class
/// library of Personal COBOL for Windows 1.1 settles it: "ofValues" with the template and the
/// size of aCollection, then "addAll" of it (collectn.cbl); of an Array "atPut" of its elements
/// one after the other, in the order of "do" (arrayed.cbl); of a SortedCollection
/// "setSortMethod" with lnkreceiver and lnkselector before "addAll" (srtdclln.cbl). `None` if
/// it is another method or another class.
pub fn with_all<H: Host>(h: &mut H, class: &str, arguments: &[H::Arg], name: &str) -> Result<Option<Option<Left>>, H::Error> {
    let is = |m: &str| name.eq_ignore_ascii_case(m);
    let (which, a) = match class {
        ARRAY => ("Array", "an Array"),
        ORDERED => ("OrderedCollection", "an OrderedCollection"),
        SORTED => ("SortedCollection", "a SortedCollection"),
        BAG => ("Bag", "a Bag"),
        VALUE_SET => ("ValueSet", "a ValueSet"),
        IDENTITY_SET => ("IdentitySet", "an IdentitySet"),
        _ => return Ok(None),
    };
    let sorting = class == SORTED && is("withAllandSortMethod");
    if !is("withAll") && !sorting {
        return Ok(None);
    }
    let (c, sort) = match arguments {
        [c] if !sorting => (c, None),
        [c, receiver, message] if sorting => (c, Some((receiver, message))),
        _ if sorting => return wrong("the method \"withAllandSortMethod\" has three parameters".into()),
        _ => return wrong("the method \"withAll\" has one parameter".into()),
    };
    let (values, size) = match object_of(h, name, c)?.and_then(|o| h.library(o)) {
        Some(Library::Bag { elements, counts, values, .. }) => (*values, counts.iter().zip(elements.iter()).map(|(&c, _)| c.max(0) as usize).sum()),
        Some(Library::Set { elements, values, .. } | Library::Ordered { elements, values, .. }) => (*values, elements.len()),
        Some(Library::Array { elements, values }) => (*values, elements.len()),
        _ => {
            return wrong(decide("UOO028", h.unspecified(), format!(
                "not supported: {name:?} of {which} with {}, which is not a Bag, ValueSet, IdentitySet, Array, OrderedCollection or SortedCollection, as the class library reference does not tell what the template and the size of another object are",
                h.name_of(c)
            )))
        }
    };
    let library = match class {
        ARRAY | ORDERED => {
            let Some(all) = sequence_in(h, name, a, c, values)? else {
                return wrong(format!("not supported: {name:?} of {which} with {}, which is not an Array, OrderedCollection or SortedCollection, as no page tells in which order it gives its elements", h.name_of(c)));
            };
            match class {
                ARRAY => Library::Array { elements: all.into_iter().map(Some).collect(), values },
                _ => Library::Ordered { elements: all, capacity: size, values, sorted: None },
            }
        }
        BAG => {
            // "withAll" of collectn.cbl: of the size of the collection, then "addAll" with each
            // element ("add" of bag.cbl).
            let members = members_for_set(h, name, a, c, values)?.0;
            let mut elements = Vec::new();
            let mut counts = Vec::new();
            let mut table = super::Table::new(size);
            for m in members {
                super::bag_add(&*h, name, &mut table, &mut elements, &mut counts, m, 1, "a Bag")?;
            }
            Library::Bag { elements, counts, values, table }
        }
        VALUE_SET | IDENTITY_SET => {
            let identity = class == IDENTITY_SET;
            if identity && values.is_some() {
                return wrong(decide("UOO029", h.unspecified(), "not supported: an IdentitySet \"ofValues\", whose elements have no object references to compare, as the class library reference does not tell how it compares them".into()));
            }
            let members = members_for_set(h, name, a, c, values)?.0;
            let which = if identity { "an IdentitySet" } else { "a ValueSet" };
            let mut elements = Vec::new();
            let mut table = super::Table::new(size);
            for m in members {
                super::set_insert(&*h, name, &mut table, &mut elements, m, identity, which)?;
            }
            Library::Set { elements, identity, values, table }
        }
        _ => {
            let method = match sort {
                Some(_) if values.is_some() => {
                    return wrong("not supported: \"withAllandSortMethod\" of a collection \"ofValues\", as the sort method gets object references (opfwcl, rhclex05) and no page tells what it gets for intrinsic data".into());
                }
                Some((receiver, message)) => Some((sort_receiver(h, name, receiver)?, sort_message(h, name, message)?)),
                None => None,
            };
            let members = members_for_set(h, name, a, c, values)?.0;
            let made = h.new_library(Library::Ordered { elements: Vec::new(), capacity: size, values, sorted: Some(Sorted { method, is_unsorted: false }) }, false);
            h.give_object(name, Some(made))?;
            return Ok(Some(Some(Left::Sort { collection: made, elements: members })));
        }
    };
    let made = h.new_library(library, false);
    h.give_object(name, Some(made))?;
    Ok(Some(None))
}
