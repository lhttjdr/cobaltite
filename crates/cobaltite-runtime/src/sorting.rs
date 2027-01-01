//! SORT and MERGE: the work file, the order of records, and what is done with a record of the
//! files of USING and GIVING. The interpreter and compiled programs both use this; they only
//! give what is in the program's memory, and do what a status asks for.

use std::cmp::Ordering;
use std::ops::Range;
use std::rc::Rc;

use crate::connection::Opened;
use crate::exact::Arithmetic;
use crate::files::Status;
use crate::moves::compare_and_tell;
use crate::{collation, compare, statements, Collation, Kind, Source};

/// A key of SORT: a part of the record, or of an occurrence.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SortKey {
    pub name: String,
    pub place: Range<usize>,
    pub kind: Rc<Kind>,
    pub descends: bool,
    /// The order of characters, as the program's collating sequence.
    pub collation: Option<Rc<Collation>>,
}

impl std::fmt::Display for SortKey {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let order = if self.collation.is_some() { " in an order of its own" } else { "" };
        write!(f, "{}..{}{}{order}", self.place.start, self.place.end, if self.descends { " down" } else { "" })
    }
}

/// What is in SORT-RETURN if a SORT failed, or is to be ended.
pub const FAILED: i128 = 16;

/// [MF] A USE procedure came back which SORT or MERGE needed when it did `what` ("opening", "reading", "writing" or "closing")
/// with the file `name` of USING or GIVING. Gives whether it closes the file now.
///
/// The procedures are executed as for the statements OPEN, READ, WRITE and CLOSE, and after a WRITE beyond the boundaries of the
/// file nothing more is written and it is closed (HRLHLHPDFC04, HRLHLHPDFA01). A SORT goes on after the others too: the procedure
/// "can set the SORT-RETURN special register to 16 [...] to terminate a sort operation before all records are processed", which it is
/// "on the next RETURN or RELEASE statement" (HRLHLHPDFC04). There is nothing left to do with a file whose OPEN or CLOSE failed. What becomes of one whose READ or WRITE
/// failed no page tells, nor how a MERGE goes on: UFI043, whose value ends what is done with the file.
pub fn ends_file(name: &str, what: &str, status: Status, is_merge: bool, policy: &cobaltite_rules::unspecified::Policy) -> Result<bool, String> {
    let is_full = what == "writing" && matches!(&status, b"24" | b"34" | &crate::files::DISK_FULL);
    let is_settled = is_full || !is_merge && matches!(what, "opening" | "closing");
    if !is_settled {
        let place = format!(
            "not supported: going on with SORT or MERGE after the USE procedure, as {what} {name} failed with the status {}",
            crate::files::status_text(status)
        );
        cobaltite_rules::unspecified::registry().decide("UFI043", policy).noted().map_err(|r| r.with(&place))?;
    }
    Ok(matches!(what, "reading" | "writing"))
}

/// Which record comes first by the keys. [MF] An order which the pages leave open with NATIVE"EBCDIC" is asked for (UDI084).
pub fn order(keys: &[SortKey], a: &[u8], b: &[u8]) -> Result<Ordering, String> {
    let (order, open) = compared(keys, a, b)?;
    if let Some((order, pair)) = open {
        order.ask(pair).map_err(collation::no_place_text)?;
    }
    Ok(order)
}

/// Two bytes whose order decides, and the pages leave open in this one ([`Collation::undecided`]).
type Open<'a> = Option<(&'a Collation, (u8, u8))>;

/// [`order`], with the pair which it would ask for.
fn compared<'a>(keys: &'a [SortKey], a: &[u8], b: &[u8]) -> Result<(Ordering, Open<'a>), String> {
    for k in keys {
        let mut open = None;
        let (x, y) = (&a[k.place.clone()], &b[k.place.clone()]);
        let by_key = match &*k.kind {
            Kind::Number(n) => {
                let value = |bytes| n.get(bytes).map_err(|f| statements::why_not_read(f, &k.name, bytes));
                n.order_of_keys((x, value(x)?), (y, value(y)?))
            }
            Kind::ExternalFloat(_) => return Err(format!("not yet: SORT key {}, an external floating-point item: the page allows it (HRLHLHPDFC04, HRLHLHPDFA01)", k.name)),
            // By the exact values (HRLHLHPDFC04 of Micro Focus).
            Kind::Floating(f) => {
                let value = |bytes| f.get(bytes).map_err(|f| statements::why_not_read(f, &k.name, bytes));
                value(x)?.order(&value(y)?)
            }
            k if k.is_national() => compare(Source::National(x), Source::National(y), None).map_err(|f| crate::end_of_run::fault_text(&f))?,
            // By the bytes, whatever the collating sequence (HRLHLHDBCS0ZU902 of Micro Focus).
            Kind::Dbcs(..) => x.cmp(y),
            // Characters as they are, also for numbers in a group.
            _ => {
                let (order, pair) = compare_and_tell(Source::Text(x), Source::Text(y), k.collation.as_deref()).map_err(|f| crate::end_of_run::fault_text(&f))?;
                open = k.collation.as_deref().zip(pair);
                order
            }
        };
        if by_key.is_ne() {
            return Ok((if k.descends { by_key.reverse() } else { by_key }, open));
        }
    }
    Ok((Ordering::Equal, None))
}

/// Puts records, or the occurrences of a table, in the order of the keys. [MF] With NATIVE"EBCDIC" each is then compared with the next
/// one, and UDI084 asked for each pair whose order the pages leave open: that finds one exactly if there is one among all pairs
/// (design/mf-native-ebcdic.md, "A sort"), and the same one whatever the algorithm is.
pub fn in_order<R: AsRef<[u8]>>(all: &mut [R], keys: &[SortKey]) -> Result<(), String> {
    // Finds keys which are not valid, so that the others can be compared.
    all.iter().map(R::as_ref).try_for_each(|r| order(keys, r, r).map(|_| ()))?;
    all.sort_by(|a, b| compared(keys, a.as_ref(), b.as_ref()).map_or(Ordering::Equal, |(order, _)| order));
    if keys.iter().any(|k| k.collation.as_ref().is_some_and(|c| c.is_native())) {
        all.windows(2).try_for_each(|pair| order(keys, pair[0].as_ref(), pair[1].as_ref()).map(drop))?;
    }
    Ok(())
}

/// An occurrence of a table, and which one it was.
struct Occurrence {
    from: usize,
    bytes: Vec<u8>,
}

impl AsRef<[u8]> for Occurrence {
    fn as_ref(&self) -> &[u8] {
        &self.bytes
    }
}

/// Puts the occurrences of a table, each `stride` long, in the order of the keys. Gives which one each was, for the marks
/// ([`crate::undefined::Marks::reorder`]).
pub fn table_in_order(table: &mut [u8], stride: usize, keys: &[SortKey]) -> Result<Vec<usize>, String> {
    let mut all: Vec<_> = table.chunks(stride).enumerate().map(|(from, bytes)| Occurrence { from, bytes: bytes.to_vec() }).collect();
    in_order(&mut all, keys)?;
    for (place, o) in table.chunks_mut(stride).zip(&all) {
        place.copy_from_slice(&o.bytes);
    }
    Ok(all.into_iter().map(|o| o.from).collect())
}

/// The lengths of the records of a file, for SORT.
pub struct Lengths {
    pub smallest: usize,
    pub size: usize,
    /// The rule that SORT takes the whole record area, as with IBM.
    pub sorts_whole_area: bool,
}

/// Shorter records get spaces if all have the same length, which those for SORT always have by
/// some rules.
pub fn lengthened(mut record: Vec<u8>, to: &Lengths) -> Vec<u8> {
    if (to.smallest == to.size || to.sorts_whole_area) && record.len() < to.size {
        record.resize(to.size, crate::charset::local(b' '));
    }
    record
}

/// The work file of a SORT which is executed.
pub struct Work {
    records: Vec<Vec<u8>>,
    /// Where the program goes on, and how many PERFORMs it was in.
    pub after: usize,
    pub performs: usize,
    /// How many were returned. `None` until they are in order.
    returned: Option<usize>,
    /// RETURN was told that there are no more.
    at_end: bool,
    /// [MF] 16 in SORT-RETURN was found at a RELEASE or RETURN which the SORT did itself, for a file of USING or GIVING.
    pub is_stopped: bool,
}

impl Work {
    pub fn new(after: usize, performs: usize) -> Work {
        Work { records: Vec::new(), after, performs, returned: None, at_end: false, is_stopped: false }
    }

    /// All records are there: puts them in order, so that they can be returned.
    pub fn sorted(&mut self, keys: &[SortKey]) -> Result<(), String> {
        in_order(&mut self.records, keys)?;
        self.returned = Some(0);
        Ok(())
    }

    /// The records, for GIVING. They stay for further files.
    pub fn take_records(&mut self) -> Vec<Vec<u8>> {
        std::mem::take(&mut self.records)
    }

    pub fn put_back(&mut self, records: Vec<Vec<u8>>) {
        self.records = records;
    }
}

pub fn sorted_again_text(name: &str) -> String {
    format!("{name} is sorted again before that came to its end")
}

/// SORT or MERGE of the file `name` while that of `other` is executed: "The range of the output procedure must not cause the execution of any
/// MERGE, RELEASE, or SORT statement", which PERFORM does not change (HRLHLHPDFA01, HRLHLHPDFC04 of Micro Focus).
pub fn nested_text(name: &str, other: &str) -> String {
    format!("the SORT or MERGE of {name} is executed in a procedure of that of {other}, where there can be none")
}

/// [MF] 16 in SORT-RETURN at the end of a SORT or MERGE: "The operation is terminated on the next RETURN or RELEASE statement"
/// (HRLHLHPDFC04, for MERGE RETURN only, HRLHLHPDFA01), and none is left. What follows no page tells: UFI060, whose value ends the statement
/// and leaves the 16.
pub fn none_left(policy: &cobaltite_rules::unspecified::Policy) -> Result<(), String> {
    let place = "not supported: the end of SORT or MERGE with 16 in SORT-RETURN, which no RELEASE or RETURN is left for";
    cobaltite_rules::unspecified::registry().decide("UFI060", policy).noted().map(drop).map_err(|r| r.with(place))
}

/// What no manual tells: 16 which is there when the statement begins, or before the GIVING of a MERGE.
pub fn stopped_text(when: &str) -> String {
    format!("it is not known what SORT or MERGE does with 16 in SORT-RETURN {when}")
}

/// Not for Micro Focus, see [`ends_file`]. Why the program ends when the USE procedure for the file `name` came to its end. With 16 in
/// SORT-RETURN that ends the SORT.
pub fn after_use_text(name: &str) -> String {
    format!("not supported: SORT and MERGE after the USE procedure for {name} came to its end, unless that puts 16 in SORT-RETURN")
}

/// A file of USING or GIVING which failed; there is no phrase for errors.
/// `rm_statuses`: FILETYPE"21", see [`crate::rm_statuses`].
pub fn failed_text(what: &str, name: &str, status: Status, rm_statuses: bool) -> String {
    let status = if rm_statuses { crate::rm_statuses::text(status) } else { crate::files::status_text(status) };
    crate::end_of_run::error(format!("{what} {name} for SORT failed with the status {status}"))
}

/// RELEASE of a file with RECORD VARYING DEPENDING ON whose item has no length which the records can have: the statement is not successful
/// (HRLHLHPDF40I of Micro Focus), and there is no phrase for that.
pub fn no_length_text(name: &str) -> String {
    format!("RELEASE for {name} failed, as the item of RECORD VARYING DEPENDING ON has no length which its records can have")
}

/// RELEASE, or a record of USING: adds a record to the work file.
pub fn add(work: &mut Option<Work>, record: Vec<u8>, to: &Lengths, name: &str) -> Result<(), String> {
    let record = lengthened(record, to);
    if record.len() < to.smallest {
        return Err(format!("a record for {name} has only {} bytes", record.len()));
    }
    match work {
        Some(Work { records, returned: None, .. }) => records.push(record),
        _ => return Err(format!("RELEASE for {name} is not in the INPUT PROCEDURE of its SORT")),
    }
    Ok(())
}

/// A record which USING read from a file with the lengths `from`, of `length` bytes: what is
/// added to the work file. For MERGE, `merges` has the keys, and `last` the record before.
pub fn used(
    mut record: Vec<u8>,
    length: usize,
    from: &Lengths,
    to: &Lengths,
    merges: Option<&[SortKey]>,
    last: &mut Option<Vec<u8>>,
    name: &str,
) -> Result<Vec<u8>, String> {
    if from.smallest != from.size {
        record.truncate(length);
    }
    let record = lengthened(record, to);
    if let Some(keys) = merges.filter(|_| record.len() >= to.smallest) {
        if last.as_ref().map(|l| order(keys, l, &record)).transpose()?.is_some_and(Ordering::is_gt) {
            return Err(format!("the records of {name} are not in the order of the keys of MERGE"));
        }
        *last = Some(record.clone());
    }
    Ok(record)
}

/// Writes the record number `i` (from 0) to a file of GIVING with the lengths `to`. `given` is
/// the value of its item of RECORD VARYING DEPENDING ON, if it has one and SORT takes the whole
/// area.
pub fn give<S>(file: &mut Opened<S>, record: &[u8], i: usize, to: &Lengths, given: Option<i128>) -> Status {
    let mut bytes = lengthened(record.to_vec(), to);
    let mut length = bytes.len().min(to.size);
    match given {
        // It is as long as the program says, as with WRITE.
        Some(n) => length = usize::try_from(n).map_or(0, |n| n.min(length)),
        None => bytes.resize(to.size, crate::charset::local(b' ')),
    }
    match file {
        _ if length < to.smallest => *b"44",
        Opened::Sequential(f) => f.write(&bytes[..length], None),
        Opened::Keyed(f) => f.write(&bytes, length, Some(i as u64 + 1)).0,
        Opened::Sort(_) => unreachable!("is not for SORT"),
    }
}

/// RETURN: the next record, or `None` at the end. `again`: RETURN after the end is not an error.
pub fn next_record(work: &mut Option<Work>, again: bool, name: &str) -> Result<Option<Vec<u8>>, String> {
    let Some(Work { records, returned: Some(n), at_end, .. }) = work.as_mut().filter(|s| again || !s.at_end) else {
        return Err(format!("RETURN for {name} is not in the OUTPUT PROCEDURE of its SORT, or after the end"));
    };
    let record = records.get(*n).cloned();
    *n += 1;
    *at_end = record.is_none();
    Ok(record)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// After the USE procedure for a file of USING or GIVING: a WRITE beyond the boundaries of the file (24, 34, a full disk)
    /// closes it (HRLHLHPDFC04, HRLHLHPDFA01), and a SORT goes on after an OPEN or CLOSE; what follows the others is UFI043, which ends
    /// what is done with the file.
    #[test]
    fn after_use_procedures_of_sort_hrlhlhpdfc04() {
        let refuses = cobaltite_rules::unspecified::Policy::default();
        let mut accepts = refuses.clone();
        accepts.take("UFI043=unguaranteed").unwrap();
        for status in [*b"24", *b"34", crate::files::DISK_FULL] {
            assert_eq!(ends_file("F", "writing", status, false, &refuses), Ok(true));
            assert_eq!(ends_file("F", "writing", status, true, &refuses), Ok(true));
        }
        for (what, status, closes) in [("opening", *b"35", false), ("reading", *b"30", true), ("writing", *b"21", true), ("closing", *b"34", false)] {
            if !closes {
                assert_eq!(ends_file("F", what, status, false, &refuses), Ok(false), "{what}");
            }
            let why = ends_file("F", what, status, !closes, &refuses).unwrap_err();
            let shown = crate::files::status_text(status);
            assert!(why.starts_with(&format!("not supported: going on with SORT or MERGE after the USE procedure, as {what} F failed with the status {shown} (UFI043 ")), "{why}");
            for is_merge in [false, true] {
                assert_eq!(ends_file("F", what, status, is_merge, &accepts), Ok(closes), "{what}");
            }
        }
    }

    /// NATIVE"EBCDIC" (HRCDRHCDIR4I, HRLHLHACHA01): a sort by one or two keys, up or down, asks for the place of a byte exactly if the
    /// order of some two of its records hangs on one.
    #[test]
    fn a_sort_asks_if_some_pair_is_undecided_hrcdrhcdir4i() {
        let native = Rc::new(Collation::native_ebcdic());
        let key = |place: Range<usize>, descends| SortKey { name: "K".into(), place, kind: Rc::new(Kind::Text), descends, collation: Some(native.clone()) };
        let characters = [0, b' ', b'.', b'1', b'A', b'a', b'|', b'[', 0x8A, 0xFF];
        // Any numbers do: those of a linear congruential generator, always the same.
        let mut state = 20_261_230u32;
        let mut next = |n: usize| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 16) as usize % n
        };
        let mut asked = [0; 2];
        for round in 0..4000 {
            let count = 2 + next(4);
            let mut records: Vec<Vec<u8>> = (0..count).map(|_| (0..3).map(|_| characters[next(characters.len())]).collect()).collect();
            let keys = match round % 4 {
                0 => vec![key(0..3, false)],
                1 => vec![key(0..2, true)],
                2 => vec![key(1..3, false), key(0..1, true)],
                _ => vec![key(0..1, true), key(1..3, true)],
            };
            let is_open = records.iter().enumerate().any(|(i, a)| records[..i].iter().any(|b| compared(&keys, a, b).unwrap().1.is_some()));
            let before = records.clone();
            let sorted = in_order(&mut records, &keys);
            assert_eq!(sorted.is_err(), is_open, "{before:02X?}: {sorted:?}");
            assert!(records.windows(2).all(|p| compared(&keys, &p[0], &p[1]).unwrap().0.is_le()), "{before:02X?}");
            asked[usize::from(is_open)] += 1;
        }
        assert!(asked.iter().all(|n| *n > 400), "{asked:?}");
        let mut records = vec![b"1".to_vec(), b"[".to_vec(), b"A".to_vec()];
        let why = in_order(&mut records, &[key(0..1, true)]).unwrap_err();
        assert!(why.starts_with("not supported: the order of X\"5B\" and X\"41\" with NATIVE\"EBCDIC\"") && why.contains("(UDI084 "), "{why}");
    }

    /// 16 in SORT-RETURN at the end of a SORT or MERGE, when no RELEASE or RETURN is left (HRLHLHPDFC04, HRLHLHPDFA01): UFI060.
    #[test]
    fn sort_return_when_none_is_left_hrlhlhpdfc04() {
        let mut policy = cobaltite_rules::unspecified::Policy::default();
        let why = none_left(&policy).unwrap_err();
        assert!(why.starts_with("not supported: the end of SORT or MERGE with 16 in SORT-RETURN, which no RELEASE or RETURN is left for (UFI060 "), "{why}");
        policy.take("UFI060=unguaranteed").unwrap();
        assert_eq!(none_left(&policy), Ok(()));
    }
}
