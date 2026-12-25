//! [MF] The table of a Dictionary of object keys, as dictinry.cbl and valueset.cbl of Personal
//! COBOL for Windows 1.1 keep it, where the pages do not tell: a Dictionary "capable of holding a
//! number of associations indicated by lnkSize" (cldict0u, cldict0r) has as many places, and
//! "grows automatically if more elements than this are added" (7.3).
//!
//! "findKey" sends "hash" to the key, whose remainder by the capacity, plus 1, is the place where
//! it starts to look, and sends "equal" to the key in each place which is not empty, with the key
//! which it looks for, until one says true or a place is empty, going round from the last place to
//! the first. "atPut" and "add" grow it first, before they look, when seven tenths of the capacity
//! is not more than the number of entries: to (capacity + 5) * 2 places, into which "grow" adds the
//! entries again in the order of their places, "add" sending "hash" to each key and "equal" to the
//! key of the entry which it adds (of one "ofValues", by "equalbyLengthValue" of Association) or to
//! the key in the place (of one "ofAssociations", by "equal" of the association, of Intrinsic).
//! "removeKey" empties the place, and "fixCollisionsFrom" puts each entry in the places after it,
//! until an empty one, where "findElement" finds it as "add" does.
//!
//! The places are known while each key has a "hash" written in COBOL: "hash" of Base gives the
//! object handle (base.cbl), and "hash" of the other classes of the class library is not told. A
//! key with an "equal" of its own and the "hash" of another class, which would be compared with the
//! keys in places which no page tells, is not executed; nor is a key with a "hash" of its own in a
//! dictionary which holds keys without one, or the other way round.

use std::collections::BTreeMap;

use super::{are_equal_in, decide, hash_of, wrong, Ask, Host, Library, Passed, Takes};

/// [MF] The capacity of a Dictionary, and the entry in each of its places while they are known.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub capacity: usize,
    /// The index of the entry, among the entries of the dictionary, in each place which is not
    /// empty, by the place, counted from 0.
    pub slots: Option<BTreeMap<usize, usize>>,
}

impl Table {
    /// An empty table of this capacity.
    pub fn new(capacity: usize) -> Table {
        Table { capacity, slots: Some(BTreeMap::new()) }
    }

    /// Whether "atPut" and "add" grow it before they add to these entries: "multiply capacity by 7
    /// giving growthLimit, divide 10 into growthLimit, if growthLimit <= numberelements".
    pub fn is_full(&self, entries: usize) -> bool {
        self.capacity * 7 / 10 <= entries
    }

    /// The table of the entries after the one at `row` is removed, which the places do not hold.
    fn renumbered(&self, row: usize) -> Table {
        let slots = self.slots.as_ref().map(|s| s.iter().map(|(&p, &r)| (p, if r > row { r - 1 } else { r })).collect());
        Table { capacity: self.capacity, slots }
    }
}

/// [MF] Where "findKey" found a key: the index of its entry, and the place, if it is known, where
/// it found it or where it stopped at an empty one.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Found {
    pub row: Option<usize>,
    pub slot: Option<usize>,
}

/// Whether a key has an "equal" written in COBOL, and a "hash" which is known: written in COBOL, or
/// of intrinsic data, which "findKey" sends "as keytemplate" (dictinry.cbl; see `hash_of`).
fn own<H: Host + ?Sized>(h: &H, key: usize) -> Result<(bool, bool), H::Error> {
    match h.library(key) {
        Some(Library::Value(t, bytes)) => return Ok((false, hash_of(*t, bytes, h.is_little_endian()).is_some())),
        Some(_) => return Ok((false, false)),
        None => {}
    }
    Ok((h.own_method(key, "equal")?.is_some(), h.own_method(key, "hash")?.is_some()))
}

/// [MF] The place where "findKey" starts to look for a key: "hash" of it, "divide anindex by asize
/// giving temp remainder anindex, add 1 to anindex", counted here from 0.
fn start<H: Host + ?Sized>(h: &H, key: usize, capacity: usize, by: &str) -> Result<usize, H::Error> {
    let hash = match h.library(key) {
        Some(Library::Value(t, bytes)) => hash_of(*t, bytes, h.is_little_endian()).expect("its hash is known"),
        _ => h.ask_integer(Ask::new(key, "hash", Vec::new(), Takes::Integer, by))?,
    };
    if hash < 0 {
        return wrong(format!(
            "not supported: \"hash\" of {} gave back {hash} to {by}, whose remainder by the capacity, plus 1, is the place where dictinry.cbl looks, which is then not in the table, as no page tells what it does then",
            h.object_for_people(key)
        ));
    }
    if capacity == 0 {
        return wrong(format!("not supported: {by} of a capacity of 0, by which dictinry.cbl divides the \"hash\" of the key, as no page tells what it does then"));
    }
    Ok(hash as usize % capacity)
}

/// [MF] What "equal" sent to `receiver` with `other` gives back: of a method written in COBOL, or
/// of Base, which "simply compares the object references" (17.2.1), or of the class library.
fn equal_to<H: Host + ?Sized>(h: &H, method: &str, receiver: usize, other: usize, by: &str) -> Result<bool, H::Error> {
    if h.library(receiver).is_some() {
        return are_equal_in(h, method, Some(receiver), Some(other), None);
    }
    if h.own_method(receiver, "equal")?.is_none() {
        return Ok(receiver == other);
    }
    h.ask_flag(Ask::new(receiver, "equal", vec![Passed::Object(Some(other))], Takes::Flag, by))
}

/// [MF] Goes through the places from `start` until `equal` of the entry in one is true, or one is
/// empty.
fn probe<E: From<String>>(slots: &BTreeMap<usize, usize>, capacity: usize, start: usize, by: &str, mut equal: impl FnMut(usize) -> Result<bool, E>) -> Result<Found, E> {
    let mut i = start;
    for _ in 0..capacity {
        match slots.get(&i).copied() {
            None => return Ok(Found { row: None, slot: Some(i) }),
            Some(r) if equal(r)? => return Ok(Found { row: Some(r), slot: Some(i) }),
            Some(_) => i = (i + 1) % capacity,
        }
    }
    wrong(format!("not supported: {by} which goes round all the {capacity} places of its table without an empty one or an equal key, where dictinry.cbl does not stop"))
}

/// [MF] "findKey" of a key among the keys of the entries of a Dictionary of object keys, which is
/// not an IdentityDictionary.
pub fn find_key<H: Host + ?Sized>(h: &H, method: &str, table: &Table, keys: &[usize], key: usize, by: &str) -> Result<Found, H::Error> {
    let (_, hashes) = own(h, key)?;
    match &table.slots {
        Some(slots) if hashes => {
            let at = start(h, key, table.capacity, by)?;
            probe(slots, table.capacity, at, by, |r| equal_to(h, method, keys[r], key, by))
        }
        Some(_) => {
            // Each key has a "hash" of its own, and so is not this one; their "equal" of Base
            // compares the object references.
            for &k in keys {
                if let Some(class) = h.own_method(k, "equal")? {
                    return wrong(format!(
                        "not supported: {method:?} of {by} with {}, which has no \"hash\" written in COBOL, where it holds a key of {class}, which has an \"equal\" of its own: which keys \"findKey\" sends \"equal\" to depends on the place where it starts, of a \"hash\" of the class library, for which the places are not kept, as that of Base is the object handle, which no page tells",
                        h.object_for_people(key)
                    ));
                }
            }
            Ok(Found { row: None, slot: None })
        }
        None => {
            // No key has methods written in COBOL, and so their order does not change what
            // "equal" of each gives back.
            if hashes {
                start(h, key, table.capacity, by)?;
            }
            for (r, &k) in keys.iter().enumerate() {
                if equal_to(h, method, k, key, by)? {
                    return Ok(Found { row: Some(r), slot: None });
                }
            }
            Ok(Found { row: None, slot: None })
        }
    }
}

/// [MF] Whether a key may be stored as a new entry in a table of these keys, where "findKey" did
/// not find it.
pub fn storable<H: Host + ?Sized>(h: &H, method: &str, table: &Table, keys: &[usize], key: usize, by: &str) -> Result<(), H::Error> {
    // Intrinsic data are compared by their bytes, and so the places matter only to what
    // "setkey" of an association does (see `key_settable`).
    if matches!(h.library(key), Some(Library::Value(..))) {
        return Ok(());
    }
    let (equals, hashes) = own(h, key)?;
    let what = h.object_for_people(key);
    if equals && !hashes {
        return wrong(format!(
            "not supported: {method:?} of {by} with {what}, which has an \"equal\" of its own but not a \"hash\": that of Base is the object handle (base.cbl), and so which keys \"findKey\" sends \"equal\" to depends on places which no page tells"
        ));
    }
    match (&table.slots, hashes) {
        (Some(_), true) | (None, false) => Ok(()),
        (Some(_), false) if keys.is_empty() => Ok(()),
        (Some(_), false) => wrong(format!(
            "not supported: {method:?} of {by} with {what}, which has no \"hash\" written in COBOL, where it holds keys which have one: the place of {what} depends on a \"hash\" of the class library, for which the places are not kept, as that of Base is the object handle, which no page tells, and so do the keys which \"grow\" and \"removeKey\" send \"equal\" to"
        )),
        (None, true) => wrong(format!(
            "not supported: {method:?} of {by} with {what}, which has a \"hash\" written in COBOL, where it holds keys which do not: their places depend on a \"hash\" of the class library, for which the places are not kept, as that of Base is the object handle, which no page tells, and so do the keys which it sends \"equal\" to"
        )),
    }
}

/// [MF] The table after a key which "findKey" did not find is stored as the entry at `row`.
pub fn stored(table: &Table, found: Found, row: usize) -> Table {
    let mut table = table.clone();
    match (&mut table.slots, found.slot) {
        (Some(slots), Some(s)) => {
            slots.insert(s, row);
        }
        (slots, _) => *slots = None,
    }
    table
}

/// [MF] "add" of valueset.cbl and of dictinry.cbl: it grows the table first when seven tenths of
/// its capacity is not more than its entries, to (capacity + 5) * 2 places, adding the entries
/// again in the order of their places; then "findElement" sends "hash" to the element which it
/// adds and "equal" to each element in the places which it probes, from the place of its hash
/// until one says true or a place is empty; if a place is empty it stores it there. `keys` gets
/// the new element at its end; the row of that element, or `None` if an equal one was there.
pub fn inserted<H: Host + ?Sized>(h: &H, method: &str, table: &mut Table, keys: &mut Vec<usize>, element: usize, of_associations: bool, by: &str) -> Result<Option<usize>, H::Error> {
    if table.is_full(keys.len()) {
        *table = grown(h, method, table, keys, of_associations, by)?;
    }
    let found = find_key(h, method, table, keys, element, by)?;
    if found.row.is_some() {
        return Ok(None);
    }
    storable(h, method, table, keys, element, by)?;
    *table = stored(table, found, keys.len());
    keys.push(element);
    Ok(Some(keys.len() - 1))
}

/// [MF] How "add" of the entries again compares a key with the key in a place: of one "ofValues"
/// "equalbyLengthValue" of the Association template sends "equal" to the key which it adds, of
/// one "ofAssociations" "equal" of the association in the place to its key (associtn.cbl).
fn readded<H: Host + ?Sized>(h: &H, method: &str, of_associations: bool, added: usize, there: usize, by: &str) -> Result<bool, H::Error> {
    match of_associations {
        true => equal_to(h, method, there, added, by),
        false => equal_to(h, method, added, there, by),
    }
}

/// [MF] "grow" of valueset.cbl: "add 5 to oldsize giving asize, multiply 2 by asize", and
/// "replaceContentsWith" of dictinry.cbl, which adds each entry again in the order of the places.
pub fn grown<H: Host + ?Sized>(h: &H, method: &str, table: &Table, keys: &[usize], of_associations: bool, by: &str) -> Result<Table, H::Error> {
    let capacity = (table.capacity + 5) * 2;
    let Some(slots) = &table.slots else { return Ok(Table { capacity, slots: None }) };
    let mut new = BTreeMap::new();
    for &row in slots.values() {
        let key = keys[row];
        let at = start(h, key, capacity, by)?;
        let found = probe(&new, capacity, at, by, |r| readded(h, method, of_associations, key, keys[r], by))?;
        if let Some(r) = found.row {
            return wrong(format!(
                "not supported: {method:?} of {by}, whose \"grow\" adds its entries again, where \"equal\" said that {} and {}, two keys which it holds, are equal: \"add\" then leaves one out, which no page tells",
                h.object_for_people(key),
                h.object_for_people(keys[r])
            ));
        }
        new.insert(found.slot.expect("a place"), row);
    }
    Ok(Table { capacity, slots: Some(new) })
}

/// [MF] The table after the entry at `row`, which "findKey" found, is removed: "setEmpty" and
/// "fixCollisionsFrom" of valueset.cbl, which puts each entry in the places after it where
/// "findElement" finds it, until a place is empty.
pub fn removed<H: Host + ?Sized>(h: &H, method: &str, table: &Table, keys: &[usize], found: Found, of_associations: bool, by: &str) -> Result<Table, H::Error> {
    let row = found.row.expect("it found the key");
    let (Some(slots), Some(slot)) = (&table.slots, found.slot) else {
        return Ok(match keys.len() {
            1 => Table::new(table.capacity),
            _ => table.renumbered(row),
        });
    };
    let capacity = table.capacity;
    let mut slots = slots.clone();
    slots.remove(&slot);
    let mut i = (slot + 1) % capacity;
    while let Some(r) = slots.get(&i).copied() {
        let key = keys[r];
        let at = start(h, key, capacity, by)?;
        let there = probe(&slots, capacity, at, by, |q| readded(h, method, of_associations, key, keys[q], by))?;
        match there.row {
            Some(q) if q != r => {
                return wrong(format!(
                    "not supported: {method:?} of {by}, whose \"fixCollisionsFrom\" puts its entries in their places again, where \"equal\" said that {} and {}, two keys which it holds, are equal: it then puts one over the other, which no page tells",
                    h.object_for_people(key),
                    h.object_for_people(keys[q])
                ));
            }
            Some(_) => {}
            None => {
                let j = there.slot.expect("a place");
                if j != i {
                    slots.insert(j, r);
                    slots.remove(&i);
                }
            }
        }
        i = (i + 1) % capacity;
        if i == slot && slots.contains_key(&i) {
            return wrong(format!("not supported: {method:?} of {by}, whose \"fixCollisionsFrom\" goes round all its places, where valueset.cbl does not stop"));
        }
    }
    Ok(Table { capacity, slots: Some(slots) }.renumbered(row))
}

/// [MF] The table of a copy of a dictionary of these keys made by "copyEmpty", of a capacity of
/// the number of entries (collectn.cbl), and "add" of each entry, in the order of the places of
/// `table`, as "deepCopy" of one "ofAssociations" makes it (dictinry.cbl): the keys of the copy, in
/// the order of the entries.
pub fn added_again<H: Host + ?Sized>(h: &H, method: &str, table: &Table, keys: &[usize], of_associations: bool, by: &str) -> Result<(Table, Vec<usize>), H::Error> {
    let order: Vec<usize> = match &table.slots {
        Some(slots) => slots.values().copied().collect(),
        None => (0..keys.len()).collect(),
    };
    let mut copy = Table::new(keys.len());
    let mut rows: Vec<usize> = Vec::new();
    for row in order {
        let key = keys[row];
        let held: Vec<usize> = rows.iter().map(|&r| keys[r]).collect();
        if copy.is_full(held.len()) {
            copy = grown(h, method, &copy, &held, of_associations, by)?;
        }
        // "add" looks for it as "findElement" does: by "equal" of the association in the place, or
        // of its key, as "findKey".
        let found = match &copy.slots {
            Some(slots) if own(h, key)?.1 => {
                let at = start(h, key, copy.capacity, by)?;
                probe(slots, copy.capacity, at, by, |r| readded(h, method, of_associations, key, held[r], by))?
            }
            _ => Found { row: None, slot: None },
        };
        if found.row.is_some() {
            return wrong(format!(
                "not supported: {method:?} of {by}, where \"equal\" said that two keys which it holds are equal, of which \"add\" of the copy leaves one out, which no page tells"
            ));
        }
        storable(h, method, &copy, &held, key, by)?;
        copy = stored(&copy, found, rows.len());
        rows.push(row);
    }
    Ok((copy, rows))
}

/// [MF] The table of a copy of `count` entries of a dictionary which finds its keys otherwise, or
/// which holds keys without methods written in COBOL, made by "copyEmpty", of the capacity of a
/// dictionary of `size` entries (collectn.cbl), which "add" grows: as many places, of which
/// those of the entries are not known, if there are entries.
pub fn copied(size: usize, count: usize) -> Table {
    let mut table = Table::new(size);
    for n in 0..count {
        if table.is_full(n) {
            table.capacity = (table.capacity + 5) * 2;
        }
    }
    if count > 0 {
        table.slots = None;
    }
    table
}

/// [MF] Whether "setkey" or "setValue" of an association which these dictionaries "ofAssociations"
/// hold may give it this key: "move akeyobject to instancedata(1:ksize)" (associtn.cbl), which
/// leaves the association in its place, where "findKey" finds it by the new key only if it
/// starts there or before it. Which place that is is known of a Dictionary whose places are
/// known, and of a key whose "hash" is known.
pub fn key_settable<H: Host + ?Sized>(h: &H, method: &str, holders: &[(bool, Table)], key: Option<usize>) -> Result<(), H::Error> {
    for (identity, table) in holders {
        if *identity {
            return wrong(format!(
                "not supported: {method:?} of an Association which an IdentityDictionary \"ofAssociations\" holds, which then finds it by its new key in the place of the old one, of a hash which idictnry.cbl makes of the object handle or of the bytes of the key, for which the places are not kept"
            ));
        }
        if table.slots.is_none() {
            return wrong(decide("UOO030", h.unspecified(), format!(
                "not supported: {method:?} of an Association which a Dictionary \"ofAssociations\" holds, which then finds it by its new key in the place of the old one, which is not known, as the dictionary holds keys of a \"hash\" of the class library, for which the places are not kept, as that of Base is the object handle, which no page tells"
            )));
        }
        let known = match key {
            Some(k) => own(h, k)?.1,
            None => false,
        };
        if !known {
            return wrong(decide("UOO031", h.unspecified(), format!(
                "not supported: {method:?} of an Association which a Dictionary \"ofAssociations\" holds with a new key whose \"hash\" is not known, by which \"findKey\" would look for it, as that of Base is the object handle, which no page tells"
            )));
        }
    }
    Ok(())
}
