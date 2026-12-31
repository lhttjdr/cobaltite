//! IBM MQ: the mode "ibm-mq" of `[mq]` in the description of the input, which passes the calls of
//! the MQI that a COBOL program makes (`CALL 'MQCONN' USING ...`, IBM MQ 9.4 q023750_) to a real
//! queue manager through the C client of IBM MQ (communication.md, "IBM MQ: the mode
//! \"ibm-mq\"").
//!
//! What it does with each call rests on the page of the call in the IBM MQ 9.4.x reference (the
//! parameters and their direction, as `cobaltite_graph::mq::CALLS` has them) and on the pages of
//! the structures (docs/evidence/cics-mq.md, "IBM MQ: structures and the Encoding field"). What those do
//! not settle is refused, naming the page, and the call is not made.
//!
//! - Integers which are parameters themselves (Hconn, Options, CompCode, ...) are read and set by
//!   their 4 bytes in the byte order of the binary item the program passes.
//! - A structure (MQMD, MQOD, MQPMO, MQGMO, MQCNO) is the bytes of the argument as the COBOL
//!   declaration on its page places them: `PIC X(n)` fields are passed as they are, an integer
//!   field is read in the order of the binary item the program declares at its place (BINARY
//!   most significant byte first, COMP-5 in the order of the machine; none there is refused) and
//!   given to the C client as MQLONG of the machine. No page states the byte order the MQI takes
//!   from COBOL (docs/evidence/cics-mq.md, IBM MQ structures). Only versions whose
//!   fields are all characters and integers are taken, where the C declaration has the same
//!   fields in the same order at the same offsets; a version with a pointer is refused.
//! - The client is the C client of the queue manager's version (9.4.5.1, tools/mq-qm.sh), loaded
//!   at run time with the feature `mq`. Where it connects is its own configuration (MQSERVER, a
//!   channel definition table), which Cobaltite does not read; the user and the password, when
//!   the channel asks for them, come from COBALTITE_MQ_USER and COBALTITE_MQ_PASSWORD.

use toml_edit::TableLike;

use super::{text, unknown, Read};

/// `[mq]` of the description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mq {
    pub mode: Mode,
}

/// What executes the calls of the MQI, `mode` of `[mq]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// A real queue manager, through the C client of IBM MQ.
    IbmMq,
}

impl Mq {
    pub(crate) fn read(table: &dyn TableLike) -> Read<Mq> {
        let mut mode = None;
        for (key, item) in table.iter() {
            match key {
                "mode" => {
                    mode = Some(match text(key, item)?.as_str() {
                        "ibm-mq" => Mode::IbmMq,
                        other => return Err((format!("the mode of mq {other} is not known: it can be \"ibm-mq\", a real queue manager through the C client of IBM MQ"), item.span())),
                    })
                }
                _ => return Err(unknown(key, "mq", item)),
            }
        }
        let mode = mode.ok_or_else(|| ("mq needs mode, which can be \"ibm-mq\"".to_string(), None))?;
        Ok(Mq { mode })
    }
}

// -- the calls ---------------------------------------------------------------

/// A call of the MQI, as the mode knows it.
#[derive(Debug)]
pub struct MqCall {
    pub name: &'static str,
    /// The page of the IBM MQ 9.4.x reference with its COBOL invocation.
    pub page: &'static str,
    /// How many arguments the COBOL invocation has.
    pub parameters: usize,
    /// Why the mode refuses it, if it does.
    pub refused: Option<&'static str>,
}

const NOT_YET: &str = "the mode \"ibm-mq\" does not make this call yet";

/// The calls of the MQI: those of `cobaltite_graph::mq::CALLS`, with as many parameters
/// (docs/evidence/cics-mq.md, "IBM MQ: the pages of the MQI calls").
pub const CALLS: [MqCall; 25] = [
    MqCall { name: "MQBACK", page: "IBM MQ 9.4 q101690_", parameters: 3, refused: None },
    MqCall { name: "MQBEGIN", page: "IBM MQ 9.4 q101700_", parameters: 4, refused: Some(NOT_YET) },
    MqCall { name: "MQBUFMH", page: "IBM MQ 9.4 q101710_", parameters: 9, refused: Some("message handles are not made by the mode \"ibm-mq\"") },
    MqCall { name: "MQCB", page: "IBM MQ 9.4 q101720_", parameters: 8, refused: Some("a callback calls a program of the run from the C client, which the mode \"ibm-mq\" does not do (MQCB_FUNCTION, q101730_, only describes the parameters passed to that program)") },
    MqCall { name: "MQCLOSE", page: "IBM MQ 9.4 q101740_", parameters: 5, refused: None },
    MqCall { name: "MQCMIT", page: "IBM MQ 9.4 q101750_", parameters: 3, refused: None },
    MqCall { name: "MQCONN", page: "IBM MQ 9.4 q101760_", parameters: 4, refused: None },
    MqCall { name: "MQCONNX", page: "IBM MQ 9.4 q101770_", parameters: 5, refused: None },
    MqCall { name: "MQCRTMH", page: "IBM MQ 9.4 q101780_", parameters: 5, refused: Some("message handles are not made by the mode \"ibm-mq\"") },
    MqCall { name: "MQCTL", page: "IBM MQ 9.4 q101790_", parameters: 5, refused: Some("its option structure MQCTLO is not read") },
    MqCall { name: "MQDISC", page: "IBM MQ 9.4 q101800_", parameters: 3, refused: None },
    MqCall { name: "MQDLTMH", page: "IBM MQ 9.4 q101810_", parameters: 5, refused: Some("message handles are not made by the mode \"ibm-mq\", and the page declares no HMSG") },
    MqCall { name: "MQDLTMP", page: "IBM MQ 9.4 q101820_", parameters: 6, refused: Some("message handles are not made by the mode \"ibm-mq\"; its option structure MQDMPO is not read") },
    MqCall { name: "MQGET", page: "IBM MQ 9.4 q101830_", parameters: 9, refused: None },
    MqCall { name: "MQINQ", page: "IBM MQ 9.4 q101840_", parameters: 10, refused: None },
    MqCall { name: "MQINQMP", page: "IBM MQ 9.4 q101850_", parameters: 11, refused: Some("message handles are not made by the mode \"ibm-mq\"; MQIMPO and MQPD are not read") },
    MqCall { name: "MQMHBUF", page: "IBM MQ 9.4 q101860_", parameters: 10, refused: Some("message handles are not made by the mode \"ibm-mq\"") },
    MqCall { name: "MQOPEN", page: "IBM MQ 9.4 q101870_", parameters: 6, refused: None },
    MqCall { name: "MQPUT", page: "IBM MQ 9.4 q101880_", parameters: 8, refused: None },
    MqCall { name: "MQPUT1", page: "IBM MQ 9.4 q101890_", parameters: 8, refused: None },
    MqCall { name: "MQSET", page: "IBM MQ 9.4 q101900_", parameters: 10, refused: None },
    MqCall { name: "MQSETMP", page: "IBM MQ 9.4 q101910_", parameters: 10, refused: Some("message handles are not made by the mode \"ibm-mq\"; MQSMPO and MQPD are not read") },
    MqCall { name: "MQSTAT", page: "IBM MQ 9.4 q101920_", parameters: 5, refused: Some("its structure MQSTS is not read") },
    MqCall {
        name: "MQSUB",
        page: "IBM MQ 9.4 q101930_",
        parameters: 6,
        refused: Some("the COBOL declaration of MQSD on IBM MQ 9.4 q100010_ cannot be used: it starts at MQSD-OBJECTSTRING-VSPTR, without StrucId to SubExpiry, and declares ResObjectString as PIC S9(9) BINARY where C has MQCHARV"),
    },
    MqCall { name: "MQSUBRQ", page: "IBM MQ 9.4 q101940_", parameters: 6, refused: Some("its option structure MQSRO is not read") },
];

/// The call of the MQI of this name, if it is one.
pub fn call(name: &str) -> Option<&'static MqCall> {
    let name = name.trim().to_ascii_uppercase();
    CALLS.iter().find(|c| c.name == name)
}

/// Whether a CALL of this name, which no program and no entry point has, is one of the MQI which the run makes: the description has `[mq]`, and
/// none of its `calls` answers the name. It asks itself for the bytes which it uses (design/mqi.md), also one which the mode refuses.
pub fn asks_itself(name: &str, description: &crate::Description) -> bool {
    call(name).is_some() && description.mq.is_some() && !description.calls.iter().any(|c| c.program.trim().eq_ignore_ascii_case(name.trim()))
}

/// Why a CALL of the MQI by a literal, with `arguments` arguments, is refused before the run
/// starts: the mode refuses the call, or its page gives it another number of parameters. The
/// interpreter and compiled programs both ask this, so that they refuse the same calls.
pub fn refused_before(call: &MqCall, arguments: usize) -> Option<String> {
    match call.refused {
        Some(why) => Some(format!("not supported: CALL '{}' in the mode \"ibm-mq\" ({}): {why}", call.name, call.page)),
        None if arguments != call.parameters => Some(format!("CALL '{}' has {arguments} arguments, but {} gives it {} parameters", call.name, call.page, call.parameters)),
        None => None,
    }
}

// -- what the mode needs of the program and of the client --------------------

/// The arguments of a CALL, as the program has them. Bytes which are asked for have to be known and not undefined: one which is not gives the
/// message of its use, `<name> is used, but ...`. What is put becomes known, exactly the bytes put (design/mqi.md, "The accessor").
pub trait Arguments {
    fn count(&self) -> usize;
    /// Whether it is OMITTED, or has no storage.
    fn is_omitted(&self, i: usize) -> bool;
    /// That it is an MQLONG: an item of 4 bytes of binary, as the COBOL declarations of the pages have `PIC S9(9) BINARY` for it. Nothing is read.
    fn is_long(&self, i: usize) -> Result<(), String>;
    /// The MQLONG in an argument, whose bytes are asked for; the MQI reads the bytes, not a value by the picture.
    fn long(&self, i: usize) -> Result<i32, String>;
    /// Puts an MQLONG into an argument, as the MQI does: its 4 bytes, whatever the picture holds.
    fn set_long(&mut self, i: usize, value: i32) -> Result<(), String>;
    /// What is in this MQLONG is not known, for this reason.
    fn set_not_known(&mut self, i: usize, why: &str) -> Result<(), String>;
    /// How many bytes the called program can use from the argument on. Nothing is read.
    fn size(&self, i: usize) -> Result<usize, String>;
    /// `count` bytes at `from` of the argument, asked for as `name`. With 0 nothing is asked.
    fn bytes_at(&self, i: usize, from: usize, count: usize, name: &str) -> Result<Vec<u8>, String>;
    /// These bytes, or `None` if one of them is not known or undefined.
    fn known_at(&self, i: usize, from: usize, count: usize) -> Result<Option<Vec<u8>>, String>;
    /// Puts bytes at `offset` of the argument.
    fn set_bytes(&mut self, i: usize, offset: usize, bytes: &[u8]) -> Result<(), String>;
    /// The name of the argument, for messages.
    fn name(&self, i: usize) -> String;
    /// Whether the binary item of `size` bytes which the program declares at `offset` of the
    /// argument has its least significant byte first (COMP-5 on a little-endian machine) or its
    /// most significant byte (BINARY); refused if no such item is declared there. Nothing is read.
    fn is_little(&self, i: usize, offset: usize, size: usize) -> Result<bool, String>;
}

/// The arguments of a CALL of a program of OpenTP1, whose bytes are looked at before the CALL as those of every program, and not here.
pub trait WholeArguments: Arguments {
    /// The bytes which the called program can use from the argument on.
    fn bytes(&self, i: usize) -> Result<Vec<u8>, String>;
}

/// What a call gives back: CompCode and Reason.
pub type Codes = (i32, i32);

/// The calls of the MQI, with the structures as the C client takes them: bytes as the C
/// declaration places them, with MQLONG in the order of the machine.
pub trait Client {
    /// MQCONNX with an MQCNO of version 1 with `options`, and the MQCSP of the user and password
    /// of the client, if it has them. Gives Hconn.
    fn connect(&mut self, queue_manager: &[u8; 48], options: i32) -> (i32, Codes);
    fn disconnect(&mut self, hconn: i32) -> (i32, Codes);
    /// `hobj` has a filler, which stays if the client gives no handle ([`filler`]).
    fn open(&mut self, hconn: i32, object: &mut [u8], options: i32, hobj: &mut i32) -> Codes;
    fn close(&mut self, hconn: i32, hobj: i32, options: i32) -> (i32, Codes);
    fn put(&mut self, hconn: i32, hobj: i32, message: &mut [u8], options: &mut [u8], buffer: &[u8]) -> Codes;
    fn put1(&mut self, hconn: i32, object: &mut [u8], message: &mut [u8], options: &mut [u8], buffer: &[u8]) -> Codes;
    /// `data_length` has a filler, as `hobj` of [`Client::open`].
    fn get(&mut self, hconn: i32, hobj: i32, message: &mut [u8], options: &mut [u8], buffer: &mut [u8], data_length: &mut i32) -> Codes;
    fn commit(&mut self, hconn: i32) -> Codes;
    fn back_out(&mut self, hconn: i32) -> Codes;
    fn inquire(&mut self, hconn: i32, hobj: i32, selectors: &[i32], integers: &mut [i32], characters: &mut [u8]) -> Codes;
    fn set(&mut self, hconn: i32, hobj: i32, selectors: &[i32], integers: &[i32], characters: &[u8]) -> Codes;
}

// -- the structures ----------------------------------------------------------

/// How many bytes the C client gets for a structure: more than the longest version taken, the
/// rest zeros, which it does not read for a lower version.
const C_SIZE: usize = 512;

/// What a call uses beside the structure: its name, the Options of MQOPEN, those of MQPMO or MQGMO, and MatchOptions, which is 0 where the
/// call ignores it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Used {
    pub call: &'static str,
    pub open: i32,
    pub options: i32,
    pub matches: i32,
}

impl Used {
    fn is_put(&self) -> bool {
        matches!(self.call, "MQPUT" | "MQPUT1")
    }

    /// MQGMO_MSG_UNDER_CURSOR (256) or MQGMO_BROWSE_MSG_UNDER_CURSOR (2048): MatchOptions is ignored (IBM MQ 9.4 Developing Applications
    /// Reference, p. 355).
    fn is_under_cursor(&self) -> bool {
        self.options & (256 | 2048) != 0
    }
}

/// Whether a call uses what the program has in a field. Never, or not now, means: the page says that the field is output, ignored, or that its
/// value is not significant. A field about which it says nothing of this kind is used always (design/mqi.md, "The fields of a structure").
#[derive(Debug)]
pub enum Input {
    Always,
    Never,
    With(fn(&Used) -> bool),
}

/// A field of a structure.
#[derive(Debug)]
pub struct Field {
    pub name: &'static str,
    pub at: usize,
    pub len: usize,
    pub input: Input,
}

const fn field(name: &'static str, at: usize, len: usize, input: Input) -> Field {
    Field { name, at, len, input }
}

/// The fields of an MQMD which are used by MQPUT and MQPUT1, and output of MQGET.
const PUT: Input = Input::With(Used::is_put);
/// Those of the identity context, with MQPMO_SET_IDENTITY_CONTEXT (1024) or MQPMO_SET_ALL_CONTEXT (2048) (p. 414 to 416).
const IDENTITY: Input = Input::With(|u| u.is_put() && u.options & (1024 | 2048) != 0);
/// Those of the origin context, with MQPMO_SET_ALL_CONTEXT (p. 418 to 421).
const ORIGIN: Input = Input::With(|u| u.is_put() && u.options & 2048 != 0);
/// Those of a group: MQPUT1, and MQPUT without MQPMO_LOGICAL_ORDER (32768); for MQGET by a bit of MatchOptions (p. 355, 356, 421, 422).
const fn is_grouped(u: &Used) -> bool {
    match u.call.as_bytes() {
        b"MQPUT1" => true,
        b"MQPUT" => u.options & 32768 == 0,
        _ => false,
    }
}
/// Encoding and CodedCharSetId, for MQGET with MQGMO_CONVERT (16384) (p. 400 to 402).
const CONVERTED: Input = Input::With(|u| u.is_put() || u.options & 16384 != 0);

/// A structure of the MQI, in the versions the mode takes.
#[derive(Debug)]
pub struct Layout {
    pub name: &'static str,
    pub page: &'static str,
    /// The versions taken, with where each ends.
    pub versions: &'static [(i32, usize)],
    /// The offsets of the `PIC S9(9) BINARY` fields, MQLONG in C.
    pub longs: &'static [usize],
    /// The offsets of the `PIC S9(18) BINARY` fields, MQINT64 in C.
    pub longs64: &'static [usize],
    /// All of it without a gap, up to the end of the last version. The pages are those of IBM MQ 9.4 Developing Applications Reference.
    pub fields: &'static [Field],
    /// Why a version which is not taken is not.
    pub other: &'static str,
}

/// MQMD (IBM MQ 9.4 q097390_): version 1 ends at 324, version 2 at 364; no pointers.
pub const MQMD: Layout = Layout {
    name: "MQMD",
    page: "IBM MQ 9.4 q097390_",
    versions: &[(1, 324), (2, 364)],
    longs: &[4, 8, 12, 16, 20, 24, 28, 40, 44, 96, 272, 348, 352, 356, 360],
    longs64: &[],
    fields: &[
        // p. 391
        field("StrucId", 0, 4, Input::Always),
        field("Version", 4, 4, Input::Always),
        // p. 393 to 408
        field("Report", 8, 4, PUT),
        field("MsgType", 12, 4, PUT),
        field("Expiry", 16, 4, PUT),
        field("Feedback", 20, 4, PUT),
        field("Encoding", 24, 4, CONVERTED),
        field("CodedCharSetId", 28, 4, CONVERTED),
        field("Format", 32, 8, PUT),
        field("Priority", 40, 4, PUT),
        field("Persistence", 44, 4, PUT),
        // MQPMO_NEW_MSG_ID (64) and MQPMO_NEW_CORREL_ID (128) replace the contents (p. 409, 411, 467); MQGET matches them by a bit of MatchOptions
        field("MsgId", 48, 24, Input::With(|u| if u.is_put() { u.options & 64 == 0 } else { u.matches & 1 != 0 })),
        field("CorrelId", 72, 24, Input::With(|u| if u.is_put() { u.options & 128 == 0 } else { u.matches & 2 != 0 })),
        // p. 412
        field("BackoutCount", 96, 4, Input::Never),
        // p. 412 to 414
        field("ReplyToQ", 100, 48, PUT),
        field("ReplyToQMgr", 148, 48, PUT),
        field("UserIdentifier", 196, 12, IDENTITY),
        field("AccountingToken", 208, 32, IDENTITY),
        field("ApplIdentityData", 240, 32, IDENTITY),
        field("PutApplType", 272, 4, ORIGIN),
        field("PutApplName", 276, 28, ORIGIN),
        field("PutDate", 304, 8, ORIGIN),
        field("PutTime", 312, 8, ORIGIN),
        field("ApplOriginData", 320, 4, ORIGIN),
        field("GroupId", 324, 24, Input::With(|u| is_grouped(u) || !u.is_put() && u.matches & 4 != 0)),
        field("MsgSeqNumber", 348, 4, Input::With(|u| is_grouped(u) || !u.is_put() && u.matches & 8 != 0)),
        field("Offset", 352, 4, Input::With(|u| is_grouped(u) || !u.is_put() && u.matches & 16 != 0)),
        // p. 423 to 427
        field("MsgFlags", 356, 4, PUT),
        field("OriginalLength", 360, 4, PUT),
    ],
    other: "the page has versions 1 and 2",
};

/// MQOD (IBM MQ 9.4 q098100_): version 1, StrucId to AlternateUserId, ends at 168. Version 2 adds
/// ObjectRecPtr and ResponseRecPtr, pointers, for distribution lists.
pub const MQOD: Layout = Layout {
    name: "MQOD",
    page: "IBM MQ 9.4 q098100_",
    versions: &[(1, 168)],
    longs: &[4, 8],
    longs64: &[],
    fields: &[
        // p. 444 to 446
        field("StrucId", 0, 4, Input::Always),
        field("Version", 4, 4, Input::Always),
        field("ObjectType", 8, 4, Input::Always),
        field("ObjectName", 12, 48, Input::Always),
        field("ObjectQMgrName", 60, 48, Input::Always),
        // MQPUT1 cannot use model queues (IBM MQ 9.4 Developing Applications, p. 832); of MQOPEN only the queue manager knows whether the
        // name is one of a model queue (p. 446)
        field("DynamicQName", 108, 48, Input::With(|u| u.call != "MQPUT1")),
        // MQOO_ALTERNATE_USER_AUTHORITY, MQPMO_ALTERNATE_USER_AUTHORITY (p. 447)
        field("AlternateUserId", 156, 12, Input::With(|u| (if u.call == "MQOPEN" { u.open } else { u.options }) & 4096 != 0)),
    ],
    other: "the mode \"ibm-mq\" takes version 1 only: version 2 and later have pointers (ObjectRecPtr, ResponseRecPtr, and the VSPtr of the variable strings)",
};

/// MQPMO (IBM MQ 9.4 q098650_): version 1 ends at 128; version 2 adds PutMsgRecPtr and
/// ResponseRecPtr, pointers.
pub const MQPMO: Layout = Layout {
    name: "MQPMO",
    page: "IBM MQ 9.4 q098650_",
    versions: &[(1, 128)],
    longs: &[4, 8, 12, 16, 20, 24, 28],
    longs64: &[],
    fields: &[
        // p. 464 to 471
        field("StrucId", 0, 4, Input::Always),
        field("Version", 4, 4, Input::Always),
        field("Options", 8, 4, Input::Always),
        // "Its value is not significant" (p. 472)
        field("Timeout", 12, 4, Input::Never),
        // MQPMO_PASS_IDENTITY_CONTEXT, MQPMO_PASS_ALL_CONTEXT (p. 472)
        field("Context", 16, 4, Input::With(|u| u.options & (256 | 512) != 0)),
        // p. 472, 473
        field("KnownDestCount", 20, 4, Input::Never),
        field("UnknownDestCount", 24, 4, Input::Never),
        field("InvalidDestCount", 28, 4, Input::Never),
        field("ResolvedQName", 32, 48, Input::Never),
        field("ResolvedQMgrName", 80, 48, Input::Never),
    ],
    other: "the mode \"ibm-mq\" takes version 1 only: version 2 and later have pointers (PutMsgRecPtr, ResponseRecPtr) and message handles",
};

/// MQGMO (IBM MQ 9.4 q096710_, q096715_): versions 1 to 4 end at 72, 80, 100 and 112. Signal1 is
/// a POINTER only on z/OS.
pub const MQGMO: Layout = Layout {
    name: "MQGMO",
    page: "IBM MQ 9.4 q096710_",
    versions: &[(1, 72), (2, 80), (3, 100), (4, 112)],
    longs: &[4, 8, 12, 16, 20, 72, 96, 100],
    longs64: &[104],
    fields: &[
        // p. 339 to 353
        field("StrucId", 0, 4, Input::Always),
        field("Version", 4, 4, Input::Always),
        field("Options", 8, 4, Input::Always),
        // MQGMO_WAIT, MQGMO_SET_SIGNAL (p. 353)
        field("WaitInterval", 12, 4, Input::With(|u| u.options & (1 | 8) != 0)),
        // Of z/OS alone (p. 354)
        field("Signal1", 16, 4, Input::Never),
        field("Signal2", 20, 4, Input::Never),
        field("ResolvedQName", 24, 48, Input::Never),
        // p. 355
        field("MatchOptions", 72, 4, Input::With(|u| !u.is_under_cursor())),
        // p. 357
        field("GroupStatus", 76, 1, Input::Never),
        field("SegmentStatus", 77, 1, Input::Never),
        field("Segmentation", 78, 1, Input::Never),
        field("Reserved1", 79, 1, Input::Always),
        // MQMO_MATCH_MSG_TOKEN (p. 356, 358)
        field("MsgToken", 80, 16, Input::With(|u| u.matches & 32 != 0)),
        // p. 358
        field("ReturnedLength", 96, 4, Input::Never),
        // p. 359: the mode refuses a handle which is not MQHM_NONE
        field("Reserved2", 100, 4, Input::Always),
        field("MsgHandle", 104, 8, Input::Always),
    ],
    other: "the page has versions 1 to 4",
};

fn read_long(bytes: &[u8], at: usize, little: bool) -> i32 {
    let b: [u8; 4] = bytes[at..at + 4].try_into().expect("4 bytes");
    if little { i32::from_le_bytes(b) } else { i32::from_be_bytes(b) }
}

fn write_long(bytes: &mut [u8], at: usize, n: i32, little: bool) {
    bytes[at..at + 4].copy_from_slice(&if little { n.to_le_bytes() } else { n.to_be_bytes() });
}

/// How the program declares the integer fields of a structure, up to where its version ends:
/// whether each of `Layout::longs` and then of `Layout::longs64` has its least significant byte
/// first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Orders {
    pub longs: Vec<bool>,
    pub longs64: Vec<bool>,
}

impl Orders {
    /// Every field `PIC S9(n) BINARY`, as the COPY files on the pages declare them.
    pub fn binary(layout: &Layout, end: usize) -> Orders {
        let longs = layout.longs.iter().filter(|&&at| at + 4 <= end).map(|_| false).collect();
        let longs64 = layout.longs64.iter().filter(|&&at| at + 8 <= end).map(|_| false).collect();
        Orders { longs, longs64 }
    }

    /// As the program declares them, from `Arguments::is_little`.
    fn of(layout: &Layout, end: usize, a: &dyn Arguments, i: usize) -> Result<Orders, String> {
        let longs = layout.longs.iter().filter(|&&at| at + 4 <= end).map(|&at| a.is_little(i, at, 4)).collect::<Result<_, _>>()?;
        let longs64 = layout.longs64.iter().filter(|&&at| at + 8 <= end).map(|&at| a.is_little(i, at, 8)).collect::<Result<_, _>>()?;
        Ok(Orders { longs, longs64 })
    }

    /// The MQLONG at `at` of these bytes.
    fn long(&self, layout: &Layout, cobol: &[u8], at: usize) -> i32 {
        let n = layout.longs.iter().position(|&l| l == at).expect("it is an MQLONG");
        read_long(cobol, at, self.longs[n])
    }
}

/// The version of a structure in the first 8 bytes of an argument, which has `size` bytes, and where it ends; refused if it is
/// not taken, or if the argument is shorter. `little`: how the program declares Version.
pub fn version_of(layout: &Layout, size: usize, head: &[u8], little: bool, what: &str) -> Result<(i32, usize), String> {
    if size < 8 {
        return Err(too_few(layout, size, what));
    }
    let version = read_long(head, 4, little);
    let Some(&(_, end)) = layout.versions.iter().find(|(v, _)| *v == version) else {
        return Err(format!("not supported: {} version {version} in {what} ({}): {}", layout.name, layout.page, layout.other));
    };
    if size < end {
        return Err(format!("{what} has {size} bytes, but {} version {version} has {end} ({})", layout.name, layout.page));
    }
    Ok((version, end))
}

fn too_few(layout: &Layout, size: usize, what: &str) -> String {
    format!("{what} has {size} bytes, too few for {} ({})", layout.name, layout.page)
}

/// What the client gets in place of bytes which the program does not have, to see what it writes: these four again and again. No comparison with
/// the bytes of before can tell that, as they can be what MQ writes. As an MQLONG it is negative in both orders of the bytes, and the only
/// negative values of the fields are small ones as -1. It never reaches the program (design/mqi.md, "The filler").
const FILLER: [u8; 4] = [0xA5, 0x5A, 0xC3, 0xBC];

/// It as an MQLONG of the machine.
pub const FILLER_LONG: i32 = i32::from_ne_bytes(FILLER);

/// So many bytes of it.
pub fn filler(len: usize) -> Vec<u8> {
    FILLER.iter().copied().cycle().take(len).collect()
}

/// A structure as the client gets it, and the same for what the client changes in it.
struct InC {
    c: Vec<u8>,
    given: Vec<u8>,
    end: usize,
    orders: Orders,
}

/// The structure in argument `i`: each field which the call uses is asked for, and another one which is not known gets a filler. The Options and
/// MatchOptions of an MQPMO or MQGMO go into `used`, for the fields behind them and for those of the MQMD.
fn structure(a: &dyn Arguments, i: usize, layout: &'static Layout, used: &mut Used) -> Result<InC, String> {
    let what = format!("{} of CALL '{}'", a.name(i), used.call);
    let in_page = |e: String| format!("{what}: {e} ({})", layout.page);
    let little = a.is_little(i, 4, 4).map_err(in_page)?;
    let size = a.size(i)?;
    if size < 8 {
        return Err(too_few(layout, size, &what));
    }
    let asked = |f: &Field| a.bytes_at(i, f.at, f.len, &format!("{} of {}", f.name, a.name(i)));
    let head = [asked(&layout.fields[0])?, asked(&layout.fields[1])?].concat();
    let (_, end) = version_of(layout, size, &head, little, &what)?;
    let orders = Orders::of(layout, end, a, i).map_err(in_page)?;
    let (mut cobol, mut filled) = (vec![0; end], Vec::new());
    for f in layout.fields.iter().filter(|f| f.at < end) {
        let is_used = match f.input {
            Input::Always => true,
            Input::Never => false,
            Input::With(when) => when(used),
        };
        match if is_used { Some(asked(f)?) } else { a.known_at(i, f.at, f.len)? } {
            Some(bytes) => cobol[f.at..f.at + f.len].copy_from_slice(&bytes),
            None => filled.push(f),
        }
        match f.name {
            "Options" => {
                used.options = orders.long(layout, &cobol, f.at);
                // That of version 1: MQMO_MATCH_MSG_ID and MQMO_MATCH_CORREL_ID (p. 355).
                used.matches = if used.is_under_cursor() { 0 } else { 3 };
            }
            "MatchOptions" if is_used => used.matches = orders.long(layout, &cobol, f.at),
            _ => {}
        }
    }
    let mut c = to_c(layout, &cobol, end, &orders);
    for f in &filled {
        c[f.at..f.at + f.len].copy_from_slice(&filler(f.len));
    }
    Ok(InC { given: c.clone(), c, end, orders })
}

/// What the client left in the structure goes back to argument `i`. A field which is as the client got it, its filler or what the
/// program gave, was not written: its bytes and its marks stay.
fn put_back(a: &mut dyn Arguments, i: usize, layout: &Layout, s: &InC) -> Result<(), String> {
    let cobol = from_c(layout, &s.c, s.end, &s.orders);
    for f in layout.fields.iter().filter(|f| f.at < s.end) {
        let range = f.at..f.at + f.len;
        if s.c[range.clone()] == s.given[range.clone()] {
            continue;
        }
        a.set_bytes(i, f.at, &cobol[range])?;
    }
    Ok(())
}

/// The structure as the C client takes it, its integers read as the program declares them.
pub fn to_c(layout: &Layout, cobol: &[u8], end: usize, orders: &Orders) -> Vec<u8> {
    let mut c = vec![0; C_SIZE];
    c[..end].copy_from_slice(&cobol[..end]);
    for (&at, &little) in layout.longs.iter().filter(|&&at| at + 4 <= end).zip(&orders.longs) {
        c[at..at + 4].copy_from_slice(&read_long(cobol, at, little).to_ne_bytes());
    }
    for (&at, &little) in layout.longs64.iter().filter(|&&at| at + 8 <= end).zip(&orders.longs64) {
        let b: [u8; 8] = cobol[at..at + 8].try_into().expect("8 bytes");
        let n = if little { i64::from_le_bytes(b) } else { i64::from_be_bytes(b) };
        c[at..at + 8].copy_from_slice(&n.to_ne_bytes());
    }
    c
}

/// The structure as the C client gave it back, as the program declares it.
pub fn from_c(layout: &Layout, c: &[u8], end: usize, orders: &Orders) -> Vec<u8> {
    let mut cobol = c[..end].to_vec();
    for (&at, &little) in layout.longs.iter().filter(|&&at| at + 4 <= end).zip(&orders.longs) {
        write_long(&mut cobol, at, i32::from_ne_bytes(c[at..at + 4].try_into().expect("4 bytes")), little);
    }
    for (&at, &little) in layout.longs64.iter().filter(|&&at| at + 8 <= end).zip(&orders.longs64) {
        let n = i64::from_ne_bytes(c[at..at + 8].try_into().expect("8 bytes"));
        cobol[at..at + 8].copy_from_slice(&if little { n.to_le_bytes() } else { n.to_be_bytes() });
    }
    cobol
}

/// Whether an Encoding is made of one constant of each kind (IBM MQ 9.4 q103990_): integer 0, 1
/// or 2 (MQENC_INTEGER_MASK 15), decimal 0, 16 or 32 (240), float 0, 256, 512, 768 or 1024 (3840),
/// and nothing in the reserved bits (q091390_, q103950_).
pub fn is_encoding(encoding: i32) -> bool {
    let reserved = encoding & !0xFFF;
    let integer = encoding & 15;
    let decimal = encoding & 240;
    let float = encoding & 3840;
    reserved == 0 && integer <= 2 && matches!(decimal, 0 | 16 | 32) && matches!(float, 0 | 256 | 512 | 768 | 1024)
}

/// The Encoding of an MQMD which a program puts: refused if it is no encoding. The copybooks
/// which come with Cobaltite give MQENC-NATIVE no value, as IBM MQ 9.4 q091390_ gives none for
/// Micro Focus COBOL on Linux or AIX (only 17 for Micro Focus COBOL on Windows).
fn check_encoding(c: &[u8], what: &str) -> Result<(), String> {
    let encoding = i32::from_ne_bytes(c[24..28].try_into().expect("4 bytes"));
    if is_encoding(encoding) {
        return Ok(());
    }
    Err(format!(
        "not supported: MQMD-ENCODING {encoding} in {what} is no encoding: one constant of each kind added up (IBM MQ 9.4 q103990_, q091390_); \
         IBM MQ 9.4 q091390_ gives MQENC_NATIVE no value for Micro Focus COBOL on Linux or AIX, so the copybooks of Cobaltite give MQENC-NATIVE none"
    ))
}

/// The CodedCharSetId of an MQMD (offset 28, IBM MQ 9.4 q097390_) which a program puts, or with
/// which it asks MQGET to convert: refused if it is not a CCSID but MQCCSI_Q_MGR (0, the initial
/// value) or another special value (MQCCSI_EMBEDDED -1, MQCCSI_INHERIT -2, MQCCSI_APPL -3,
/// MQCCSI_AS_PUBLISHED -4). With them the C client takes a CCSID of its own, from its environment;
/// the page which says how was not reachable (docs/evidence/cics-mq.md, "IBM MQ: the CCSID of the C
/// client"), and the program's characters, in the encoding of its source, could be labelled with
/// another CCSID without anything telling it.
fn check_ccsid(c: &[u8], what: &str) -> Result<(), String> {
    let ccsid = i32::from_ne_bytes(c[28..32].try_into().expect("4 bytes"));
    if ccsid > 0 {
        return Ok(());
    }
    Err(format!(
        "not supported: MQMD-CODEDCHARSETID {ccsid} in {what} is no CCSID but MQCCSI_Q_MGR or another special value (IBM MQ 9.4 q097390_): the C client would take \
         a CCSID from its environment, which no page read says how, and could label the characters of the program, in the encoding of its source, with another one; \
         set MQMD-CODEDCHARSETID to the CCSID of the data"
    ))
}

// -- executing a call --------------------------------------------------------

/// Makes a call of the MQI with `client`. The arguments are checked first; if one is refused,
/// the call is not made.
pub fn execute(name: &str, arguments: &mut dyn Arguments, client: &mut dyn Client) -> Result<(), String> {
    let call = call(name).ok_or_else(|| format!("{name} is no call of the MQI"))?;
    if let Some(text) = refused_before(call, arguments.count()) {
        return Err(text);
    }
    if let Some(i) = (0..call.parameters).find(|&i| arguments.is_omitted(i)) {
        return Err(format!("CALL '{}': argument {} is omitted, but {} gives every parameter of the call", call.name, i + 1, call.page));
    }
    let a = arguments;
    // The parameters of type MQLONG, MQHCONN and MQHOBJ, PIC S9(9) BINARY in the COBOL
    // declarations of the pages: each is checked to be one before the call is made, the outputs
    // too, so that a call is not made whose results could not be given back.
    let mqlongs: &[usize] = match call.name {
        "MQCONN" => &[1, 2, 3],
        "MQCONNX" => &[2, 3, 4],
        "MQDISC" | "MQCMIT" | "MQBACK" => &[0, 1, 2],
        "MQOPEN" => &[0, 2, 3, 4, 5],
        "MQCLOSE" => &[0, 1, 2, 3, 4],
        "MQPUT" => &[0, 1, 4, 6, 7],
        "MQPUT1" => &[0, 4, 6, 7],
        "MQGET" => &[0, 1, 4, 6, 7, 8],
        "MQINQ" | "MQSET" => &[0, 1, 2, 4, 6, 8, 9],
        _ => &[],
    };
    for &i in mqlongs {
        a.is_long(i).map_err(|e| format!("CALL '{}': {e} ({})", call.name, call.page))?;
    }
    let set = |a: &mut dyn Arguments, i: usize, n: i32| -> Result<(), String> { a.set_long(i, n).map_err(|e| format!("CALL '{}': {e} ({})", call.name, call.page)) };
    // One which is input and output, and which the client left as it was, keeps its marks too.
    let again = |a: &mut dyn Arguments, i: usize, was: i32, now: i32| if was == now { Ok(()) } else { set(a, i, now) };
    // How many bytes of argument `i` the length for it names.
    let length_in = |a: &dyn Arguments, length: i32, i: usize| -> Result<usize, String> {
        let size = a.size(i)?;
        usize::try_from(length).ok().filter(|&n| n <= size).ok_or_else(|| {
            format!("CALL '{}': BufferLength {length} is more than the {size} bytes of {}, or negative ({})", call.name, a.name(i), call.page)
        })
    };
    let mut used = Used { call: call.name, ..Used::default() };
    let codes = |a: &mut dyn Arguments, (cc, rc): Codes, at: usize| -> Result<(), String> {
        set(a, at, cc)?;
        set(a, at + 1, rc)
    };
    match call.name {
        // MQCONN (q101760_): QMgrName input, Hconn output. MQCONNX (q101770_): ConnectOpts
        // input/output in between.
        "MQCONN" | "MQCONNX" => {
            let size = a.size(0)?;
            if size < 48 {
                return Err(format!("CALL '{}': QMgrName {} has {size} bytes, not the 48 of MQ_Q_MGR_NAME_LENGTH ({})", call.name, a.name(0), call.page));
            }
            let name: [u8; 48] = a.bytes_at(0, 0, 48, &a.name(0))?.try_into().expect("48 bytes");
            let options = match call.name {
                "MQCONNX" => connect_options(a, 1)?,
                _ => 0,
            };
            let (hconn, done) = client.connect(&name, options);
            let at = if call.name == "MQCONNX" { 2 } else { 1 };
            // "The Hconn value is undefined" after MQCC_FAILED (p. 638, 641, 643), so nothing is put.
            match done.0 {
                FAILED => a.set_not_known(at, &format!("CALL '{}', which failed: IBM MQ calls Hconn undefined then", call.name))?,
                _ => set(a, at, hconn)?,
            }
            codes(a, done, at + 1)
        }
        // MQDISC (q101800_): Hconn input/output.
        "MQDISC" => {
            let was = a.long(0)?;
            let (hconn, done) = client.disconnect(was);
            again(a, 0, was, hconn)?;
            codes(a, done, 1)
        }
        // MQOPEN (q101870_): Hconn, ObjDesc input/output, Options, Hobj output.
        "MQOPEN" => {
            let hconn = a.long(0)?;
            let options = a.long(2)?;
            used.open = options;
            let mut od = structure(a, 1, &MQOD, &mut used)?;
            let mut hobj = FILLER_LONG;
            let done = client.open(hconn, &mut od.c, options, &mut hobj);
            put_back(a, 1, &MQOD, &od)?;
            // "Other parameters are unchanged" after a failure (p. 846).
            if hobj != FILLER_LONG {
                set(a, 3, hobj)?;
            }
            codes(a, done, 4)
        }
        // MQCLOSE (q101740_): Hconn, Hobj input/output, Options.
        "MQCLOSE" => {
            let (hconn, hobj, options) = (a.long(0)?, a.long(1)?, a.long(2)?);
            let (now, done) = client.close(hconn, hobj, options);
            again(a, 1, hobj, now)?;
            codes(a, done, 3)
        }
        // MQPUT (q101880_): Hconn, Hobj, MsgDesc and PutMsgOpts input/output, BufferLength,
        // Buffer input. MQPUT1 (q101890_): ObjDesc input/output in place of Hobj.
        "MQPUT" | "MQPUT1" => {
            let hconn = a.long(0)?;
            let hobj = if call.name == "MQPUT" { a.long(1)? } else { 0 };
            // The options first: they tell which fields of the others are used.
            let mut pmo = structure(a, 3, &MQPMO, &mut used)?;
            let mut object = match call.name {
                "MQPUT1" => Some(structure(a, 1, &MQOD, &mut used)?),
                _ => None,
            };
            let mut md = structure(a, 2, &MQMD, &mut used)?;
            check_encoding(&md.c, &format!("{} of CALL '{}'", a.name(2), call.name))?;
            check_ccsid(&md.c, &format!("{} of CALL '{}'", a.name(2), call.name))?;
            let length = length_in(a, a.long(4)?, 5)?;
            let data = a.bytes_at(5, 0, length, &a.name(5))?;
            let done = match &mut object {
                Some(od) => client.put1(hconn, &mut od.c, &mut md.c, &mut pmo.c, &data),
                None => client.put(hconn, hobj, &mut md.c, &mut pmo.c, &data),
            };
            if let Some(od) = &object {
                put_back(a, 1, &MQOD, od)?;
            }
            put_back(a, 2, &MQMD, &md)?;
            put_back(a, 3, &MQPMO, &pmo)?;
            codes(a, done, 6)
        }
        // MQGET (q101830_): Hconn, Hobj, MsgDesc and GetMsgOpts input/output, BufferLength input,
        // Buffer and DataLength output. Only the bytes of the message are put into Buffer.
        "MQGET" => {
            let (hconn, hobj) = (a.long(0)?, a.long(1)?);
            let mut gmo = structure(a, 3, &MQGMO, &mut used)?;
            // MQGMO_UNLOCK (1024): "The MsgDesc, BufferLength, Buffer, and DataLength parameters are not checked or altered" (p. 344).
            if used.options & 1024 != 0 {
                let mut md = vec![0; C_SIZE];
                md[..4].copy_from_slice(b"MD  ");
                md[4..8].copy_from_slice(&1i32.to_ne_bytes());
                let done = client.get(hconn, hobj, &mut md, &mut gmo.c, &mut [], &mut FILLER_LONG.clone());
                put_back(a, 3, &MQGMO, &gmo)?;
                return codes(a, done, 7);
            }
            let mut md = structure(a, 2, &MQMD, &mut used)?;
            // MQGMO_CONVERT (16384) converts to the CodedCharSetId of MsgDesc.
            if used.options & 16384 != 0 {
                check_ccsid(&md.c, &format!("{} of CALL 'MQGET' with MQGMO_CONVERT", a.name(2)))?;
            }
            if gmo.end >= 112 && i64::from_ne_bytes(gmo.c[104..112].try_into().expect("8 bytes")) != 0 {
                return Err(format!("not supported: MQGMO-MSGHANDLE of CALL 'MQGET' is not MQHM_NONE: message handles are not made by the mode \"ibm-mq\" ({})", MQGMO.page));
            }
            let mut data = vec![0; length_in(a, a.long(4)?, 5)?];
            let mut got = FILLER_LONG;
            let done = client.get(hconn, hobj, &mut md.c, &mut gmo.c, &mut data, &mut got);
            put_back(a, 2, &MQMD, &md)?;
            put_back(a, 3, &MQGMO, &gmo)?;
            // Not written, as after a failure (p. 846): the item keeps what it has, and Buffer gets nothing.
            if got != FILLER_LONG {
                let Ok(returned) = usize::try_from(got) else {
                    return Err(format!("CALL 'MQGET': the C client gave DataLength {got}, which is negative ({})", call.page));
                };
                a.set_bytes(5, 0, &data[..returned.min(data.len())])?;
                set(a, 6, got)?;
            }
            codes(a, done, 7)
        }
        // MQCMIT (q101750_) and MQBACK (q101690_): Hconn input.
        "MQCMIT" => {
            let done = client.commit(a.long(0)?);
            codes(a, done, 1)
        }
        "MQBACK" => {
            let done = client.back_out(a.long(0)?);
            codes(a, done, 1)
        }
        // MQINQ (q101840_) and MQSET (q101900_): Hconn, Hobj, SelectorCount, Selectors,
        // IntAttrCount, IntAttrs, CharAttrLength, CharAttrs; IntAttrs and CharAttrs output of MQINQ
        // and input of MQSET. The arrays are of PIC S9(9) BINARY.
        "MQINQ" | "MQSET" => {
            let (hconn, hobj) = (a.long(0)?, a.long(1)?);
            let count = count_in(a, a.long(2)?, 3, call)?;
            let orders = orders_of(a, count, 3, call)?;
            let selectors = longs(&a.bytes_at(3, 0, 4 * count, &a.name(3))?, &orders);
            let int_count = a.long(4)?;
            let char_length = length_in(a, a.long(6)?, 7)?;
            let int_count = count_in(a, int_count, 5, call)?;
            let orders = orders_of(a, int_count, 5, call)?;
            if call.name == "MQSET" {
                // With a SelectorCount of 0 neither is referred to (p. 745, 746).
                let (integers, chars) = match count {
                    0 => (vec![0; int_count], vec![0; char_length]),
                    _ => (longs(&a.bytes_at(5, 0, 4 * int_count, &a.name(5))?, &orders), a.bytes_at(7, 0, char_length, &a.name(7))?),
                };
                return codes(a, client.set(hconn, hobj, &selectors, &integers, &chars), 8);
            }
            let known = (0..int_count).map(|k| a.known_at(5, 4 * k, 4)).collect::<Result<Vec<_>, _>>()?;
            let mut integers: Vec<i32> = known.iter().zip(&orders).map(|(b, &little)| b.as_ref().map_or(FILLER_LONG, |b| read_long(b, 0, little))).collect();
            // The values are put one after the other from the start (p. 689), so what is written ends at the last byte which is not x"FF". No
            // character of UTF-8, Shift_JIS or EUC has that byte, and a value is filled up with spaces.
            let chars_before = a.known_at(7, 0, char_length)?;
            let mut chars = chars_before.clone().unwrap_or_else(|| vec![0xFF; char_length]);
            let done = client.inquire(hconn, hobj, &selectors, &mut integers, &mut chars);
            for (k, (&n, &little)) in integers.iter().zip(&orders).enumerate() {
                // "The excess elements are unchanged" (p. 689).
                if known[k].is_some() || n != FILLER_LONG {
                    let mut bytes = [0; 4];
                    write_long(&mut bytes, 0, n, little);
                    a.set_bytes(5, 4 * k, &bytes)?;
                }
            }
            let written = match chars_before {
                Some(_) => chars.len(),
                None => chars.iter().rposition(|b| *b != 0xFF).map_or(0, |last| last + 1),
            };
            a.set_bytes(7, 0, &chars[..written])?;
            codes(a, done, 8)
        }
        _ => unreachable!("every call which is not refused is made"),
    }
}

/// MQCC_FAILED.
const FAILED: i32 = 2;

/// How many integers of the array in argument `i` the count for it names.
fn count_in(a: &dyn Arguments, count: i32, i: usize, call: &MqCall) -> Result<usize, String> {
    let has = a.size(i)? / 4;
    usize::try_from(count).ok().filter(|&n| n <= has).ok_or_else(|| {
        format!("CALL '{}': the count {count} is more than the {has} integers of {}, or negative ({})", call.name, a.name(i), call.page)
    })
}

/// How the program declares each of them (BINARY or COMP-5).
fn orders_of(a: &dyn Arguments, count: usize, i: usize, call: &MqCall) -> Result<Vec<bool>, String> {
    (0..count).map(|k| a.is_little(i, 4 * k, 4)).collect::<Result<Vec<_>, _>>().map_err(|e| format!("CALL '{}': {e} ({})", call.name, call.page))
}

/// The integers in these bytes.
fn longs(bytes: &[u8], orders: &[bool]) -> Vec<i32> {
    orders.iter().enumerate().map(|(k, &little)| read_long(bytes, 4 * k, little)).collect()
}

/// The Options of the MQCNO of CALL 'MQCONNX', which the mode takes in version 1 only (IBM MQ 9.4
/// q095410_): StrucId, Version and Options, no pointer.
fn connect_options(a: &dyn Arguments, i: usize) -> Result<i32, String> {
    let page = "IBM MQ 9.4 q095410_";
    let (size, what) = (a.size(i)?, a.name(i));
    if size < 12 {
        return Err(format!("{what} of CALL 'MQCONNX' has {size} bytes, too few for MQCNO version 1 ({page})"));
    }
    let long = |name: &str, at: usize, little: bool| a.bytes_at(i, at, 4, &format!("{name} of {what}")).map(|b| read_long(&b, 0, little));
    let declared = |at: usize| a.is_little(i, at, 4).map_err(|e| format!("{what} of CALL 'MQCONNX': {e} ({page})"));
    match long("Version", 4, declared(4)?)? {
        1 => long("Options", 8, declared(8)?),
        v @ 2..=5 => Err(format!(
            "not supported: MQCNO version {v} in {what} of CALL 'MQCONNX' ({page}): the mode \"ibm-mq\" takes version 1 only, as versions 2 to 5 have pointers \
             (ClientConnPtr, SSLConfigPtr, SecurityParmsPtr); the MQCSP of SecurityParmsPtr has no COBOL declaration past Reserved2, PIC X(4) where C has MQBYTE8 \
             (IBM MQ 9.4 q095610_, q095615_)"
        )),
        v @ 6..=8 => Err(format!(
            "not supported: MQCNO version {v} in {what} of CALL 'MQCONNX' ({page}): the COBOL declaration on the page has no PIC for the fields of versions 6 to 8, \
             and lists CCDTURLPTR before CCDTURLOFFSET where C has CCDTUrlOffset first"
        )),
        v => Err(format!("not supported: MQCNO version {v} in {what} of CALL 'MQCONNX' ({page}): the page has versions 1 to 8")),
    }
}

// -- the client --------------------------------------------------------------

/// The C client of IBM MQ, as the mode "ibm-mq" uses it: loaded before the program runs, so that
/// a run which cannot have it does not start.
pub fn open_client(mq: &Mq) -> Result<Box<dyn Client>, String> {
    match mq.mode {
        Mode::IbmMq => library::open(),
    }
}

#[cfg(not(all(feature = "mq", target_os = "linux")))]
mod library {
    pub(super) fn open() -> Result<Box<dyn super::Client>, String> {
        Err("not supported: the mode \"ibm-mq\" of [mq] needs cobaltite built with the feature mq, on Linux, with the C client of IBM MQ (communication.md, \"IBM MQ: the mode \\\"ibm-mq\\\"\")".into())
    }
}

#[cfg(all(feature = "mq", target_os = "linux"))]
mod library {
    //! The C client, `libmqic_r.so`, found as the dynamic linker finds a library (LD_LIBRARY_PATH:
    //! for the redistributable client `<its folder>/lib64`). The functions are those of the C
    //! invocation of each call: handles and lengths by value, the rest by address.

    use std::ffi::{c_char, c_int, c_void, CStr};

    use super::{Client, Codes};

    extern "C" {
        fn dlopen(file: *const c_char, mode: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
        fn dlerror() -> *mut c_char;
    }
    const RTLD_NOW: c_int = 2;

    type L = i32;
    type Connx = unsafe extern "C" fn(*mut c_char, *mut c_void, *mut L, *mut L, *mut L);
    type Disc = unsafe extern "C" fn(*mut L, *mut L, *mut L);
    type Open = unsafe extern "C" fn(L, *mut c_void, L, *mut L, *mut L, *mut L);
    type Close = unsafe extern "C" fn(L, *mut L, L, *mut L, *mut L);
    type Put = unsafe extern "C" fn(L, L, *mut c_void, *mut c_void, L, *mut c_void, *mut L, *mut L);
    type Put1 = unsafe extern "C" fn(L, *mut c_void, *mut c_void, *mut c_void, L, *mut c_void, *mut L, *mut L);
    type Get = unsafe extern "C" fn(L, L, *mut c_void, *mut c_void, L, *mut c_void, *mut L, *mut L, *mut L);
    type Unit = unsafe extern "C" fn(L, *mut L, *mut L);
    type Inq = unsafe extern "C" fn(L, L, L, *mut L, L, *mut L, L, *mut c_char, *mut L, *mut L);

    pub(super) struct Library {
        connx: Connx,
        disc: Disc,
        open: Open,
        close: Close,
        put: Put,
        put1: Put1,
        get: Get,
        cmit: Unit,
        back: Unit,
        inq: Inq,
        set: Inq,
        /// COBALTITE_MQ_USER and COBALTITE_MQ_PASSWORD.
        credentials: Option<(Vec<u8>, Vec<u8>)>,
    }

    fn last_error() -> String {
        // SAFETY: dlerror gives a text of the C library or null.
        let e = unsafe { dlerror() };
        if e.is_null() {
            return "no reason given".into();
        }
        // SAFETY: not null, a text which ends with a zero.
        unsafe { CStr::from_ptr(e) }.to_string_lossy().into_owned()
    }

    pub(super) fn open() -> Result<Box<dyn Client>, String> {
        let user = std::env::var("COBALTITE_MQ_USER").ok().filter(|s| !s.is_empty());
        let password = std::env::var("COBALTITE_MQ_PASSWORD").ok().filter(|s| !s.is_empty());
        let credentials = match (user, password) {
            (Some(u), Some(p)) => Some((u.into_bytes(), p.into_bytes())),
            (None, None) => None,
            _ => return Err("the mode \"ibm-mq\" of [mq] takes COBALTITE_MQ_USER and COBALTITE_MQ_PASSWORD together, but only one is set".into()),
        };
        // SAFETY: a text which ends with a zero; the library stays loaded for the rest of the process.
        let handle = unsafe { dlopen(c"libmqic_r.so".as_ptr(), RTLD_NOW) };
        if handle.is_null() {
            return Err(format!(
                "the mode \"ibm-mq\" of [mq] needs the C client of IBM MQ, libmqic_r.so, which could not be loaded: {}; set LD_LIBRARY_PATH to its lib64 folder (tools/mq-qm.sh)",
                last_error()
            ));
        }
        let symbol = |name: &CStr| -> Result<*mut c_void, String> {
            // SAFETY: a loaded library and a text which ends with a zero.
            let f = unsafe { dlsym(handle, name.as_ptr()) };
            if f.is_null() {
                return Err(format!("libmqic_r.so has no {}: {}", name.to_string_lossy(), last_error()));
            }
            Ok(f)
        };
        // SAFETY: each function has the C invocation of its call.
        unsafe {
            Ok(Box::new(Library {
                connx: std::mem::transmute::<*mut c_void, Connx>(symbol(c"MQCONNX")?),
                disc: std::mem::transmute::<*mut c_void, Disc>(symbol(c"MQDISC")?),
                open: std::mem::transmute::<*mut c_void, Open>(symbol(c"MQOPEN")?),
                close: std::mem::transmute::<*mut c_void, Close>(symbol(c"MQCLOSE")?),
                put: std::mem::transmute::<*mut c_void, Put>(symbol(c"MQPUT")?),
                put1: std::mem::transmute::<*mut c_void, Put1>(symbol(c"MQPUT1")?),
                get: std::mem::transmute::<*mut c_void, Get>(symbol(c"MQGET")?),
                cmit: std::mem::transmute::<*mut c_void, Unit>(symbol(c"MQCMIT")?),
                back: std::mem::transmute::<*mut c_void, Unit>(symbol(c"MQBACK")?),
                inq: std::mem::transmute::<*mut c_void, Inq>(symbol(c"MQINQ")?),
                set: std::mem::transmute::<*mut c_void, Inq>(symbol(c"MQSET")?),
                credentials,
            }))
        }
    }

    fn put_long(c: &mut [u8], at: usize, n: i32) {
        c[at..at + 4].copy_from_slice(&n.to_ne_bytes());
    }

    fn put_pointer(c: &mut [u8], at: usize, p: *const u8) {
        c[at..at + std::mem::size_of::<usize>()].copy_from_slice(&(p as usize).to_ne_bytes());
    }

    impl Client for Library {
        /// MQCNO (IBM MQ 9.4 q095410_) as C declares it on a 64-bit machine: version 1 is StrucId,
        /// Version, Options; version 5 adds ClientConnOffset (12), ClientConnPtr (16), ConnTag
        /// (24, 128 bytes), SSLConfigPtr (152), SSLConfigOffset (160), ConnectionId (164, 24
        /// bytes), SecurityParmsOffset (188) and SecurityParmsPtr (192). MQCSP version 1 (IBM MQ
        /// 9.4 q095610_, q095615_) as C declares it: StrucId, Version, AuthenticationType,
        /// Reserved1 (12), CSPUserIdPtr (16), CSPUserIdOffset (24), CSPUserIdLength (28), Reserved2
        /// MQBYTE8 (32), CSPPasswordPtr (40), CSPPasswordOffset (48), CSPPasswordLength (52).
        fn connect(&mut self, queue_manager: &[u8; 48], options: i32) -> (i32, Codes) {
            let mut cno = vec![0u8; 512];
            cno[..4].copy_from_slice(b"CNO ");
            put_long(&mut cno, 8, options);
            let mut csp = vec![0u8; 512];
            match &self.credentials {
                Some((user, password)) => {
                    put_long(&mut cno, 4, 5);
                    csp[..4].copy_from_slice(b"CSP ");
                    put_long(&mut csp, 4, 1);
                    // MQCSP_AUTH_USER_ID_AND_PWD
                    put_long(&mut csp, 8, 1);
                    put_pointer(&mut csp, 16, user.as_ptr());
                    put_long(&mut csp, 28, user.len() as i32);
                    put_pointer(&mut csp, 40, password.as_ptr());
                    put_long(&mut csp, 52, password.len() as i32);
                    put_pointer(&mut cno, 192, csp.as_ptr());
                }
                None => put_long(&mut cno, 4, 1),
            }
            let mut name = *queue_manager;
            let (mut hconn, mut cc, mut rc) = (0, 0, 0);
            // SAFETY: the structures outlive the call, and are larger than C declares them.
            unsafe { (self.connx)(name.as_mut_ptr().cast(), cno.as_mut_ptr().cast(), &mut hconn, &mut cc, &mut rc) };
            (hconn, (cc, rc))
        }

        fn disconnect(&mut self, hconn: i32) -> (i32, Codes) {
            let (mut h, mut cc, mut rc) = (hconn, 0, 0);
            // SAFETY: addresses of integers.
            unsafe { (self.disc)(&mut h, &mut cc, &mut rc) };
            (h, (cc, rc))
        }

        fn open(&mut self, hconn: i32, object: &mut [u8], options: i32, hobj: &mut i32) -> Codes {
            let (mut cc, mut rc) = (0, 0);
            // SAFETY: the structure has the C size of version 1 and more.
            unsafe { (self.open)(hconn, object.as_mut_ptr().cast(), options, hobj, &mut cc, &mut rc) };
            (cc, rc)
        }

        fn close(&mut self, hconn: i32, hobj: i32, options: i32) -> (i32, Codes) {
            let (mut h, mut cc, mut rc) = (hobj, 0, 0);
            // SAFETY: addresses of integers.
            unsafe { (self.close)(hconn, &mut h, options, &mut cc, &mut rc) };
            (h, (cc, rc))
        }

        fn put(&mut self, hconn: i32, hobj: i32, message: &mut [u8], options: &mut [u8], buffer: &[u8]) -> Codes {
            let (mut cc, mut rc) = (0, 0);
            let mut data = buffer.to_vec();
            // SAFETY: the structures have the C size of their versions and more; the buffer has its length.
            unsafe { (self.put)(hconn, hobj, message.as_mut_ptr().cast(), options.as_mut_ptr().cast(), data.len() as i32, data.as_mut_ptr().cast(), &mut cc, &mut rc) };
            (cc, rc)
        }

        fn put1(&mut self, hconn: i32, object: &mut [u8], message: &mut [u8], options: &mut [u8], buffer: &[u8]) -> Codes {
            let (mut cc, mut rc) = (0, 0);
            let mut data = buffer.to_vec();
            // SAFETY: as for put.
            unsafe { (self.put1)(hconn, object.as_mut_ptr().cast(), message.as_mut_ptr().cast(), options.as_mut_ptr().cast(), data.len() as i32, data.as_mut_ptr().cast(), &mut cc, &mut rc) };
            (cc, rc)
        }

        fn get(&mut self, hconn: i32, hobj: i32, message: &mut [u8], options: &mut [u8], buffer: &mut [u8], data_length: &mut i32) -> Codes {
            let (mut cc, mut rc) = (0, 0);
            // SAFETY: as for put; the buffer has room for its length.
            unsafe { (self.get)(hconn, hobj, message.as_mut_ptr().cast(), options.as_mut_ptr().cast(), buffer.len() as i32, buffer.as_mut_ptr().cast(), data_length, &mut cc, &mut rc) };
            (cc, rc)
        }

        fn commit(&mut self, hconn: i32) -> Codes {
            let (mut cc, mut rc) = (0, 0);
            // SAFETY: addresses of integers.
            unsafe { (self.cmit)(hconn, &mut cc, &mut rc) };
            (cc, rc)
        }

        fn back_out(&mut self, hconn: i32) -> Codes {
            let (mut cc, mut rc) = (0, 0);
            // SAFETY: addresses of integers.
            unsafe { (self.back)(hconn, &mut cc, &mut rc) };
            (cc, rc)
        }

        fn inquire(&mut self, hconn: i32, hobj: i32, selectors: &[i32], integers: &mut [i32], characters: &mut [u8]) -> Codes {
            let (mut cc, mut rc) = (0, 0);
            let mut s = selectors.to_vec();
            // SAFETY: each array has the length passed with it.
            unsafe {
                (self.inq)(hconn, hobj, s.len() as i32, s.as_mut_ptr(), integers.len() as i32, integers.as_mut_ptr(), characters.len() as i32, characters.as_mut_ptr().cast(), &mut cc, &mut rc)
            };
            (cc, rc)
        }

        fn set(&mut self, hconn: i32, hobj: i32, selectors: &[i32], integers: &[i32], characters: &[u8]) -> Codes {
            let (mut cc, mut rc) = (0, 0);
            let (mut s, mut i, mut c) = (selectors.to_vec(), integers.to_vec(), characters.to_vec());
            // SAFETY: as for inquire.
            unsafe { (self.set)(hconn, hobj, s.len() as i32, s.as_mut_ptr(), i.len() as i32, i.as_mut_ptr(), c.len() as i32, c.as_mut_ptr().cast(), &mut cc, &mut rc) };
            (cc, rc)
        }
    }
}
