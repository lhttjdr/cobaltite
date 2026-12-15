//! EXEC CICS. There is no CICS: a [`Description`](crate::description::Description)
//! of the input has what it gives, and what goes out is told on the output.
//!
//! What commands do is after the API reference of CICS Transaction Server for
//! z/OS. There is one task at a time, so nothing is ever locked by another one.

mod channels;
mod storage;
mod store;
mod terminal;
mod tasks;
mod time;

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ops::Range;

use cobaltite_ir::{
    Area, Argument, BlockId, Cics, CicsCommand, CicsValue, EibKind, Place, CONDITIONS, EIB, EIB_FIELDS, EIB_SIZE,
};
use cobaltite_runtime::{Decimal, Kind, Number, Repr};

use crate::description::{fits, words, Description, Value};
use crate::{External, Frame, Loaded, Machine, Problem, Result1};

/// The longest COMMAREA.
const LONGEST: i128 = 32763;

/// The fields of the EIB which nothing tells, those for APPC and the like.
const NOT_KNOWN: [&str; 14] = [
    "EIBATT", "EIBCOMPL", "EIBCONF", "EIBEOC", "EIBERR", "EIBERRCD", "EIBFMH", "EIBFREE", "EIBNODAT", "EIBRECV", "EIBRLDBK", "EIBSIG",
    "EIBSYNC", "EIBSYNRB",
];

/// What there is of CICS while a task is executed.
#[derive(Default)]
pub(crate) struct Session<'a> {
    /// Where the EIB is in the memory.
    eib: Option<usize>,
    /// The programs which were started by LINK, from the first one of the
    /// task on, which is one as well.
    levels: Vec<Level<'a>>,
    /// Of the programs which have some, by how many programs called them.
    handles: Vec<Handles>,
    /// The code of the last abend.
    abend: String,
    stores: store::Stores,
    /// The fields of the EIB which are not known.
    unknown: Vec<&'static str>,
    /// Where HANDLE AID goes to after what was just received.
    key: Option<BlockId>,
    /// Where the storage of GETMAIN is which is not given back.
    task_storage: BTreeSet<usize>,
    /// The addresses of that which FREEMAIN gave back.
    freed: HashSet<u64>,
    /// Where the copies are which GET CONTAINER SET gave.
    copies: BTreeSet<usize>,
    channels: channels::Channels,
    /// Where the storage of a task starts.
    base: usize,
    /// The tasks which START started, which come after this one.
    pending: Vec<tasks::Started>,
    /// How many STARTs there were.
    starts: u64,
    /// What START gave this task, if it started it.
    task: Option<tasks::Task>,
}

/// A program which LINK started, or XCTL from such a one, and all which it calls.
struct Level<'a> {
    /// How many frames are before that of its program.
    depth: usize,
    /// What its programs have in the memory starts here.
    start: usize,
    command: Option<&'a Cics>,
    commarea: Option<Range<usize>>,
    /// The program which started this one by LINK or XCTL.
    invoked_by: String,
    /// Of the level before: a program which is there twice has its data twice.
    loaded: Vec<Option<Loaded>>,
    externals: Vec<(&'a External, usize)>,
    length: i128,
    /// The current channel of its programs.
    channel: Option<u64>,
}

#[derive(Clone, Copy, PartialEq)]
enum Handle {
    Label(BlockId),
    Default,
    Ignore,
}

#[derive(Default)]
struct Handling {
    conditions: BTreeMap<String, Handle>,
    keys: BTreeMap<String, Option<BlockId>>,
    /// Where an abend goes to, and whether it still does.
    exit: Option<(BlockId, bool)>,
}

struct Handles {
    depth: usize,
    now: Handling,
    /// By PUSH HANDLE.
    pushed: Vec<Handling>,
}

/// Why a command did not do what it should.
enum Stop {
    Problem(Problem),
    /// A condition, and RESP2.
    Raised(&'static str, i32),
}

impl<T: Into<Problem>> From<T> for Stop {
    fn from(p: T) -> Stop {
        Stop::Problem(p.into())
    }
}

type Done<T> = Result<T, Stop>;

fn raised<T>(condition: &'static str, resp2: i32) -> Done<T> {
    Err(Stop::Raised(condition, resp2))
}

fn wrong<T, E: From<Problem>>(text: impl Into<String>) -> Result<T, E> {
    Err(Problem::Text(text.into()).into())
}

/// Where control goes after a command.
enum Next {
    On,
    /// The command is done, or will be when the program comes back.
    To(Option<BlockId>),
}

fn option<'c>(c: &'c Cics, name: &str) -> Option<&'c CicsValue> {
    c.options.iter().find(|o| o.0 == name).map(|o| &o.1)
}

fn has(c: &Cics, name: &str) -> bool {
    option(c, name).is_some()
}

/// The abend codes of conditions: "AEIA" in "CICS Transaction Server for z/OS,
/// Messages and Codes".
const CODES: &[(&str, &str)] = &[
    ("ERROR", "AEIA"), ("EOF", "AEID"), ("EODS", "AEIE"), ("INBFMH", "AEIG"), ("NONVAL", "AEII"), ("NOSTART", "AEIJ"),
    ("TERMIDERR", "AEIK"), ("FILENOTFOUND", "AEIL"), ("NOTFND", "AEIM"), ("DUPREC", "AEIN"), ("DUPKEY", "AEIO"), ("INVREQ", "AEIP"),
    ("IOERR", "AEIQ"), ("NOSPACE", "AEIR"), ("NOTOPEN", "AEIS"), ("ENDFILE", "AEIT"), ("ILLOGIC", "AEIU"), ("LENGERR", "AEIV"),
    ("QZERO", "AEIW"), ("ITEMERR", "AEIZ"), ("PGMIDERR", "AEI0"), ("TRANSIDERR", "AEI1"), ("ENDDATA", "AEI2"), ("INVTSREQ", "AEI3"),
    ("TSIOERR", "AEI8"), ("MAPFAIL", "AEI9"), ("RESIDERR", "AEXC"), ("UOWLNOTFOUND", "AEXG"), ("TERMERR", "AEXI"),
    ("ROLLEDBACK", "AEXJ"), ("END", "AEXK"), ("DISABLED", "AEXL"), ("VOLIDERR", "AEXV"), ("TASKIDERR", "AEXW"),
    ("DSNNOTFOUND", "AEX1"), ("LOADING", "AEX2"), ("MODELIDERR", "AEX3"), ("UOWNOTFOUND", "AEX4"), ("PARTNERIDERR", "AEX5"),
    ("PROFILEIDERR", "AEX6"), ("NETNAMEIDERR", "AEX7"), ("LOCKED", "AEX8"), ("RECORDBUSY", "AEX9"), ("INVERRTERM", "AEYA"),
    ("INVMPSZ", "AEYB"), ("IGREQID", "AEYC"), ("INVLDC", "AEYE"), ("JIDERR", "AEYG"), ("QIDERR", "AEYH"), ("DSSTAT", "AEYJ"),
    ("SELNERR", "AEYK"), ("FUNCERR", "AEYL"), ("UNEXPIN", "AEYM"), ("NOPASSBKRD", "AEYN"), ("NOPASSBKWR", "AEYO"),
    ("SEGIDERR", "AEYP"), ("SYSIDERR", "AEYQ"), ("ISCINVREQ", "AEYR"), ("ENVDEFERR", "AEYT"), ("IGREQCD", "AEYU"),
    ("SESSIONERR", "AEYV"), ("USERIDERR", "AEYX"), ("CBIDERR", "AEYZ"), ("INVEXITREQ", "AEY0"), ("INVPARTNSET", "AEY1"),
    ("INVPARTN", "AEY2"), ("PARTNFAIL", "AEY3"), ("NOTAUTH", "AEY7"), ("CHANGED", "AEZE"), ("RESUNAVAIL", "AEZU"),
    ("CHANNELERR", "AEZV"),
];

/// The default action for these is to go on.
const IGNORED: [&str; 5] = ["EOC", "RDATT", "WRBRK", "RETPAGE", "EXPIRED"];

/// What EIBRCODE has, after "EIBRCODE" in the API reference: for the first byte
/// of EIBFN, which byte of it has which value.
const RETURN_CODES: &[(u8, &str, usize, u8)] = &[
    (0x02, "INVREQ", 0, 0xe0),
    (0x04, "EOF", 0, 0x04), (0x04, "EODS", 0, 0x10), (0x04, "EOC", 0, 0xc2), (0x04, "SIGNAL", 0, 0xe5), (0x04, "INVREQ", 0, 0xe0),
    (0x04, "LENGERR", 0, 0xe1), (0x04, "TERMERR", 0, 0xf1), (0x04, "TERMIDERR", 0, 0xe6), (0x04, "SYSIDERR", 0, 0xd0),
    (0x06, "FILENOTFOUND", 0, 0x01), (0x06, "ILLOGIC", 0, 0x02), (0x06, "LOCKED", 0, 0x03), (0x06, "RECORDBUSY", 0, 0x05),
    (0x06, "INVREQ", 0, 0x08), (0x06, "NOTOPEN", 0, 0x0c), (0x06, "DISABLED", 0, 0x0d), (0x06, "ENDFILE", 0, 0x0f),
    (0x06, "IOERR", 0, 0x80), (0x06, "NOTFND", 0, 0x81), (0x06, "DUPREC", 0, 0x82), (0x06, "NOSPACE", 0, 0x83),
    (0x06, "DUPKEY", 0, 0x84), (0x06, "SUPPRESSED", 0, 0x85), (0x06, "LOADING", 0, 0x86), (0x06, "SYSIDERR", 0, 0xd0),
    (0x06, "ISCINVREQ", 0, 0xd1), (0x06, "NOTAUTH", 0, 0xd6), (0x06, "LENGERR", 0, 0xe1),
    (0x08, "QZERO", 0, 0x01), (0x08, "QIDERR", 0, 0x02), (0x08, "IOERR", 0, 0x04), (0x08, "NOTOPEN", 0, 0x08),
    (0x08, "NOSPACE", 0, 0x10), (0x08, "QBUSY", 0, 0xc0), (0x08, "SYSIDERR", 0, 0xd0), (0x08, "ISCINVREQ", 0, 0xd1),
    (0x08, "NOTAUTH", 0, 0xd6), (0x08, "DISABLED", 0, 0xd7), (0x08, "INVREQ", 0, 0xe0), (0x08, "LENGERR", 0, 0xe1),
    (0x0a, "ITEMERR", 0, 0x01), (0x0a, "QIDERR", 0, 0x02), (0x0a, "IOERR", 0, 0x04), (0x0a, "NOSPACE", 0, 0x08),
    (0x0a, "INVREQ", 0, 0x20), (0x0a, "SYSIDERR", 0, 0xd0), (0x0a, "ISCINVREQ", 0, 0xd1), (0x0a, "NOTAUTH", 0, 0xd6),
    (0x0a, "LENGERR", 0, 0xe1),
    (0x0c, "INVREQ", 0, 0xe0), (0x0c, "LENGERR", 0, 0xe1), (0x0c, "NOSTG", 0, 0xe2),
    (0x0e, "PGMIDERR", 0, 0x01), (0x0e, "NOTAUTH", 0, 0xd6), (0x0e, "RESUNAVAIL", 0, 0xd9), (0x0e, "CHANNELERR", 0, 0xda),
    (0x0e, "INVREQ", 0, 0xe0), (0x0e, "LENGERR", 0, 0xe1), (0x0e, "TERMERR", 0, 0xf1),
    (0x10, "ENDDATA", 0, 0x01), (0x10, "IOERR", 0, 0x04), (0x10, "TRANSIDERR", 0, 0x11), (0x10, "TERMIDERR", 0, 0x12),
    (0x10, "EXPIRED", 0, 0x20), (0x10, "NOTFND", 0, 0x81), (0x10, "SYSIDERR", 0, 0xd0), (0x10, "ISCINVREQ", 0, 0xd1),
    (0x10, "NOTAUTH", 0, 0xd6), (0x10, "USERIDERR", 0, 0xd8), (0x10, "RESUNAVAIL", 0, 0xd9), (0x10, "CHANNELERR", 0, 0xda),
    (0x10, "LENGERR", 0, 0xe1), (0x10, "ENVDEFERR", 0, 0xe9), (0x10, "INVREQ", 0, 0xff),
    (0x12, "ENQBUSY", 0, 0x32), (0x12, "INVREQ", 0, 0xe0), (0x12, "LENGERR", 0, 0xe1),
    (0x16, "ROLLEDBACK", 0, 0x01),
    (0x18, "INVREQ", 0, 0x01), (0x18, "RETPAGE", 0, 0x02), (0x18, "MAPFAIL", 0, 0x04), (0x18, "INVMPSZ", 0, 0x08),
    (0x18, "INVERRTERM", 0, 0x20), (0x18, "RTESOME", 0, 0x40), (0x18, "RTEFAIL", 0, 0x80), (0x18, "LENGERR", 0, 0xe1),
    (0x18, "WRBRK", 0, 0xe3), (0x18, "RDATT", 0, 0xe4), (0x18, "INVLDC", 1, 0x10), (0x18, "TSIOERR", 1, 0x80),
    (0x18, "OVERFLOW", 2, 0x01), (0x18, "EODS", 2, 0x04), (0x18, "EOC", 2, 0x08), (0x18, "IGREQID", 2, 0x10),
    (0x4a, "INVREQ", 3, 0x01),
];

/// The words a command starts with.
fn name(c: CicsCommand) -> &'static str {
    use CicsCommand::*;
    match c {
        Abend => "ABEND",
        Address => "ADDRESS",
        AskTime => "ASKTIME",
        Assign => "ASSIGN",
        Delay => "DELAY",
        Delete => "DELETE",
        DeleteContainer => "DELETE CONTAINER",
        DeleteTd => "DELETEQ TD",
        DeleteTs => "DELETEQ TS",
        Deq => "DEQ",
        EndBrowse => "ENDBR",
        Enq => "ENQ",
        FormatTime => "FORMATTIME",
        FreeMain => "FREEMAIN",
        GetContainer => "GET CONTAINER",
        GetMain => "GETMAIN",
        HandleAbend => "HANDLE ABEND",
        HandleAid => "HANDLE AID",
        HandleCondition => "HANDLE CONDITION",
        IgnoreCondition => "IGNORE CONDITION",
        Link => "LINK",
        MoveContainer => "MOVE CONTAINER",
        Pop => "POP HANDLE",
        Push => "PUSH HANDLE",
        PutContainer => "PUT CONTAINER",
        Read => "READ",
        ReadNext => "READNEXT",
        ReadPrevious => "READPREV",
        ReadTd => "READQ TD",
        ReadTs => "READQ TS",
        Receive => "RECEIVE",
        ReceiveMap => "RECEIVE",
        ResetBrowse => "RESETBR",
        Retrieve => "RETRIEVE",
        Return => "RETURN",
        Rewrite => "REWRITE",
        Send => "SEND",
        SendControl => "SEND CONTROL",
        SendMap => "SEND",
        SendPage => "SEND PAGE",
        SendText => "SEND TEXT",
        Start => "START",
        StartBrowse => "STARTBR",
        SyncPoint => "SYNCPOINT",
        Unlock => "UNLOCK",
        Write => "WRITE",
        WriteTd => "WRITEQ TD",
        WriteTs => "WRITEQ TS",
        Xctl => "XCTL",
    }
}

impl Session<'_> {
    /// How many frames there are before those of the program which LINK
    /// started, so that only those after them are in its run unit.
    pub fn depth(&self) -> usize {
        self.levels.last().map_or(0, |l| l.depth)
    }

    /// A program came back: what it handled is over.
    pub fn left(&mut self, depth: usize) {
        self.handles.retain(|h| h.depth <= depth);
    }
}

impl<'a> Session<'a> {
    /// The programs and EXTERNAL records of the programs before LINK.
    pub fn before_link(&self) -> impl Iterator<Item = (&[Option<Loaded>], &[(&'a External, usize)])> {
        self.levels.iter().map(|l| (&l.loaded[..], &l.externals[..]))
    }

    /// What has its own place in the memory: the EIB, and the areas which programs got.
    pub fn areas(&self) -> impl Iterator<Item = Range<usize>> + '_ {
        self.eib.iter().map(|&e| e..e + EIB_SIZE).chain(self.levels.iter().filter_map(|l| l.commarea.clone()))
    }

    /// Where the memory of the program which LINK started begins.
    pub fn start(&self) -> usize {
        self.levels.last().map_or(0, |l| l.start)
    }

    /// Whether GETMAIN gave the storage which starts there, which it has not given back.
    /// Or GET CONTAINER SET gave it.
    pub fn is_task_storage(&self, at: usize) -> bool {
        self.task_storage.contains(&at) || self.copies.contains(&at)
    }

    /// The storage which starts there is given back.
    pub fn not_task_storage(&mut self, at: usize) {
        self.task_storage.remove(&at);
        self.copies.remove(&at);
    }
}

impl<'a> Machine<'a> {
    // -- the task ------------------------------------------------------------

    /// Makes the EIB, if a program needs one.
    pub(crate) fn prepare_cics(&mut self) {
        let description = self.described.as_ref().and_then(|d| d.description.cics.clone());
        let Some(cics) = description.filter(|_| self.programs.iter().any(|p| p.cics.is_some())) else { return };
        let start = self.memory.len();
        self.memory.resize(start + EIB_SIZE, 0);
        self.cics.eib = Some(start);
        self.cics.stores = store::Stores::new(&cics);
        let input = cics.inputs.as_ref().and_then(|all| all.first());
        let key = cics.key.or(input.map(|i| i.key));
        let cursor = cics.cursor.or(input.and_then(|i| i.cursor));
        let mut unknown = NOT_KNOWN.to_vec();
        for (field, text) in [("EIBTRNID", &cics.transaction), ("EIBTRMID", &cics.terminal)] {
            match text {
                Some(t) => self.eib_text(field, t.as_bytes()),
                None => unknown.push(field),
            }
        }
        for (field, number) in [("EIBTASKN", cics.task), ("EIBCPOSN", cursor)] {
            match number {
                Some(n) => self.eib_number(field, n as i128),
                None => unknown.push(field),
            }
        }
        match key {
            Some((_, byte)) => self.eib_text("EIBAID", &[byte]),
            None => unknown.push("EIBAID"),
        }
        match self.time_now() {
            Ok(now) => self.eib_time(&now),
            Err(_) => unknown.extend(["EIBDATE", "EIBTIME"]),
        }
        self.cics.unknown = unknown;
    }

    /// Where the EIB is, for the EXTERNAL record which stands for it.
    pub(crate) fn eib(&self) -> Result1<usize> {
        self.cics.eib.ok_or_else(|| Problem::Text("the program needs CICS, but there is no `cics` in the description of the input".into()))
    }

    /// Whether what the program uses of the EIB is known.
    pub(crate) fn needs_eib(&self, id: usize) -> Result1<()> {
        let program = &self.programs[id];
        let Some(cics) = &program.cics else { return Ok(()) };
        self.eib()?;
        let Some(field) = cics.uses.iter().find(|f| self.cics.unknown.contains(f)) else { return Ok(()) };
        if self.cics.task.is_some() && !matches!(*field, "EIBDATE" | "EIBTIME") {
            return wrong(format!("not supported: {} uses {field}, which is not known in a task which START started", program.name));
        }
        let key = match *field {
            "EIBTRNID" => "`cics.transaction`",
            "EIBTRMID" => "`cics.terminal`",
            "EIBTASKN" => "`cics.task`",
            "EIBCPOSN" => "`cics.cursor`",
            "EIBAID" => "`cics.aid` or an input",
            "EIBDATE" | "EIBTIME" => "`now`",
            _ => return wrong(format!("not supported: {field}, as it is not known what it has here")),
        };
        wrong(format!("{} uses {field}, so the description of the input needs {key}", program.name))
    }

    /// Starts the first program as the program of a transaction.
    pub(crate) fn start_task(&mut self, description: &Description) -> Result1<()> {
        if description.parm.is_some() || !description.parameters.is_empty() {
            return wrong("a program for CICS has no `parm` or `parameters`, but `cics.commarea`");
        }
        self.cics.base = self.current.base;
        self.needs_eib(0)?;
        let has_commarea = self.programs[0].cics.as_ref().is_some_and(|c| c.has_commarea);
        let commarea = match description.cics.as_ref().and_then(|c| c.commarea.as_ref()) {
            None => None,
            Some(c) => {
                let start = self.memory.len();
                let length = match &c.given.value {
                    Some(Value::Bytes(b)) => {
                        self.memory.extend(b);
                        b.len()
                    }
                    _ => {
                        let is_it = |d: &&cobaltite_ir::Datum| crate::described::is_parameter(&self.programs[0], d.area, 0) && d.groups.is_empty() && !d.redefines;
                        let Some(record) = self.programs[0].data.iter().filter(|_| has_commarea).find(is_it) else {
                            return wrong("the program has no DFHCOMMAREA, so `cics.commarea` can only have a value");
                        };
                        let length = c.length.unwrap_or(record.size);
                        if length > record.size {
                            return wrong(format!("the length of `cics.commarea` is {length}, but DFHCOMMAREA has {} bytes", record.size));
                        }
                        self.memory.resize(start + record.size, 0);
                        self.current.parameters.push(Some(start..self.memory.len()));
                        self.tell_addresses()?;
                        self.fill_parameter(0, &c.given, record, start)?;
                        self.current.parameters.clear();
                        length
                    }
                };
                Some(start..start + length)
            }
        };
        let length = commarea.as_ref().map_or(0, |c| c.len() as i128);
        self.current.parameters = if has_commarea { vec![commarea.clone()] } else { Vec::new() };
        self.eib_number("EIBCALEN", length);
        let start = self.memory.len();
        let level = Level {
            depth: 0, start, command: None, commarea, invoked_by: String::new(), loaded: Vec::new(), externals: Vec::new(), length: 0, channel: None,
        };
        self.cics.levels.push(level);
        self.tell_addresses()
    }

    /// Whether the argument is a COMMAREA which is not there, so that the program can pass it on.
    pub(crate) fn is_missing(&self, a: &Argument) -> bool {
        let is_for_cics = self.programs[self.current.program].cics.is_some() && a.place.part.is_none();
        let Area::Parameter(n) = a.place.area else { return is_for_cics && self.has_no_address(a.place.area) };
        is_for_cics && self.current.parameters.get(n).is_some_and(Option::is_none)
    }

    /// The arguments for the parameters of a program. Those which went through the translator
    /// get the EIB and DFHCOMMAREA before the rest.
    pub(crate) fn without_eib<'b>(&self, id: usize, arguments: &'b [Argument]) -> Result1<&'b [Argument]> {
        self.needs_eib(id)?;
        let callee = &self.programs[id];
        let Some(cics) = callee.cics.as_ref().filter(|_| callee.parent.is_none()) else { return Ok(arguments) };
        let eib = self.eib()?;
        if arguments.len() < 2 || self.argument_range(&arguments[0])?.start != eib {
            return wrong(format!("{} is a program for CICS, so it has to be called with {EIB} and DFHCOMMAREA first", callee.name));
        }
        Ok(&arguments[if cics.has_commarea { 1 } else { 2 }..])
    }

    // -- the EIB -------------------------------------------------------------

    fn eib_field(&mut self, name: &str) -> &mut [u8] {
        let start = self.cics.eib.expect("the task was started");
        let &(_, address, size, _) = EIB_FIELDS.iter().find(|f| f.0 == name).expect("is in the EIB");
        &mut self.memory[start + address..start + address + size]
    }

    fn eib_text(&mut self, name: &str, text: &[u8]) {
        let field = self.eib_field(name);
        field.fill(b' ');
        let n = text.len().min(field.len());
        field[..n].copy_from_slice(&text[..n]);
    }

    fn eib_number(&mut self, name: &str, n: i128) {
        let kind = EIB_FIELDS.iter().find(|f| f.0 == name).expect("is in the EIB").3;
        let field = self.eib_field(name);
        let (repr, digits) = if kind == EibKind::Packed { (Repr::Packed, 7) } else { (Repr::WholeBinary, if field.len() == 2 { 4 } else { 8 }) };
        Number { repr, digits, scale: 0, signed: true }.put(field, Decimal::new(n, 0), false, false);
    }

    /// What every command sets, with what it is for in EIBRSRCE.
    fn begins(&mut self, c: &Cics) -> Result1<()> {
        let mut function = c.function;
        // ASKTIME ABSTIME is another one.
        if c.command == CicsCommand::AskTime && has(c, "ABSTIME") {
            function = [0x4a, 0x02];
        }
        self.eib_field("EIBFN").copy_from_slice(&function);
        let resource = ["FILE", "QUEUE", "MAP", "PROGRAM", "TRANSID"].iter().find_map(|n| option(c, n));
        if let Some(CicsValue::Name(..)) = resource.filter(|_| !matches!(c.command, CicsCommand::Retrieve)) {
            let name = ["FILE", "QUEUE", "MAP", "PROGRAM", "TRANSID"].iter().find(|n| has(c, n)).expect("it has one");
            let name = self.name_in(c, name)?.unwrap_or_default();
            self.eib_text("EIBRSRCE", name.as_bytes());
            if has(c, "FILE") {
                self.eib_text("EIBDS", name.as_bytes());
            }
        }
        Ok(())
    }

    /// Tells how a command ended.
    fn ends(&mut self, c: &Cics, condition: &str, resp2: i32) -> Result1<()> {
        let number = CONDITIONS.iter().find(|x| x.0 == condition).expect("it is one of them").1;
        let mut code = [0; 6];
        if number != 0 {
            let found = RETURN_CODES.iter().find(|r| r.0 == c.function[0] && r.1 == condition);
            let (at, value) = found.map_or((3, number as u8), |r| (r.2, r.3));
            code[at] = value;
        }
        self.eib_field("EIBRCODE").copy_from_slice(&code);
        for (field, place, n) in [("EIBRESP", &c.resp, number), ("EIBRESP2", &c.resp2, resp2)] {
            self.eib_number(field, n as i128);
            if let Some(p) = place {
                self.put(p, Decimal::new(n as i128, 0), false, false)?;
            }
        }
        Ok(())
    }

    // -- commands ------------------------------------------------------------

    pub(crate) fn cics(&mut self, c: &'a Cics, then: BlockId) -> Result1<Option<BlockId>> {
        self.eib()?;
        self.begins(c)?;
        self.cics.key = None;
        let result = match self.forced(c)? {
            Some((condition, resp2)) => raised(condition, resp2),
            None => self.command(c, then),
        };
        let (condition, resp2) = match result {
            Ok(Next::To(to)) => return Ok(to),
            Ok(Next::On) => ("NORMAL", 0),
            Err(Stop::Raised(condition, resp2)) => (condition, resp2),
            Err(Stop::Problem(p)) => return Err(p),
        };
        self.ends(c, condition, resp2)?;
        if c.handled {
            return Ok(Some(then));
        }
        // It is before any condition.
        if let Some(label) = self.cics.key.take() {
            return Ok(Some(label));
        }
        if condition == "NORMAL" { Ok(Some(then)) } else { self.raises(c, condition, then) }
    }

    /// A condition which the description has for this command.
    fn forced(&mut self, c: &Cics) -> Result1<Option<(&'static str, i32)>> {
        let uses_resp2 = c.resp2.is_some() || self.programs[self.current.program].cics.as_ref().is_some_and(|a| a.uses.contains(&"EIBRESP2"));
        let Some(d) = &mut self.described else { return Ok(None) };
        let Some(cics) = &d.description.cics else { return Ok(None) };
        let command = words(&c.text);
        let is_it = |(i, f): &(usize, &crate::description::Forced)| (f.repeats || d.forced[*i] == 0) && fits(&f.command, &command);
        let Some((i, f)) = cics.conditions.iter().enumerate().find(is_it) else { return Ok(None) };
        if f.resp2.is_none() && uses_resp2 {
            return wrong(format!("the program uses RESP2, so the condition in line {} of the description of the input needs `resp2`", f.line));
        }
        d.forced[i] += 1;
        Ok(Some((f.condition, f.resp2.unwrap_or(0))))
    }

    fn command(&mut self, c: &'a Cics, then: BlockId) -> Done<Next> {
        use CicsCommand::*;
        match c.command {
            Link => return self.link(c, then),
            Xctl => return self.transfer(c),
            Return => return self.returns(c),
            Abend => {
                let code = self.name_in(c, "ABCODE")?.unwrap_or_else(|| "????".into());
                let why = format!("{}: EXEC CICS {}", self.programs[self.current.program].name, c.text);
                return Ok(Next::To(Some(self.abends(&code, has(c, "CANCEL"), &why)?)));
            }
            HandleCondition | IgnoreCondition | HandleAid | HandleAbend | Push | Pop => self.handle(c)?,
            Read | ReadNext | ReadPrevious | Write | Rewrite | Delete | Unlock | StartBrowse | ResetBrowse | EndBrowse => self.file_command(c)?,
            ReadTs | WriteTs | DeleteTs | ReadTd | WriteTd | DeleteTd => self.queue_command(c)?,
            SyncPoint => self.sync_point(c)?,
            Send | SendText | SendMap | SendControl | SendPage => self.sends(c)?,
            Receive | ReceiveMap => self.receives(c)?,
            Retrieve => self.retrieves(c)?,
            Start => self.starts(c)?,
            AskTime | FormatTime | Delay => self.time_command(c)?,
            GetMain | FreeMain | Address => self.storage_command(c)?,
            PutContainer => self.put_container(c)?,
            GetContainer => self.get_container(c)?,
            DeleteContainer => self.delete_container(c)?,
            MoveContainer => self.move_container(c)?,
            Assign => self.assigns(c)?,
            Enq | Deq => {
                // Nobody else has it.
                if let Some(n) = self.count(c, "LENGTH")? {
                    if !(1..=255).contains(&n) {
                        return raised("LENGERR", 1);
                    }
                    self.bytes_of(c, "RESOURCE")?;
                }
            }
        }
        Ok(Next::On)
    }

    // -- the values of options -----------------------------------------------

    fn name_in(&self, c: &Cics, name: &str) -> Result1<Option<String>> {
        let Some(CicsValue::Name(operand, longest)) = option(c, name) else { return Ok(None) };
        let mut bytes = self.characters(operand, *longest)?;
        bytes.truncate(*longest);
        Ok(Some(String::from_utf8_lossy(&bytes).trim_end_matches([' ', '\0']).to_string()))
    }

    fn count(&self, c: &Cics, name: &str) -> Result1<Option<i128>> {
        match option(c, name) {
            Some(CicsValue::Number(e)) => match self.evaluate(e)?.to_integer() {
                Some(n) => Ok(Some(n)),
                None => wrong(format!("{name} is not an integer")),
            },
            _ => Ok(None),
        }
    }

    /// All of an area.
    fn area_in(&self, c: &Cics, name: &str) -> Result1<Option<Range<usize>>> {
        match option(c, name) {
            Some(CicsValue::Area(a)) => self.range(&a.place).map(Some),
            _ => Ok(None),
        }
    }

    /// The first bytes of an area, which can go on up to the end of its record.
    fn part_of(&self, c: &Cics, name: &str, length: usize) -> Result1<Range<usize>> {
        let Some(CicsValue::Area(a)) = option(c, name) else { unreachable!("{name} has to be there") };
        let mut a = a.clone();
        // The rest may be missing, as for DFHCOMMAREA with the length EIBCALEN.
        if a.place.cut.is_none() && a.place.part.is_none() {
            a.place.size = a.place.size.min(length);
        }
        let range = self.range(&a.place)?;
        let end = self.argument_range(&a)?.end;
        if range.start + length > end {
            return wrong(format!("{name} of {} has {length} bytes, but there are only {} in its record", c.text, end - range.start));
        }
        Ok(range.start..range.start + length)
    }

    /// Those of FROM and so on, by LENGTH if that is there. Without it, or if it is
    /// not known how long they can be, `None` is not given but all of the item.
    fn bytes_of(&self, c: &Cics, name: &str) -> Result1<Vec<u8>> {
        let length = match self.count(c, "LENGTH")?.or(self.count(c, "FLENGTH")?) {
            Some(n) => usize::try_from(n).unwrap_or(0),
            None => self.area_in(c, name)?.map_or(0, |a| a.len()),
        };
        Ok(self.memory[self.part_of(c, name, length)?].to_vec())
    }

    /// Puts data into INTO as far as there is room, and its length into LENGTH.
    /// Gives whether it was too long.
    fn puts(&mut self, c: &Cics, data: &[u8], room: &[&str]) -> Result1<bool> {
        let mut most = None;
        for option in room {
            most = most.or(self.count(c, option)?);
        }
        let most = match most {
            Some(n) => usize::try_from(n).unwrap_or(0),
            None => self.area_in(c, "INTO")?.map_or(0, |a| a.len()),
        };
        let range = self.part_of(c, "INTO", data.len().min(most))?;
        let n = range.len();
        self.memory[range].copy_from_slice(&data[..n]);
        for option_name in ["LENGTH", "FLENGTH"] {
            if let Some(CicsValue::Number(cobaltite_ir::Expression::Item(p))) = option(c, option_name) {
                self.put(p, Decimal::new(data.len() as i128, 0), false, false)?;
            }
        }
        Ok(data.len() > most)
    }

    /// Puts a number into an item which CICS takes to be binary.
    fn puts_number(&mut self, c: &Cics, name: &str, n: i128, size: usize) -> Result1<()> {
        let Some(CicsValue::Target(p)) = option(c, name) else { return Ok(()) };
        let is_binary = matches!(&*p.kind, Kind::Number(n) if n.scale == 0 && !matches!(n.repr, Repr::Zoned(_) | Repr::Packed));
        if !is_binary || p.size != size {
            return wrong(format!("{name} needs a binary number of {size} bytes, not {}", p.name));
        }
        self.put(p, Decimal::new(n, 0), false, false)
    }

    /// Puts a text into an item which CICS takes to have this size.
    fn puts_text(&mut self, c: &Cics, name: &str, text: &[u8], size: usize) -> Result1<()> {
        let Some(CicsValue::Target(p)) = option(c, name) else { return Ok(()) };
        self.puts_text_at(name, p, text, size)
    }

    fn puts_text_at(&mut self, name: &str, p: &Place, text: &[u8], size: usize) -> Result1<()> {
        let range = self.range(p)?;
        if range.len() < size {
            return wrong(format!("{name} sets {size} characters, but {} has only {}", p.name, range.len()));
        }
        let target = &mut self.memory[range.start..range.start + size];
        target.fill(b' ');
        target[..text.len()].copy_from_slice(text);
        Ok(())
    }

    // -- programs ------------------------------------------------------------

    /// COMMAREA with its length.
    fn commarea(&self, c: &Cics) -> Done<Option<Range<usize>>> {
        let length = self.count(c, "LENGTH")?;
        if length.is_some_and(|n| !(0..=LONGEST).contains(&n)) {
            return raised("LENGERR", 11);
        }
        if !has(c, "COMMAREA") {
            return Ok(None);
        }
        let length = match length {
            Some(n) => n as usize,
            None => self.area_in(c, "COMMAREA")?.map_or(0, |a| a.len()),
        };
        Ok(Some(self.part_of(c, "COMMAREA", length)?))
    }

    /// The program which LINK and XCTL start. `None` if the description tells what it
    /// did.
    fn program_for(&mut self, c: &'a Cics) -> Done<Option<usize>> {
        let name = self.name_in(c, "PROGRAM")?.unwrap_or_default();
        let found = self.programs.iter().position(|p| p.parent.is_none() && p.name.eq_ignore_ascii_case(&name));
        match found {
            Some(id) if self.programs[id].cics.is_none() => {
                wrong(format!("not supported: {} starts {name}, which has nothing of CICS", c.text))
            }
            Some(id) => {
                self.needs_eib(id)?;
                Ok(Some(id))
            }
            None => {
                let arguments: Vec<Argument> = match option(c, "COMMAREA") {
                    Some(CicsValue::Area(a)) => vec![a.clone()],
                    _ => Vec::new(),
                };
                if self.call_described(&name, &arguments, None)? { Ok(None) } else { raised("PGMIDERR", 1) }
            }
        }
    }

    /// The name of the program which a level has started with.
    fn program_of(&self, level: usize) -> String {
        let depth = self.cics.levels[level].depth;
        let frame = self.callers.get(depth).unwrap_or(&self.current);
        self.programs[frame.program].name.clone()
    }

    fn link(&mut self, c: &'a Cics, then: BlockId) -> Done<Next> {
        let commarea = self.commarea(c)?;
        let channel = self.channel_for(c, "CHANNEL", false)?;
        let Some(id) = self.program_for(c)? else { return Ok(Next::On) };
        let invoked_by = self.cics.levels.len().checked_sub(1).map_or(String::new(), |l| self.program_of(l));
        let fresh = self.programs.iter().map(|_| None).collect();
        let level = Level {
            depth: self.callers.len() + 1,
            start: self.memory.len(),
            command: Some(c),
            commarea: commarea.clone(),
            invoked_by,
            loaded: std::mem::replace(&mut self.loaded, fresh),
            externals: std::mem::take(&mut self.externals),
            length: self.length_of_commarea(),
            channel,
        };
        self.cics.levels.push(level);
        let frame = self.enters(id, commarea, then)?;
        self.callers.push(std::mem::replace(&mut self.current, frame));
        self.tell_addresses()?;
        Ok(Next::To(Some(self.programs[id].entry)))
    }

    fn length_of_commarea(&mut self) -> i128 {
        let field = self.eib_field("EIBCALEN");
        i16::from_be_bytes([field[0], field[1]]) as i128
    }

    /// A program as it starts, with new data.
    fn enters(&mut self, id: usize, commarea: Option<Range<usize>>, then: BlockId) -> Result1<Frame<'a>> {
        let base = self.load(id)?;
        let length = commarea.as_ref().map_or(0, |c| c.len() as i128);
        self.eib_number("EIBCALEN", length);
        let has_commarea = self.programs[id].cics.as_ref().is_some_and(|c| c.has_commarea);
        let parameters = if has_commarea { vec![commarea] } else { Vec::new() };
        Ok(Frame { program: id, base, parameters, returning: None, performs: Vec::new(), then, declarative: None, copies: Vec::new(), object: None, local: base })
    }

    fn transfer(&mut self, c: &'a Cics) -> Done<Next> {
        let channel = self.channel_for(c, "CHANNEL", false)?;
        let commarea = self.commarea(c)?;
        let Some(id) = self.program_for(c)? else {
            // It does not come back here, but where it would go.
            return Ok(Next::To(self.comes_back()?));
        };
        let Some(level) = self.cics.levels.len().checked_sub(1) else { return wrong("XCTL in a program which CICS did not start") };
        let invoked_by = self.program_of(level);
        let (depth, start) = (self.cics.levels[level].depth, self.cics.levels[level].start);
        self.unwind(depth);
        self.cics.left(depth);
        self.cics.handles.retain(|h| h.depth < depth);
        // The channels of the program are gone, but the one which it passes.
        self.leave_channels(level, channel);
        self.cics.levels[level].channel = channel;
        // The one which the program got stays where it is, so that the one before
        // gets what is put into it.
        let is_same = commarea == self.cics.levels[level].commarea;
        let copy = commarea.clone().filter(|_| !is_same).map(|c| self.memory[c].to_vec());
        self.give_up_memory(start);
        let commarea = match copy {
            Some(copy) => {
                // What GETMAIN gave can be there after the start.
                let at = self.memory.len();
                self.memory.extend(&copy);
                Some(at..at + copy.len())
            }
            None => commarea,
        };
        self.loaded = self.programs.iter().map(|_| None).collect();
        self.externals.clear();
        let then = self.current.then;
        self.current = self.enters(id, commarea.clone(), then)?;
        let l = &mut self.cics.levels[level];
        (l.commarea, l.invoked_by) = (commarea, invoked_by);
        self.tell_addresses()?;
        Ok(Next::To(Some(self.programs[id].entry)))
    }

    fn returns(&mut self, c: &Cics) -> Done<Next> {
        if self.cics.levels.is_empty() {
            return wrong("RETURN in a program which CICS did not start");
        }
        let is_first = self.cics.levels.len() == 1;
        let has_options = !c.options.is_empty();
        if !is_first && (has(c, "COMMAREA") || has(c, "IMMEDIATE") || has(c, "CHANNEL")) {
            return raised("INVREQ", 2);
        }
        self.commarea(c)?;
        let channel = self.channel_for(c, "CHANNEL", false)?;
        if has_options {
            let lines = self.told_containers(channel);
            self.tells(c, &lines)?;
        }
        Ok(Next::To(self.comes_back()?))
    }

    /// The program which LINK started is done, or the task. Gives where the one
    /// before goes on.
    fn comes_back(&mut self) -> Result1<Option<BlockId>> {
        let Some(level) = self.cics.levels.last() else { return wrong("the program was not started by CICS") };
        let (depth, command) = (level.depth, level.command);
        self.unwind(depth);
        let Some(c) = command else { return Ok(None) };
        let then = self.current.then;
        self.unwind(depth - 1);
        self.begins(c)?;
        self.ends(c, "NORMAL", 0)?;
        Ok(Some(then))
    }

    /// For GOBACK and the like: the same, if it is in the program which LINK
    /// started.
    pub(crate) fn leaves_level(&mut self) -> Result1<Option<BlockId>> {
        let is_it = self.cics.levels.last().is_some_and(|l| l.command.is_some() && l.depth == self.callers.len());
        if is_it { self.comes_back() } else { Ok(None) }
    }

    /// Gives up all programs which were called after the one with so many before
    /// it.
    fn unwind(&mut self, depth: usize) {
        while let Some(l) = self.cics.levels.pop_if(|l| l.depth > depth) {
            (self.loaded, self.externals) = (l.loaded, l.externals);
            self.leave_channels(self.cics.levels.len(), None);
            self.give_up_memory(l.start);
            self.eib_number("EIBCALEN", l.length);
        }
        while self.callers.len() > depth {
            self.current = self.callers.pop().expect("there are more");
        }
        self.cics.left(depth);
    }

    // -- conditions and abends -----------------------------------------------

    fn handling(&mut self) -> &mut Handles {
        let depth = self.callers.len();
        let all = &mut self.cics.handles;
        if all.last().is_none_or(|h| h.depth != depth) {
            all.push(Handles { depth, now: Handling::default(), pushed: Vec::new() });
        }
        all.last_mut().expect("there is one now")
    }

    fn handle(&mut self, c: &Cics) -> Done<()> {
        let all = self.handling();
        let label = |v: &CicsValue| if let CicsValue::Label(b) = v { Some(*b) } else { None };
        match c.command {
            CicsCommand::Push => {
                let before = std::mem::take(&mut all.now);
                all.pushed.push(before);
            }
            CicsCommand::Pop => match all.pushed.pop() {
                Some(before) => all.now = before,
                None => return raised("INVREQ", 0),
            },
            CicsCommand::HandleAid => {
                for (key, value) in c.options.iter().filter(|o| o.0 != "AID") {
                    all.now.keys.insert(key.clone(), label(value));
                }
            }
            CicsCommand::HandleAbend => {
                all.now.exit = match option(c, "LABEL").map(label) {
                    Some(Some(to)) => Some((to, true)),
                    Some(None) => return wrong("not supported: HANDLE ABEND LABEL without a label"),
                    None if has(c, "RESET") => all.now.exit.map(|(to, _)| (to, true)),
                    None => None,
                };
            }
            _ => {
                let is_ignored = c.command == CicsCommand::IgnoreCondition;
                for (condition, value) in c.options.iter().filter(|o| o.0 != "CONDITION") {
                    let handle = match label(value) {
                        _ if is_ignored => Handle::Ignore,
                        Some(to) => Handle::Label(to),
                        None => Handle::Default,
                    };
                    all.now.conditions.insert(condition.clone(), handle);
                }
            }
        }
        Ok(())
    }

    /// What was handled in a program around the current one, which CICS cannot go to.
    fn is_handled_outside(&self, is_it: impl Fn(&Handling) -> bool) -> bool {
        let depths = self.cics.depth()..self.callers.len();
        let is_nested = self.programs[self.current.program].parent.is_some();
        is_nested && self.cics.handles.iter().any(|h| depths.contains(&h.depth) && is_it(&h.now))
    }

    /// Does what HANDLE CONDITION says, or else what CICS does by default.
    fn raises(&mut self, c: &Cics, condition: &'static str, then: BlockId) -> Result1<Option<BlockId>> {
        let now = &self.handling().now;
        let own = now.conditions.get(condition).copied();
        let error = now.conditions.get("ERROR").copied();
        if own.is_none() && error.is_none() && self.is_handled_outside(|h| h.conditions.contains_key(condition) || h.conditions.contains_key("ERROR")) {
            return wrong(format!("not supported: {condition} after {}, which a program around this one handles", c.text));
        }
        let handle = match own {
            Some(h) => h,
            None if IGNORED.contains(&condition) => Handle::Ignore,
            None => error.unwrap_or(Handle::Default),
        };
        match handle {
            Handle::Label(to) => Ok(Some(to)),
            Handle::Ignore => Ok(Some(then)),
            Handle::Default if IGNORED.contains(&condition) => Ok(Some(then)),
            Handle::Default if matches!(condition, "ENQBUSY" | "QBUSY") => wrong(format!("the task waits for ever after {}: {condition}", c.text)),
            Handle::Default => {
                let Some((_, code)) = CODES.iter().find(|x| x.0 == condition) else {
                    return wrong(format!("not supported: {condition} after {}, as it is not known what CICS does", c.text));
                };
                let why = format!("{condition} after {}", c.text);
                self.abends(code, false, &why).map(Some)
            }
        }
    }

    /// Goes to the label of HANDLE ABEND: that of the current program, or of those
    /// which started it by LINK. Without one the task ends.
    fn abends(&mut self, code: &str, cancels: bool, why: &str) -> Result1<BlockId> {
        if !cancels {
            let mut depth = self.callers.len();
            if self.is_handled_outside(|h| h.exit.is_some()) {
                return wrong(format!("not supported: the abend {code}, which a program around this one handles: {why}"));
            }
            let mut levels = self.cics.levels.iter().rev().map(|l| l.depth);
            loop {
                let found = self.cics.handles.iter_mut().find(|h| h.depth == depth).and_then(|h| h.now.exit.as_mut()).filter(|e| e.1);
                if let Some(exit) = found {
                    let to = exit.0;
                    // So that another one does not come here again.
                    exit.1 = false;
                    self.unwind(depth);
                    self.cics.abend = code.to_string();
                    return Ok(to);
                }
                match levels.next() {
                    Some(d) if d > 0 => depth = d - 1,
                    _ => break,
                }
            }
        }
        wrong(format!("the task ends with the abend {code}: {why}"))
    }

    // -- what is told on the output ------------------------------------------

    /// Shows a command with the values of its options, and then some lines.
    fn tells(&mut self, c: &Cics, lines: &[String]) -> Result1<()> {
        let mut text = format!("EXEC CICS {}", name(c.command));
        let is_in_name = |o: &str| name(c.command).split(' ').skip(1).any(|w| w == o);
        for (option, value) in &c.options {
            let is_length = matches!(option.as_str(), "LENGTH" | "FLENGTH" | "KEYLENGTH" | "DATALENGTH");
            let is_map = c.command == CicsCommand::SendMap && option == "FROM";
            if is_in_name(option) || matches!(option.as_str(), "TS" | "TD") || is_length || is_map {
                continue;
            }
            let shown = match value {
                CicsValue::None => String::new(),
                CicsValue::Name(..) => quoted(self.name_in(c, option)?.unwrap_or_default().as_bytes()),
                CicsValue::Number(_) => self.count(c, option)?.unwrap_or_default().to_string(),
                CicsValue::Area(_) if *option == "RIDFLD" => {
                    let range = self.key_in(c)?;
                    match <[u8; 4]>::try_from(&self.memory[range.clone()]) {
                        Ok(n) if has(c, "RRN") => u32::from_be_bytes(n).to_string(),
                        _ => quoted(&self.memory[range]),
                    }
                }
                CicsValue::Area(_) if *option == "CTLCHAR" => quoted(&self.memory[self.part_of(c, option, 1)?]),
                CicsValue::Area(_) => quoted(&self.bytes_of(c, option)?),
                CicsValue::Target(_) | CicsValue::Label(_) => continue,
            };
            text.push(' ');
            text.push_str(option);
            if !shown.is_empty() {
                text.push_str(&format!("({shown})"));
            }
        }
        writeln!(self.out, "{text}")?;
        for l in lines {
            writeln!(self.out, "    {l}")?;
        }
        Ok(())
    }
}

/// `'A'`, or `X'00'` if it cannot be read.
pub(crate) fn quoted(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(t) if !t.chars().any(char::is_control) => format!("'{}'", t.replace('\'', "''")),
        _ => format!("X'{}'", bytes.iter().map(|b| format!("{b:02X}")).collect::<String>()),
    }
}
