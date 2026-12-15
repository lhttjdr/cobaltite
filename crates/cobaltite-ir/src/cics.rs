//! EXEC CICS. Each command is the end of a block, as it can call a program,
//! end this one, or go to a label of HANDLE CONDITION.
//!
//! What a command has is after "CICS API commands" in the documentation of
//! CICS Transaction Server for z/OS. All commands and options which are not
//! in [`COMMANDS`] are refused by their names.

use std::rc::Rc;

use cobaltite_core::data::Tag;
use cobaltite_core::trees::Tree;
use cobaltite_runtime::{Decimal, Kind, Number, Repr};
use cobaltite_semantics::{Definition, ItemId, Outcome, Section, Target};

use crate::lower::Lowerer;
use crate::operands::{binary, shape, Value};
use crate::statements::Context;
use crate::syntax::{error, position, text_of, unsupported, upper, Result};
use crate::*;

/// What a program has for CICS. Its EIB is the [`External`] `DFHEIBLK`.
#[derive(Clone, Debug)]
pub struct CicsArea {
    /// The first of its parameters is DFHCOMMAREA.
    pub has_commarea: bool,
    /// The fields of the EIB which it uses.
    pub uses: Vec<&'static str>,
}

#[derive(Clone, Debug)]
pub struct Cics {
    /// As it is written, without EXEC CICS, and with single spaces.
    pub text: String,
    pub command: CicsCommand,
    /// What EIBFN has after it.
    pub function: [u8; 2],
    /// In the order of the source. `FILE` is also there for DATASET, and
    /// `QUEUE` for QNAME.
    pub options: Vec<(&'static str, CicsValue)>,
    /// What these get.
    pub resp: Option<Place>,
    pub resp2: Option<Place>,
    /// RESP or NOHANDLE: it goes on whatever happened.
    pub handled: bool,
}

#[derive(Clone, Debug)]
pub enum CicsValue {
    None,
    /// A name, which has this length at most.
    Name(Operand, usize),
    /// Characters, which are used or set.
    Area(Argument),
    Number(Expression),
    /// What is set, whether it is a number or not.
    Target(Place),
    Label(BlockId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CicsCommand {
    Abend,
    Address,
    AskTime,
    Assign,
    Delay,
    Delete,
    DeleteContainer,
    DeleteTd,
    DeleteTs,
    Deq,
    EndBrowse,
    Enq,
    FormatTime,
    FreeMain,
    GetMain,
    HandleAbend,
    HandleAid,
    HandleCondition,
    IgnoreCondition,
    GetContainer,
    Link,
    MoveContainer,
    Pop,
    Push,
    PutContainer,
    Read,
    ReadNext,
    ReadPrevious,
    ReadTd,
    ReadTs,
    Receive,
    ReceiveMap,
    ResetBrowse,
    Retrieve,
    Return,
    Rewrite,
    Send,
    SendControl,
    SendMap,
    SendPage,
    SendText,
    Start,
    StartBrowse,
    SyncPoint,
    Unlock,
    Write,
    WriteTd,
    WriteTs,
    Xctl,
}

/// What the value of an option is.
#[derive(Clone, Copy, PartialEq)]
enum Want {
    /// It has none.
    Bare,
    /// A name, of this length at most.
    Named(usize),
    Bytes,
    Count,
    Out,
    /// These can also be without a value.
    OptBytes,
    OptCount,
    OptLabel,
    /// A pointer, or ADDRESS OF a record whose address can be set.
    Pointer,
}

use Want::*;

struct Form {
    /// The words it starts with. Those after the first one are options as
    /// well, and the first form which has all of its words is taken.
    words: &'static [&'static str],
    command: CicsCommand,
    function: [u8; 2],
    options: &'static [(&'static str, Want)],
    needs: &'static [&'static str],
}

macro_rules! form {
    ($words:expr, $command:ident, $function:expr, $options:expr, $needs:expr) => {
        Form { words: &$words, command: CicsCommand::$command, function: $function, options: &$options, needs: &$needs }
    };
}

const COMMANDS: &[Form] = &[
    form!(["ABEND"], Abend, [0x0e, 0x0c], [("ABCODE", Named(4)), ("CANCEL", Bare), ("NODUMP", Bare)], []),
    // Not ACEE, CWA, TCTUA and TWA, which nothing here describes.
    form!(["ADDRESS"], Address, [0x02, 0x02], [("COMMAREA", Pointer), ("EIB", Pointer)], []),
    form!(["ASKTIME"], AskTime, [0x10, 0x02], [("ABSTIME", Out)], []),
    form!(["ASSIGN"], Assign, [0x02, 0x08], [
        ("ABCODE", Out), ("ABDUMP", Out), ("ABPROGRAM", Out), ("APPLID", Out), ("CWALENG", Out), ("FACILITY", Out),
        ("INVOKINGPROG", Out), ("NETNAME", Out), ("OPCLASS", Out), ("OPID", Out), ("PROGRAM", Out), ("RETURNPROG", Out),
        ("SCRNHT", Out), ("SCRNWD", Out), ("STARTCODE", Out), ("SYSID", Out), ("TCTUALENG", Out), ("TWALENG", Out),
        ("USERID", Out), ("USERNAME", Out), ("CHANNEL", Out),
    ], []),
    form!(["DELAY"], Delay, [0x10, 0x04], [
        ("INTERVAL", Count), ("FOR", Bare), ("HOURS", Count), ("MINUTES", Count), ("SECONDS", Count), ("REQID", Named(8)),
    ], []),
    // Those of channels, not of BTS.
    form!(["DELETE", "CONTAINER"], DeleteContainer, [0x34, 0x12], [("CONTAINER", Named(16)), ("CHANNEL", Named(16))], []),
    form!(["DELETE"], Delete, [0x06, 0x08], [
        ("FILE", Named(8)), ("RIDFLD", Bytes), ("KEYLENGTH", Count), ("GENERIC", Bare), ("NUMREC", Out), ("RRN", Bare),
    ], ["FILE"]),
    form!(["DELETEQ", "TD"], DeleteTd, [0x08, 0x06], [("TD", Bare), ("QUEUE", Named(4))], ["QUEUE"]),
    form!(["DELETEQ"], DeleteTs, [0x0a, 0x06], [("TS", Bare), ("QUEUE", Named(16))], ["QUEUE"]),
    form!(["DEQ"], Deq, [0x12, 0x06], [("RESOURCE", Bytes), ("LENGTH", Count), ("UOW", Bare), ("TASK", Bare)], ["RESOURCE"]),
    form!(["ENDBR"], EndBrowse, [0x06, 0x12], [("FILE", Named(8)), ("REQID", Count)], ["FILE"]),
    form!(["ENQ"], Enq, [0x12, 0x04], [
        ("RESOURCE", Bytes), ("LENGTH", Count), ("UOW", Bare), ("TASK", Bare), ("NOSUSPEND", Bare),
    ], ["RESOURCE"]),
    form!(["FORMATTIME"], FormatTime, [0x4a, 0x04], [
        ("ABSTIME", Count), ("DATE", Out), ("DATEFORM", Out), ("DATESEP", OptBytes), ("DAYOFMONTH", Out),
        ("DAYOFWEEK", Out), ("DDMMYY", Out), ("DDMMYYYY", Out), ("FULLDATE", Out), ("MILLISECONDS", Out), ("MMDDYY", Out),
        ("MMDDYYYY", Out), ("MONTHOFYEAR", Out), ("TIME", Out), ("TIMESEP", OptBytes), ("YEAR", Out), ("YYDDD", Out),
        ("YYDDMM", Out), ("YYMMDD", Out), ("YYYYDDD", Out), ("YYYYDDMM", Out), ("YYYYMMDD", Out),
    ], ["ABSTIME"]),
    form!(["FREEMAIN"], FreeMain, [0x0c, 0x04], [("DATA", Bytes), ("DATAPOINTER", Pointer)], []),
    form!(["GETMAIN"], GetMain, [0x0c, 0x02], [
        ("SET", Pointer), ("FLENGTH", Count), ("LENGTH", Count), ("BELOW", Bare), ("INITIMG", Bytes), ("SHARED", Bare), ("NOSUSPEND", Bare),
        ("USERDATAKEY", Bare), ("CICSDATAKEY", Bare), ("EXECUTABLE", Bare),
    ], ["SET"]),
    form!(["HANDLE", "ABEND"], HandleAbend, [0x0e, 0x0e], [
        ("ABEND", Bare), ("LABEL", OptLabel), ("CANCEL", Bare), ("RESET", Bare),
    ], []),
    // The names of keys and conditions are looked for elsewhere.
    form!(["HANDLE", "AID"], HandleAid, [0x02, 0x06], [("AID", Bare)], []),
    form!(["HANDLE", "CONDITION"], HandleCondition, [0x02, 0x04], [("CONDITION", Bare)], []),
    form!(["IGNORE", "CONDITION"], IgnoreCondition, [0x02, 0x0a], [("CONDITION", Bare)], []),
    form!(["GET", "CONTAINER"], GetContainer, [0x34, 0x14], [
        ("CONTAINER", Named(16)), ("CHANNEL", Named(16)), ("INTO", Bytes), ("SET", Pointer), ("NODATA", Bare), ("FLENGTH", Count),
        ("BYTEOFFSET", Count),
    ], []),
    form!(["LINK"], Link, [0x0e, 0x02], [
        ("PROGRAM", Named(8)), ("COMMAREA", Bytes), ("LENGTH", Count), ("DATALENGTH", Count), ("SYNCONRETURN", Bare), ("CHANNEL", Named(16)),
    ], ["PROGRAM"]),
    form!(["MOVE", "CONTAINER"], MoveContainer, [0x34, 0x40], [
        ("CONTAINER", Named(16)), ("AS", Named(16)), ("CHANNEL", Named(16)), ("TOCHANNEL", Named(16)),
    ], ["AS"]),
    form!(["POP", "HANDLE"], Pop, [0x02, 0x0e], [("HANDLE", Bare)], []),
    form!(["PUSH", "HANDLE"], Push, [0x02, 0x0c], [("HANDLE", Bare)], []),
    form!(["PUT", "CONTAINER"], PutContainer, [0x34, 0x16], [
        ("CONTAINER", Named(16)), ("CHANNEL", Named(16)), ("FROM", Bytes), ("FLENGTH", Count), ("DATATYPE", Count), ("APPEND", Bare),
    ], ["FROM"]),
    form!(["READ"], Read, [0x06, 0x02], [
        ("FILE", Named(8)), ("INTO", Bytes), ("LENGTH", Count), ("RIDFLD", Bytes), ("KEYLENGTH", Count), ("GENERIC", Bare),
        ("UPDATE", Bare), ("EQUAL", Bare), ("GTEQ", Bare), ("UNCOMMITTED", Bare), ("CONSISTENT", Bare), ("REPEATABLE", Bare),
        ("NOSUSPEND", Bare), ("RRN", Bare),
    ], ["FILE", "INTO", "RIDFLD"]),
    form!(["READNEXT"], ReadNext, [0x06, 0x0e], [
        ("FILE", Named(8)), ("INTO", Bytes), ("LENGTH", Count), ("RIDFLD", Bytes), ("KEYLENGTH", Count), ("REQID", Count),
        ("UNCOMMITTED", Bare), ("CONSISTENT", Bare), ("REPEATABLE", Bare), ("NOSUSPEND", Bare), ("RRN", Bare),
    ], ["FILE", "INTO", "RIDFLD"]),
    form!(["READPREV"], ReadPrevious, [0x06, 0x10], [
        ("FILE", Named(8)), ("INTO", Bytes), ("LENGTH", Count), ("RIDFLD", Bytes), ("KEYLENGTH", Count), ("REQID", Count),
        ("UNCOMMITTED", Bare), ("CONSISTENT", Bare), ("REPEATABLE", Bare), ("NOSUSPEND", Bare), ("RRN", Bare),
    ], ["FILE", "INTO", "RIDFLD"]),
    form!(["READQ", "TD"], ReadTd, [0x08, 0x04], [
        ("TD", Bare), ("QUEUE", Named(4)), ("INTO", Bytes), ("LENGTH", Count), ("NOSUSPEND", Bare),
    ], ["QUEUE", "INTO"]),
    form!(["READQ"], ReadTs, [0x0a, 0x04], [
        ("TS", Bare), ("QUEUE", Named(16)), ("INTO", Bytes), ("LENGTH", Count), ("NUMITEMS", Out), ("ITEM", Count), ("NEXT", Bare),
    ], ["QUEUE", "INTO"]),
    form!(["RECEIVE", "MAP"], ReceiveMap, [0x18, 0x02], [
        ("MAP", Named(7)), ("MAPSET", Named(7)), ("INTO", Bytes), ("ASIS", Bare), ("TERMINAL", Bare),
    ], ["MAP"]),
    form!(["RECEIVE"], Receive, [0x04, 0x02], [
        ("INTO", Bytes), ("LENGTH", Count), ("FLENGTH", Count), ("MAXLENGTH", Count), ("MAXFLENGTH", Count), ("NOTRUNCATE", Bare),
        ("ASIS", Bare),
    ], ["INTO"]),
    form!(["RESETBR"], ResetBrowse, [0x06, 0x14], [
        ("FILE", Named(8)), ("RIDFLD", Bytes), ("KEYLENGTH", Count), ("GENERIC", Bare), ("REQID", Count), ("GTEQ", Bare), ("EQUAL", Bare), ("RRN", Bare),
    ], ["FILE", "RIDFLD"]),
    form!(["RETRIEVE"], Retrieve, [0x10, 0x0a], [
        ("INTO", Bytes), ("LENGTH", Count), ("RTRANSID", Out), ("RTERMID", Out), ("QUEUE", Out),
    ], []),
    form!(["RETURN"], Return, [0x0e, 0x08], [
        ("TRANSID", Named(4)), ("COMMAREA", Bytes), ("LENGTH", Count), ("IMMEDIATE", Bare), ("CHANNEL", Named(16)),
    ], []),
    form!(["REWRITE"], Rewrite, [0x06, 0x06], [
        ("FILE", Named(8)), ("FROM", Bytes), ("LENGTH", Count), ("NOSUSPEND", Bare),
    ], ["FILE", "FROM"]),
    form!(["SEND", "MAP"], SendMap, [0x18, 0x04], [
        ("MAP", Named(7)), ("MAPSET", Named(7)), ("FROM", Bytes), ("LENGTH", Count), ("DATAONLY", Bare), ("MAPONLY", Bare),
        ("CURSOR", OptCount), ("ERASE", Bare), ("ERASEAUP", Bare), ("DEFAULT", Bare), ("ALTERNATE", Bare), ("FREEKB", Bare),
        ("ALARM", Bare), ("FRSET", Bare), ("PRINT", Bare), ("TERMINAL", Bare), ("WAIT", Bare), ("LAST", Bare),
    ], ["MAP"]),
    form!(["SEND", "TEXT"], SendText, [0x18, 0x06], [
        ("TEXT", Bare), ("FROM", Bytes), ("LENGTH", Count), ("CURSOR", Count), ("ERASE", Bare), ("DEFAULT", Bare), ("ALTERNATE", Bare),
        ("FREEKB", Bare), ("ALARM", Bare), ("FORMFEED", Bare), ("PRINT", Bare), ("NLEOM", Bare), ("L40", Bare), ("L64", Bare),
        ("L80", Bare), ("HONEOM", Bare), ("TERMINAL", Bare), ("WAIT", Bare), ("LAST", Bare), ("ACCUM", Bare), ("PAGING", Bare),
    ], ["FROM"]),
    form!(["SEND", "CONTROL"], SendControl, [0x18, 0x12], [
        ("CONTROL", Bare), ("CURSOR", OptCount), ("ERASE", Bare), ("ERASEAUP", Bare), ("DEFAULT", Bare), ("ALTERNATE", Bare),
        ("FREEKB", Bare), ("ALARM", Bare), ("FRSET", Bare), ("FORMFEED", Bare), ("PRINT", Bare), ("TERMINAL", Bare), ("WAIT", Bare),
        ("LAST", Bare),
    ], []),
    form!(["SEND", "PAGE"], SendPage, [0x18, 0x08], [("PAGE", Bare), ("LAST", Bare), ("RETAIN", Bare)], []),
    form!(["SEND"], Send, [0x04, 0x04], [
        ("FROM", Bytes), ("LENGTH", Count), ("FLENGTH", Count), ("ERASE", Bare), ("DEFAULT", Bare), ("ALTERNATE", Bare),
        ("CTLCHAR", Bytes), ("WAIT", Bare), ("LAST", Bare),
    ], ["FROM"]),
    form!(["START"], Start, [0x10, 0x08], [
        ("TRANSID", Named(4)), ("INTERVAL", Count), ("TIME", Count), ("AFTER", Bare), ("AT", Bare), ("HOURS", Count), ("MINUTES", Count),
        ("SECONDS", Count), ("REQID", Named(8)), ("FROM", Bytes), ("LENGTH", Count), ("TERMID", Named(4)), ("USERID", Named(8)),
        ("RTRANSID", Named(4)), ("RTERMID", Named(4)), ("QUEUE", Named(8)), ("NOCHECK", Bare), ("PROTECT", Bare), ("CHANNEL", Named(16)),
    ], ["TRANSID"]),
    form!(["STARTBR"], StartBrowse, [0x06, 0x0c], [
        ("FILE", Named(8)), ("RIDFLD", Bytes), ("KEYLENGTH", Count), ("GENERIC", Bare), ("REQID", Count), ("GTEQ", Bare), ("EQUAL", Bare), ("RRN", Bare),
    ], ["FILE", "RIDFLD"]),
    form!(["SYNCPOINT"], SyncPoint, [0x16, 0x02], [("ROLLBACK", Bare)], []),
    form!(["UNLOCK"], Unlock, [0x06, 0x0a], [("FILE", Named(8))], ["FILE"]),
    form!(["WRITE"], Write, [0x06, 0x04], [
        ("FILE", Named(8)), ("FROM", Bytes), ("LENGTH", Count), ("RIDFLD", Bytes), ("KEYLENGTH", Count), ("MASSINSERT", Bare),
        ("NOSUSPEND", Bare), ("RRN", Bare),
    ], ["FILE", "FROM", "RIDFLD"]),
    form!(["WRITEQ", "TD"], WriteTd, [0x08, 0x02], [
        ("TD", Bare), ("QUEUE", Named(4)), ("FROM", Bytes), ("LENGTH", Count),
    ], ["QUEUE", "FROM"]),
    form!(["WRITEQ"], WriteTs, [0x0a, 0x02], [
        ("TS", Bare), ("QUEUE", Named(16)), ("FROM", Bytes), ("LENGTH", Count), ("NUMITEMS", Out), ("ITEM", Count), ("REWRITE", Bare),
        ("MAIN", Bare), ("AUXILIARY", Bare), ("NOSUSPEND", Bare),
    ], ["QUEUE", "FROM"]),
    form!(["XCTL"], Xctl, [0x0e, 0x04], [("PROGRAM", Named(8)), ("COMMAREA", Bytes), ("LENGTH", Count), ("CHANNEL", Named(16))], ["PROGRAM"]),
];

/// Those which exclude each other.
const EITHER: &[&[&str]] = &[
    &["EQUAL", "GTEQ"],
    &["DATAONLY", "MAPONLY"],
    &["MAPONLY", "FROM"],
    &["MAIN", "AUXILIARY"],
    &["UOW", "TASK"],
    &["ITEM", "NEXT"],
    &["LENGTH", "FLENGTH"],
    &["MAXLENGTH", "MAXFLENGTH"],
    &["INTERVAL", "TIME", "AFTER", "AT", "FOR"],
    &["UNCOMMITTED", "CONSISTENT", "REPEATABLE"],
    &["DEFAULT", "ALTERNATE"],
    &["L40", "L64", "L80", "HONEOM"],
    &["LABEL", "CANCEL", "RESET"],
    &["USERDATAKEY", "CICSDATAKEY"],
    &["DATA", "DATAPOINTER"],
    &["LENGTH", "BELOW"],
    &["INTO", "SET", "NODATA"],
];

pub use cobaltite_runtime::cics::{CONDITIONS, KEYS};

/// For all of the PA and PF keys and CLEAR, but not ENTER.
pub const ANY_KEY: &str = "ANYKEY";

/// The name which the EIB has among the EXTERNAL records.
pub const EIB: &str = "DFHEIBLK";
pub const EIB_SIZE: usize = 85;
const COMMAREA: &str = "DFHCOMMAREA";

/// Its fields, with where they start and how many bytes they have.
pub const EIB_FIELDS: &[(&str, usize, usize, EibKind)] = &[
    ("EIBTIME", 0, 4, EibKind::Packed), ("EIBDATE", 4, 4, EibKind::Packed), ("EIBTRNID", 8, 4, EibKind::Text),
    ("EIBTASKN", 12, 4, EibKind::Packed), ("EIBTRMID", 16, 4, EibKind::Text), ("EIBCPOSN", 22, 2, EibKind::Binary),
    ("EIBCALEN", 24, 2, EibKind::Binary), ("EIBAID", 26, 1, EibKind::Text), ("EIBFN", 27, 2, EibKind::Text),
    ("EIBRCODE", 29, 6, EibKind::Text), ("EIBDS", 35, 8, EibKind::Text), ("EIBREQID", 43, 8, EibKind::Text),
    ("EIBRSRCE", 51, 8, EibKind::Text), ("EIBSYNC", 59, 1, EibKind::Text), ("EIBFREE", 60, 1, EibKind::Text),
    ("EIBRECV", 61, 1, EibKind::Text), ("EIBATT", 63, 1, EibKind::Text), ("EIBEOC", 64, 1, EibKind::Text),
    ("EIBFMH", 65, 1, EibKind::Text), ("EIBCOMPL", 66, 1, EibKind::Text), ("EIBSIG", 67, 1, EibKind::Text),
    ("EIBCONF", 68, 1, EibKind::Text), ("EIBERR", 69, 1, EibKind::Text), ("EIBERRCD", 70, 4, EibKind::Text),
    ("EIBSYNRB", 74, 1, EibKind::Text), ("EIBNODAT", 75, 1, EibKind::Text), ("EIBRESP", 76, 4, EibKind::Binary),
    ("EIBRESP2", 80, 4, EibKind::Binary), ("EIBRLDBK", 84, 1, EibKind::Text),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EibKind {
    Text,
    /// COMP
    Binary,
    /// PIC S9(7) COMP-3
    Packed,
}

/// "CVDAs and numeric values" in the documentation. Only those are in it for
/// which its two lists agree.
const CVDAS: &str = include_str!("cvda.txt");

/// What DFHRESP or DFHVALUE stands for.
fn constant(function: &str, name: &str) -> Option<i32> {
    match function {
        "DFHRESP" => CONDITIONS.iter().find(|c| c.0 == name).map(|c| c.1),
        _ => {
            let mut words = CVDAS.split_whitespace();
            words.find(|w| *w == name)?;
            words.next()?.parse().ok()
        }
    }
}

// -- the values of options ----------------------------------------------------

enum Token {
    /// A name or an integer, with it in upper case.
    Word(Rc<Tree>, String),
    /// A literal.
    Text(String),
    Sign(String),
}

fn tokens(value: &Rc<Tree>) -> Result<Vec<Token>> {
    let mut out: Vec<Token> = Vec::new();
    for c in value.children() {
        let Some(t) = c.token() else {
            match c.is_node() {
                true if c.is_node_named("cobolWord") => out.push(Token::Word(c.clone(), upper(&c))),
                true => return unsupported(&c),
                false => {}
            }
            continue;
        };
        if !t.has_tag(Tag::PROGRAM_TEXT_AREA) || t.has_any_tag(&[Tag::COMMENT, Tag::SKIPPED]) {
            continue;
        }
        let text = t.text().trim();
        match text.chars().next() {
            None => {}
            Some('\'' | '"') => {
                // X'00' can be two tokens.
                let is_hex = matches!(out.last(), Some(Token::Word(_, w)) if w == "X");
                if is_hex {
                    out.pop();
                }
                out.push(Token::Text(format!("{}{text}", if is_hex { "X" } else { "" })));
            }
            Some('X' | 'x') => out.push(Token::Text(text.to_string())),
            Some(_) => out.push(Token::Sign(text.to_string())),
        }
    }
    Ok(out)
}

/// Reads the value of an option.
struct Reader<'l, 'a> {
    l: &'l Lowerer<'a>,
    node: &'l Rc<Tree>,
    all: &'l [Token],
    at: usize,
}

impl<'l> Reader<'l, '_> {
    fn is_sign(&self, sign: &str) -> bool {
        matches!(self.all.get(self.at), Some(Token::Sign(s)) if s == sign)
    }

    fn takes(&mut self, sign: &str) -> bool {
        let is_it = self.is_sign(sign);
        self.at += is_it as usize;
        is_it
    }

    fn word(&self, ahead: usize) -> Option<&'l str> {
        match self.all.get(self.at + ahead) {
            Some(Token::Word(_, w)) => Some(w),
            _ => None,
        }
    }

    fn fails<T>(&self) -> Result<T> {
        unsupported(self.node)
    }

    fn as_expression(&self, value: Value) -> Result<Expression> {
        self.l.number_of(value, self.node)
    }

    /// `A + B * 2`
    fn sum(&mut self) -> Result<Value> {
        let mut out = self.product()?;
        loop {
            let operator = match () {
                _ if self.takes("+") => Operator::Add,
                _ if self.takes("-") => Operator::Subtract,
                _ => return Ok(out),
            };
            let right = self.product()?;
            out = self.compute(operator, out, right)?;
        }
    }

    fn product(&mut self) -> Result<Value> {
        let mut out = self.single()?;
        while self.takes("*") {
            let right = self.single()?;
            out = self.compute(Operator::Multiply, out, right)?;
        }
        Ok(out)
    }

    fn compute(&self, operator: Operator, a: Value, b: Value) -> Result<Value> {
        let mut e = binary(operator, self.as_expression(a)?, self.as_expression(b)?);
        shape(&mut e, 0, crate::rules::most_digits(&self.l.rules));
        Ok(Value::Expression(e))
    }

    fn single(&mut self) -> Result<Value> {
        if self.takes("(") {
            let inner = self.sum()?;
            return if self.takes(")") { Ok(inner) } else { self.fails() };
        }
        if self.takes("-") {
            let inner = self.single()?;
            return Ok(Value::Expression(Expression::Negate(Box::new(self.as_expression(inner)?))));
        }
        let all = self.all;
        match all.get(self.at) {
            Some(Token::Text(t)) => {
                self.at += 1;
                self.l.literal_text(t, self.node).map(Value::Operand)
            }
            Some(Token::Word(_, w)) if matches!(w.as_str(), "DFHRESP" | "DFHVALUE") => {
                let name = match all.get(self.at + 1..self.at + 4) {
                    Some([Token::Sign(a), Token::Word(_, name), Token::Sign(b)]) if a == "(" && b == ")" => name,
                    _ => return self.fails(),
                };
                self.at += 4;
                constant(w, name).map_or_else(|| self.fails(), |n| Ok(Value::Operand(number(n))))
            }
            Some(Token::Word(_, w)) if w == "LENGTH" && self.word(1).is_some() => {
                self.at += if self.word(1) == Some("OF") { 2 } else { 1 };
                let place = self.place()?;
                Ok(Value::Expression(self.l.length(Operand::Item(place), self.node)?))
            }
            Some(Token::Word(_, w)) if w == "ADDRESS" => {
                error(self.node, format!("not supported: an address, as in {}", text_of(self.node)))
            }
            Some(Token::Word(_, w)) if w.bytes().all(|b| b.is_ascii_digit()) => {
                self.at += 1;
                self.l.literal_text(w, self.node).map(Value::Operand)
            }
            Some(Token::Word(node, _)) => {
                if let Some(Target { program, definition: Definition::Constant(i) }) = self.l.resolved(node)? {
                    let Some((_, there)) = self.l.around(program) else { return self.fails() };
                    self.at += 1;
                    return self.l.literal_text(&there.program.constants[i].value, node).map(Value::Operand);
                }
                self.place().map(|p| Value::Operand(Operand::Item(p)))
            }
            _ => self.fails(),
        }
    }

    /// `A OF B (I, J + 1) (1:2)`
    fn place(&mut self) -> Result<Place> {
        let all = self.all;
        let Some(Token::Word(name, _)) = all.get(self.at) else { return self.fails() };
        self.at += 1;
        while matches!(self.word(0), Some("OF" | "IN")) && self.word(1).is_some() {
            self.at += 2;
        }
        let mut subscripts = Vec::new();
        if self.is_sign("(") && !self.is_part() {
            self.at += 1;
            while !self.takes(")") {
                let value = self.sum()?;
                subscripts.push(self.as_expression(value)?);
                self.takes(",");
            }
        }
        let mut place = self.l.place_in(self.l.resolved(name)?, name, subscripts)?;
        if self.is_sign("(") && self.is_part() {
            self.at += 1;
            let start = self.sum()?;
            let start = self.as_expression(start)?;
            if !self.takes(":") {
                return self.fails();
            }
            let mut length = None;
            if !self.is_sign(")") {
                let value = self.sum()?;
                length = Some(self.as_expression(value)?);
            }
            if !self.takes(")") {
                return self.fails();
            }
            if !matches!(&*place.kind, Kind::Text | Kind::RightText) {
                return error(self.node, format!("not supported: a part of {}", place.name));
            }
            place.part = Some(Box::new(Part { start, length, width: 1, may_be_empty: self.l.program.settings.allows_empty_parts }));
            place.kind = Rc::new(Kind::Text);
        }
        Ok(place)
    }

    /// Whether what is in the parentheses here is for reference modification.
    fn is_part(&self) -> bool {
        let mut depth = 0;
        for t in &self.all[self.at..] {
            match t {
                Token::Sign(s) if s == "(" => depth += 1,
                Token::Sign(s) if s == ")" && depth == 1 => return false,
                Token::Sign(s) if s == ")" => depth -= 1,
                Token::Sign(s) if s == ":" && depth == 1 => return true,
                _ => {}
            }
        }
        false
    }
}

fn number(n: i32) -> Operand {
    Operand::Number(Decimal::new(n as i128, 0), n.to_string().len() as u32)
}

/// An option of a command: its name, its value, and its node.
type Given = (String, Option<Rc<Tree>>, Rc<Tree>);

fn options(command: &Rc<Tree>) -> Vec<Given> {
    let read = command.children_named("option").into_iter().filter_map(|o| {
        let name = o.children().into_iter().find(|c| c.is_node())?;
        let value = o.child_named("value").or_else(|| name.child_named("value"));
        let text = upper(&name);
        let word = text.split(|c: char| !c.is_alphanumeric()).next().unwrap_or_default();
        Some((word.to_string(), value, o))
    });
    read.collect()
}

impl Lowerer<'_> {
    /// `DFHRESP(NORMAL)`
    pub fn cics_value(&self, node: &Tree) -> Result<Operand> {
        let text = upper(node).replace(' ', "");
        let found = text.trim_end_matches(')').split_once('(').and_then(|(f, name)| constant(f, name));
        found.map_or_else(|| error(node, format!("it is not known what {text} stands for")), |n| Ok(number(n)))
    }

    pub fn cics(&mut self, exec: &Rc<Tree>, context: Context) -> Result<()> {
        let Some(s) = exec.child_named("cicsStatement") else { return unsupported(exec) };
        let Some(first) = s.child_named("command").map(|c| upper(&c)) else { return unsupported(exec) };
        let all = options(&s);
        let fits = |f: &&Form| f.words[0] == first && f.words[1..].iter().all(|w| all.iter().any(|o| o.0 == *w));
        let Some(form) = COMMANDS.iter().find(fits) else {
            let is_known = COMMANDS.iter().any(|f| f.words[0] == first);
            let second = all.first().filter(|_| is_known).map_or(String::new(), |o| format!(" {}", o.0));
            return error(&s, format!("not supported: EXEC CICS {first}{second}"));
        };
        let name = form.words.join(" ");
        let (mut out, mut resp, mut resp2, mut handled) = (Vec::new(), None, None, false);
        for (option, value, node) in &all {
            match option.as_str() {
                "NOHANDLE" => handled = true,
                "RESP" | "RESP2" => {
                    let place = self.cics_target(value.as_ref(), node)?;
                    if !matches!(&*place.kind, Kind::Number(n) if n.scale == 0) {
                        return error(node, format!("{option} needs an integer, not {}", place.name));
                    }
                    if option == "RESP" { (resp, handled) = (Some(place), true) } else { resp2 = Some(place) }
                }
                _ => {
                    let Some((option, want)) = form.option(option) else {
                        return error(node, format!("not supported: the option {option} of EXEC CICS {name}"));
                    };
                    if out.iter().any(|(o, _)| *o == option) {
                        return error(node, format!("{option} is there twice"));
                    }
                    let value = match (want, value) {
                        (Bare | OptBytes | OptCount | OptLabel, None) => CicsValue::None,
                        (Bare, Some(_)) => return error(node, format!("{option} of EXEC CICS {name} has no value")),
                        (_, None) => return error(node, format!("{option} of EXEC CICS {name} needs a value")),
                        (OptLabel, Some(v)) => CicsValue::Label(self.cics_label(v, context)?),
                        (Out, v) => CicsValue::Target(self.cics_target(v.as_ref(), node)?),
                        (Pointer, Some(v)) => CicsValue::Target(self.cics_pointer(v)?),
                        (want, Some(v)) => self.cics_option(want, v, exec)?,
                    };
                    out.push((option, value));
                }
            }
        }
        let given = |name: &str| out.iter().any(|(o, _)| *o == name);
        if let Some(needed) = form.needs.iter().find(|n| !given(n)) {
            return error(&s, format!("EXEC CICS {name} needs {needed}"));
        }
        for group in EITHER {
            if let [a, b, ..] = group.iter().filter(|n| given(n)).collect::<Vec<_>>()[..] {
                return error(&s, format!("EXEC CICS {name} cannot have both {a} and {b}"));
            }
        }
        let needs_one = match form.command {
            CicsCommand::GetMain => Some(("FLENGTH", "LENGTH")),
            CicsCommand::FreeMain => Some(("DATA", "DATAPOINTER")),
            _ => None,
        };
        if let Some((a, b)) = needs_one.filter(|(a, b)| !given(a) && !given(b)) {
            return error(&s, format!("EXEC CICS {name} needs {a} or {b}"));
        }
        if form.command == CicsCommand::GetContainer {
            if !["INTO", "SET", "NODATA"].iter().any(|o| given(o)) {
                return error(&s, "EXEC CICS GET CONTAINER needs INTO, SET or NODATA");
            }
            let length = out.iter().find(|(o, _)| *o == "FLENGTH").map(|(_, v)| v);
            match length {
                None if !given("INTO") => return error(&s, "EXEC CICS GET CONTAINER needs FLENGTH with SET or NODATA"),
                Some(CicsValue::Number(e)) if !matches!(e, Expression::Item(_)) => {
                    return error(&s, "FLENGTH of EXEC CICS GET CONTAINER needs an item, which it sets");
                }
                _ => {}
            }
        }
        if given("COMMAREA") && given("CHANNEL") {
            return error(&s, format!("not supported: EXEC CICS {name} with both COMMAREA and CHANNEL, as the API reference does not say what the program gets then"));
        }
        if form.command == CicsCommand::Return && given("CHANNEL") && !given("TRANSID") {
            return error(&s, "not supported: EXEC CICS RETURN with CHANNEL but without TRANSID, which the API reference only has for the next transaction");
        }
        let with_channel = ["TRANSID", "CHANNEL", "TERMID", "USERID", "NOCHECK", "PROTECT"];
        if form.command == CicsCommand::Start && given("CHANNEL") {
            if let Some((other, _)) = out.iter().find(|(o, _)| !with_channel.contains(o)) {
                return error(&s, format!("EXEC CICS START with CHANNEL cannot have {other}"));
            }
        }
        if resp2.is_some() && !handled {
            return error(&s, "RESP2 needs RESP or NOHANDLE");
        }
        if matches!(form.command, CicsCommand::HandleCondition | CicsCommand::HandleAid | CicsCommand::IgnoreCondition) && out.len() > 17 {
            return error(&s, format!("EXEC CICS {name} can have 16 names at most"));
        }
        let (option, suffix) = if form.command == CicsCommand::SendMap { ("FROM", "O") } else { ("INTO", "I") };
        let is_map = matches!(form.command, CicsCommand::SendMap | CicsCommand::ReceiveMap);
        if is_map && !given(option) && !given("MAPONLY") {
            let place = self.map_record(&out, suffix, &s)?;
            out.push((option, CicsValue::Area(Argument { end: self.end_of(&place), place, passing: Passing::Reference, is_copy: false })));
        }
        let command = Cics { text: text_of(&s), command: form.command, function: form.function, options: out, resp, resp2, handled };
        let then = self.block();
        self.end(End::Cics { command: Box::new(command), then }, exec, then);
        Ok(())
    }

    /// The record of a map which a command uses without saying so.
    fn map_record(&self, options: &[(&'static str, CicsValue)], suffix: &str, s: &Rc<Tree>) -> Result<Place> {
        let name = options.iter().find_map(|o| match o {
            ("MAP", CicsValue::Name(Operand::Text(t), _)) => Some(String::from_utf8_lossy(t).trim().to_uppercase()),
            _ => None,
        });
        let Some(name) = name else { return error(s, "FROM or INTO is needed if the name of the map is not a literal") };
        let name = format!("{name}{suffix}");
        for l in self.outwards() {
            let items = &l.program.items;
            let is_it = |i: &ItemId| items[*i].name.as_deref() == Some(&name) && items[*i].parent.is_none() && !l.program.is_in_type(*i);
            if let Some(i) = (0..items.len()).find(is_it) {
                let target = Target { program: l.id, definition: Definition::Item(i) };
                let place = self.place_in(Some(target), &items[i].node, Vec::new())?;
                return Ok(Place { name, kind: Rc::new(Kind::Text), ..place });
            }
        }
        error(s, format!("there is no record {name} for the map"))
    }

    fn cics_option(&mut self, want: Want, node: &Rc<Tree>, exec: &Tree) -> Result<CicsValue> {
        let all = tokens(node)?;
        let mut reader = Reader { l: self, node, all: &all, at: 0 };
        let value = reader.sum()?;
        if reader.at < all.len() {
            return unsupported(node);
        }
        // As its bytes are.
        let text = |p: Place| Place { kind: Rc::new(Kind::Text), ..p };
        Ok(match (want, value) {
            (Named(n), Value::Operand(Operand::Item(p))) => CicsValue::Name(Operand::Item(text(p)), n),
            (Named(n), Value::Operand(Operand::Text(t))) if t.len() > n => {
                return error(node, format!("{} has more than {n} characters", text_of(node)));
            }
            (Named(n), Value::Operand(Operand::Text(t))) => CicsValue::Name(Operand::Text(t), n),
            (Bytes | OptBytes, Value::Operand(Operand::Item(p))) => CicsValue::Area(Argument { end: self.end_of(&p), place: text(p), passing: Passing::Reference, is_copy: false }),
            (Bytes | OptBytes, Value::Operand(Operand::Text(t))) => {
                let place = self.temporary(&text_of(node), t.len());
                self.add(Operation::Move { from: Operand::Text(t), to: vec![place.clone()] }, exec);
                // It has storage of its own.
                CicsValue::Area(Argument { end: Some(place.address + place.size), place, passing: Passing::Reference, is_copy: false })
            }
            (Count | OptCount, value) => CicsValue::Number(self.number_of(value, node)?),
            _ => return unsupported(node),
        })
    }

    fn cics_target(&self, value: Option<&Rc<Tree>>, option: &Rc<Tree>) -> Result<Place> {
        let Some(v) = value else { return error(option, format!("{} needs an item", text_of(option))) };
        let all = tokens(v)?;
        let mut reader = Reader { l: self, node: v, all: &all, at: 0 };
        let place = reader.place()?;
        if reader.at < all.len() { unsupported(v) } else { Ok(place) }
    }

    /// A pointer to data, or the special register ADDRESS OF of a record whose
    /// address can be set.
    fn cics_pointer(&self, value: &Rc<Tree>) -> Result<Place> {
        let all = tokens(value)?;
        let mut reader = Reader { l: self, node: value, all: &all, at: 0 };
        let is_register = reader.word(0) == Some("ADDRESS") && reader.word(1) == Some("OF") && reader.word(2).is_some();
        reader.at += if is_register { 2 } else { 0 };
        let place = reader.place()?;
        if reader.at < all.len() {
            return unsupported(value);
        }
        if is_register {
            return self.register_for(place, value).map(|(pointer, _)| pointer);
        }
        self.needs_pointers(value)?;
        match &*place.kind {
            Kind::Pointer(p) if !p.of_program && place.part.is_none() => Ok(place),
            _ => error(value, format!("{} has to be a pointer to data, or ADDRESS OF a record", place.name)),
        }
    }

    fn cics_label(&self, value: &Rc<Tree>, context: Context) -> Result<BlockId> {
        let all = tokens(value)?;
        let [Token::Word(label, _)] = all.as_slice() else { return unsupported(value) };
        let Some(Definition::Procedure(to)) = self.definition(label)? else { return unsupported(label) };
        if self.declarative_of(Some(to)) != self.declarative_of(context.procedure) {
            return error(label, "not supported: a label which is in a section of the DECLARATIVES, or HANDLE in one");
        }
        Ok(self.starts[to])
    }

    // -- the EIB and DFHCOMMAREA ---------------------------------------------

    /// Whether the program has a name of the EIB which it does not declare.
    fn uses_eib(&self, is_it: impl Fn(&str) -> bool) -> bool {
        self.program.references.iter().any(|r| r.outcome == Outcome::BuiltIn && is_it(&r.name))
    }

    /// If the program has to go through the translator of CICS, what it gets.
    /// DFHCOMMAREA is its first parameter then, if it has it.
    pub fn cics_header(&self, division: &Rc<Tree>, mut parameters: Vec<ItemId>) -> (Option<CicsArea>, Vec<ItemId>) {
        let items = &self.program.items;
        let is_commarea = |i: &ItemId| {
            let item = &items[*i];
            item.section == Section::Linkage && item.parent.is_none() && item.name.as_deref() == Some(COMMAREA)
        };
        let commarea = (0..items.len()).find(is_commarea).filter(|_| self.program.parent.is_none());
        let has_names = self.uses_eib(|n| n == EIB || EIB_FIELDS.iter().any(|f| f.0 == n));
        if !has_command(division) && !has_names && commarea.is_none_or(|c| parameters.contains(&c)) {
            return (None, parameters);
        }
        if let Some(c) = commarea {
            parameters.retain(|p| *p != c);
            parameters.insert(0, c);
        }
        let uses = EIB_FIELDS.iter().map(|f| f.0).filter(|f| self.uses_eib(|n| n == *f)).collect();
        (Some(CicsArea { has_commarea: commarea.is_some(), uses }), parameters)
    }

    /// Adds the EIB to the EXTERNAL records, unless a program around this one
    /// has it.
    pub fn describe_eib(&mut self) {
        if !self.externals.iter().any(|e| e.name == EIB) {
            self.externals.push(External { name: EIB.into(), size: EIB_SIZE, of_file: false });
        }
        // The copybooks which come with Cobaltite have some names without a
        // value.
        let items = &self.program.items;
        let mut unknown = Vec::new();
        for r in &self.program.references {
            let Outcome::Resolved(Target { program, definition: Definition::Item(i) }) = r.outcome else { continue };
            if program != self.id {
                continue;
            }
            let record = self.program.record_of(i);
            let is_constant = i != record && matches!(items[record].name.as_deref(), Some("DFHAID" | "DFHBMSCA"));
            if is_constant && items[i].value.is_none() && items[record].value.is_none() && items[i].redefines.is_none() {
                let text = format!("the value of {} is not known: the copybook of IBM is needed for it", r.name);
                unknown.push(Error { position: position(&r.node), text });
            }
        }
        unknown.into_iter().for_each(|e| self.fail(e));
    }

    /// Where a name of the EIB is, if it is one.
    pub fn eib(&self, name: &str) -> Option<Place> {
        let area = Area::External(self.externals.iter().position(|e| e.name == EIB)?);
        let place = |address, size, kind| {
            let kind = Rc::new(kind);
            Place { name: name.into(), area, address, size, kind, subscripts: Vec::new(), cut: None, slides: None, part: None, item: None }
        };
        if name == EIB {
            return Some(place(0, EIB_SIZE, Kind::Text));
        }
        let &(_, address, size, kind) = EIB_FIELDS.iter().find(|f| f.0 == name)?;
        let number = |repr, digits| Kind::Number(Number { repr, digits, scale: 0, signed: true });
        let kind = match kind {
            EibKind::Text => Kind::Text,
            EibKind::Packed => number(Repr::Packed, 7),
            EibKind::Binary => {
                number(if self.rules.cuts_binaries { Repr::Binary } else { Repr::WholeBinary }, if size == 2 { 4 } else { 8 })
            }
        };
        Some(place(address, size, kind))
    }
}

impl Form {
    /// An option as it is called here, and what it wants.
    fn option(&self, name: &str) -> Option<(&'static str, Want)> {
        let name = match name {
            "DATASET" => "FILE",
            "QNAME" if matches!(self.command, CicsCommand::ReadTs | CicsCommand::WriteTs | CicsCommand::DeleteTs) => "QUEUE",
            other => other,
        };
        if let Some(found) = self.options.iter().find(|o| o.0 == name) {
            return Some(*found);
        }
        let condition = || CONDITIONS.iter().map(|c| c.0).find(|n| *n == name && name != "NORMAL");
        match self.command {
            CicsCommand::HandleCondition => condition().map(|n| (n, OptLabel)),
            CicsCommand::IgnoreCondition => condition().map(|n| (n, Bare)),
            CicsCommand::HandleAid => KEYS.iter().map(|k| k.0).chain([ANY_KEY]).find(|n| *n == name).map(|n| (n, OptLabel)),
            _ => None,
        }
    }
}

/// Not those of the programs in it.
fn has_command(node: &Rc<Tree>) -> bool {
    match node.name() {
        Some("execCICSStatement") => true,
        Some("sourceUnit") => false,
        _ => node.children().iter().any(has_command),
    }
}
