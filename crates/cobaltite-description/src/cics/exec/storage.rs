//! GETMAIN, FREEMAIN, ADDRESS, LOAD and RELEASE: storage of the task, and where what CICS
//! has is.
//!
//! What GETMAIN gives stays until FREEMAIN or the end of the task, also
//! after the program which got it is gone.

use std::collections::BTreeMap;

use cobaltite_runtime::cics::{CicsCommand, Command, Value};
use cobaltite_runtime::Decimal;

use super::{has, option, raised, wrong, Done, Executes};

/// What a pointer is set to for what is not there, "the null value" of the API
/// reference.
const NOTHING: u64 = 0xff00_0000;

/// The most LENGTH can have.
const MOST: i128 = 65520;

/// The commands of storage.
pub trait Storage: Executes {
    fn storage_command(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        match c.command {
            CicsCommand::GetMain => self.get_main(c),
            CicsCommand::FreeMain => self.free_main(c),
            _ => self.address_command(c),
        }
    }

    fn get_main(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let Some(Value::Target(to)) = option(c, "SET") else { unreachable!("GETMAIN needs SET") };
        let length = match (self.count(c, "FLENGTH")?, self.count(c, "LENGTH")?) {
            (Some(n), _) => n,
            (None, Some(n)) if n > MOST => {
                return wrong(format!("not supported: {} with LENGTH {n}, which is more than {MOST}", c.text));
            }
            (None, Some(n)) => n,
            (None, None) => unreachable!("GETMAIN needs FLENGTH or LENGTH"),
        };
        if length < 1 {
            // "sets ptr-ref to zero"
            self.put_pointer(to, 0)?;
            return raised("LENGERR", 1);
        }
        let fill = match option(c, "INITIMG") {
            Some(Value::Area(_)) => {
                let size = self.area_in(c, "INITIMG")?.expect("it is an area");
                if size != 1 {
                    return wrong(format!("INITIMG of {} needs one byte, not {size}", c.text));
                }
                Some(self.sent_bytes(c, "INITIMG", self.part_of(c, "INITIMG", 1)?, 1)?[0])
            }
            _ => None,
        };
        // CICS gives a multiple of 16 bytes.
        let size = (length as u128).next_multiple_of(16);
        let Some((at, address)) = self.get_storage(size) else {
            // Neither LENGERR nor NOSTG, as how much there is is not known.
            return wrong(format!("not supported: {}, as it is not known whether there is room for {length} bytes", c.text));
        };
        // Without INITIMG what is in it is not known: here it has zeros.
        if let Some(byte) = fill {
            self.bytes_mut(at, size as usize).fill(byte);
        }
        self.put_pointer(to, address)?;
        Ok(())
    }

    fn free_main(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let address = match option(c, "DATA").or(option(c, "DATAPOINTER")) {
            Some(Value::Area(a)) => self.address_of(a)?,
            Some(Value::Target(p)) => self.pointer_in(p)?,
            _ => unreachable!("FREEMAIN needs DATA or DATAPOINTER"),
        };
        if self.state().freed.contains(&address) {
            return wrong(format!("not supported: {}, as what it gives back was given back before", c.text));
        }
        // It has to be its start, as GETMAIN gave it.
        if !self.free_storage(address) {
            return raised("INVREQ", 1);
        }
        self.state_mut().freed.insert(address);
        Ok(())
    }

    fn address_command(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        if let Some(Value::Target(p)) = option(c, "COMMAREA") {
            let address = self.commarea_address()?.unwrap_or(NOTHING);
            self.put_pointer(p, address)?;
        }
        if has(c, "EIB") {
            let Some(Value::Target(p)) = option(c, "EIB") else { unreachable!("it is a pointer") };
            let address = self.eib_address()?;
            self.put_pointer(p, address)?;
        }
        for name in ["CWA", "TCTUA", "TWA"] {
            if let Some(Value::Target(p)) = option(c, name) {
                let address = self.area_address(c, name)?;
                self.put_pointer(p, address)?;
            }
        }
        Ok(())
    }

    /// Where the CWA, the TCTUA or the TWA is, "the null value" if there is none. The task
    /// gets it when it first asks for it.
    fn area_address(&mut self, c: &Command<Self::Parts>, name: &str) -> Done<u64> {
        if let Some((_, address, _)) = *self.state_mut().areas.of(name) {
            return Ok(address);
        }
        let first = match name {
            // "initially set to binary zeros" (WRKAREA of the system initialization parameters),
            // and it is there as long as CICS is.
            "CWA" => match self.state().areas.kept_cwa.clone() {
                Some(kept) => kept,
                None => vec![0; self.described_length(c, "CWALENG")?],
            },
            // "initialized to binary zeroes" ("Transaction work area (TWA)").
            "TWA" => vec![0; self.described_length(c, "TWALENG")?],
            _ => self.first_tctua(c)?,
        };
        if first.is_empty() {
            // "If a CWA does not exist", and so on.
            return Ok(NOTHING);
        }
        let Some((at, address)) = self.get_storage(first.len() as u128) else {
            return wrong(format!("not supported: {}, as it is not known whether there is room for {} bytes", c.text, first.len()));
        };
        self.bytes_mut(at, first.len()).copy_from_slice(&first);
        *self.state_mut().areas.of(name) = Some((at.into(), address, first.len()));
        Ok(address)
    }

    /// What the TCTUA has: `tctua` of the description, as the pages of CICS do not say what it
    /// has at first. That of the terminal of the task, which one which START started has only
    /// with TERMID.
    fn first_tctua(&mut self, c: &Command<Self::Parts>) -> Done<Vec<u8>> {
        if self.state().starts.is_started() {
            if !self.state().starts.has_terminal() {
                return Ok(Vec::new());
            }
            return wrong(format!("not supported: {} in a task which START started with TERMID, or the chain request of CSPG, as the description has only the TCTUA of the first task", c.text));
        }
        let described = self.description().and_then(|d| d.cics.as_ref()).and_then(|x| x.tctua.clone());
        let length = self.description().and_then(|d| d.cics.as_ref()).and_then(|x| x.assigns.get("TCTUALENG")).is_some();
        match described {
            Some(bytes) if length && self.described_length(c, "TCTUALENG")? != bytes.len() => {
                wrong(format!("TCTUALENG in `cics.assign` is not the length of `cics.tctua`: {}", c.text))
            }
            Some(bytes) => Ok(bytes),
            None if length && self.described_length(c, "TCTUALENG")? == 0 => Ok(Vec::new()),
            None => wrong(format!(
                "the description of the input needs `cics.tctua`, as the pages of CICS do not say what the TCTUA has at first: {}",
                c.text
            )),
        }
    }

    /// A length of `cics.assign`.
    fn described_length(&self, c: &Command<Self::Parts>, name: &str) -> Done<usize> {
        let value = self.description().and_then(|d| d.cics.as_ref()).and_then(|x| x.assigns.get(name));
        match value {
            Some(crate::Value::Number(n)) => match n.to_integer().and_then(|n| usize::try_from(n).ok()) {
                Some(n) => Ok(n),
                None => wrong(format!("{name} in `cics.assign` must be a length")),
            },
            Some(_) => wrong(format!("{name} in `cics.assign` must be a number")),
            None => wrong(format!("the description of the input needs {name} in `cics.assign`: {}", c.text)),
        }
    }

    /// The task ends: what the CWA has is kept for the next one.
    fn areas_end(&mut self) {
        if let Some((at, _, length)) = self.state().areas.cwa {
            let kept = self.bytes(Self::At::from(at), length).to_vec();
            self.state_mut().areas.kept_cwa = Some(kept);
        }
        // What was loaded with HOLD stays, "released only by a RELEASE".
        let held: Vec<(String, usize, usize)> =
            self.state().areas.loaded.iter().filter(|(_, l)| l.hold).map(|(n, l)| (n.clone(), l.at, l.length)).collect();
        for (name, at, length) in held {
            let bytes = self.bytes(Self::At::from(at), length).to_vec();
            self.state_mut().areas.held.insert(name, bytes);
        }
        let areas = &mut self.state_mut().areas;
        (areas.cwa, areas.tctua, areas.twa) = (None, None, None);
        areas.loaded.clear();
        areas.copies.clear();
    }

    /// SET: the data in storage of CICS, and its length in LENGTH. The storage stays until
    /// `slot` gets the next, if there is a slot, else until the task ends.
    fn gives_set(&mut self, c: &Command<Self::Parts>, data: &[u8], slot: Option<String>) -> Done<()> {
        let Some((at, address)) = self.copy_storage(data.len().max(1) as u128) else {
            return wrong(format!("not supported: {}, as it is not known whether there is room for it", c.text));
        };
        self.bytes_mut(at, data.len()).copy_from_slice(data);
        if let Some(Value::Target(p)) = option(c, "SET") {
            self.put_pointer(p, address)?;
        }
        if let Some(Value::Number(n)) = option(c, "LENGTH") {
            self.set_count(n, Decimal::new(data.len() as i128, 0))?;
        }
        if let Some(slot) = slot {
            self.forgets_sets(|s| *s == slot);
            self.state_mut().areas.copies.insert(slot, address);
        }
        Ok(())
    }

    /// What SET gave for the slots which are `gone` is gone.
    fn forgets_sets(&mut self, gone: impl Fn(&String) -> bool) {
        let slots: Vec<String> = self.state().areas.copies.keys().filter(|s| gone(s)).cloned().collect();
        for slot in slots {
            let address = self.state_mut().areas.copies.remove(&slot).expect("it is there");
            self.give_back_copy(address);
        }
    }

    /// LOAD and RELEASE of what `load` of the description has ("LOAD" and "RELEASE" of the API
    /// reference). A copy which the task loaded is used again by the next LOAD of it.
    fn loads(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let Some(name) = self.name_in(c, "PROGRAM")? else { unreachable!("it needs PROGRAM") };
        let name = name.to_uppercase();
        let described = self.description().and_then(|d| d.cics.as_ref()).and_then(|x| x.loads.get(&name)).cloned();
        if described.is_none() {
            let current = self.link_level().map(|l| self.program_of(l).to_uppercase());
            return match self.program_named(&name) {
                // "The program tries to release itself."
                Some(_) if c.command == CicsCommand::Release && current.as_deref() == Some(name.as_str()) => raised("INVREQ", 5),
                // "The program is not loaded."
                Some(_) if c.command == CicsCommand::Release => raised("INVREQ", 6),
                Some(_) => wrong(format!("not supported: {}, as what the load module of a program has is not known", c.text)),
                None => wrong(format!("the description of the input needs {name} in `cics.load`: {}", c.text)),
            };
        }
        if c.command == CicsCommand::Release {
            let areas = &mut self.state_mut().areas;
            let was_loaded = areas.loaded.remove(&name).is_some();
            let was_held = areas.held.remove(&name).is_some();
            return if was_loaded || was_held { Ok(()) } else { raised("INVREQ", 6) };
        }
        let bytes = self.state().areas.held.get(&name).cloned().or(described).expect("it is described");
        if has(c, "LENGTH") && bytes.len() > i16::MAX as usize {
            // "LENGTH was used and the loaded program is larger than 32 KB."
            return raised("LENGERR", 19);
        }
        let loaded = match self.state().areas.loaded.get(&name) {
            Some(l) => (l.address, l.length),
            None => {
                let Some((at, address)) = self.get_storage(bytes.len() as u128) else {
                    return wrong(format!("not supported: {}, as it is not known whether there is room for {} bytes", c.text, bytes.len()));
                };
                self.bytes_mut(at, bytes.len()).copy_from_slice(&bytes);
                let l = Loaded { at: at.into(), address, length: bytes.len(), hold: false };
                self.state_mut().areas.loaded.insert(name.clone(), l);
                (address, bytes.len())
            }
        };
        if has(c, "HOLD") {
            self.state_mut().areas.loaded.get_mut(&name).expect("it is loaded").hold = true;
        }
        if let Some(Value::Target(p)) = option(c, "SET") {
            self.put_pointer(p, loaded.0)?;
        }
        self.puts_number(c, "LENGTH", loaded.1 as i128, 2)?;
        self.puts_number(c, "FLENGTH", loaded.1 as i128, 4)?;
        Ok(())
    }
}

/// A copy of what LOAD loaded in the current task.
struct Loaded {
    at: usize,
    address: u64,
    length: usize,
    hold: bool,
}

/// Where the CWA, the TCTUA and the TWA are in the current task, with their lengths.
#[derive(Default)]
pub struct Areas {
    cwa: Option<(usize, u64, usize)>,
    tctua: Option<(usize, u64, usize)>,
    twa: Option<(usize, u64, usize)>,
    /// What the CWA had when the task before ended.
    kept_cwa: Option<Vec<u8>>,
    /// What this task loaded, by the names of the programs.
    loaded: BTreeMap<String, Loaded>,
    /// What tasks before loaded with HOLD, as it was when they ended.
    held: BTreeMap<String, Vec<u8>>,
    /// What SET gave, by what it stays until: `TS` and `TD` for the queues, `READ` or `READ UPDATE`
    /// and the file, `BROWSE`, the file and the REQID.
    copies: BTreeMap<String, u64>,
}

impl Areas {
    /// What `areas_end` keeps for the tasks after the current one, with what it is.
    pub fn kept(&self) -> Vec<(String, std::ops::Range<usize>)> {
        let cwa = self.cwa.iter().map(|&(at, _, length)| ("the CWA".to_string(), at..at + length));
        let held = self.loaded.iter().filter(|(_, l)| l.hold).map(|(name, l)| (format!("what LOAD loaded of {name}"), l.at..l.at + l.length));
        cwa.chain(held).collect()
    }

    fn of(&mut self, name: &str) -> &mut Option<(usize, u64, usize)> {
        match name {
            "CWA" => &mut self.cwa,
            "TCTUA" => &mut self.tctua,
            _ => &mut self.twa,
        }
    }
}

impl<E: Executes + ?Sized> Storage for E {}
