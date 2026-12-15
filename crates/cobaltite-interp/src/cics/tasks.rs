//! The tasks which START starts, when the description of the input tells in
//! `cics.transactions` which program a transaction has.
//!
//! There is one task at a time. When it ends, the next one is the one which is
//! due first, and of those which are due at the same time, the one which was
//! started first. The API reference does not say in which order CICS executes
//! them: this order is Cobaltite's own. The clock goes on to when the task is
//! due, as for DELAY.

use cobaltite_ir::{BlockId, Cics, EIB_SIZE};

use super::{has, raised, wrong, Containers, Done, Executes, Level, Passed, Store, Times};
use crate::description::cics::exec::eib::NOT_KNOWN;
use crate::description::Retrieve;
use crate::{Machine, Problem, Result1};

/// A task which START started, which comes when the current one has ended.
pub(super) struct Started {
    /// When it is due, in the seconds of DELAY.
    due: u64,
    /// How many STARTs were before it.
    order: u64,
    transaction: String,
    program: usize,
    terminal: Option<String>,
    /// What RETRIEVE gets, if START gave anything for it.
    retrieve: Option<Retrieve>,
    has_data: bool,
    channel: Option<Passed>,
    /// Without PROTECT, or after a sync point of the task which started it.
    committed: bool,
}

/// What START gave the task which it started.
pub(super) struct Task {
    /// Until RETRIEVE got it.
    retrieve: Option<Retrieve>,
    /// FROM.
    has_data: bool,
    has_channel: bool,
    has_terminal: bool,
}

impl Machine<'_> {
    /// The task which START asks for comes after this one, if its program is
    /// one of those which are executed.
    pub(super) fn schedule(&mut self, c: &Cics, seconds: u64, channel: Option<u64>) -> Done<()> {
        let order = self.cics.starts;
        self.cics.starts += 1;
        let transaction = self.name_in(c, "TRANSID")?.unwrap_or_default();
        let cics = self.described.as_ref().and_then(|d| d.description.cics.as_ref());
        let Some(name) = cics.and_then(|x| x.transactions.get(&transaction.to_uppercase())).cloned() else { return Ok(()) };
        let found = self.programs.iter().position(|p| p.parent.is_none() && p.name.eq_ignore_ascii_case(&name));
        let Some(program) = found else { return Ok(()) };
        if self.programs[program].cics.is_none() {
            return wrong(format!("not supported: {} starts {name}, which has nothing of CICS", c.text));
        }
        let delay = if has(c, "TIME") || has(c, "AT") {
            let now = self.time_now().map_err(|_| Problem::Text(format!("the description of the input needs `now` for the time of {}", c.text)))?;
            let now = (now.hour * 3600 + now.minute * 60 + now.second) as u64;
            if seconds < now {
                return wrong(format!("not supported: {}, as the time is before now, and the API reference does not say clearly when the task is started then", c.text));
            }
            seconds - now
        } else {
            seconds
        };
        let delayed = self.described.as_ref().map_or(0, |d| d.time.delayed.get());
        let has_data = has(c, "FROM");
        let retrieve = if ["FROM", "RTRANSID", "RTERMID", "QUEUE"].iter().any(|o| has(c, o)) {
            let data = if has_data { Some(self.bytes_of(c, "FROM")?) } else { None };
            Some(Retrieve { data, transaction: self.name_in(c, "RTRANSID")?, terminal: self.name_in(c, "RTERMID")?, queue: self.name_in(c, "QUEUE")? })
        } else {
            None
        };
        let terminal = self.name_in(c, "TERMID")?;
        let channel = channel.map(|id| self.pass(id));
        let committed = !has(c, "PROTECT");
        self.cics.pending.push(Started { due: delayed + delay, order, transaction, program, terminal, retrieve, has_data, channel, committed });
        Ok(())
    }

    /// At a sync point those with PROTECT are started, or with ROLLBACK not.
    pub(super) fn sync_starts(&mut self, rolls_back: bool) {
        let pending = &mut self.cics.pending;
        if rolls_back {
            pending.retain(|s| s.committed);
        } else {
            pending.iter_mut().for_each(|s| s.committed = true);
        }
    }

    /// What RETRIEVE gets in a task which START started: `None` if it is not one.
    pub(super) fn retrieve_started(&mut self, c: &Cics) -> Done<Option<Retrieve>> {
        let Some(task) = &mut self.cics.task else { return Ok(None) };
        if task.has_channel {
            return wrong(format!("not supported: {} in a task which START started with a channel, as the API reference does not say what it gets", c.text));
        }
        match task.retrieve.take() {
            Some(r) => Ok(Some(r)),
            None => raised("ENDDATA", 0),
        }
    }

    /// ASSIGN STARTCODE in a task which START started.
    pub(super) fn start_code(&self, c: &Cics) -> Done<Option<&'static str>> {
        let Some(task) = &self.cics.task else { return Ok(None) };
        if task.has_channel {
            return wrong(format!("not supported: {} in a task which START started with a channel, as the API reference does not say what STARTCODE has then", c.text));
        }
        Ok(Some(if task.has_data { "SD" } else { "S" }))
    }

    /// SEND and RECEIVE need a terminal.
    pub(super) fn needs_terminal(&self, c: &Cics) -> Done<()> {
        if self.cics.task.as_ref().is_some_and(|t| !t.has_terminal) {
            return wrong(format!("not supported: {}, in a task which START started without TERMID", c.text));
        }
        Ok(())
    }

    /// Whether the current task is one which START started.
    pub(super) fn is_started(&self) -> bool {
        self.cics.task.is_some()
    }

    /// The task has ended. Starts the next one which START started, if there is
    /// one: gives where it starts.
    pub(crate) fn next_task(&mut self) -> Result1<Option<BlockId>> {
        let Some(eib) = self.cics.eib.filter(|_| !self.cics.pending.is_empty()) else { return Ok(None) };
        // The end of a task is a sync point.
        self.cics_commits();
        let pending = &self.cics.pending;
        let i = (0..pending.len()).min_by_key(|&i| (pending[i].due, pending[i].order)).expect("there is one");
        let s = self.cics.pending.remove(i);
        if let Some(d) = &self.described {
            d.time.delayed.set(d.time.delayed.get().max(s.due));
        }
        // All that the task had is gone.
        self.unwind(0);
        self.cics.levels.clear();
        self.cics.handles.clear();
        self.cics.abend.clear();
        self.cics.key = None;
        self.cics.task_storage.clear();
        self.cics.copies.clear();
        self.cics.state.freed.clear();
        self.given = None;
        self.is_back = false;
        let channel = self.new_channels(s.channel);
        self.give_up_memory(self.cics.base);
        self.loaded = self.programs.iter().map(|_| None).collect();
        self.externals.clear();
        // It has its own EIB.
        self.memory[eib..eib + EIB_SIZE].fill(0);
        let mut unknown = NOT_KNOWN.to_vec();
        unknown.extend(["EIBTASKN", "EIBAID", "EIBCPOSN"]);
        self.eib_text("EIBTRNID", s.transaction.as_bytes());
        match &s.terminal {
            Some(t) => self.eib_text("EIBTRMID", t.as_bytes()),
            None => unknown.push("EIBTRMID"),
        }
        match self.time_now() {
            Ok(now) => self.eib_time(&now),
            Err(_) => unknown.extend(["EIBDATE", "EIBTIME"]),
        }
        self.cics.unknown = unknown;
        let has_channel = channel.is_some();
        self.cics.task = Some(Task { retrieve: s.retrieve, has_data: s.has_data, has_channel, has_terminal: s.terminal.is_some() });
        self.needs_eib(s.program)?;
        self.current = self.enters(s.program, None, 0)?;
        let level = Level {
            depth: 0, start: self.memory.len(), command: None, commarea: None, invoked_by: String::new(), loaded: Vec::new(), externals: Vec::new(), length: 0, channel,
        };
        self.cics.levels.push(level);
        self.tell_addresses()?;
        Ok(Some(self.programs[s.program].entry))
    }
}
