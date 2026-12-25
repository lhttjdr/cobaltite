//! Collections (LR 23, ch. 6, "PL/SQL Collections and Records"): associative arrays, varrays
//! and nested tables, their elements, and their methods ("Collection Methods"; ch. 14,
//! "Collection Method Invocation"). What no page tells was measured on Oracle AI Database 26ai
//! Free 23.26.4 (2026-12-20); the cases are in tests/cases/collections.toml.

use std::collections::BTreeMap;

use super::{as_text, compare, fitted, raised, text_bytes, value_error, Done, Stop};
use crate::ast::{Binary, Pos};
use crate::value::{Collection, CollectionKind, CollectionType, Type, Value};

/// An index of a collection, as its type has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Key {
    Integer(i32),
    Text(String),
}

impl Key {
    /// The index as a value, as FIRST, LAST, PRIOR and NEXT give it: a PLS_INTEGER, or a VARCHAR2,
    /// which is NULL for the key '' (measured: a('') := 1, then a.FIRST IS NULL).
    pub(super) fn value(self) -> Value {
        match self {
            Key::Integer(i) => Value::Integer(i, false),
            Key::Text(t) => Value::text(t),
        }
    }
}

/// COLLECTION_IS_NULL (LR 23, Table 12-3): a method other than EXISTS, or an element, of a null
/// varray or nested table (measured: the text of 26).
pub(super) fn is_null(at: Pos) -> Stop {
    raised(6531, "ORA-06531: Reference to uninitialized collection", at)
}

/// SUBSCRIPT_OUTSIDE_LIMIT (Table 12-3): an index which is outside of the range of the type.
fn outside_limit(at: Pos) -> Stop {
    raised(6532, "ORA-06532: subscript outside of limit", at)
}

/// SUBSCRIPT_BEYOND_COUNT (Table 12-3): an index beyond the number of elements.
fn beyond_count(at: Pos) -> Stop {
    raised(6533, "ORA-06533: Subscript beyond count", at)
}

/// NO_DATA_FOUND (Table 12-3): an element which was deleted, or a key which an associative array
/// does not have.
fn no_data(at: Pos) -> Stop {
    raised(1403, "ORA-01403: no data found", at)
}

/// A value as the index of a collection of this type, which is not NULL; NULL is ORA-06502
/// (measured: "NULL index table key value", for every kind of collection).
pub(super) fn key(t: &CollectionType, v: &Value, at: Pos) -> Done<Key> {
    // The literal '' is a key of an associative array indexed by string (measured: a('') := 1
    // makes one element), although a VARCHAR2 which is NULL is not.
    let empty_literal = matches!(v, Value::Char(s) | Value::NChar(s) if s.is_empty());
    if v.is_null_like() && !(empty_literal && matches!(t.kind, CollectionKind::Associative { by_text: Some(_) })) {
        return Err(value_error(Some("NULL index table key value"), at));
    }
    match t.kind {
        CollectionKind::Associative { by_text: Some(size) } => {
            let text = as_text(v, at)?;
            // A key longer than VARCHAR2(size) (measured: 'abcd' for VARCHAR2(3)), in bytes of the
            // database character set, which has each character of a key (T0455).
            if text_bytes(&text)? > size as usize {
                return Err(value_error(Some("associative array key violates its type constraints"), at));
            }
            Ok(Key::Text(text))
        }
        // A number is rounded to a PLS_INTEGER (measured: a(1.6) is a(2), a(1.4) is a(1));
        // beyond PLS_INTEGER ORA-01426, a text which is no number ORA-06502.
        _ => match fitted(v.clone(), &Type::Integer { wrap: false, min: i32::MIN, max: i32::MAX, not_null: false }, false, at)? {
            Value::Integer(i, _) => Ok(Key::Integer(i)),
            _ => Err(Stop::Refused("an index of a collection which is no PLS_INTEGER".into())),
        },
    }
}

/// The index of a varray or nested table, if it is within the limit of its type.
fn position(t: &CollectionType, k: &Key, at: Pos) -> Done<usize> {
    let Key::Integer(i) = *k else { return Err(Stop::Refused("a text index of a varray or nested table".into())) };
    let limit = match t.kind {
        CollectionKind::Varray { limit } => limit as i64,
        _ => i32::MAX as i64,
    };
    if i < 1 || i as i64 > limit {
        return Err(outside_limit(at));
    }
    Ok(i as usize - 1)
}

/// The collection of a value of a collection type: NULL is COLLECTION_IS_NULL.
fn existing<'v>(v: &'v Value, at: Pos) -> Done<&'v Collection> {
    match v {
        Value::Collection(c) => Ok(c),
        Value::Null => Err(is_null(at)),
        _ => Err(Stop::Refused("a value which is no collection where one is".into())),
    }
}

fn existing_mut(v: &mut Value, at: Pos) -> Done<&mut Collection> {
    match v {
        Value::Collection(c) => Ok(c),
        Value::Null => Err(is_null(at)),
        _ => Err(Stop::Refused("a value which is no collection where one is".into())),
    }
}

/// An empty collection of a type: what a constructor without values gives, and what an
/// associative array is when it is declared (Table 6-1, Uninitialized Status).
pub(super) fn empty(t: &CollectionType) -> Collection {
    match t.kind {
        CollectionKind::Associative { by_text: Some(_) } => Collection::ByText(BTreeMap::new()),
        CollectionKind::Associative { by_text: None } => Collection::ByInteger(BTreeMap::new()),
        _ => Collection::Array(Vec::new()),
    }
}

/// The initial value of a variable of a collection type: an empty associative array, or a null
/// varray or nested table (Table 6-1).
pub(super) fn initial(t: &CollectionType) -> Value {
    match t.kind {
        CollectionKind::Associative { .. } => Value::Collection(empty(t)),
        _ => Value::Null,
    }
}

/// The constructor of a varray or nested table, with values which are already those of its
/// elements; more values than a varray may have is SUBSCRIPT_OUTSIDE_LIMIT (measured: t(1,2,3,4)
/// for VARRAY(3)).
pub(super) fn constructed(t: &CollectionType, values: Vec<Value>, at: Pos) -> Done<Value> {
    if let CollectionKind::Varray { limit } = t.kind {
        if values.len() > limit as usize {
            return Err(outside_limit(at));
        }
    }
    Ok(Value::Collection(Collection::Array(values.into_iter().map(Some).collect())))
}

/// The element of a collection at an index: of a null collection COLLECTION_IS_NULL, outside of
/// the limit SUBSCRIPT_OUTSIDE_LIMIT, after the last SUBSCRIPT_BEYOND_COUNT, and one which was
/// deleted, or which an associative array does not have, NO_DATA_FOUND (all measured).
pub(super) fn element<'v>(t: &CollectionType, v: &'v Value, k: &Key, at: Pos) -> Done<&'v Value> {
    match (existing(v, at)?, k) {
        (Collection::Array(items), _) => {
            let i = position(t, k, at)?;
            match items.get(i) {
                None => Err(beyond_count(at)),
                Some(None) => Err(no_data(at)),
                Some(Some(e)) => Ok(e),
            }
        }
        (Collection::ByInteger(m), Key::Integer(i)) => m.get(i).ok_or_else(|| no_data(at)),
        (Collection::ByText(m), Key::Text(s)) => m.get(s).ok_or_else(|| no_data(at)),
        _ => Err(Stop::Refused("an index of the wrong kind for its collection".into())),
    }
}

/// The element of a collection at an index, to be assigned: an associative array gets one, and a
/// deleted element of a nested table is restored ("DELETE Collection Method"); `fill` is the value
/// of one which is new, which the assignment replaces.
pub(super) fn element_mut<'v>(t: &CollectionType, v: &'v mut Value, k: &Key, fill: Value, at: Pos) -> Done<&'v mut Value> {
    let i = match k {
        Key::Integer(_) if !matches!(t.kind, CollectionKind::Associative { .. }) => Some(position(t, k, at)?),
        _ => None,
    };
    match (existing_mut(v, at)?, k) {
        (Collection::Array(items), _) => {
            let i = i.unwrap_or_default();
            let Some(slot) = items.get_mut(i) else { return Err(beyond_count(at)) };
            Ok(slot.get_or_insert(fill))
        }
        (Collection::ByInteger(m), Key::Integer(i)) => Ok(m.entry(*i).or_insert(fill)),
        (Collection::ByText(m), Key::Text(s)) => Ok(m.entry(s.clone()).or_insert(fill)),
        _ => Err(Stop::Refused("an index of the wrong kind for its collection".into())),
    }
}

/// The indexes of the elements which exist, in order.
pub(super) fn keys(c: &Collection) -> Vec<Key> {
    match c {
        Collection::Array(items) => items.iter().enumerate().filter(|(_, e)| e.is_some()).map(|(i, _)| Key::Integer(i as i32 + 1)).collect(),
        Collection::ByInteger(m) => m.keys().map(|i| Key::Integer(*i)).collect(),
        Collection::ByText(m) => {
            let mut all: Vec<Key> = m.keys().map(|s| Key::Text(s.clone())).collect();
            if crate::charset::other().is_some() {
                all.sort_by(|a, b| text_order(a).cmp(&text_order(b)));
            }
            all
        }
    }
}

/// The order of the keys of an associative array indexed by string: that of their bytes in the
/// database character set (LR 23, Character Comparisons, 3-39; T0455), which has each character
/// of a key, as `key` counts its bytes there.
fn text_order(k: &Key) -> Vec<u8> {
    match k {
        Key::Text(s) => crate::charset::encoded(s).expect("a key of the database character set, whose bytes `key` counted"),
        Key::Integer(_) => Vec::new(),
    }
}

pub(super) fn before(a: &Key, b: &Key) -> bool {
    match (a, b) {
        (Key::Integer(x), Key::Integer(y)) => x < y,
        (Key::Text(_), Key::Text(_)) if crate::charset::other().is_some() => text_order(a) < text_order(b),
        (Key::Text(x), Key::Text(y)) => x.as_bytes() < y.as_bytes(),
        _ => false,
    }
}

/// A count, which a PLS_INTEGER is.
fn count_value(n: usize) -> Value {
    Value::Integer(n as i32, false)
}

/// A collection method which is a function: COUNT, FIRST, LAST, LIMIT, EXISTS, PRIOR, NEXT, with
/// its argument, which is evaluated, if it has one.
pub(super) fn function(t: &CollectionType, v: &Value, method: &str, argument: Option<&Value>, at: Pos) -> Done<Value> {
    // EXISTS is the only one which a null collection does not make raise COLLECTION_IS_NULL
    // ("Collection Methods", Note); EXISTS(NULL) and EXISTS of an index which is out of range are
    // FALSE ("EXISTS Collection Method"; measured: EXISTS(NULL)).
    if method == "EXISTS" {
        let (Value::Collection(c), Some(a)) = (v, argument) else { return Ok(Value::Boolean(false)) };
        if a.is_null_like() {
            return Ok(Value::Boolean(false));
        }
        let k = key(t, a, at)?;
        return Ok(Value::Boolean(keys(c).contains(&k)));
    }
    let c = existing(v, at)?;
    let all = keys(c);
    Ok(match method {
        "COUNT" => count_value(all.len()),
        "FIRST" => all.first().cloned().map_or(Value::Null, Key::value),
        "LAST" => all.last().cloned().map_or(Value::Null, Key::value),
        // Only a varray has a maximum size ("LIMIT Collection Method"); a null nested table is
        // COLLECTION_IS_NULL as well (measured).
        "LIMIT" => match t.kind {
            CollectionKind::Varray { limit } => Value::Integer(limit as i32, false),
            _ => Value::Null,
        },
        // The given index need not exist; PRIOR(NULL) and NEXT(NULL) are NULL (measured), and
        // beyond the LIMIT of a varray PRIOR is LAST and NEXT is NULL ("PRIOR and NEXT Collection
        // Methods").
        "PRIOR" | "NEXT" => {
            let Some(a) = argument.filter(|a| !a.is_null_like()) else { return Ok(Value::Null) };
            let k = key(t, a, at)?;
            let found = if method == "PRIOR" { all.iter().rev().find(|x| before(x, &k)) } else { all.iter().find(|x| before(&k, x)) };
            found.cloned().map_or(Value::Null, Key::value)
        }
        _ => return Err(Stop::Refused(format!("the collection method {method}"))),
    })
}

/// A count of DELETE, TRIM and EXTEND: NULL does nothing (`None`), and one below zero is
/// ORA-06502 (measured: TRIM(NULL), EXTEND(NULL), TRIM(-1), EXTEND(-1)).
fn how_many(t: &CollectionType, v: Option<&Value>, at: Pos) -> Done<Option<usize>> {
    let Some(v) = v else { return Ok(Some(1)) };
    if v.is_null_like() {
        return Ok(None);
    }
    let Key::Integer(n) = key(&CollectionType { kind: CollectionKind::NestedTable, ..t.clone() }, v, at)? else { return Ok(None) };
    if n < 0 {
        return Err(value_error(None, at));
    }
    Ok(Some(n as usize))
}

/// A collection method which is a procedure: DELETE, TRIM or EXTEND, with its arguments, which
/// are evaluated. Which kinds of collections may have which is checked when the block is
/// compiled (PLS-00306).
pub(super) fn procedure(t: &CollectionType, v: &mut Value, method: &str, arguments: &[Value], at: Pos) -> Done<()> {
    let c = existing_mut(v, at)?;
    match method {
        // DELETE deletes all; DELETE(n) the element n, if it exists; DELETE(m,n) those from m to
        // n, if neither is NULL and m <= n ("DELETE Collection Method"; that "both m and n exist"
        // of LR 23 is "if m or n is null, DELETE(m,n) does nothing" of the PL/SQL User's Guide
        // 10.2, 5-25, as Oracle does: measured, DELETE(-10, 5) deletes the element -5). A
        // varray or nested table keeps the places of the elements which it deletes one by one.
        "DELETE" => {
            if arguments.iter().any(|a| a.is_null_like()) {
                return Ok(());
            }
            let ks = arguments.iter().map(|a| key(t, a, at)).collect::<Done<Vec<Key>>>()?;
            let (low, high) = match ks.as_slice() {
                [] => {
                    *c = empty(t);
                    return Ok(());
                }
                [k] => (k.clone(), k.clone()),
                [m, n] => (m.clone(), n.clone()),
                _ => return Err(Stop::Refused("DELETE with more than two arguments".into())),
            };
            let within = |k: &Key| !before(k, &low) && !before(&high, k);
            match c {
                Collection::Array(items) => {
                    for (i, e) in items.iter_mut().enumerate() {
                        if within(&Key::Integer(i as i32 + 1)) {
                            *e = None;
                        }
                    }
                }
                Collection::ByInteger(m) => m.retain(|i, _| !within(&Key::Integer(*i))),
                Collection::ByText(m) => m.retain(|s, _| !within(&Key::Text(s.clone()))),
            }
            Ok(())
        }
        // TRIM(n) takes away the last n places, deleted ones too, or is SUBSCRIPT_BEYOND_COUNT
        // ("TRIM Collection Method").
        "TRIM" => {
            let Some(n) = how_many(t, arguments.first(), at)? else { return Ok(()) };
            let Collection::Array(items) = c else { return Err(Stop::Refused("TRIM of an associative array".into())) };
            if n > items.len() {
                return Err(beyond_count(at));
            }
            items.truncate(items.len() - n);
            Ok(())
        }
        // EXTEND(n) appends n NULLs, EXTEND(n,i) n copies of the element i, beyond the places of
        // the deleted elements ("EXTEND Collection Method"); beyond the LIMIT of a varray it is
        // SUBSCRIPT_OUTSIDE_LIMIT (measured). Oracle appends NULL to a collection of NOT NULL
        // elements too (measured), where LR 23 says only that EXTEND(n,i) is the form "that you
        // can use".
        "EXTEND" => {
            let Some(n) = how_many(t, arguments.first(), at)? else { return Ok(()) };
            let copy = match arguments.get(1) {
                None => Value::Null,
                Some(i) if i.is_null_like() => return Ok(()),
                Some(i) => {
                    let k = key(t, i, at)?;
                    let Collection::Array(items) = &*c else { return Err(Stop::Refused("EXTEND of an associative array".into())) };
                    let i = position(t, &k, at)?;
                    match items.get(i) {
                        None => return Err(beyond_count(at)),
                        Some(None) => return Err(no_data(at)),
                        Some(Some(e)) => e.clone(),
                    }
                }
            };
            let Collection::Array(items) = c else { return Err(Stop::Refused("EXTEND of an associative array".into())) };
            let limit = match t.kind {
                CollectionKind::Varray { limit } => limit as usize,
                _ => i32::MAX as usize,
            };
            if items.len() + n > limit {
                return Err(outside_limit(at));
            }
            items.extend(std::iter::repeat_n(Some(copy), n));
            Ok(())
        }
        _ => Err(Stop::Refused(format!("the collection method {method}"))),
    }
}

/// = and <> of two nested tables (LR 23, ch. 6, "Comparing Nested Tables for Equality and
/// Inequality"): equal if they have the same elements in any order; NULL if one is null. "There
/// is a one-to-one correspondence between their elements" (SQL Language Reference 23, Comparison
/// Conditions), with NULL equal to nothing: TRUE if the elements pair off equal, FALSE if no
/// pairing is without an unequal pair, NULL otherwise (measured: t(1,NULL) = t(2,NULL) is NULL,
/// t(1,2,NULL) = t(1,3,4) FALSE, t(NULL) = t(NULL) NULL).
pub(super) fn equal(op: Binary, x: &Value, y: &Value, at: Pos) -> Done<Value> {
    let (Value::Collection(Collection::Array(a)), Value::Collection(Collection::Array(b))) = (x, y) else { return Ok(Value::Null) };
    let a: Vec<&Value> = a.iter().flatten().collect();
    let mut rest: Vec<&Value> = b.iter().flatten().collect();
    let same = if a.len() != rest.len() {
        Some(false)
    } else {
        let mut unmatched = 0;
        for v in a.iter().filter(|v| !v.is_null_like()) {
            let mut found = None;
            for (j, w) in rest.iter().enumerate() {
                if compare(Binary::Equal, v, w, at)? == Value::Boolean(true) {
                    found = Some(j);
                    break;
                }
            }
            match found {
                Some(j) => {
                    rest.remove(j);
                }
                None => unmatched += 1,
            }
        }
        let nulls_a = a.iter().filter(|v| v.is_null_like()).count();
        let nulls_b = rest.iter().filter(|v| v.is_null_like()).count();
        let unmatched_b = rest.len() - nulls_b;
        if unmatched == 0 && nulls_a == 0 && rest.is_empty() {
            Some(true)
        } else if unmatched <= nulls_b && unmatched_b <= nulls_a && nulls_a + nulls_b > 0 {
            None
        } else {
            Some(false)
        }
    };
    Ok(match same {
        Some(s) => Value::Boolean(if op == Binary::NotEqual { !s } else { s }),
        None => Value::Null,
    })
}
