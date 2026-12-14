//! SORT and MERGE.

use std::cmp::Ordering;

use cobaltite_ir::{BlockId, File, FileId, Place, SortKey};
use cobaltite_runtime::files::{self, OpenMode};
use cobaltite_runtime::{compare, Decimal, Kind, Source};

use crate::files::Opened;
use crate::{not_a_number, Machine, Problem, Result1};

/// The work file of a SORT which is executed.
pub(crate) struct Sort {
    records: Vec<Vec<u8>>,
    /// Where the program goes on, and how many PERFORMs it was in.
    after: BlockId,
    performs: usize,
    /// How many were returned. `None` until they are in order.
    returned: Option<usize>,
    /// RETURN was told that there are no more.
    at_end: bool,
}

/// What is in SORT-RETURN if a SORT failed, or is to be ended.
const FAILED: i128 = 16;

fn wrong<T>(text: String) -> Result1<T> {
    Err(Problem::Text(text))
}

/// Which record comes first by the keys.
fn order(keys: &[SortKey], a: &[u8], b: &[u8]) -> Result1<Ordering> {
    for k in keys {
        let (x, y) = (&a[k.place.clone()], &b[k.place.clone()]);
        let by_key = match &*k.kind {
            Kind::Number(n) => {
                let value = |bytes| n.get(bytes).map_err(|_| not_a_number(&k.name, bytes));
                value(x)?.compare(value(y)?)
            }
            k if k.is_national() => compare(Source::National(x), Source::National(y), None)?,
            // Characters as they are, also for numbers in a group.
            _ => compare(Source::Text(x), Source::Text(y), k.collation.as_deref())?,
        };
        if by_key.is_ne() {
            return Ok(if k.descends { by_key.reverse() } else { by_key });
        }
    }
    Ok(Ordering::Equal)
}

fn in_order(all: &mut [Vec<u8>], keys: &[SortKey]) -> Result1<()> {
    // Finds keys which are not valid, so that the others can be compared.
    all.iter().try_for_each(|r| order(keys, r, r).map(|_| ()))?;
    all.sort_by(|a, b| order(keys, a, b).unwrap_or(Ordering::Equal));
    Ok(())
}

impl<'a> Machine<'a> {
    fn description(&self, id: FileId) -> &'a File {
        let programs = self.programs;
        &programs[self.current.program].files[id]
    }

    pub(crate) fn sort(&mut self, id: FileId) -> &mut Option<Sort> {
        match self.file(id) {
            Opened::Sort(s) => s,
            _ => unreachable!("is for SORT"),
        }
    }

    fn sort_return(&self) -> Option<&'a Place> {
        let programs = self.programs;
        programs[self.current.program].sort_return.as_ref()
    }

    fn set_sort_return(&mut self, code: i128) -> Result1<()> {
        match self.sort_return() {
            Some(place) => self.put(place, Decimal::new(code, 0), false, false),
            None => Ok(()),
        }
    }

    /// The program has put 16 in SORT-RETURN.
    fn is_stopped(&self) -> Result1<bool> {
        match self.sort_return() {
            Some(place) if !self.rules().sorts_without_files => Ok(self.integer(place)? == FAILED),
            _ => Ok(false),
        }
    }

    /// What the manual of IBM does not tell.
    fn not_stopped(&self, when: &str) -> Result1<()> {
        if self.is_stopped()? { wrong(format!("it is not known what SORT does with 16 in SORT-RETURN {when}")) } else { Ok(()) }
    }

    pub(crate) fn sort_begin(&mut self, id: FileId, after: BlockId) -> Result1<()> {
        self.not_stopped("from before")?;
        let sort = Sort { records: Vec::new(), after, performs: self.current.performs.len(), returned: None, at_end: false };
        if self.sort(id).replace(sort).is_some() {
            return wrong(format!("{} is sorted again before that came to its end", self.description(id).name));
        }
        if self.rules().sorts_without_files { self.set_sort_return(0) } else { Ok(()) }
    }

    pub(crate) fn sort_end(&mut self, id: FileId) -> Result1<()> {
        *self.sort(id) = None;
        if !self.rules().sorts_without_files {
            self.not_stopped("after the last RETURN")?;
            self.set_sort_return(0)?;
        }
        Ok(())
    }

    /// Where to go on if the program has ended the SORT. All which is
    /// performed for it is left.
    pub(crate) fn stop_sort(&mut self, id: FileId) -> Result1<Option<BlockId>> {
        if !self.is_stopped()? {
            return Ok(None);
        }
        let Some(sort) = self.sort(id).take() else { unreachable!("RELEASE and RETURN need it") };
        self.current.performs.truncate(sort.performs);
        Ok(Some(sort.after))
    }

    pub(crate) fn sort_table(&mut self, table: &Place, stride: usize, keys: &[SortKey]) -> Result1<()> {
        let range = self.range(table)?;
        let mut all: Vec<Vec<u8>> = self.memory[range.clone()].chunks(stride).map(<[u8]>::to_vec).collect();
        in_order(&mut all, keys)?;
        self.memory[range].copy_from_slice(&all.concat());
        Ok(())
    }

    /// Shorter records get spaces if all have the same length, which those for
    /// SORT always have by some rules.
    fn lengthened(&self, mut record: Vec<u8>, to: &File) -> Vec<u8> {
        if (to.smallest == to.record.size || self.rules().sorts_whole_area) && record.len() < to.record.size {
            record.resize(to.record.size, b' ');
        }
        record
    }

    fn add(&mut self, id: FileId, record: Vec<u8>) -> Result1<()> {
        let file = self.description(id);
        let record = self.lengthened(record, file);
        if record.len() < file.smallest {
            return wrong(format!("a record for {} has only {} bytes", file.name, record.len()));
        }
        match self.sort(id) {
            Some(Sort { records, returned: None, .. }) => records.push(record),
            _ => return wrong(format!("RELEASE for {} is not in the INPUT PROCEDURE of its SORT", file.name)),
        }
        Ok(())
    }

    /// For what SORT does with a file itself. There is no phrase for errors.
    fn sort_file_done(&mut self, what: &str, id: FileId, status: files::Status) -> Result1<()> {
        if self.rules().sort_sets_status {
            self.done(what, id, status, false)?;
        }
        if status[0] == b'0' {
            return Ok(());
        }
        let [a, b] = status.map(char::from);
        wrong(format!("{what} {} for SORT failed with the status {a}{b}", self.description(id).name))
    }

    /// Opens a file of USING or GIVING. `false` if it is left out.
    fn sort_open(&mut self, id: FileId, path: &std::path::Path, mode: OpenMode) -> Result1<bool> {
        self.check_print(id, "SORT with", false)?;
        let status = self.open_file(id, path, mode);
        if status[0] != b'0' && self.rules().sorts_without_files {
            self.set_sort_return(FAILED)?;
            return Ok(false);
        }
        self.sort_file_done("opening", id, status)?;
        Ok(true)
    }

    pub(crate) fn sort_using(&mut self, id: FileId, from: FileId, merges: Option<&[SortKey]>) -> Result1<()> {
        let (file, sorted) = (self.description(from), self.description(id));
        let path = self.path(file)?;
        if !self.sort_open(from, &path, OpenMode::Input)? {
            return Ok(());
        }
        let mut last: Option<Vec<u8>> = None;
        loop {
            let mut record = vec![b' '; file.record.size];
            let (status, length, _) = self.file(from).read_next(&mut record);
            if status == files::AT_END {
                break;
            }
            self.sort_file_done("reading", from, status)?;
            if file.smallest != file.record.size {
                record.truncate(length);
            }
            let record = self.lengthened(record, sorted);
            if let Some(keys) = merges.filter(|_| record.len() >= sorted.smallest) {
                if last.as_ref().map(|l| order(keys, l, &record)).transpose()?.is_some_and(Ordering::is_gt) {
                    return wrong(format!("the records of {} are not in the order of the keys of MERGE", file.name));
                }
                last = Some(record.clone());
            }
            self.add(id, record)?;
        }
        let status = self.file(from).close();
        self.sort_file_done("closing", from, status)
    }

    pub(crate) fn sort_records(&mut self, id: FileId, keys: &[SortKey]) -> Result1<()> {
        let Some(sort) = self.sort(id) else { unreachable!("SORT began") };
        in_order(&mut sort.records, keys)?;
        sort.returned = Some(0);
        Ok(())
    }

    pub(crate) fn sort_giving(&mut self, id: FileId, to: FileId) -> Result1<()> {
        let file = self.description(to);
        let path = self.path(file)?;
        self.not_stopped("and GIVING")?;
        if !self.sort_open(to, &path, OpenMode::Output)? {
            return Ok(());
        }
        // They stay for further files.
        let records = self.sort(id).as_mut().map(|s| std::mem::take(&mut s.records)).unwrap_or_default();
        for (i, record) in records.iter().enumerate() {
            let mut bytes = self.lengthened(record.clone(), file);
            let mut length = bytes.len().min(file.record.size);
            if let (Some(place), true) = (&file.length, self.rules().sorts_whole_area) {
                // It is as long as the program says, as with WRITE.
                length = usize::try_from(self.integer(place)?).map_or(0, |n| n.min(length));
            } else {
                bytes.resize(file.record.size, b' ');
            }
            let status = match self.file(to) {
                _ if length < file.smallest => *b"44",
                Opened::Sequential(f) => f.write(&bytes[..length], None),
                Opened::Keyed(f) => f.write(&bytes, length, Some(i as u64 + 1)).0,
                Opened::Sort(_) => unreachable!("is not for SORT"),
            };
            self.sort_file_done("writing", to, status)?;
        }
        if let Some(s) = self.sort(id) {
            s.records = records;
        }
        let status = self.file(to).close();
        self.sort_file_done("closing", to, status)
    }

    pub(crate) fn release(&mut self, id: FileId, record: &Place) -> Result1<()> {
        let place = if self.rules().sorts_whole_area { &self.description(id).record } else { record };
        let bytes = self.memory[self.range(place)?].to_vec();
        self.add(id, bytes)
    }

    pub(crate) fn return_record(&mut self, id: FileId) -> Result1<()> {
        let file = self.description(id);
        let range = self.range(&file.record)?;
        let again = self.rules().returns_after_end;
        let Some(Sort { records, returned: Some(n), at_end, .. }) = self.sort(id).as_mut().filter(|s| again || !s.at_end) else {
            return wrong(format!("RETURN for {} is not in the OUTPUT PROCEDURE of its SORT, or after the end", file.name));
        };
        let record = records.get(*n).cloned();
        *n += 1;
        *at_end = record.is_none();
        self.outcome = if record.is_some() { crate::Outcome::Succeeded } else { crate::Outcome::Failed };
        if let Some(mut record) = record {
            record.resize(range.len(), b' ');
            self.memory[range].copy_from_slice(&record);
        }
        Ok(())
    }
}
