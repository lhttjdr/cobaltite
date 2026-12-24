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
    /// How many arguments the COBOL invocation has; 0 where the page was not read for them.
    pub parameters: usize,
    /// Why the mode refuses it, if it does.
    pub refused: Option<&'static str>,
}

const NOT_YET: &str = "the mode \"ibm-mq\" does not make this call yet";

/// The calls of the MQI: those of `cobaltite_graph::mq::CALLS` with as many parameters, and the
/// seven whose pages T0149 read without the COBOL details (docs/evidence/cics-mq.md, "IBM MQ: the pages
/// of the MQI calls").
pub const CALLS: [MqCall; 25] = [
    MqCall { name: "MQBACK", page: "IBM MQ 9.4 q101690_", parameters: 3, refused: None },
    MqCall { name: "MQBEGIN", page: "IBM MQ 9.4 q101700_", parameters: 4, refused: Some(NOT_YET) },
    MqCall { name: "MQBUFMH", page: "IBM MQ 9.4 q101710_", parameters: 9, refused: Some("message handles are not made by the mode \"ibm-mq\"") },
    MqCall { name: "MQCB", page: "IBM MQ 9.4 q101720_", parameters: 8, refused: Some("a callback calls a program of the run from the C client, which the mode \"ibm-mq\" does not do; the page of MQCB_FUNCTION, q101730_, is not read") },
    MqCall { name: "MQCLOSE", page: "IBM MQ 9.4 q101740_", parameters: 5, refused: None },
    MqCall { name: "MQCMIT", page: "IBM MQ 9.4 q101750_", parameters: 3, refused: None },
    MqCall { name: "MQCONN", page: "IBM MQ 9.4 q101760_", parameters: 4, refused: None },
    MqCall { name: "MQCONNX", page: "IBM MQ 9.4 q101770_", parameters: 5, refused: None },
    MqCall { name: "MQCRTMH", page: "IBM MQ 9.4 q101780_", parameters: 5, refused: Some("message handles are not made by the mode \"ibm-mq\"") },
    MqCall { name: "MQCTL", page: "IBM MQ 9.4 q101790_", parameters: 0, refused: Some("its option structure MQCTLO is not read") },
    MqCall { name: "MQDISC", page: "IBM MQ 9.4 q101800_", parameters: 3, refused: None },
    MqCall { name: "MQDLTMH", page: "IBM MQ 9.4 q101810_", parameters: 0, refused: Some("message handles are not made by the mode \"ibm-mq\", and the page declares no HMSG") },
    MqCall { name: "MQDLTMP", page: "IBM MQ 9.4 q101820_", parameters: 0, refused: Some("message handles are not made by the mode \"ibm-mq\"; its option structure MQDMPO is not read") },
    MqCall { name: "MQGET", page: "IBM MQ 9.4 q101830_", parameters: 9, refused: None },
    MqCall { name: "MQINQ", page: "IBM MQ 9.4 q101840_", parameters: 10, refused: None },
    MqCall { name: "MQINQMP", page: "IBM MQ 9.4 q101850_", parameters: 0, refused: Some("message handles are not made by the mode \"ibm-mq\"; MQIMPO and MQPD are not read") },
    MqCall { name: "MQMHBUF", page: "IBM MQ 9.4 q101860_", parameters: 10, refused: Some("message handles are not made by the mode \"ibm-mq\"") },
    MqCall { name: "MQOPEN", page: "IBM MQ 9.4 q101870_", parameters: 6, refused: None },
    MqCall { name: "MQPUT", page: "IBM MQ 9.4 q101880_", parameters: 8, refused: None },
    MqCall { name: "MQPUT1", page: "IBM MQ 9.4 q101890_", parameters: 8, refused: None },
    MqCall { name: "MQSET", page: "IBM MQ 9.4 q101900_", parameters: 10, refused: None },
    MqCall { name: "MQSETMP", page: "IBM MQ 9.4 q101910_", parameters: 0, refused: Some("message handles are not made by the mode \"ibm-mq\"; MQSMPO and MQPD are not read") },
    MqCall { name: "MQSTAT", page: "IBM MQ 9.4 q101920_", parameters: 0, refused: Some("its structure MQSTS is not read") },
    MqCall {
        name: "MQSUB",
        page: "IBM MQ 9.4 q101930_",
        parameters: 6,
        refused: Some("the COBOL declaration of MQSD on IBM MQ 9.4 q100010_ cannot be used: it starts at MQSD-OBJECTSTRING-VSPTR, without StrucId to SubExpiry, and declares ResObjectString as PIC S9(9) BINARY where C has MQCHARV"),
    },
    MqCall { name: "MQSUBRQ", page: "IBM MQ 9.4 q101940_", parameters: 0, refused: Some("its option structure MQSRO is not read") },
];

/// The call of the MQI of this name, if it is one.
pub fn call(name: &str) -> Option<&'static MqCall> {
    let name = name.trim().to_ascii_uppercase();
    CALLS.iter().find(|c| c.name == name)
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

/// The arguments of a CALL, as the program has them.
pub trait Arguments {
    fn count(&self) -> usize;
    /// Whether it is OMITTED, or has no storage.
    fn is_omitted(&self, i: usize) -> bool;
    /// The MQLONG in an argument: an item of 4 bytes of binary, as the COBOL declarations of the
    /// pages have `PIC S9(9) BINARY` for it; the MQI reads the bytes, not a value by the picture.
    fn long(&self, i: usize) -> Result<i32, String>;
    /// Puts an MQLONG into an argument, as the MQI does: its 4 bytes, whatever the picture holds.
    fn set_long(&mut self, i: usize, value: i32) -> Result<(), String>;
    /// The bytes which the called program can use from the argument on.
    fn bytes(&self, i: usize) -> Result<Vec<u8>, String>;
    /// Puts bytes at `offset` of the argument.
    fn set_bytes(&mut self, i: usize, offset: usize, bytes: &[u8]) -> Result<(), String>;
    /// The name of the argument, for messages.
    fn name(&self, i: usize) -> String;
    /// Whether the binary item of `size` bytes which the program declares at `offset` of the
    /// argument has its least significant byte first (COMP-5 on a little-endian machine) or its
    /// most significant byte (BINARY); refused if no such item is declared there.
    fn is_little(&self, i: usize, offset: usize, size: usize) -> Result<bool, String>;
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
    fn open(&mut self, hconn: i32, object: &mut [u8], options: i32) -> (i32, Codes);
    fn close(&mut self, hconn: i32, hobj: i32, options: i32) -> (i32, Codes);
    fn put(&mut self, hconn: i32, hobj: i32, message: &mut [u8], options: &mut [u8], buffer: &[u8]) -> Codes;
    fn put1(&mut self, hconn: i32, object: &mut [u8], message: &mut [u8], options: &mut [u8], buffer: &[u8]) -> Codes;
    /// Gives DataLength.
    fn get(&mut self, hconn: i32, hobj: i32, message: &mut [u8], options: &mut [u8], buffer: &mut [u8]) -> (i32, Codes);
    fn commit(&mut self, hconn: i32) -> Codes;
    fn back_out(&mut self, hconn: i32) -> Codes;
    fn inquire(&mut self, hconn: i32, hobj: i32, selectors: &[i32], integers: &mut [i32], characters: &mut [u8]) -> Codes;
    fn set(&mut self, hconn: i32, hobj: i32, selectors: &[i32], integers: &[i32], characters: &[u8]) -> Codes;
}

// -- the structures ----------------------------------------------------------

/// How many bytes the C client gets for a structure: more than the longest version taken, the
/// rest zeros, which it does not read for a lower version.
const C_SIZE: usize = 512;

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
}

/// The version of a structure in the bytes of an argument, and where it ends; refused if it is
/// not taken, or if the argument is shorter. `little`: how the program declares Version.
pub fn version_of(layout: &Layout, cobol: &[u8], little: bool, what: &str) -> Result<(i32, usize), String> {
    if cobol.len() < 8 {
        return Err(format!("{what} has {} bytes, too few for {} ({})", cobol.len(), layout.name, layout.page));
    }
    let version = read_long(cobol, 4, little);
    let Some(&(_, end)) = layout.versions.iter().find(|(v, _)| *v == version) else {
        return Err(format!("not supported: {} version {version} in {what} ({}): {}", layout.name, layout.page, layout.other));
    };
    if cobol.len() < end {
        return Err(format!("{what} has {} bytes, but {} version {version} has {end} ({})", cobol.len(), layout.name, layout.page));
    }
    Ok((version, end))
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
        a.long(i).map_err(|e| format!("CALL '{}': {e} ({})", call.name, call.page))?;
    }
    let long = |a: &dyn Arguments, i: usize| -> Result<i32, String> { a.long(i).map_err(|e| format!("CALL '{}': {e} ({})", call.name, call.page)) };
    let set = |a: &mut dyn Arguments, i: usize, n: i32| -> Result<(), String> { a.set_long(i, n).map_err(|e| format!("CALL '{}': {e} ({})", call.name, call.page)) };
    let structure = |a: &dyn Arguments, i: usize, layout: &Layout| -> Result<(Vec<u8>, usize, Orders), String> {
        let what = format!("{} of CALL '{}'", a.name(i), call.name);
        let bytes = a.bytes(i)?;
        let in_page = |e: String| format!("{what}: {e} ({})", layout.page);
        let (_, end) = version_of(layout, &bytes, a.is_little(i, 4, 4).map_err(in_page)?, &what)?;
        let orders = Orders::of(layout, end, a, i).map_err(in_page)?;
        Ok((to_c(layout, &bytes, end, &orders), end, orders))
    };
    let buffer = |a: &dyn Arguments, length: i32, i: usize| -> Result<Vec<u8>, String> {
        let bytes = a.bytes(i)?;
        match usize::try_from(length) {
            Ok(n) if n <= bytes.len() => Ok(bytes[..n].to_vec()),
            _ => Err(format!("CALL '{}': BufferLength {length} is more than the {} bytes of {}, or negative ({})", call.name, bytes.len(), a.name(i), call.page)),
        }
    };
    let codes = |a: &mut dyn Arguments, (cc, rc): Codes, at: usize| -> Result<(), String> {
        set(a, at, cc)?;
        set(a, at + 1, rc)
    };
    match call.name {
        // MQCONN (q101760_): QMgrName input, Hconn output. MQCONNX (q101770_): ConnectOpts
        // input/output in between.
        "MQCONN" | "MQCONNX" => {
            let bytes = a.bytes(0)?;
            let name: [u8; 48] = bytes.get(..48).and_then(|b| b.try_into().ok()).ok_or_else(|| {
                format!("CALL '{}': QMgrName {} has {} bytes, not the 48 of MQ_Q_MGR_NAME_LENGTH ({})", call.name, a.name(0), bytes.len(), call.page)
            })?;
            let options = match call.name {
                "MQCONNX" => connect_options(a, 1)?,
                _ => 0,
            };
            let (hconn, done) = client.connect(&name, options);
            let at = if call.name == "MQCONNX" { 2 } else { 1 };
            set(a, at, hconn)?;
            codes(a, done, at + 1)
        }
        // MQDISC (q101800_): Hconn input/output.
        "MQDISC" => {
            let (hconn, done) = client.disconnect(long(a, 0)?);
            set(a, 0, hconn)?;
            codes(a, done, 1)
        }
        // MQOPEN (q101870_): Hconn, ObjDesc input/output, Options, Hobj output.
        "MQOPEN" => {
            let hconn = long(a, 0)?;
            let (mut od, end, od_orders) = structure(a, 1, &MQOD)?;
            let options = long(a, 2)?;
            let (hobj, done) = client.open(hconn, &mut od, options);
            a.set_bytes(1, 0, &from_c(&MQOD, &od, end, &od_orders))?;
            set(a, 3, hobj)?;
            codes(a, done, 4)
        }
        // MQCLOSE (q101740_): Hconn, Hobj input/output, Options.
        "MQCLOSE" => {
            let (hconn, hobj, options) = (long(a, 0)?, long(a, 1)?, long(a, 2)?);
            let (hobj, done) = client.close(hconn, hobj, options);
            set(a, 1, hobj)?;
            codes(a, done, 3)
        }
        // MQPUT (q101880_): Hconn, Hobj, MsgDesc and PutMsgOpts input/output, BufferLength,
        // Buffer input. MQPUT1 (q101890_): ObjDesc input/output in place of Hobj.
        "MQPUT" | "MQPUT1" => {
            let hconn = long(a, 0)?;
            let object = match call.name {
                "MQPUT1" => Some(structure(a, 1, &MQOD)?),
                _ => None,
            };
            let hobj = if object.is_none() { long(a, 1)? } else { 0 };
            let (mut md, md_end, md_orders) = structure(a, 2, &MQMD)?;
            check_encoding(&md, &format!("{} of CALL '{}'", a.name(2), call.name))?;
            check_ccsid(&md, &format!("{} of CALL '{}'", a.name(2), call.name))?;
            let (mut pmo, pmo_end, pmo_orders) = structure(a, 3, &MQPMO)?;
            let length = long(a, 4)?;
            let data = buffer(a, length, 5)?;
            let done = match object {
                Some((mut od, od_end, od_orders)) => {
                    let done = client.put1(hconn, &mut od, &mut md, &mut pmo, &data);
                    a.set_bytes(1, 0, &from_c(&MQOD, &od, od_end, &od_orders))?;
                    done
                }
                None => client.put(hconn, hobj, &mut md, &mut pmo, &data),
            };
            a.set_bytes(2, 0, &from_c(&MQMD, &md, md_end, &md_orders))?;
            a.set_bytes(3, 0, &from_c(&MQPMO, &pmo, pmo_end, &pmo_orders))?;
            codes(a, done, 6)
        }
        // MQGET (q101830_): Hconn, Hobj, MsgDesc and GetMsgOpts input/output, BufferLength input,
        // Buffer and DataLength output. Only the bytes of the message are put into Buffer.
        "MQGET" => {
            let (hconn, hobj) = (long(a, 0)?, long(a, 1)?);
            let (mut md, md_end, md_orders) = structure(a, 2, &MQMD)?;
            let (mut gmo, gmo_end, gmo_orders) = structure(a, 3, &MQGMO)?;
            // MQGMO_CONVERT (16384) converts to the CodedCharSetId of MsgDesc.
            if i32::from_ne_bytes(gmo[8..12].try_into().expect("4 bytes")) & 16384 != 0 {
                check_ccsid(&md, &format!("{} of CALL 'MQGET' with MQGMO_CONVERT", a.name(2)))?;
            }
            if gmo_end >= 112 && i64::from_ne_bytes(gmo[104..112].try_into().expect("8 bytes")) != 0 {
                return Err(format!("not supported: MQGMO-MSGHANDLE of CALL 'MQGET' is not MQHM_NONE: message handles are not made by the mode \"ibm-mq\" ({})", MQGMO.page));
            }
            let length = long(a, 4)?;
            let room = a.bytes(5)?.len();
            let n = usize::try_from(length).ok().filter(|&n| n <= room).ok_or_else(|| {
                format!("CALL 'MQGET': BufferLength {length} is more than the {room} bytes of {}, or negative ({})", a.name(5), call.page)
            })?;
            let mut data = vec![0; n];
            let (got, done) = client.get(hconn, hobj, &mut md, &mut gmo, &mut data);
            a.set_bytes(2, 0, &from_c(&MQMD, &md, md_end, &md_orders))?;
            a.set_bytes(3, 0, &from_c(&MQGMO, &gmo, gmo_end, &gmo_orders))?;
            let Ok(returned) = usize::try_from(got) else {
                return Err(format!("CALL 'MQGET': the C client gave DataLength {got}, which is negative ({})", call.page));
            };
            let returned = returned.min(n);
            a.set_bytes(5, 0, &data[..returned])?;
            set(a, 6, got)?;
            codes(a, done, 7)
        }
        // MQCMIT (q101750_) and MQBACK (q101690_): Hconn input.
        "MQCMIT" => {
            let done = client.commit(long(a, 0)?);
            codes(a, done, 1)
        }
        "MQBACK" => {
            let done = client.back_out(long(a, 0)?);
            codes(a, done, 1)
        }
        // MQINQ (q101840_) and MQSET (q101900_): Hconn, Hobj, SelectorCount, Selectors,
        // IntAttrCount, IntAttrs, CharAttrLength, CharAttrs; IntAttrs and CharAttrs output of MQINQ
        // and input of MQSET. The arrays are of PIC S9(9) BINARY.
        "MQINQ" | "MQSET" => {
            let (hconn, hobj) = (long(a, 0)?, long(a, 1)?);
            let (selectors, _) = longs(a, long(a, 2)?, 3, call)?;
            let int_count = long(a, 4)?;
            let char_length = long(a, 6)?;
            let chars = buffer(a, char_length, 7)?;
            if call.name == "MQSET" {
                let (integers, _) = longs(a, int_count, 5, call)?;
                return codes(a, client.set(hconn, hobj, &selectors, &integers, &chars), 8);
            }
            let (mut integers, orders) = longs(a, int_count, 5, call)?;
            let mut chars = chars;
            let done = client.inquire(hconn, hobj, &selectors, &mut integers, &mut chars);
            let mut bytes = vec![0; 4 * integers.len()];
            for (k, (&n, &little)) in integers.iter().zip(&orders).enumerate() {
                write_long(&mut bytes, 4 * k, n, little);
            }
            a.set_bytes(5, 0, &bytes)?;
            a.set_bytes(7, 0, &chars)?;
            codes(a, done, 8)
        }
        _ => unreachable!("every call which is not refused is made"),
    }
}

/// `count` integers of an array of MQLONG, each read as the program declares it (BINARY or
/// COMP-5), with how each is declared.
fn longs(a: &dyn Arguments, count: i32, i: usize, call: &MqCall) -> Result<(Vec<i32>, Vec<bool>), String> {
    let bytes = a.bytes(i)?;
    match usize::try_from(count) {
        Ok(n) if n * 4 <= bytes.len() => {
            let orders = (0..n).map(|k| a.is_little(i, 4 * k, 4)).collect::<Result<Vec<_>, _>>().map_err(|e| format!("CALL '{}': {e} ({})", call.name, call.page))?;
            Ok(((0..n).map(|k| read_long(&bytes, 4 * k, orders[k])).collect(), orders))
        }
        _ => Err(format!("CALL '{}': the count {count} is more than the {} integers of {}, or negative ({})", call.name, bytes.len() / 4, a.name(i), call.page)),
    }
}

/// The Options of the MQCNO of CALL 'MQCONNX', which the mode takes in version 1 only (IBM MQ 9.4
/// q095410_): StrucId, Version and Options, no pointer.
fn connect_options(a: &dyn Arguments, i: usize) -> Result<i32, String> {
    let page = "IBM MQ 9.4 q095410_";
    let (cobol, what) = (a.bytes(i)?, a.name(i));
    if cobol.len() < 12 {
        return Err(format!("{what} of CALL 'MQCONNX' has {} bytes, too few for MQCNO version 1 ({page})", cobol.len()));
    }
    let declared = |at: usize| a.is_little(i, at, 4).map_err(|e| format!("{what} of CALL 'MQCONNX': {e} ({page})"));
    match read_long(&cobol, 4, declared(4)?) {
        1 => Ok(read_long(&cobol, 8, declared(8)?)),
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

        fn open(&mut self, hconn: i32, object: &mut [u8], options: i32) -> (i32, Codes) {
            let (mut hobj, mut cc, mut rc) = (0, 0, 0);
            // SAFETY: the structure has the C size of version 1 and more.
            unsafe { (self.open)(hconn, object.as_mut_ptr().cast(), options, &mut hobj, &mut cc, &mut rc) };
            (hobj, (cc, rc))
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

        fn get(&mut self, hconn: i32, hobj: i32, message: &mut [u8], options: &mut [u8], buffer: &mut [u8]) -> (i32, Codes) {
            let (mut length, mut cc, mut rc) = (0, 0, 0);
            // SAFETY: as for put; the buffer has room for its length.
            unsafe { (self.get)(hconn, hobj, message.as_mut_ptr().cast(), options.as_mut_ptr().cast(), buffer.len() as i32, buffer.as_mut_ptr().cast(), &mut length, &mut cc, &mut rc) };
            (length, (cc, rc))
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
