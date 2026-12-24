//! The tasks which START starts, when the description of the input tells in
//! `cics.transactions` which program a transaction has.
//!
//! There is one task at a time. When it ends, the next one is the one which is
//! due first, and of those which are due at the same time, the one which was
//! started first. The API reference does not say in which order CICS executes
//! them: this order is Cobaltite's own. The clock goes on to when the task is
//! due, as for DELAY.

use cobaltite_runtime::cics::{Command, EIB_SIZE};

use super::eib::NOT_KNOWN;
use super::{decide, has, raised, unsettled, wrong, Commands, Containers, Done, Executes, Passed, Storage, Store, Times};
use crate::cics::Retrieve;
use crate::executing::Problem;

/// A task which START started, which comes when the current one has ended.
pub struct Started {
    /// When it is due, in the seconds of DELAY.
    due: u64,
    /// How many STARTs were before it.
    order: u64,
    /// The bytes of the transaction and of the terminal, as EIBTRNID and EIBTRMID of the task have them: those which
    /// the program gave, or those of the characters in the encoding in which the source is read.
    transaction_bytes: Vec<u8>,
    terminal_bytes: Option<Vec<u8>>,
    /// Which program it starts, as [`Executes::program_named`] gives it.
    pub program: usize,
    terminal: Option<String>,
    /// What RETRIEVE gets, if START gave anything for it.
    retrieve: Option<Retrieve>,
    has_data: bool,
    channel: Option<Passed>,
    /// Without PROTECT, or after a sync point of the task which started it.
    committed: bool,
    reqid: Option<String>,
    /// A transaction which the chain request of CSPG named, not START.
    chained: bool,
}

/// What START gave the task which it started.
pub struct Task {
    /// Until RETRIEVE got it.
    retrieve: Option<Retrieve>,
    /// FROM.
    has_data: bool,
    has_channel: bool,
    has_terminal: bool,
    /// The chain request of CSPG started it, not START.
    chained: bool,
}

/// What START keeps.
#[derive(Default)]
pub struct Starts {
    /// The tasks which START started, which come after this one.
    pending: Vec<Started>,
    /// How many STARTs there were.
    count: u64,
    /// What START gave this task, if it started it.
    task: Option<Task>,
    /// The REQID of each START which was only written.
    written: Vec<String>,
}

impl Starts {
    /// At a sync point those with PROTECT are started, or with ROLLBACK not.
    pub fn sync(&mut self, rolls_back: bool) {
        if rolls_back {
            self.pending.retain(|s| s.committed);
        } else {
            self.pending.iter_mut().for_each(|s| s.committed = true);
        }
    }

    /// Whether a task comes after this one.
    pub fn is_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    /// Whether the current task, which START started, has a terminal.
    pub fn has_terminal(&self) -> bool {
        self.task.as_ref().is_some_and(|t| t.has_terminal)
    }

    /// Whether the current task is one which START started.
    pub fn is_started(&self) -> bool {
        self.task.is_some()
    }
}

/// What START does, for what executes the program.
pub trait Tasks: Executes {
    /// The task comes after this one, if its program is one of those which are executed.
    fn starts(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let seconds = self.seconds(c, if has(c, "TIME") { "TIME" } else { "INTERVAL" })?;
        match self.name_with_bytes_in(c, "REQID")? {
            Some((_, bytes)) => self.eib_text("EIBREQID", &bytes)?,
            None if self.is_eib_used("EIBREQID") => {
                return wrong(format!("not supported: EIBREQID after START without REQID, as CICS makes it up: {}", c.text));
            }
            None => {}
        }
        // The task gets a copy of its containers as they are now.
        let channel = self.channel_for(c, "CHANNEL", false)?;
        let lines = self.told_containers(channel);
        self.tells(c, &lines)?;
        // To a remote system which `cics.systems` describes it is only written, as the task runs
        // there: "You can, however, name a remote system explicitly in the SYSID option. This use of
        // the START command is thus essentially a special case of CICS function shipping"
        // (Intercommunication Guide 5.3, SC34-7415-00, "Starting a transaction on a remote
        // system", p. 259).
        if self.is_shipped(c)? {
            return Ok(());
        }
        self.schedule(c, seconds, channel)
    }

    fn schedule(&mut self, c: &Command<Self::Parts>, seconds: u64, channel: Option<u64>) -> Done<()> {
        let starts = &mut self.state_mut().starts;
        let order = starts.count;
        starts.count += 1;
        let (transaction, transaction_bytes) = self.name_with_bytes_in(c, "TRANSID")?.unwrap_or_default();
        let reqid = self.name_in(c, "REQID")?;
        let cics = self.description().and_then(|d| d.cics.as_ref());
        let Some(name) = cics.and_then(|x| x.transactions.get(&transaction.to_uppercase())).cloned() else { return self.only_written(reqid) };
        let Some((program, has_cics)) = self.program_named(&name) else { return self.only_written(reqid) };
        if !has_cics {
            return wrong(format!("not supported: {} starts {name}, which has nothing of CICS", c.text));
        }
        let delay = if has(c, "TIME") || has(c, "AT") {
            let now = self.time_now().map_err(|_| Problem::Text(format!("the description of the input needs `now` for the time of {}", c.text)))?;
            let now = (now.hour * 3600 + now.minute * 60 + now.second) as u64;
            super::time::until(now, seconds, &c.text)?.unwrap_or(0)
        } else {
            seconds
        };
        let delayed = self.delayed();
        let has_data = has(c, "FROM");
        let retrieve = if ["FROM", "RTRANSID", "RTERMID", "QUEUE"].iter().any(|o| has(c, o)) {
            let data = if has_data { Some(self.bytes_of(c, "FROM")?) } else { None };
            Some(Retrieve { data, transaction: self.name_in(c, "RTRANSID")?, terminal: self.name_in(c, "RTERMID")?, queue: self.name_in(c, "QUEUE")? })
        } else {
            None
        };
        let (terminal, terminal_bytes) = self.name_with_bytes_in(c, "TERMID")?.map_or((None, None), |(t, b)| (Some(t), Some(b)));
        let channel = channel.map(|id| self.pass(id));
        let committed = !has(c, "PROTECT");
        let started = Started { due: delayed + delay, order, transaction_bytes, program, terminal, terminal_bytes, retrieve, has_data, channel, committed, reqid, chained: false };
        self.state_mut().starts.pending.push(started);
        Ok(())
    }

    /// The chain request of CSPG: the transaction is started at the terminal, as the next task
    /// ("messchnyyyy [parameters]", SC33-0511-1 (1991) p. 127). It comes before every task which
    /// START started.
    /// The transaction and the terminal come with their bytes in the encoding in which the source is read.
    fn chains(&mut self, transaction_bytes: Vec<u8>, program: usize, terminal: (String, Vec<u8>)) {
        let (terminal, terminal_bytes) = terminal;
        let started = Started {
            due: 0, order: 0, transaction_bytes, program, terminal: Some(terminal), terminal_bytes: Some(terminal_bytes), retrieve: None, has_data: false, channel: None, committed: true, reqid: None, chained: true,
        };
        // Of those which are due first, the first one comes first.
        self.state_mut().starts.pending.insert(0, started);
    }

    /// Refuses what a transaction which CSPG chained does, as no page says what it has then.
    fn not_when_chained(&self, c: &Command<Self::Parts>, what: &str) -> Done<()> {
        if self.state().starts.task.as_ref().is_some_and(|t| t.chained) {
            return wrong(format!(
                "not supported: {}, in a transaction which the chain request of CSPG started, as no page says {what}: SC33-0511-1 (1991) p. 127 says only that it gets the \"parameters required by transaction yyyy\"",
                c.text
            ));
        }
        Ok(())
    }

    /// A START which is only written can still be cancelled by its REQID.
    fn only_written(&mut self, reqid: Option<String>) -> Done<()> {
        self.state_mut().starts.written.extend(reqid);
        Ok(())
    }

    /// CANCEL of a START by its REQID: "as if the START was never issued", before the task
    /// is started ("CANCEL" of the API reference). There is no DELAY of another task, as there
    /// is one task at a time, and no POST.
    fn cancels(&mut self, c: &Command<Self::Parts>) -> Done<()> {
        let Some(reqid) = self.name_in(c, "REQID")? else { unreachable!("CANCEL needs REQID here") };
        let starts = &self.state().starts;
        let pending = starts.pending.iter().position(|s| s.reqid.as_deref() == Some(&reqid));
        let all = starts.pending.iter().filter(|s| s.reqid.as_deref() == Some(&reqid)).count()
            + starts.written.iter().filter(|r| **r == reqid).count();
        if all > 1 {
            return wrong(format!(
                "not supported: {}, as more than one START has this REQID, which the API reference says should be unique",
                c.text
            ));
        }
        match pending {
            Some(i) if !starts.pending[i].committed => wrong(format!(
                "not supported: {}, as its START has PROTECT and is not committed yet, and the API reference only says that CANCEL cancels it once it is",
                c.text
            )),
            Some(i) => {
                self.state_mut().starts.pending.remove(i);
                Ok(())
            }
            // It was written, and so is this.
            None if all == 1 => {
                self.state_mut().starts.written.retain(|r| *r != reqid);
                self.tells(c, &[])?;
                Ok(())
            }
            // "the REQID does not match an unexpired interval control command"
            None => raised("NOTFND", 0),
        }
    }

    /// What RETRIEVE gets in a task which START started: `None` if it is not one.
    fn retrieve_started(&mut self, c: &Command<Self::Parts>) -> Done<Option<Retrieve>> {
        self.not_when_chained(c, "what RETRIEVE gets")?;
        let Some(task) = &mut self.state_mut().starts.task else { return Ok(None) };
        if task.has_channel {
            return unsettled(decide("UCI035"), format!("not supported: {} in a task which START started with a channel, as the API reference does not say what it gets", c.text));
        }
        match task.retrieve.take() {
            Some(r) => Ok(Some(r)),
            None => raised("ENDDATA", 0),
        }
    }

    /// ASSIGN STARTCODE in a task which START started.
    fn start_code(&self, c: &Command<Self::Parts>) -> Done<Option<&'static str>> {
        self.not_when_chained(c, "what STARTCODE has")?;
        let Some(task) = &self.state().starts.task else { return Ok(None) };
        if task.has_channel {
            return unsettled(decide("UCI036"), format!("not supported: {} in a task which START started with a channel, as the API reference does not say what STARTCODE has then", c.text));
        }
        Ok(Some(if task.has_data { "SD" } else { "S" }))
    }

    /// SEND and RECEIVE need a terminal.
    fn needs_terminal(&self, c: &Command<Self::Parts>) -> Done<()> {
        if self.state().starts.task.as_ref().is_some_and(|t| !t.has_terminal) {
            return wrong(format!("not supported: {}, in a task which START started without TERMID", c.text));
        }
        Ok(())
    }

    fn is_started(&self) -> bool {
        self.state().starts.is_started()
    }

    /// The task has ended: the next one which START started, if there is one. The end of a task
    /// is a sync point, and the clock goes on to when the next one is due.
    fn next_started(&mut self) -> Option<Started> {
        if !self.state().starts.is_pending() {
            return None;
        }
        self.cics_commits();
        let pending = &self.state().starts.pending;
        let i = (0..pending.len()).min_by_key(|&i| (pending[i].due, pending[i].order)).expect("there is one");
        let s = self.state_mut().starts.pending.remove(i);
        self.areas_end();
        let delayed = self.delayed();
        if s.due > delayed {
            self.delay(s.due - delayed);
        }
        Some(s)
    }

    /// The task starts, after what executes the program gave up all of the one before: its
    /// channel, its EIB, and what is not known of it. Gives the channel.
    fn begins_started(&mut self, s: Started) -> Option<u64> {
        let state = self.state_mut();
        state.handles.clear();
        state.abend.clear();
        state.key = None;
        state.freed.clear();
        // "The document exists only for the duration of the current transaction"
        state.documents = Default::default();
        // "Each time a request from a Web client is received, CICS starts a new task to process the
        // request" (WEB SEND): one which START started has none.
        state.web = super::web::Web::without_request();
        let channel = self.new_channels(s.channel);
        // It has its own EIB.
        self.eib_bytes()[..EIB_SIZE].fill(0);
        let mut unknown = NOT_KNOWN.to_vec();
        unknown.extend(["EIBTASKN", "EIBAID", "EIBCPOSN"]);
        // START gave at most 4 bytes, TRANSID(4) and TERMID(4), and CSPG and `cics.terminal` were checked.
        self.eib_text("EIBTRNID", &s.transaction_bytes).expect("at most 4 bytes");
        match &s.terminal_bytes {
            Some(t) => self.eib_text("EIBTRMID", t).expect("at most 4 bytes"),
            None => unknown.push("EIBTRMID"),
        }
        match self.time_now() {
            Ok(now) => self.eib_time(&now),
            Err(_) => unknown.extend(["EIBDATE", "EIBTIME"]),
        }
        let state = self.state_mut();
        state.unknown = unknown;
        let has_channel = channel.is_some();
        state.starts.task = Some(Task { retrieve: s.retrieve, has_data: s.has_data, has_channel, has_terminal: s.terminal.is_some(), chained: s.chained });
        channel
    }
}

impl<E: Executes + ?Sized> Tasks for E {}
