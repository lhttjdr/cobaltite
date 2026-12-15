//! EXEC DLI commands, as both the interpreter and compiled programs have them. What a command
//! has is after "EXEC DLI commands" in IMS Application Programming APIs.

pub use crate::cics::Parts;

/// The commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DliCommand {
    Accept,
    Checkpoint,
    Delete,
    Dequeue,
    GetNext,
    GetNextInParent,
    GetUnique,
    Insert,
    Load,
    Log,
    Query,
    Refresh,
    Replace,
    Retrieve,
    RollBack,
    Roll,
    Schedule,
    SymbolicCheckpoint,
    Terminate,
    Restart,
}

impl DliCommand {
    /// As the call of DL/I is called which does the same.
    pub fn name(self) -> &'static str {
        use DliCommand::*;
        match self {
            Accept => "ACCEPT",
            Checkpoint => "CHKP",
            Delete => "DLET",
            Dequeue => "DEQ",
            GetNext => "GN",
            GetNextInParent => "GNP",
            GetUnique => "GU",
            Insert => "ISRT",
            Load => "LOAD",
            Log => "LOG",
            Query => "QUERY",
            Refresh => "REFRESH",
            Replace => "REPL",
            Retrieve => "RETRIEVE",
            RollBack => "ROLB",
            Roll => "ROLL",
            Schedule => "SCHD",
            SymbolicCheckpoint => "SYMCHKP",
            Terminate => "TERM",
            Restart => "XRST",
        }
    }
}

/// The length of the DL/I interface block, and its fields: name, start and bytes.
pub const DIB_SIZE: usize = 40;
pub const DIB_FIELDS: &[(&str, usize, usize)] = &[
    ("DIBVER", 0, 2), ("DIBSTAT", 2, 2), ("DIBSEGM", 4, 8), ("DIBSEGLV", 14, 2), ("DIBKFBL", 16, 2), ("DIBDBDNM", 18, 8), ("DIBDBORG", 26, 8),
];

/// An EXEC DLI command.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(bound(
    serialize = "P::Name: serde::Serialize, P::Area: serde::Serialize, P::Number: serde::Serialize, P::Target: serde::Serialize",
    deserialize = "P::Name: serde::Deserialize<'de>, P::Area: serde::Deserialize<'de>, P::Number: serde::Deserialize<'de>, P::Target: serde::Deserialize<'de>"
))]
pub struct Command<P: Parts> {
    /// As it is written, without EXEC DLI, and with single spaces.
    pub text: String,
    pub command: DliCommand,
    /// USING PCB
    pub pcb: Option<P::Number>,
    pub segments: Vec<Segment<P>>,
    /// Those which are not for a segment, by their names.
    pub options: Vec<(String, Value<P>)>,
    /// The DL/I interface block of the program.
    pub block: P::Target,
}

/// SEGMENT, with what follows it.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(bound(
    serialize = "P::Name: serde::Serialize, P::Area: serde::Serialize, P::Number: serde::Serialize, P::Target: serde::Serialize",
    deserialize = "P::Name: serde::Deserialize<'de>, P::Area: serde::Deserialize<'de>, P::Number: serde::Deserialize<'de>, P::Target: serde::Deserialize<'de>"
))]
pub struct Segment<P: Parts> {
    pub name: Value<P>,
    /// FIRST and LAST
    pub is_first: bool,
    pub is_last: bool,
    /// CURRENT
    pub is_current: bool,
    /// The lock class, of LOCKCLASS or LOCKED.
    pub lock: Option<Value<P>>,
    /// SETPARENT
    pub sets_parent: bool,
    /// INTO or FROM
    pub area: Option<P::Area>,
    /// SEGLENGTH
    pub length: Option<P::Number>,
    /// WHERE: sets of conditions with AND, between which there is OR.
    pub conditions: Vec<Vec<Condition<P>>>,
    /// KEYS and KEYLENGTH
    pub keys: Option<(P::Area, Option<P::Number>)>,
}

impl<P: Parts> Default for Segment<P> {
    fn default() -> Self {
        Segment {
            name: Value::None,
            is_first: false,
            is_last: false,
            is_current: false,
            lock: None,
            sets_parent: false,
            area: None,
            length: None,
            conditions: Vec::new(),
            keys: None,
        }
    }
}

/// A condition of WHERE.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(bound(
    serialize = "P::Name: serde::Serialize, P::Area: serde::Serialize, P::Number: serde::Serialize, P::Target: serde::Serialize",
    deserialize = "P::Name: serde::Deserialize<'de>, P::Area: serde::Deserialize<'de>, P::Number: serde::Deserialize<'de>, P::Target: serde::Deserialize<'de>"
))]
pub struct Condition<P: Parts> {
    pub field: String,
    /// As in a segment search argument: EQ, NE, GT, GE, LT or LE.
    pub operator: String,
    pub value: P::Name,
    /// FIELDLENGTH
    pub length: Option<P::Number>,
}

/// What the value of an option is.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(bound(
    serialize = "P::Name: serde::Serialize, P::Area: serde::Serialize, P::Number: serde::Serialize, P::Target: serde::Serialize",
    deserialize = "P::Name: serde::Deserialize<'de>, P::Area: serde::Deserialize<'de>, P::Number: serde::Deserialize<'de>, P::Target: serde::Deserialize<'de>"
))]
pub enum Value<P: Parts> {
    None,
    Text(P::Name),
    Area(P::Area),
    Number(P::Number),
}

impl<P: Parts> Default for Value<P> {
    fn default() -> Self {
        Value::None
    }
}
