//! SORT and MERGE: the work file, the order of records, and what is done with a record of the
//! files of USING and GIVING. The interpreter and compiled programs both use this; they only
//! give what is in the program's memory, and do what a status asks for.

use std::cmp::Ordering;
use std::ops::Range;
use std::rc::Rc;

use crate::connection::Opened;
use crate::exact::Arithmetic;
use crate::files::Status;
use crate::{compare, statements, Collation, Kind, Source};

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

/// Which record comes first by the keys.
pub fn order(keys: &[SortKey], a: &[u8], b: &[u8]) -> Result<Ordering, String> {
    for k in keys {
        let (x, y) = (&a[k.place.clone()], &b[k.place.clone()]);
        let by_key = match &*k.kind {
            Kind::Number(n) => {
                let value = |bytes| n.get(bytes).map_err(|f| statements::why_not_read(f, &k.name, bytes));
                value(x)?.compare(value(y)?)
            }
            // By the exact values (HRLHLHPDFC04 of Micro Focus).
            Kind::Floating(f) => {
                let value = |bytes| f.get(bytes).map_err(|f| statements::why_not_read(f, &k.name, bytes));
                value(x)?.order(&value(y)?)
            }
            k if k.is_national() => compare(Source::National(x), Source::National(y), None).map_err(|f| f.to_string())?,
            // By the bytes, whatever the collating sequence (HRLHLHDBCS0ZU902 of Micro Focus).
            Kind::Dbcs(..) => x.cmp(y),
            // Characters as they are, also for numbers in a group.
            _ => compare(Source::Text(x), Source::Text(y), k.collation.as_deref()).map_err(|f| f.to_string())?,
        };
        if by_key.is_ne() {
            return Ok(if k.descends { by_key.reverse() } else { by_key });
        }
    }
    Ok(Ordering::Equal)
}

/// Puts records, or the occurrences of a table, in the order of the keys.
pub fn in_order(all: &mut [Vec<u8>], keys: &[SortKey]) -> Result<(), String> {
    // Finds keys which are not valid, so that the others can be compared.
    all.iter().try_for_each(|r| order(keys, r, r).map(|_| ()))?;
    all.sort_by(|a, b| order(keys, a, b).unwrap_or(Ordering::Equal));
    Ok(())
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
}

impl Work {
    pub fn new(after: usize, performs: usize) -> Work {
        Work { records: Vec::new(), after, performs, returned: None, at_end: false }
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

/// What the manual of IBM does not tell.
pub fn stopped_text(when: &str) -> String {
    format!("it is not known what SORT does with 16 in SORT-RETURN {when}")
}

/// Why the program ends when the USE procedure for the file `name` came to its end. With 16 in SORT-RETURN that ends the SORT
/// (HRLHLHCLANU020). Else the pages of Micro Focus (HRLHLHPDFC04, HRLHLHPDFA01) only tell how it goes on after a record of GIVING which is
/// beyond the boundaries of the file: with the next file.
pub fn after_use_text(name: &str) -> String {
    format!("not supported: SORT and MERGE after the USE procedure for {name} came to its end, unless that puts 16 in SORT-RETURN")
}

/// A file of USING or GIVING which failed; there is no phrase for errors.
pub fn failed_text(what: &str, name: &str, status: Status) -> String {
    format!("{what} {name} for SORT failed with the status {}", crate::files::status_text(status))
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
