//! Files and queues.

use std::collections::BTreeSet;
use std::ops::Bound;

use cobaltite_runtime::cics::{CicsCommand, Command, Value};
use cobaltite_runtime::Decimal;

use super::{decide, has, option, quoted, raised, unsettled, wrong, Done, Executes, Spools, Storage, LONGEST};
use crate::executing::Problem;
use crate::{DataSet, Queue};

#[derive(Default)]
pub struct Stores {
    now: Contents,
    /// As it was after the last SYNCPOINT.
    before: Contents,
    /// Whether the description tells which temporary storage queues there are.
    knows_queues: bool,
    browses: Vec<Browse>,
    /// The records which were read for UPDATE.
    held: Vec<Held>,
    /// The last TOKEN given.
    tokens: i128,
    /// The name of the remote system whose files and queues these are; `None` for the local one.
    system: Option<String>,
    /// Those of each remote system of `cics.systems`, by its name, to which commands are shipped.
    remote: Vec<(String, Stores)>,
    /// Those of the local system while a command is shipped to a remote one.
    away: Option<Box<Stores>>,
}

/// A record which READ UPDATE, or READNEXT or READPREV with TOKEN, read.
struct Held {
    file: String,
    key: Vec<u8>,
    /// What READ, READNEXT or READPREV gave, if it did.
    token: Option<i128>,
    /// The REQID of the browse of READNEXT or READPREV: "CICS supports only one active TOKEN at a
    /// time for a given REQID" (dfhp4_readnext, dfhp4_readprev).
    browse: Option<i128>,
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
    pub fn new(cics: &crate::Cics) -> Stores {
        let mut stores = Stores::of(&cics.files, &cics.temporary, &cics.transient, None);
        stores.remote = cics.systems.iter().map(|s| (s.name.clone(), Stores::of(&s.files, &s.temporary, &s.transient, Some(s.name.clone())))).collect();
        stores
    }

    fn of(files: &[DataSet], temporary: &Option<Vec<Queue>>, transient: &[Queue], system: Option<String>) -> Stores {
        let knows_queues = temporary.is_some();
        let temporary = temporary.iter().flatten().map(|q| Temporary { queue: q.clone(), read: 0 }).collect();
        let now = Contents { files: files.to_vec(), temporary, transient: transient.to_vec() };
        Stores { before: now.clone(), now, knows_queues, system, ..Stores::default() }
    }

    /// Does the same to those of the local system and of each remote one. A sync point is for all
    /// of them: "when the application program reaches a sync point, the intercommunication
    /// component exchanges sync point messages with any mirror transactions that have not yet
    /// ended" (Intercommunication Guide 5.3, SC34-7415-00, "CICS function shipping", p. 45), and
    /// synchronization level 2 "is the equivalent of full CICS syncpointing, including rollback"
    /// (p. 28, "Synchronization levels").
    fn each(&mut self, mut f: impl FnMut(&mut Stores) -> Result<(), String>) -> Result<(), String> {
        let mut remote = std::mem::take(&mut self.remote);
        let result = f(self).and_then(|_| remote.iter_mut().try_for_each(|(_, s)| f(s)));
        self.remote = remote;
        result
    }

    /// Where the description has these, for a message: `cics.files`, or `files` of a remote system.
    fn place(&self, key: &str) -> String {
        match &self.system {
            Some(s) => format!("`{key}` of the system {s} in `cics.systems`"),
            None => format!("`cics.{key}`"),
        }
    }

    /// The name of a file as SET keeps it: that of a remote system has the name of the system
    /// before it, as it is another file.
    fn slot_of(&self, file: &str) -> String {
        match &self.system {
            Some(s) => format!("{s}/{}", file.to_uppercase()),
            None => file.to_uppercase(),
        }
    }

    /// Makes everything which is recoverable what it was. Fails for what was
    /// changed, if it is not known whether it is.
    fn roll_back(&mut self) -> Result<(), String> {
        let of = self.system.as_ref().map_or(String::new(), |s| format!(" of the system {s}"));
        let Stores { now, before, .. } = self;
        for (f, old) in now.files.iter_mut().zip(&before.files).filter(|(f, old)| f.records != old.records) {
            match f.recoverable {
                None => return Err(not_told(&format!("the file {}{of}", f.name))),
                // "CICS cannot remove new records added by the unit of work": the global user exit
                // XFCLDEL of the site may flag the record as deleted, and without one "CICS handles
                // the unit of work as backout-failed" (Recovery and Restart Guide 5.3, SC34-7424-00,
                // "BDAM files and VSAM ESDS files").
                Some(true) if f.address.is_some() && f.records.keys().any(|k| !old.records.contains_key(k)) => {
                    return Err(format!(
                        "not supported: SYNCPOINT ROLLBACK of WRITE to {}{of}, which is entry-sequenced, as CICS cannot remove the new record, and what then happens depends on the XFCLDEL exit of the site, or the unit of work is backout-failed",
                        f.name
                    ));
                }
                Some(true) => f.records = old.records.clone(),
                Some(false) => {}
            }
        }
        for (q, old) in now.transient.iter_mut().zip(&before.transient).filter(|(q, old)| q.records != old.records) {
            match q.recoverable {
                None => return Err(not_told(&format!("the queue {}{of}", q.name))),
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
                (None, ..) | (_, None, _) => return Err(not_told(&format!("the queue {name}{of}"))),
                (Some(false), ..) => {}
                (Some(true), Some(o), Some(i)) => now.temporary[i].queue = o.queue.clone(),
                (Some(true), Some(o), None) => now.temporary.push(o.clone()),
            }
        }
        Ok(())
    }
}

fn not_told(what: &str) -> String {
    format!("the description of the input does not tell whether {what} is `recoverable`")
}

/// The first key from here on. Without `or_later` it has to be this one, or
/// begin with it if it is `generic`.
fn first_from(file: &DataSet, key: &[u8], generic: bool, or_later: bool) -> Option<Vec<u8>> {
    let (found, _) = file.records.range::<[u8], _>((Bound::Included(key), Bound::Unbounded)).next()?;
    let fits = or_later || if generic { found.starts_with(key) } else { found == key };
    fits.then(|| found.clone())
}

/// The commands of files and queues, and SYNCPOINT.
pub trait Store: Executes {
    /// Ships a command for files or queues to the remote system which SYSID names, if
    /// `cics.systems` describes it, by putting its files and queues in place of the local ones
    /// until [`Store::ships_back`]. "The mirror transaction executes the request on your behalf",
    /// and "the resource definitions on the local system are not referenced, unless the SYSID
    /// option names the local system" (Intercommunication Guide 5.3, SC34-7415-00, "Introduction to
    /// programming for function shipping", p. 251). A TOKEN stays unique among all of them.
    fn ships(&mut self, c: &Command<Self::Parts>) -> Result<Option<usize>, Problem> {
        let Some(sysid) = self.name_in(c, "SYSID")? else { return Ok(None) };
        let stores = &mut self.state_mut().stores;
        let Some(i) = stores.remote.iter().position(|(name, _)| *name == sysid) else { return Ok(None) };
        let mut remote = std::mem::take(&mut stores.remote[i].1);
        remote.tokens = stores.tokens;
        let local = std::mem::replace(stores, remote);
        stores.away = Some(Box::new(local));
        Ok(Some(i))
    }

    /// Puts the local files and queues back after a command which [`Store::ships`] shipped.
    fn ships_back(&mut self, shipped: Option<usize>) {
        let Some(i) = shipped else { return };
        let stores = &mut self.state_mut().stores;
        let local = *stores.away.take().expect("a command was shipped");
        let remote = std::mem::replace(stores, local);
        stores.tokens = remote.tokens;
        stores.remote[i].1 = remote;
    }

    /// The key in RIDFLD, as far as it counts.
    fn key_in(&self, c: &Command<Self::Parts>) -> Result<Vec<u8>, Problem> {
        let size = match self.count(c, "KEYLENGTH")? {
            Some(n) if has(c, "GENERIC") => usize::try_from(n).unwrap_or(0),
            _ => {
                let name = self.name_in(c, "FILE")?.unwrap_or_default();
                let file = self.state().stores.now.files.iter().find(|f| f.name.eq_ignore_ascii_case(&name));
                file.map_or(0, key_size)
            }
        };
        Ok(self.sent_bytes(c, "RIDFLD", self.part_of(c, "RIDFLD", size)?, size)?.to_vec())
    }

    /// Shows a command with the values of its options, and then some lines.
    fn tells(&mut self, c: &Command<Self::Parts>, lines: &[String]) -> Result<(), Problem> {
        let mut text = format!("EXEC CICS {}", c.command.name());
        let is_in_name = |o: &str| c.command.name().split(' ').skip(1).any(|w| w == o);
        for (option, value) in &c.options {
            let is_length = matches!(option.as_str(), "LENGTH" | "FLENGTH" | "KEYLENGTH" | "DATALENGTH");
            let is_map = c.command == CicsCommand::SendMap && option == "FROM";
            if is_in_name(option) || matches!(option.as_str(), "TS" | "TD") || is_length || is_map {
                continue;
            }
            let shown = match value {
                Value::None => String::new(),
                Value::Name(..) => quoted(self.name_in(c, option)?.unwrap_or_default().as_bytes()),
                Value::Number(_) => self.count(c, option)?.unwrap_or_default().to_string(),
                Value::Area(_) if *option == "RIDFLD" => {
                    let key = self.key_in(c)?;
                    match (<[u8; 4]>::try_from(&key[..]), <[u8; 8]>::try_from(&key[..])) {
                        (Ok(n), _) if has(c, "RRN") || has(c, "RBA") => u32::from_be_bytes(n).to_string(),
                        (_, Ok(n)) if has(c, "XRBA") => u64::from_be_bytes(n).to_string(),
                        _ => quoted(&cobaltite_runtime::charset::to_ascii_bytes(&key)),
                    }
                }
                Value::Area(_) if *option == "CTLCHAR" => quoted(self.sent_bytes(c, option, self.part_of(c, option, 1)?, 1)?),
                // What goes to the output is ASCII: converted with CHARSET"EBCDIC", as DISPLAY does.
                Value::Area(_) => quoted(&cobaltite_runtime::charset::to_ascii_bytes(&self.bytes_of(c, option)?)),
                Value::Target(_) | Value::Label(_) => continue,
            };
            text.push(' ');
            text.push_str(option);
            if !shown.is_empty() {
                text.push_str(&format!("({shown})"));
            }
        }
        writeln!(self.out(), "{text}")?;
        for l in lines {
            writeln!(self.out(), "    {l}")?;
        }
        Ok(())
    }

    /// What a command looks for, after KEYLENGTH and GENERIC were checked.
    fn wanted_key(&self, c: &Command<Self::Parts>, file: usize) -> Done<Vec<u8>> {
        let f = &self.state().stores.now.files[file];
        match (numbered_by(f), number_option(c)) {
            (Some(by), Some(given)) if by == given => return self.wanted_number(c, given),
            // "XRBA was specified, but the data set is not an extended ESDS."
            (_, Some("XRBA")) => return raised("INVREQ", 59),
            (Some("RRN"), None) => return wrong(format!("{} has relative records, so RIDFLD needs RRN: {}", f.name, c.text)),
            // "All file control commands that refer to an ESDS base, and specify the RIDFLD option,
            // must also specify the RBA option" (dfhp3a8)
            (Some(by), None) => return wrong(format!("{} is entry-sequenced, so RIDFLD needs {by}: {}", f.name, c.text)),
            (_, Some(given)) => return wrong(format!("not supported: {given} for {}, which {}: {}", f.name, kind_of(f), c.text)),
            (None, None) => {}
        }
        let full = f.key.len() as i128;
        match (self.count(c, "KEYLENGTH")?, has(c, "GENERIC")) {
            (None, true) => return wrong(format!("GENERIC needs KEYLENGTH: {}", c.text)),
            (Some(n), true) if n < 0 => return raised("INVREQ", 42),
            (Some(n), true) if n >= full => return raised("INVREQ", 25),
            (Some(n), false) if n != full => return raised("INVREQ", 26),
            _ => {}
        }
        Ok(self.key_in(c)?)
    }

    /// Gives a record to the program, which gets it also with LENGERR.
    fn gives_record(&mut self, c: &Command<Self::Parts>, file: usize, key: &[u8]) -> Done<()> {
        let f = &self.state().stores.now.files[file];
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
    fn new_record(&self, c: &Command<Self::Parts>, file: usize) -> Done<(Vec<u8>, Option<i32>)> {
        let f = &self.state().stores.now.files[file];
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

    fn file_command(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let name = self.name_in(c, "FILE")?.unwrap_or_default();
        let Some(file) = self.state().stores.now.files.iter().position(|f| f.name.eq_ignore_ascii_case(&name)) else {
            return wrong(format!("there is no file {name} in {} of the description of the input: {}", self.state().stores.place("files"), c.text));
        };
        // TOKEN is what READ, READNEXT or READPREV gave for REWRITE, DELETE and UNLOCK; without it
        // they are for the READ UPDATE without it. READ, READNEXT and READPREV give it.
        let uses_token = matches!(c.command, CicsCommand::Rewrite | CicsCommand::Delete | CicsCommand::Unlock);
        let token = if uses_token { self.count(c, "TOKEN")? } else { None };
        let held = self.state().stores.held.iter().position(|h| h.token == token && (token.is_some() || h.file.eq_ignore_ascii_case(&name)));
        match (token, held) {
            // "a token whose value cannot be matched against any token in use"
            (Some(_), None) => return raised("INVREQ", 47),
            (Some(_), Some(i)) if !self.state().stores.held[i].file.eq_ignore_ascii_case(&name) => {
                return unsettled(decide("UCI029"), format!("not supported: TOKEN of a record of another file, as the API reference does not say what then: {}", c.text));
            }
            _ => {}
        }
        // The TOKEN of READNEXT or READPREV "remains valid only until the following READNEXT,
        // READPREV, RESETBR, or ENDBR command for this browse, or until a REWRITE, DELETE, or
        // UNLOCK command (whichever is first)", and "An UNLOCK in a browse invalidates the TOKEN
        // returned by the last request" (dfhp4_readnext, dfhp4_readprev); UNLOCK and DELETE speak
        // only of the TOKEN which they name (dfhp4_unlock, dfhp4_delete). Whether a command for
        // another record of the file ends each TOKEN of a browse which it does not name is not said.
        let all = &self.state().stores.held;
        let unnamed = all.iter().filter(|h| uses_token && h.browse.is_some() && h.file.eq_ignore_ascii_case(&name) && h.token != token);
        let others: Vec<String> = unnamed.map(|h| format!("TOKEN({})", h.token.unwrap_or_default())).collect();
        if !others.is_empty() {
            return unsettled(decide("UCI030"), format!(
                "not supported: EXEC CICS {} of {name} while {} of READNEXT or READPREV, which it does not name, is valid, as the API reference does not say whether it ends it: {}",
                c.command.name(),
                others.join(" and "),
                c.text
            ));
        }
        match c.command {
            CicsCommand::Read => {
                // "valid until the next READ command for the same file"
                let upper = self.state().stores.slot_of(&name);
                self.forgets_sets(|s| s == &format!("READ {upper}") || s == &format!("READ UPDATE {upper}") || s.starts_with(&format!("READ UPDATE {upper} TOKEN ")));
                let wanted = self.wanted_key(c, file)?;
                // "If you specify TOKEN it implies update."
                let update = has(c, "UPDATE") || has(c, "TOKEN");
                if update && !has(c, "TOKEN") && held.is_some() {
                    return raised("INVREQ", 28);
                }
                let found = first_from(&self.state().stores.now.files[file], &wanted, has(c, "GENERIC"), has(c, "GTEQ"));
                let Some(key) = found else { return raised("NOTFND", 80) };
                let mut given = None;
                if update {
                    let stores = &mut self.state_mut().stores;
                    if stores.held.iter().any(|h| h.file.eq_ignore_ascii_case(&name) && h.key == key) {
                        return unsettled(decide("UCI031"), format!("not supported: READ UPDATE of a record which the task has read for update already, as the API reference does not say what then: {}", c.text));
                    }
                    if has(c, "TOKEN") {
                        stores.tokens += 1;
                        given = Some(stores.tokens);
                    }
                    stores.held.push(Held { file: name, key: key.clone(), token: given, browse: None });
                }
                if let Some(t) = given {
                    self.puts_number(c, "TOKEN", t, 4)?;
                }
                if has(c, "SET") {
                    let slot = match given {
                        Some(t) => format!("READ UPDATE {upper} TOKEN {t}"),
                        None if update => format!("READ UPDATE {upper}"),
                        None => format!("READ {upper}"),
                    };
                    let record = self.state().stores.now.files[file].records[&key].clone();
                    return self.gives_set(c, &record, Some(slot));
                }
                self.gives_record(c, file, &key)
            }
            CicsCommand::Write => {
                if let Some(size) = self.state().stores.now.files[file].address {
                    return self.adds_at_end(c, file, size);
                }
                let wanted = self.wanted_key(c, file)?;
                let (record, wrong_length) = self.new_record(c, file)?;
                let f = &mut self.state_mut().stores.now.files[file];
                if !f.is_relative && record[f.key.clone()] != wanted[..] {
                    return raised("INVREQ", 23);
                }
                if f.records.contains_key(&wanted) {
                    if f.is_relative {
                        return unsettled(decide("UCI032"), format!("not supported: WRITE to a number which has a record, as the API reference does not say what then: {}", c.text));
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
                let key = self.state().stores.held[i].key.clone();
                let f = &mut self.state_mut().stores.now.files[file];
                if !f.key.is_empty() && record[f.key.clone()] != key[..] {
                    return wrong(format!("the record must not have another key than before: {}", c.text));
                }
                if f.address.is_some() && f.records[&key].len() != record.len() {
                    // "You cannot delete records or alter their lengths." (dfhp3mk)
                    return unsettled(decide("UCI033"), format!("not supported: REWRITE with another length of a record of an entry-sequenced file, which cannot be altered, as the API reference does not say what then: {}", c.text));
                }
                f.records.insert(key, record);
                self.state_mut().stores.held.remove(i);
                self.forgets_read_sets(&name, token);
                self.tells(c, &[])?;
                wrong_length.map_or(Ok(()), |resp2| raised("LENGERR", resp2))
            }
            CicsCommand::Delete => {
                // "A DELETE command is issued for a file referring to a VSAM ESDS."
                if self.state().stores.now.files[file].address.is_some() {
                    return raised("INVREQ", 21);
                }
                let keys: Vec<Vec<u8>> = if has(c, "RIDFLD") {
                    let wanted = self.wanted_key(c, file)?;
                    let records = &self.state().stores.now.files[file].records;
                    let fits = |k: &&Vec<u8>| if has(c, "GENERIC") { k.starts_with(&wanted) } else { **k == wanted };
                    records.keys().filter(fits).cloned().collect()
                } else {
                    let Some(i) = held else { return raised("INVREQ", 31) };
                    let key = self.state_mut().stores.held.remove(i).key;
                    let is_there = self.state().stores.now.files[file].records.contains_key(&key);
                    is_there.then_some(key).into_iter().collect()
                };
                if keys.is_empty() {
                    return raised("NOTFND", 80);
                }
                for k in &keys {
                    self.state_mut().stores.now.files[file].records.remove(k);
                }
                self.puts_number(c, "NUMREC", keys.len() as i128, 2)?;
                self.forgets_read_sets(&name, token);
                // Without RIDFLD the command does not tell which record it was.
                let lines = match <[u8; 4]>::try_from(&keys[0][..]) {
                    _ if has(c, "RIDFLD") => Vec::new(),
                    Ok(n) if self.state().stores.now.files[file].is_relative => vec![format!("the number is {}", u32::from_be_bytes(n))],
                    _ => vec![format!("the key is {}", quoted(&keys[0]))],
                };
                Ok(self.tells(c, &lines)?)
            }
            CicsCommand::Unlock => {
                // Without TOKEN, "an attempt is made to match it to" a READ UPDATE without one; if none, nothing is done.
                if let Some(i) = held {
                    self.state_mut().stores.held.remove(i);
                }
                self.forgets_read_sets(&name, token);
                Ok(())
            }
            _ => self.browse(c, file, name),
        }
    }

    /// WRITE to an entry-sequenced file: "the record is always added at the end of the data set.
    /// CICS does not use the identification field specified in RIDFLD when calculating the
    /// relative byte address", and "the new RBA or XRBA is returned to the application in the
    /// record identification field specified in the RIDFLD option" (dfhp4_write). As no page tells
    /// how the address is counted, it is the next of `new-rbas` of the description.
    fn adds_at_end(&mut self, c: &Command<Self::Parts>, file: usize, size: usize) -> Done<()> {
        // RBA, or XRBA for an extended one; XRBA for another is INVREQ 59.
        self.wanted_key(c, file)?;
        let (record, wrong_length) = self.new_record(c, file)?;
        let f = &self.state().stores.now.files[file];
        let Some(address) = f.new_rbas.first().cloned() else {
            return wrong(format!(
                "not supported: WRITE to {}, which is entry-sequenced, beyond `new-rbas` of the description of the input, which tells the address of each new record: {}",
                f.name, c.text
            ));
        };
        let ridfld = self.part_of(c, "RIDFLD", size)?;
        self.bytes_mut(ridfld, size).copy_from_slice(&address);
        let f = &mut self.state_mut().stores.now.files[file];
        f.new_rbas.remove(0);
        f.records.insert(address, record);
        self.tells(c, &[])?;
        wrong_length.map_or(Ok(()), |resp2| raised("LENGERR", resp2))
    }

    /// "or until completion of a corresponding REWRITE, DELETE, or UNLOCK command"
    fn forgets_read_sets(&mut self, name: &str, token: Option<i128>) {
        let upper = self.state().stores.slot_of(name);
        let update = match token {
            Some(t) => format!("READ UPDATE {upper} TOKEN {t}"),
            None => format!("READ UPDATE {upper}"),
        };
        self.forgets_sets(|s| s == &format!("READ {upper}") || s == &update);
    }

    fn browse(&mut self, c: &Command<Self::Parts>, file: usize, name: String) -> Done<()> {
        let number = self.count(c, "REQID")?.unwrap_or(0);
        let open = self.state().stores.browses.iter().position(|b| b.number == number && b.file.eq_ignore_ascii_case(&name));
        // The TOKEN of the last READNEXT or READPREV of the browse is no longer valid.
        if open.is_some() && c.command != CicsCommand::StartBrowse {
            self.state_mut().stores.held.retain(|h| !(h.browse == Some(number) && h.file.eq_ignore_ascii_case(&name)));
        }
        match (c.command, open) {
            (CicsCommand::StartBrowse, Some(_)) => return raised("INVREQ", 33),
            (CicsCommand::StartBrowse, None) => {
                let browse = start_of_browse(self, c, file, name, number)?;
                self.state_mut().stores.browses.push(browse);
            }
            (CicsCommand::ResetBrowse, None) => return raised("INVREQ", 36),
            (CicsCommand::ResetBrowse, Some(i)) => {
                if number_option(c) != numbered_by(&self.state().stores.now.files[file]) {
                    return raised("INVREQ", 37);
                }
                let browse = start_of_browse(self, c, file, name, number)?;
                self.state_mut().stores.browses[i] = browse;
            }
            (CicsCommand::EndBrowse, None) => return raised("INVREQ", 35),
            (CicsCommand::EndBrowse, Some(i)) => {
                self.state_mut().stores.browses.remove(i);
                // "The pointer is no longer valid after an ENDBR"
                let slot = format!("BROWSE {} {number}", self.state().stores.slot_of(&name));
                self.forgets_sets(|s| *s == slot);
            }
            (_, None) => return raised("INVREQ", 34),
            (_, Some(i)) => return self.read_on(c, file, i),
        }
        Ok(())
    }

    /// READNEXT and READPREV
    fn read_on(&mut self, c: &Command<Self::Parts>, file: usize, browse: usize) -> Done<()> {
        let f = &self.state().stores.now.files[file];
        let b = &self.state().stores.browses[browse];
        // "TOKEN without the UPDATE keyword implies UPDATE"; "If you specify UPDATE for a file
        // accessed in non-RLS mode, CICS returns INVREQ", RESP2 54 (dfhp4_readnext, dfhp4_readprev).
        let update = has(c, "UPDATE") || has(c, "TOKEN");
        if update && !f.rls {
            return raised("INVREQ", 54);
        }
        if number_option(c) != numbered_by(f) {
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
        let ridfld = self.part_of(c, "RIDFLD", full)?;
        let given = self.sent_bytes(c, "RIDFLD", ridfld, full)?.to_vec();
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
        self.bytes_mut(ridfld, full).copy_from_slice(&key);
        let b = &mut self.state_mut().stores.browses[browse];
        b.key = key[..counts].to_vec();
        b.at = if is_next { At::Next } else { At::Previous };
        if update {
            let (name, number) = (b.file.clone(), b.number);
            let stores = &mut self.state_mut().stores;
            if stores.held.iter().any(|h| h.file.eq_ignore_ascii_case(&name) && h.key == key) {
                return unsettled(decide("UCI034"), format!("not supported: {} UPDATE of a record which the task has read for update already, as the API reference does not say what then: {}", c.command.name(), c.text));
            }
            // "Returns, as a fullword binary value, the request identifier for this READNEXT
            // UPDATE request"; here it counts on from those of READ.
            stores.tokens += 1;
            let token = stores.tokens;
            stores.held.push(Held { file: name, key: key.clone(), token: Some(token), browse: Some(number) });
            self.puts_number(c, "TOKEN", token, 4)?;
        }
        if has(c, "SET") {
            // "valid until the next READNEXT or READPREV command that specifies SET for the same browse"
            let b = &self.state().stores.browses[browse];
            let slot = format!("BROWSE {} {}", self.state().stores.slot_of(&b.file), b.number);
            let record = self.state().stores.now.files[file].records[&key].clone();
            return self.gives_set(c, &record, Some(slot));
        }
        self.gives_record(c, file, &key)
    }

    // -- queues --------------------------------------------------------------

    fn queue_command(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let name = self.name_in(c, "QUEUE")?.unwrap_or_default();
        if matches!(c.command, CicsCommand::ReadTd | CicsCommand::WriteTd | CicsCommand::DeleteTd) {
            return self.transient_command(c, name);
        }
        let found = self.state().stores.now.temporary.iter().position(|t| t.queue.name == name);
        if found.is_none() && !self.state().stores.knows_queues {
            return wrong(format!("{} in the description of the input has to tell which queues there are, and can be []: {}", self.state().stores.place("ts"), c.text));
        }
        match c.command {
            CicsCommand::ReadTs => {
                self.forgets_sets(|s| s == "TS");
                let Some(i) = found else { return raised("QIDERR", 0) };
                let t = &self.state().stores.now.temporary[i];
                let item = self.count(c, "ITEM")?.unwrap_or(t.read as i128 + 1);
                let count = t.queue.records.len();
                let Some(n) = number_of_item(item, count) else { return raised("ITEMERR", 0) };
                let data = t.queue.records[n - 1].clone();
                self.state_mut().stores.now.temporary[i].read = n;
                self.puts_number(c, "NUMITEMS", count as i128, 2)?;
                if has(c, "SET") {
                    return self.gives_set(c, &data, Some("TS".into()));
                }
                if self.puts(c, &data, &["LENGTH"])? { raised("LENGERR", 0) } else { Ok(()) }
            }
            CicsCommand::WriteTs => self.write_item(c, name, found),
            _ => {
                let Some(i) = found else { return raised("QIDERR", 0) };
                self.state_mut().stores.now.temporary.remove(i);
                Ok(self.tells(c, &[])?)
            }
        }
    }

    fn write_item(&mut self, c: &Command<Self::Parts>, name: String, found: Option<usize>) -> Done<()> {
        let data = self.data_for_queue(c)?;
        if has(c, "REWRITE") {
            let Some(item) = self.count(c, "ITEM")? else { return wrong(format!("REWRITE needs ITEM: {}", c.text)) };
            let Some(i) = found else { return raised("QIDERR", 0) };
            let records = &mut self.state_mut().stores.now.temporary[i].queue.records;
            let Some(n) = number_of_item(item, records.len()) else { return raised("ITEMERR", 0) };
            records[n - 1] = data;
            return Ok(self.tells(c, &[])?);
        }
        let all = &mut self.state_mut().stores.now.temporary;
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
            Some(Value::Number(n)) if self.is_item(n) => self.set_count(n, Decimal::new(count, 0))?,
            Some(_) => return wrong(format!("ITEM needs an item without REWRITE: {}", c.text)),
            None => {}
        }
        self.puts_number(c, "NUMITEMS", count, 2)?;
        Ok(self.tells(c, &[])?)
    }

    fn data_for_queue(&self, c: &Command<Self::Parts>) -> Done<Vec<u8>> {
        if self.count(c, "LENGTH")?.is_some_and(|n| !(1..=LONGEST).contains(&n)) {
            return raised("LENGERR", 0);
        }
        Ok(self.bytes_of(c, "FROM")?)
    }

    fn transient_command(&mut self, c: &Command<Self::Parts>, name: String) -> Done<()> {
        let Some(i) = self.state().stores.now.transient.iter().position(|q| q.name == name) else {
            return wrong(format!("there is no queue {name} in {} of the description of the input: {}", self.state().stores.place("td"), c.text));
        };
        self.forgets_sets(|s| s == "TD");
        match c.command {
            CicsCommand::ReadTd => {
                // Then the record stays there.
                if self.count(c, "LENGTH")?.is_some_and(|n| n < 0) {
                    return raised("LENGERR", 0);
                }
                let records = &mut self.state_mut().stores.now.transient[i].records;
                if records.is_empty() {
                    return raised("QZERO", 0);
                }
                let data = records.remove(0);
                if has(c, "SET") {
                    return self.gives_set(c, &data, Some("TD".into()));
                }
                return if self.puts(c, &data, &["LENGTH"])? { raised("LENGERR", 0) } else { Ok(()) };
            }
            CicsCommand::WriteTd => {
                let data = self.data_for_queue(c)?;
                self.state_mut().stores.now.transient[i].records.push(data);
            }
            _ => self.state_mut().stores.now.transient[i].records.clear(),
        }
        Ok(self.tells(c, &[])?)
    }

    // -- units of work -------------------------------------------------------

    fn sync_point(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        self.no_open_report("SYNCPOINT")?;
        // It ends a logical message "as if you had issued SEND PAGE", but the last page of ACCUM is
        // lost (dfhp37j).
        self.state_mut().message = None;
        // "or a SYNCPOINT in the case of READ UPDATE SET", and of browses.
        self.forgets_sets(|s| s.starts_with("READ UPDATE ") || s.starts_with("BROWSE "));
        let rolls_back = has(c, "ROLLBACK");
        // Those of the remote systems too, whose mirror transactions take the sync point.
        let synced = self.state_mut().stores.each(|stores| {
            stores.browses.clear();
            stores.held.clear();
            if rolls_back {
                stores.roll_back()?;
            }
            stores.before = stores.now.clone();
            Ok(())
        });
        synced.map_err(|why| Problem::Text(format!("{why}: {}", c.text)))?;
        self.ends_sql_unit(rolls_back);
        self.state_mut().starts.sync(rolls_back);
        self.dli_syncs(rolls_back)?;
        Ok(self.tells(c, &[])?)
    }

    /// What a sync point does which EXEC DLI TERM asks for.
    fn cics_commits(&mut self) {
        let committed = self.state_mut().stores.each(|stores| {
            stores.browses.clear();
            stores.held.clear();
            stores.before = stores.now.clone();
            Ok(())
        });
        committed.expect("a commit does not fail");
        self.ends_sql_unit(false);
        self.state_mut().starts.sync(false);
    }

    /// RIDFLD with RRN: the number of a record, from 1 on, or all X'FF' for the end; or with RBA or
    /// XRBA, the address of one.
    fn wanted_number(&self, c: &Command<Self::Parts>, option: &str) -> Done<Vec<u8>> {
        if has(c, "GENERIC") {
            // "A generic delete is issued for a file that is not a VSAM KSDS."
            return if c.command == CicsCommand::Delete { raised("INVREQ", 22) } else { wrong(format!("not supported: GENERIC with {option}: {}", c.text)) };
        }
        if has(c, "KEYLENGTH") {
            return wrong(format!("KEYLENGTH is not valid with {option}: {}", c.text));
        }
        if option != "RRN" && c.command == CicsCommand::Read && has(c, "GTEQ") {
            return wrong(format!("not supported: GTEQ of READ with {option}, which the API reference has for key-sequenced files: {}", c.text));
        }
        let key = self.key_in(c)?;
        if option != "RRN" {
            return Ok(key);
        }
        let n = u32::from_be_bytes(key[..].try_into().expect("it has four bytes"));
        if n == 0 || (n > i32::MAX as u32 && n != u32::MAX) {
            return wrong(format!("RIDFLD has {n}, but a relative record number is from 1 on: {}", c.text));
        }
        Ok(key)
    }
}

impl<E: Executes + ?Sized> Store for E {}

/// If there is such an item.
fn number_of_item(item: i128, count: usize) -> Option<usize> {
    usize::try_from(item).ok().filter(|n| (1..=count).contains(n))
}

/// How many bytes of RIDFLD a file needs.
fn key_size(file: &DataSet) -> usize {
    file.address.unwrap_or(if file.is_relative { 4 } else { file.key.len() })
}

/// The option of RIDFLD for a file whose records are by their numbers or addresses.
fn numbered_by(file: &DataSet) -> Option<&'static str> {
    match file.address {
        Some(8) => Some("XRBA"),
        Some(_) => Some("RBA"),
        None => file.is_relative.then_some("RRN"),
    }
}

/// RRN, RBA or XRBA, if a command has one.
fn number_option<P: cobaltite_runtime::cics::Parts>(c: &Command<P>) -> Option<&'static str> {
    ["RRN", "RBA", "XRBA"].into_iter().find(|o| has(c, o))
}

fn kind_of(file: &DataSet) -> &'static str {
    match numbered_by(file) {
        Some("XRBA") => "is an extended entry-sequenced file",
        Some("RBA") => "is entry-sequenced",
        Some(_) => "has relative records",
        None => "is key-sequenced",
    }
}

fn start_of_browse<E: Executes + ?Sized>(e: &E, c: &Command<E::Parts>, file: usize, name: String, number: i128) -> Done<Browse> {
    let key = e.wanted_key(c, file)?;
    let (generic, is_equal) = (has(c, "GENERIC"), has(c, "EQUAL"));
    let found = first_from(&e.state().stores.now.files[file], &key, generic, !is_equal);
    let is_last = !generic && key.iter().all(|b| *b == 0xff);
    if found.is_none() && !is_last {
        return raised("NOTFND", 80);
    }
    let at = if found.is_some() { At::Start } else { At::End };
    Ok(Browse { file: name, number, generic: generic.then_some(key.len()), is_equal, key, at })
}
