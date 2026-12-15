//! Files and queues.

use std::collections::BTreeSet;
use std::ops::{Bound, Range};

use cobaltite_ir::{Cics, CicsCommand, CicsValue, Expression};
use cobaltite_runtime::Decimal;

use super::{has, option, quoted, raised, wrong, Done, Executes, LONGEST};
use crate::description::{self, DataSet, Queue};
use crate::{Machine, Problem, Result1};

#[derive(Default)]
pub(super) struct Stores {
    now: Contents,
    /// As it was after the last SYNCPOINT.
    before: Contents,
    /// Whether the description tells which temporary storage queues there are.
    knows_queues: bool,
    browses: Vec<Browse>,
    /// The records which were read for UPDATE: their files and keys.
    held: Vec<(String, Vec<u8>)>,
}

#[derive(Clone, Default)]
struct Contents {
    files: Vec<DataSet>,
    temporary: Vec<Temporary>,
    transient: Vec<Queue>,
}

#[derive(Clone)]
struct Temporary {
    queue: Queue,
    /// How many items READQ NEXT has behind it.
    read: usize,
}

struct Browse {
    file: String,
    number: i128,
    /// With GENERIC, how much of the key counts.
    generic: Option<usize>,
    /// EQUAL, so not GTEQ.
    is_equal: bool,
    /// What was in RIDFLD after the last command, as far as it counts.
    key: Vec<u8>,
    at: At,
}

#[derive(Clone, Copy, PartialEq)]
enum At {
    /// The key is where it starts.
    Start,
    End,
    /// It is that of a record which was read, in one of the directions.
    Next,
    Previous,
}

impl Stores {
    pub fn new(cics: &description::Cics) -> Stores {
        let temporary = cics.temporary.iter().flatten().map(|q| Temporary { queue: q.clone(), read: 0 }).collect();
        let now = Contents { files: cics.files.clone(), temporary, transient: cics.transient.clone() };
        Stores { before: now.clone(), now, knows_queues: cics.temporary.is_some(), browses: Vec::new(), held: Vec::new() }
    }

    /// Makes everything which is recoverable what it was. Fails for what was
    /// changed, if it is not known whether it is.
    fn roll_back(&mut self) -> Result<(), String> {
        let Stores { now, before, .. } = self;
        for (f, old) in now.files.iter_mut().zip(&before.files).filter(|(f, old)| f.records != old.records) {
            match f.recoverable {
                None => return Err(format!("the file {}", f.name)),
                Some(true) => f.records = old.records.clone(),
                Some(false) => {}
            }
        }
        for (q, old) in now.transient.iter_mut().zip(&before.transient).filter(|(q, old)| q.records != old.records) {
            match q.recoverable {
                None => return Err(format!("the queue {}", q.name)),
                Some(true) => q.records = old.records.clone(),
                Some(false) => {}
            }
        }
        let names: BTreeSet<String> = now.temporary.iter().chain(&before.temporary).map(|t| t.queue.name.clone()).collect();
        for name in names {
            let find = |all: &[Temporary]| all.iter().position(|t| t.queue.name == name);
            let (new, old) = (find(&now.temporary), find(&before.temporary).map(|i| &before.temporary[i]));
            if matches!((new, old), (Some(i), Some(o)) if now.temporary[i].queue.records == o.queue.records) {
                continue;
            }
            match (old.and_then(|o| o.queue.recoverable), old, new) {
                // Nothing tells it of one which the program made either.
                (None, ..) | (_, None, _) => return Err(format!("the queue {name}")),
                (Some(false), ..) => {}
                (Some(true), Some(o), Some(i)) => now.temporary[i].queue = o.queue.clone(),
                (Some(true), Some(o), None) => now.temporary.push(o.clone()),
            }
        }
        Ok(())
    }
}

/// The first key from here on. Without `or_later` it has to be this one, or
/// begin with it if it is `generic`.
fn first_from(file: &DataSet, key: &[u8], generic: bool, or_later: bool) -> Option<Vec<u8>> {
    let (found, _) = file.records.range::<[u8], _>((Bound::Included(key), Bound::Unbounded)).next()?;
    let fits = or_later || if generic { found.starts_with(key) } else { found == key };
    fits.then(|| found.clone())
}

impl Machine<'_> {
    /// Where the key is in RIDFLD, as far as it counts.
    pub(super) fn key_in(&self, c: &Cics) -> Result1<Range<usize>> {
        let size = match self.count(c, "KEYLENGTH")? {
            Some(n) if has(c, "GENERIC") => usize::try_from(n).unwrap_or(0),
            _ => {
                let name = self.name_in(c, "FILE")?.unwrap_or_default();
                let file = self.cics.stores.now.files.iter().find(|f| f.name.eq_ignore_ascii_case(&name));
                file.map_or(0, key_size)
            }
        };
        self.part_range(c, "RIDFLD", size)
    }

    /// What a command looks for, after KEYLENGTH and GENERIC were checked.
    fn wanted_key(&self, c: &Cics, file: usize) -> Done<Vec<u8>> {
        let f = &self.cics.stores.now.files[file];
        match (f.is_relative, has(c, "RRN")) {
            (true, false) => return wrong(format!("{} has relative records, so RIDFLD needs RRN: {}", f.name, c.text)),
            (false, true) => return wrong(format!("not supported: RRN for {}, which is key-sequenced: {}", f.name, c.text)),
            (false, false) => {}
            (true, true) => return self.wanted_number(c),
        }
        let full = f.key.len() as i128;
        match (self.count(c, "KEYLENGTH")?, has(c, "GENERIC")) {
            (None, true) => return wrong(format!("GENERIC needs KEYLENGTH: {}", c.text)),
            (Some(n), true) if n < 0 => return raised("INVREQ", 42),
            (Some(n), true) if n >= full => return raised("INVREQ", 25),
            (Some(n), false) if n != full => return raised("INVREQ", 26),
            _ => {}
        }
        Ok(self.memory[self.key_in(c)?].to_vec())
    }

    /// Gives a record to the program, which gets it also with LENGERR.
    fn gives_record(&mut self, c: &Cics, file: usize, key: &[u8]) -> Done<()> {
        let f = &self.cics.stores.now.files[file];
        let (record, is_variable) = (f.records[key].clone(), f.is_variable);
        // Without LENGTH the translator takes that of the area.
        let room = match self.count(c, "LENGTH")? {
            Some(n) => n,
            None => self.area_in(c, "INTO")?.map_or(0, |a| a as i128),
        };
        let is_longer = self.puts(c, &record, &["LENGTH"])?;
        match () {
            _ if is_variable && is_longer => raised("LENGERR", 11),
            _ if !is_variable && room != record.len() as i128 => raised("LENGERR", 13),
            _ => Ok(()),
        }
    }

    /// What FROM has for a file, and RESP2 if that does not have the right
    /// length.
    fn new_record(&self, c: &Cics, file: usize) -> Done<(Vec<u8>, Option<i32>)> {
        let f = &self.cics.stores.now.files[file];
        let mut record = self.bytes_of(c, "FROM")?;
        let resp2 = match f.is_variable {
            true if record.len() > f.size => Some(12),
            false if record.len() != f.size => Some(14),
            _ => None,
        };
        record.resize(if f.is_variable { record.len().min(f.size) } else { f.size }, 0);
        if record.len() < f.key.end {
            return wrong(format!("the record is too short to have the key of {}: {}", f.name, c.text));
        }
        Ok((record, resp2))
    }

    pub(super) fn file_command(&mut self, c: &Cics) -> Done<()> {
        let name = self.name_in(c, "FILE")?.unwrap_or_default();
        let Some(file) = self.cics.stores.now.files.iter().position(|f| f.name.eq_ignore_ascii_case(&name)) else {
            return wrong(format!("there is no file {name} in `cics.files` of the description of the input: {}", c.text));
        };
        let held = self.cics.stores.held.iter().position(|h| h.0.eq_ignore_ascii_case(&name));
        match c.command {
            CicsCommand::Read => {
                let wanted = self.wanted_key(c, file)?;
                if has(c, "UPDATE") && held.is_some() {
                    return raised("INVREQ", 28);
                }
                let found = first_from(&self.cics.stores.now.files[file], &wanted, has(c, "GENERIC"), has(c, "GTEQ"));
                let Some(key) = found else { return raised("NOTFND", 80) };
                if has(c, "UPDATE") {
                    self.cics.stores.held.push((name, key.clone()));
                }
                self.gives_record(c, file, &key)
            }
            CicsCommand::Write => {
                let wanted = self.wanted_key(c, file)?;
                let (record, wrong_length) = self.new_record(c, file)?;
                let f = &mut self.cics.stores.now.files[file];
                if !f.is_relative && record[f.key.clone()] != wanted[..] {
                    return raised("INVREQ", 23);
                }
                if f.records.contains_key(&wanted) {
                    if f.is_relative {
                        return wrong(format!("not supported: WRITE to a number which has a record, as the API reference does not say what then: {}", c.text));
                    }
                    return raised("DUPREC", 150);
                }
                f.records.insert(wanted, record);
                self.tells(c, &[])?;
                wrong_length.map_or(Ok(()), |resp2| raised("LENGERR", resp2))
            }
            CicsCommand::Rewrite => {
                let Some(i) = held else { return raised("INVREQ", 30) };
                let (record, wrong_length) = self.new_record(c, file)?;
                let key = self.cics.stores.held[i].1.clone();
                let f = &mut self.cics.stores.now.files[file];
                if !f.is_relative && record[f.key.clone()] != key[..] {
                    return wrong(format!("the record must not have another key than before: {}", c.text));
                }
                f.records.insert(key, record);
                self.cics.stores.held.remove(i);
                self.tells(c, &[])?;
                wrong_length.map_or(Ok(()), |resp2| raised("LENGERR", resp2))
            }
            CicsCommand::Delete => {
                let keys: Vec<Vec<u8>> = if has(c, "RIDFLD") {
                    let wanted = self.wanted_key(c, file)?;
                    let records = &self.cics.stores.now.files[file].records;
                    let fits = |k: &&Vec<u8>| if has(c, "GENERIC") { k.starts_with(&wanted) } else { **k == wanted };
                    records.keys().filter(fits).cloned().collect()
                } else {
                    let Some(i) = held else { return raised("INVREQ", 31) };
                    let key = self.cics.stores.held.remove(i).1;
                    let is_there = self.cics.stores.now.files[file].records.contains_key(&key);
                    is_there.then_some(key).into_iter().collect()
                };
                if keys.is_empty() {
                    return raised("NOTFND", 80);
                }
                for k in &keys {
                    self.cics.stores.now.files[file].records.remove(k);
                }
                self.puts_number(c, "NUMREC", keys.len() as i128, 2)?;
                // Without RIDFLD the command does not tell which record it was.
                let lines = match <[u8; 4]>::try_from(&keys[0][..]) {
                    _ if has(c, "RIDFLD") => Vec::new(),
                    Ok(n) if self.cics.stores.now.files[file].is_relative => vec![format!("the number is {}", u32::from_be_bytes(n))],
                    _ => vec![format!("the key is {}", quoted(&keys[0]))],
                };
                Ok(self.tells(c, &lines)?)
            }
            CicsCommand::Unlock => {
                self.cics.stores.held.retain(|h| !h.0.eq_ignore_ascii_case(&name));
                Ok(())
            }
            _ => self.browse(c, file, name),
        }
    }

    fn browse(&mut self, c: &Cics, file: usize, name: String) -> Done<()> {
        let number = self.count(c, "REQID")?.unwrap_or(0);
        let open = self.cics.stores.browses.iter().position(|b| b.number == number && b.file.eq_ignore_ascii_case(&name));
        match (c.command, open) {
            (CicsCommand::StartBrowse, Some(_)) => return raised("INVREQ", 33),
            (CicsCommand::StartBrowse, None) => {
                let browse = self.start_of_browse(c, file, name, number)?;
                self.cics.stores.browses.push(browse);
            }
            (CicsCommand::ResetBrowse, None) => return raised("INVREQ", 36),
            (CicsCommand::ResetBrowse, Some(i)) => {
                if has(c, "RRN") != self.cics.stores.now.files[file].is_relative {
                    return raised("INVREQ", 37);
                }
                self.cics.stores.browses[i] = self.start_of_browse(c, file, name, number)?;
            }
            (CicsCommand::EndBrowse, None) => return raised("INVREQ", 35),
            (CicsCommand::EndBrowse, Some(i)) => {
                self.cics.stores.browses.remove(i);
            }
            (_, None) => return raised("INVREQ", 34),
            (_, Some(i)) => return self.read_on(c, file, i),
        }
        Ok(())
    }

    fn start_of_browse(&self, c: &Cics, file: usize, name: String, number: i128) -> Done<Browse> {
        let key = self.wanted_key(c, file)?;
        let (generic, is_equal) = (has(c, "GENERIC"), has(c, "EQUAL"));
        let found = first_from(&self.cics.stores.now.files[file], &key, generic, !is_equal);
        let is_last = !generic && key.iter().all(|b| *b == 0xff);
        if found.is_none() && !is_last {
            return raised("NOTFND", 80);
        }
        let at = if found.is_some() { At::Start } else { At::End };
        Ok(Browse { file: name, number, generic: generic.then_some(key.len()), is_equal, key, at })
    }

    /// READNEXT and READPREV
    fn read_on(&mut self, c: &Cics, file: usize, browse: usize) -> Done<()> {
        let f = &self.cics.stores.now.files[file];
        let b = &self.cics.stores.browses[browse];
        if has(c, "RRN") != f.is_relative {
            return raised("INVREQ", 37);
        }
        let is_next = c.command == CicsCommand::ReadNext;
        let full = key_size(f);
        if let Some(n) = self.count(c, "KEYLENGTH")? {
            match b.generic {
                _ if n == full as i128 => {}
                None => return raised("INVREQ", 26),
                Some(g) if n == g as i128 => {}
                Some(_) => return wrong(format!("not supported: KEYLENGTH which changes in a browse: {}", c.text)),
            }
        }
        if !is_next && b.generic.is_some() {
            return raised("INVREQ", 24);
        }
        let range = self.part_range(c, "RIDFLD", full)?;
        let given = self.memory[range.clone()].to_vec();
        // Another key in RIDFLD starts it anew from there.
        let counts = b.generic.unwrap_or(full);
        let now = &given[..counts];
        let is_changed = now != &b.key[..];
        let at = if is_changed { At::Start } else { b.at };
        let last = f.records.keys().next_back();
        let from = |bound: Bound<&[u8]>| f.records.range::<[u8], _>((bound, Bound::Unbounded)).map(|(k, _)| k).next();
        let up_to = |bound: Bound<&[u8]>| f.records.range::<[u8], _>((Bound::Unbounded, bound)).map(|(k, _)| k).next_back();
        let found = match (at, is_next) {
            (At::Start, true) => {
                let found = first_from(f, now, b.generic.is_some(), !b.is_equal);
                if found.is_none() && is_changed {
                    return raised("NOTFND", 80);
                }
                found
            }
            (At::Start, false) if now.iter().all(|x| *x == 0xff) => last.cloned(),
            (At::Start, false) if !f.records.contains_key(now) => return raised("NOTFND", 80),
            (At::Start, false) => Some(now.to_vec()),
            (At::End, true) => None,
            (At::End, false) => last.cloned(),
            (At::Next, true) => from(Bound::Excluded(&given)).cloned(),
            // After the other direction the same one is read once more.
            (At::Previous, true) => from(Bound::Included(&given)).cloned(),
            (At::Next, false) => up_to(Bound::Included(&given)).cloned(),
            (At::Previous, false) => up_to(Bound::Excluded(&given)).cloned(),
        };
        let Some(key) = found else { return raised("ENDFILE", 90) };
        self.memory[range].copy_from_slice(&key);
        let b = &mut self.cics.stores.browses[browse];
        b.key = key[..counts].to_vec();
        b.at = if is_next { At::Next } else { At::Previous };
        self.gives_record(c, file, &key)
    }

    // -- queues --------------------------------------------------------------

    pub(super) fn queue_command(&mut self, c: &Cics) -> Done<()> {
        let name = self.name_in(c, "QUEUE")?.unwrap_or_default();
        if matches!(c.command, CicsCommand::ReadTd | CicsCommand::WriteTd | CicsCommand::DeleteTd) {
            return self.transient_command(c, name);
        }
        let found = self.cics.stores.now.temporary.iter().position(|t| t.queue.name == name);
        if found.is_none() && !self.cics.stores.knows_queues {
            return wrong(format!("`cics.ts` in the description of the input has to tell which queues there are, and can be []: {}", c.text));
        }
        match c.command {
            CicsCommand::ReadTs => {
                let Some(i) = found else { return raised("QIDERR", 0) };
                let t = &self.cics.stores.now.temporary[i];
                let item = self.count(c, "ITEM")?.unwrap_or(t.read as i128 + 1);
                let count = t.queue.records.len();
                let Some(n) = number_of_item(item, count) else { return raised("ITEMERR", 0) };
                let data = t.queue.records[n - 1].clone();
                self.cics.stores.now.temporary[i].read = n;
                self.puts_number(c, "NUMITEMS", count as i128, 2)?;
                if self.puts(c, &data, &["LENGTH"])? { raised("LENGERR", 0) } else { Ok(()) }
            }
            CicsCommand::WriteTs => self.write_item(c, name, found),
            _ => {
                let Some(i) = found else { return raised("QIDERR", 0) };
                self.cics.stores.now.temporary.remove(i);
                Ok(self.tells(c, &[])?)
            }
        }
    }

    fn write_item(&mut self, c: &Cics, name: String, found: Option<usize>) -> Done<()> {
        let data = self.data_for_queue(c)?;
        if has(c, "REWRITE") {
            let Some(item) = self.count(c, "ITEM")? else { return wrong(format!("REWRITE needs ITEM: {}", c.text)) };
            let Some(i) = found else { return raised("QIDERR", 0) };
            let records = &mut self.cics.stores.now.temporary[i].queue.records;
            let Some(n) = number_of_item(item, records.len()) else { return raised("ITEMERR", 0) };
            records[n - 1] = data;
            return Ok(self.tells(c, &[])?);
        }
        let all = &mut self.cics.stores.now.temporary;
        let i = found.unwrap_or_else(|| {
            all.push(Temporary { queue: Queue { name, records: Vec::new(), recoverable: None }, read: 0 });
            all.len() - 1
        });
        let records = &mut all[i].queue.records;
        if records.len() == i16::MAX as usize {
            return raised("ITEMERR", 0);
        }
        records.push(data);
        let count = records.len() as i128;
        // ITEM gets the number, and is not used for anything.
        match option(c, "ITEM") {
            Some(CicsValue::Number(Expression::Item(p))) => self.put(p, Decimal::new(count, 0), false, false)?,
            Some(_) => return wrong(format!("ITEM needs an item without REWRITE: {}", c.text)),
            None => {}
        }
        self.puts_number(c, "NUMITEMS", count, 2)?;
        Ok(self.tells(c, &[])?)
    }

    fn data_for_queue(&self, c: &Cics) -> Done<Vec<u8>> {
        if self.count(c, "LENGTH")?.is_some_and(|n| !(1..=LONGEST).contains(&n)) {
            return raised("LENGERR", 0);
        }
        Ok(self.bytes_of(c, "FROM")?)
    }

    fn transient_command(&mut self, c: &Cics, name: String) -> Done<()> {
        let Some(i) = self.cics.stores.now.transient.iter().position(|q| q.name == name) else {
            return wrong(format!("there is no queue {name} in `cics.td` of the description of the input: {}", c.text));
        };
        match c.command {
            CicsCommand::ReadTd => {
                // Then the record stays there.
                if self.count(c, "LENGTH")?.is_some_and(|n| n < 0) {
                    return raised("LENGERR", 0);
                }
                let records = &mut self.cics.stores.now.transient[i].records;
                if records.is_empty() {
                    return raised("QZERO", 0);
                }
                let data = records.remove(0);
                return if self.puts(c, &data, &["LENGTH"])? { raised("LENGERR", 0) } else { Ok(()) };
            }
            CicsCommand::WriteTd => {
                let data = self.data_for_queue(c)?;
                self.cics.stores.now.transient[i].records.push(data);
            }
            _ => self.cics.stores.now.transient[i].records.clear(),
        }
        Ok(self.tells(c, &[])?)
    }

    // -- units of work -------------------------------------------------------

    pub(super) fn sync_point(&mut self, c: &Cics) -> Done<()> {
        let stores = &mut self.cics.stores;
        stores.browses.clear();
        stores.held.clear();
        let rolls_back = has(c, "ROLLBACK");
        if rolls_back {
            stores.roll_back().map_err(|what| {
                Problem::Text(format!("the description of the input does not tell whether {what} is `recoverable`: {}", c.text))
            })?;
        }
        stores.before = stores.now.clone();
        self.ends_unit(rolls_back);
        self.sync_starts(rolls_back);
        self.dli_sync_point(rolls_back)?;
        Ok(self.tells(c, &[])?)
    }

    /// What a sync point does which EXEC DLI TERM asks for.
    pub(crate) fn cics_commits(&mut self) {
        let stores = &mut self.cics.stores;
        stores.browses.clear();
        stores.held.clear();
        stores.before = stores.now.clone();
        self.ends_unit(false);
        self.sync_starts(false);
    }
}

/// If there is such an item.
fn number_of_item(item: i128, count: usize) -> Option<usize> {
    usize::try_from(item).ok().filter(|n| (1..=count).contains(n))
}

/// How many bytes of RIDFLD a file needs.
fn key_size(file: &DataSet) -> usize {
    if file.is_relative { 4 } else { file.key.len() }
}

impl Machine<'_> {
    /// RIDFLD with RRN: the number of a record, from 1 on, or all X'FF' for the end.
    fn wanted_number(&self, c: &Cics) -> Done<Vec<u8>> {
        if has(c, "GENERIC") {
            // "A generic delete is issued for a file that is not a VSAM KSDS."
            return if c.command == CicsCommand::Delete { raised("INVREQ", 22) } else { wrong(format!("not supported: GENERIC with RRN: {}", c.text)) };
        }
        if has(c, "KEYLENGTH") {
            return wrong(format!("KEYLENGTH is not valid with RRN: {}", c.text));
        }
        let key = self.memory[self.key_in(c)?].to_vec();
        let n = u32::from_be_bytes(key[..].try_into().expect("it has four bytes"));
        if n == 0 || (n > i32::MAX as u32 && n != u32::MAX) {
            return wrong(format!("RIDFLD has {n}, but a relative record number is from 1 on: {}", c.text));
        }
        Ok(key)
    }
}
