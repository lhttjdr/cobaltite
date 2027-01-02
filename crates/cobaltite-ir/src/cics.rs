//! EXEC CICS. Each command is the end of a block, as it can call a program,
//! end this one, or go to a label of HANDLE CONDITION.
//!
//! What a command has is after "CICS API commands" in the documentation of
//! CICS Transaction Server for z/OS. All commands and options which are not
//! in [`COMMANDS`] are refused by their names.

use std::collections::HashSet;
use std::rc::Rc;

use cobaltite_core::data::Tag;
use cobaltite_core::trees::Tree;
use cobaltite_runtime::{Decimal, Kind, Number, Signs, Repr};
pub use cobaltite_runtime::cics::CicsCommand;
use cobaltite_runtime::cics::{Command, Parts};
use cobaltite_rules::options::CicsUnsupported;
use cobaltite_rules::unspecified::{registry, Decision};
use cobaltite_semantics::pointer_coercion::{self, address_moves};
use cobaltite_semantics::{Definition, ItemId, Outcome, Reference, Section, Target};

use crate::length::Length;
use crate::lower::Lowerer;
use crate::operands::{binary, shape, Value};
use crate::statements::Context;
use crate::syntax::{below, error, position, text_of, unsupported, upper, Result};
use crate::*;

/// What a program has for CICS. Its EIB is the [`External`] `DFHEIBLK`.
#[derive(Clone, Debug)]
pub struct CicsArea {
    /// The first of its parameters is DFHCOMMAREA.
    pub has_commarea: bool,
    /// The translator put DFHEIBLK and DFHCOMMAREA into its USING phrase: LINKAGE, the default (CICS TS 5.3
    /// Application Programming Guide SC34-7401-00, p. 89), or LINKAGE=YES of CICSECM (HRCORHCPRE04). With
    /// NOLINKAGE (p. 91) or LINKAGE=NO it did not: CALL passes the arguments of the caller as they are, and a
    /// program which CICS starts, or enters by LINK or XCTL, has no parameters here.
    pub linkage: bool,
    /// The fields of the EIB which it uses, by their names or through a record of its own which has the
    /// address of the EIB (see [`Lowerer::eib_overlays`]).
    pub uses: Vec<&'static str>,
}

/// What the options of a command have in a program.
#[derive(Clone, Debug)]
pub struct InProgram;

impl Parts for InProgram {
    type Name = Operand;
    type Area = Argument;
    type Number = Expression;
    type Target = Place;
}

pub type Cics = Command<InProgram>;
pub type CicsValue = cobaltite_runtime::cics::Value<InProgram>;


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
    // Not ACEE, which is of RACF.
    form!(["ADDRESS"], Address, [0x02, 0x02], [
        ("COMMAREA", Pointer), ("CWA", Pointer), ("EIB", Pointer), ("TCTUA", Pointer), ("TWA", Pointer),
    ], []),
    form!(["ASKTIME"], AskTime, [0x10, 0x02], [("ABSTIME", Out)], []),
    form!(["ASSIGN"], Assign, [0x02, 0x08], [
        ("ABCODE", Out), ("ABDUMP", Out), ("ABPROGRAM", Out), ("APPLID", Out), ("CWALENG", Out), ("FACILITY", Out),
        ("INVOKINGPROG", Out), ("NETNAME", Out), ("OPCLASS", Out), ("OPID", Out), ("PROGRAM", Out), ("RETURNPROG", Out),
        ("SCRNHT", Out), ("SCRNWD", Out), ("STARTCODE", Out), ("SYSID", Out), ("TCTUALENG", Out), ("TWALENG", Out),
        ("USERID", Out), ("USERNAME", Out), ("CHANNEL", Out),
    ], []),
    form!(["CANCEL"], Cancel, [0x10, 0x0c], [("SYSID", Named(4)), ("REQID", Named(8)), ("TRANSID", Named(4))], []),
    form!(["DELAY"], Delay, [0x10, 0x04], [
        ("INTERVAL", Count), ("TIME", Count), ("FOR", Bare), ("UNTIL", Bare), ("HOURS", Count),
        ("MINUTES", Count), ("SECONDS", Count), ("REQID", Named(8)),
    ], []),
    // Those of channels, not of BTS.
    form!(["DELETE", "CONTAINER"], DeleteContainer, [0x34, 0x12], [("CONTAINER", Named(16)), ("CHANNEL", Named(16))], []),
    form!(["DELETE"], Delete, [0x06, 0x08], [("SYSID", Named(4)),
        ("FILE", Named(8)), ("RIDFLD", Bytes), ("KEYLENGTH", Count), ("GENERIC", Bare), ("NUMREC", Out), ("RRN", Bare), ("RBA", Bare), ("XRBA", Bare), ("TOKEN", Count),
    ], ["FILE"]),
    form!(["DELETEQ", "TD"], DeleteTd, [0x08, 0x06], [("SYSID", Named(4)), ("TD", Bare), ("QUEUE", Named(4))], ["QUEUE"]),
    form!(["DELETEQ"], DeleteTs, [0x0a, 0x06], [("SYSID", Named(4)), ("TS", Bare), ("QUEUE", Named(16))], ["QUEUE"]),
    form!(["DEQ"], Deq, [0x12, 0x06], [("RESOURCE", Bytes), ("LENGTH", Count), ("UOW", Bare), ("TASK", Bare)], ["RESOURCE"]),
    // "Function codes of EXEC CICS commands" of the Application Programming Reference of CICS TS 5.3 (SC34-7402).
    form!(["DOCUMENT", "CREATE"], DocumentCreate, [0x3c, 0x02], [
        ("CREATE", Bare), ("DOCTOKEN", Out), ("FROM", Bytes), ("TEXT", Bytes), ("BINARY", Bytes), ("FROMDOC", Bytes), ("TEMPLATE", Named(48)),
        ("LENGTH", Count), ("SYMBOLLIST", Bytes), ("LISTLENGTH", Count), ("DELIMITER", Bytes), ("UNESCAPED", Bare), ("DOCSIZE", Out),
        ("HOSTCODEPAGE", Named(8)),
    ], ["DOCTOKEN"]),
    form!(["DOCUMENT", "DELETE"], DocumentDelete, [0x3c, 0x10], [("DELETE", Bare), ("DOCTOKEN", Bytes)], ["DOCTOKEN"]),
    form!(["DOCUMENT", "INSERT"], DocumentInsert, [0x3c, 0x04], [
        ("INSERT", Bare), ("DOCTOKEN", Bytes), ("TEXT", Bytes), ("BINARY", Bytes), ("FROM", Bytes), ("SYMBOL", Named(32)), ("TEMPLATE", Named(48)),
        ("FROMDOC", Bytes), ("BOOKMARK", Named(16)), ("LENGTH", Count), ("DOCSIZE", Out), ("HOSTCODEPAGE", Named(8)), ("AT", Named(16)), ("TO", Named(16)),
    ], ["DOCTOKEN"]),
    form!(["DOCUMENT", "RETRIEVE"], DocumentRetrieve, [0x3c, 0x06], [
        ("RETRIEVE", Bare), ("DOCTOKEN", Bytes), ("INTO", Bytes), ("LENGTH", Count), ("MAXLENGTH", Count), ("CHARACTERSET", Named(40)),
        ("CLNTCODEPAGE", Named(40)), ("DATAONLY", Bare),
    ], ["DOCTOKEN", "INTO", "LENGTH"]),
    form!(["DOCUMENT", "SET"], DocumentSet, [0x3c, 0x08], [
        ("SET", Bare), ("DOCTOKEN", Bytes), ("SYMBOL", Named(32)), ("VALUE", Bytes), ("SYMBOLLIST", Bytes), ("DELIMITER", Bytes), ("LENGTH", Count),
        ("UNESCAPED", Bare),
    ], ["DOCTOKEN"]),
    form!(["ENDBR"], EndBrowse, [0x06, 0x12], [("SYSID", Named(4)), ("FILE", Named(8)), ("REQID", Count)], ["FILE"]),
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
        ("ABEND", Bare), ("LABEL", OptLabel), ("PROGRAM", Named(8)), ("CANCEL", Bare), ("RESET", Bare),
    ], []),
    // The names of keys and conditions are looked for elsewhere.
    form!(["HANDLE", "AID"], HandleAid, [0x02, 0x06], [("AID", Bare)], []),
    form!(["HANDLE", "CONDITION"], HandleCondition, [0x02, 0x04], [("CONDITION", Bare)], []),
    form!(["IGNORE", "CONDITION"], IgnoreCondition, [0x02, 0x0a], [("CONDITION", Bare)], []),
    form!(["GET", "CONTAINER"], GetContainer, [0x34, 0x14], [
        ("CONTAINER", Named(16)), ("CHANNEL", Named(16)), ("INTO", Bytes), ("SET", Pointer), ("NODATA", Bare), ("FLENGTH", Count),
        ("BYTEOFFSET", Count), ("INTOCCSID", Count), ("INTOCODEPAGE", Named(40)), ("CONVERTST", Count), ("CCSID", Out),
    ], []),
    // Not ENTRY, which depends on the AMODE of what is loaded.
    form!(["LOAD"], Load, [0x0e, 0x06], [
        ("PROGRAM", Named(8)), ("SET", Pointer), ("LENGTH", Out), ("FLENGTH", Out), ("HOLD", Bare),
    ], ["PROGRAM"]),
    form!(["LINK"], Link, [0x0e, 0x02], [("SYSID", Named(4)),
        ("PROGRAM", Named(8)), ("COMMAREA", Bytes), ("LENGTH", Count), ("DATALENGTH", Count), ("SYNCONRETURN", Bare), ("CHANNEL", Named(16)),
    ], ["PROGRAM"]),
    form!(["MOVE", "CONTAINER"], MoveContainer, [0x34, 0x40], [
        ("CONTAINER", Named(16)), ("AS", Named(16)), ("CHANNEL", Named(16)), ("TOCHANNEL", Named(16)),
    ], ["AS"]),
    form!(["POP", "HANDLE"], Pop, [0x02, 0x0e], [("HANDLE", Bare)], []),
    form!(["PUSH", "HANDLE"], Push, [0x02, 0x0c], [("HANDLE", Bare)], []),
    form!(["PUT", "CONTAINER"], PutContainer, [0x34, 0x16], [
        ("CONTAINER", Named(16)), ("CHANNEL", Named(16)), ("FROM", Bytes), ("FLENGTH", Count), ("DATATYPE", Count), ("APPEND", Bare),
        ("FROMCCSID", Count), ("FROMCODEPAGE", Named(40)),
    ], ["FROM"]),
    form!(["READ"], Read, [0x06, 0x02], [("SYSID", Named(4)),
        ("FILE", Named(8)), ("INTO", Bytes), ("SET", Pointer), ("LENGTH", Count), ("RIDFLD", Bytes), ("KEYLENGTH", Count), ("GENERIC", Bare),
        ("UPDATE", Bare), ("EQUAL", Bare), ("GTEQ", Bare), ("UNCOMMITTED", Bare), ("CONSISTENT", Bare), ("REPEATABLE", Bare),
        ("NOSUSPEND", Bare), ("RRN", Bare), ("RBA", Bare), ("XRBA", Bare), ("TOKEN", Out),
    ], ["FILE", "RIDFLD"]),
    form!(["READNEXT"], ReadNext, [0x06, 0x0e], [("SYSID", Named(4)),
        ("FILE", Named(8)), ("INTO", Bytes), ("SET", Pointer), ("LENGTH", Count), ("RIDFLD", Bytes), ("KEYLENGTH", Count), ("REQID", Count),
        ("UNCOMMITTED", Bare), ("CONSISTENT", Bare), ("REPEATABLE", Bare), ("NOSUSPEND", Bare), ("RRN", Bare), ("RBA", Bare), ("XRBA", Bare), ("UPDATE", Bare), ("TOKEN", Out),
    ], ["FILE", "RIDFLD"]),
    form!(["READPREV"], ReadPrevious, [0x06, 0x10], [("SYSID", Named(4)),
        ("FILE", Named(8)), ("INTO", Bytes), ("SET", Pointer), ("LENGTH", Count), ("RIDFLD", Bytes), ("KEYLENGTH", Count), ("REQID", Count),
        ("UNCOMMITTED", Bare), ("CONSISTENT", Bare), ("REPEATABLE", Bare), ("NOSUSPEND", Bare), ("RRN", Bare), ("RBA", Bare), ("XRBA", Bare), ("UPDATE", Bare), ("TOKEN", Out),
    ], ["FILE", "RIDFLD"]),
    form!(["READQ", "TD"], ReadTd, [0x08, 0x04], [("SYSID", Named(4)),
        ("TD", Bare), ("QUEUE", Named(4)), ("INTO", Bytes), ("SET", Pointer), ("LENGTH", Count), ("NOSUSPEND", Bare),
    ], ["QUEUE"]),
    form!(["READQ"], ReadTs, [0x0a, 0x04], [("SYSID", Named(4)),
        ("TS", Bare), ("QUEUE", Named(16)), ("INTO", Bytes), ("SET", Pointer), ("LENGTH", Count), ("NUMITEMS", Out), ("ITEM", Count),
        ("NEXT", Bare),
    ], ["QUEUE"]),
    form!(["RECEIVE", "MAP"], ReceiveMap, [0x18, 0x02], [
        ("MAP", Named(7)), ("MAPSET", Named(7)), ("INTO", Bytes), ("ASIS", Bare), ("TERMINAL", Bare),
    ], ["MAP"]),
    form!(["RECEIVE"], Receive, [0x04, 0x02], [
        ("INTO", Bytes), ("LENGTH", Count), ("FLENGTH", Count), ("MAXLENGTH", Count), ("MAXFLENGTH", Count), ("NOTRUNCATE", Bare),
        ("ASIS", Bare),
    ], ["INTO"]),
    form!(["RESETBR"], ResetBrowse, [0x06, 0x14], [("SYSID", Named(4)),
        ("FILE", Named(8)), ("RIDFLD", Bytes), ("KEYLENGTH", Count), ("GENERIC", Bare), ("REQID", Count), ("GTEQ", Bare), ("EQUAL", Bare), ("RRN", Bare), ("RBA", Bare), ("XRBA", Bare),
    ], ["FILE", "RIDFLD"]),
    form!(["RETRIEVE"], Retrieve, [0x10, 0x0a], [
        ("INTO", Bytes), ("SET", Pointer), ("LENGTH", Count), ("RTRANSID", Out), ("RTERMID", Out), ("QUEUE", Out),
    ], []),
    form!(["RETURN"], Return, [0x0e, 0x08], [
        ("TRANSID", Named(4)), ("COMMAREA", Bytes), ("LENGTH", Count), ("IMMEDIATE", Bare), ("CHANNEL", Named(16)),
    ], []),
    form!(["RELEASE"], Release, [0x0e, 0x0a], [("PROGRAM", Named(8))], ["PROGRAM"]),
    form!(["REWRITE"], Rewrite, [0x06, 0x06], [("SYSID", Named(4)),
        ("FILE", Named(8)), ("FROM", Bytes), ("LENGTH", Count), ("NOSUSPEND", Bare), ("TOKEN", Count),
    ], ["FILE", "FROM"]),
    form!(["SEND", "MAP"], SendMap, [0x18, 0x04], [
        ("MAP", Named(7)), ("MAPSET", Named(7)), ("FROM", Bytes), ("LENGTH", Count), ("DATAONLY", Bare), ("MAPONLY", Bare),
        ("CURSOR", OptCount), ("ERASE", Bare), ("ERASEAUP", Bare), ("DEFAULT", Bare), ("ALTERNATE", Bare), ("FREEKB", Bare),
        ("ALARM", Bare), ("FRSET", Bare), ("PRINT", Bare), ("TERMINAL", Bare), ("WAIT", Bare), ("LAST", Bare), ("ACCUM", Bare),
        ("NOFLUSH", Bare), ("PAGING", Bare), ("REQID", Named(2)),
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
    form!(["SEND", "PAGE"], SendPage, [0x18, 0x08], [
        ("PAGE", Bare), ("LAST", Bare), ("RETAIN", Bare), ("RELEASE", Bare), ("TRANSID", Named(4)), ("OPERPURGE", Bare),
        ("AUTOPAGE", Bare), ("NOAUTOPAGE", Bare), ("TRAILER", Bytes),
    ], []),
    // EIBFN 180A in "Function codes of EXEC CICS commands" (CICS TS 6.x, dfha8mf).
    form!(["PURGE", "MESSAGE"], PurgeMessage, [0x18, 0x0a], [("MESSAGE", Bare)], []),
    form!(["SEND"], Send, [0x04, 0x04], [
        ("FROM", Bytes), ("LENGTH", Count), ("FLENGTH", Count), ("ERASE", Bare), ("DEFAULT", Bare), ("ALTERNATE", Bare),
        ("CTLCHAR", Bytes), ("WAIT", Bare), ("LAST", Bare),
    ], ["FROM"]),
    form!(["START"], Start, [0x10, 0x08], [("SYSID", Named(4)),
        ("TRANSID", Named(4)), ("INTERVAL", Count), ("TIME", Count), ("AFTER", Bare), ("AT", Bare), ("HOURS", Count), ("MINUTES", Count),
        ("SECONDS", Count), ("REQID", Named(8)), ("FROM", Bytes), ("LENGTH", Count), ("TERMID", Named(4)), ("USERID", Named(8)),
        ("RTRANSID", Named(4)), ("RTERMID", Named(4)), ("QUEUE", Named(8)), ("NOCHECK", Bare), ("PROTECT", Bare), ("CHANNEL", Named(16)),
    ], ["TRANSID"]),
    // "EIBFN" in Appendix A of the Application Programming Reference (SC33-1688-02): 5602, 5606, 5610.
    form!(["SPOOLOPEN", "OUTPUT"], SpoolOpen, [0x56, 0x02], [
        ("OUTPUT", Bare), ("TOKEN", Out), ("USERID", Named(8)), ("NODE", Named(8)), ("CLASS", Named(1)), ("OUTDESCR", Pointer),
        ("NOCC", Bare), ("ASA", Bare), ("MCC", Bare), ("PRINT", Bare), ("PUNCH", Bare), ("RECORDLENGTH", Count),
    ], ["TOKEN"]),
    form!(["SPOOLWRITE"], SpoolWrite, [0x56, 0x06], [("TOKEN", Named(8)), ("FROM", Bytes), ("FLENGTH", Count), ("LINE", Bare), ("PAGE", Bare)], ["TOKEN"]),
    form!(["SPOOLCLOSE"], SpoolClose, [0x56, 0x10], [("TOKEN", Named(8)), ("KEEP", Bare), ("DELETE", Bare)], ["TOKEN"]),
    form!(["STARTBR"], StartBrowse, [0x06, 0x0c], [("SYSID", Named(4)),
        ("FILE", Named(8)), ("RIDFLD", Bytes), ("KEYLENGTH", Count), ("GENERIC", Bare), ("REQID", Count), ("GTEQ", Bare), ("EQUAL", Bare), ("RRN", Bare), ("RBA", Bare), ("XRBA", Bare),
    ], ["FILE", "RIDFLD"]),
    form!(["SYNCPOINT"], SyncPoint, [0x16, 0x02], [("ROLLBACK", Bare)], []),
    form!(["UNLOCK"], Unlock, [0x06, 0x0a], [("SYSID", Named(4)), ("FILE", Named(8)), ("TOKEN", Count)], ["FILE"]),
    // "Function codes of EXEC CICS commands" of the Application Programming Reference of CICS TS 5.3 (SC34-7402).
    // Those of CICS as an HTTP server; SESSTOKEN, URIMAP and REALM are of CICS as an HTTP client, and are refused.
    form!(["WEB", "ENDBROWSE", "FORMFIELD"], WebEndBrowseFormField, [0x38, 0x0c], [("ENDBROWSE", Bare), ("FORMFIELD", Bare)], []),
    form!(["WEB", "ENDBROWSE", "HTTPHEADER"], WebEndBrowseHttpHeader, [0x38, 0x0c], [("ENDBROWSE", Bare), ("HTTPHEADER", Bare), ("SESSTOKEN", Bytes)], []),
    form!(["WEB", "ENDBROWSE", "QUERYPARM"], WebEndBrowseQueryParm, [0x38, 0x0c], [("ENDBROWSE", Bare), ("QUERYPARM", Bare)], []),
    form!(["WEB", "EXTRACT"], WebExtract, [0x38, 0x10], WEB_EXTRACT, []),
    form!(["EXTRACT", "WEB"], WebExtract, [0x38, 0x10], WEB_EXTRACT, []),
    form!(["WEB", "PARSE", "URL"], WebParseUrl, [0x38, 0x16], [
        ("PARSE", Bare), ("URL", Bytes), ("URLLENGTH", Count), ("SCHEMENAME", Bytes), ("HOST", Bytes), ("HOSTLENGTH", Count), ("HOSTTYPE", Out),
        ("PORTNUMBER", Out), ("PATH", Bytes), ("PATHLENGTH", Count), ("QUERYSTRING", Bytes), ("QUERYSTRLEN", Count),
    ], ["URL", "URLLENGTH"]),
    form!(["WEB", "READ", "FORMFIELD"], WebReadFormField, [0x38, 0x06], [
        ("READ", Bare), ("FORMFIELD", Bytes), ("NAMELENGTH", Count), ("VALUE", Bytes), ("SET", Pointer), ("VALUELENGTH", Count),
        ("CHARACTERSET", Named(40)), ("CLNTCODEPAGE", Named(40)), ("HOSTCODEPAGE", Named(8)),
    ], ["VALUELENGTH"]),
    form!(["WEB", "READ", "HTTPHEADER"], WebReadHttpHeader, [0x38, 0x06], [
        ("READ", Bare), ("HTTPHEADER", Bytes), ("NAMELENGTH", Count), ("SESSTOKEN", Bytes), ("VALUE", Bytes), ("VALUELENGTH", Count),
    ], ["NAMELENGTH", "VALUE", "VALUELENGTH"]),
    form!(["WEB", "READ", "QUERYPARM"], WebReadQueryParm, [0x38, 0x06], [
        ("READ", Bare), ("QUERYPARM", Bytes), ("NAMELENGTH", Count), ("VALUE", Bytes), ("SET", Pointer), ("VALUELENGTH", Count),
        ("HOSTCODEPAGE", Named(8)),
    ], ["VALUELENGTH"]),
    form!(["WEB", "READNEXT", "FORMFIELD"], WebReadNextFormField, [0x38, 0x0a], [
        ("READNEXT", Bare), ("FORMFIELD", Bytes), ("NAMELENGTH", Count), ("VALUE", Bytes), ("VALUELENGTH", Count),
    ], ["NAMELENGTH", "VALUE", "VALUELENGTH"]),
    form!(["WEB", "READNEXT", "HTTPHEADER"], WebReadNextHttpHeader, [0x38, 0x0a], [
        ("READNEXT", Bare), ("HTTPHEADER", Bytes), ("NAMELENGTH", Count), ("SESSTOKEN", Bytes), ("VALUE", Bytes), ("VALUELENGTH", Count),
    ], ["NAMELENGTH", "VALUE", "VALUELENGTH"]),
    form!(["WEB", "READNEXT", "QUERYPARM"], WebReadNextQueryParm, [0x38, 0x0a], [
        ("READNEXT", Bare), ("QUERYPARM", Bytes), ("NAMELENGTH", Count), ("VALUE", Bytes), ("VALUELENGTH", Count),
    ], ["NAMELENGTH", "VALUE", "VALUELENGTH"]),
    form!(["WEB", "RECEIVE"], WebReceive, [0x38, 0x02], [
        ("RECEIVE", Bare), ("INTO", Bytes), ("SET", Pointer), ("LENGTH", Count), ("MAXLENGTH", Count), ("NOTRUNCATE", Bare), ("TYPE", Out),
        ("SERVERCONV", Count), ("SRVCONVERT", Bare), ("NOSRVCONVERT", Bare), ("CHARACTERSET", Named(40)), ("CLNTCODEPAGE", Named(40)),
        ("HOSTCODEPAGE", Named(8)), ("BODYCHARSET", Bytes), ("MEDIATYPE", Bytes), ("TOCONTAINER", Named(16)), ("TOCHANNEL", Named(16)),
        ("SESSTOKEN", Bytes), ("STATUSCODE", Out), ("STATUSTEXT", Bytes), ("STATUSLEN", Count),
    ], []),
    form!(["WEB", "RETRIEVE"], WebRetrieve, [0x38, 0x14], [("RETRIEVE", Bare), ("DOCTOKEN", Out)], ["DOCTOKEN"]),
    form!(["WEB", "SEND"], WebSend, [0x38, 0x04], [
        ("SEND", Bare), ("DOCTOKEN", Bytes), ("DOCSTATUS", Count), ("DOCDELETE", Bare), ("NODOCDELETE", Bare), ("FROM", Bytes),
        ("FROMLENGTH", Count), ("CHUNKING", Count), ("CHUNKNO", Bare), ("CHUNKYES", Bare), ("CHUNKEND", Bare), ("CONTAINER", Named(16)),
        ("CHANNEL", Named(16)), ("MEDIATYPE", Bytes), ("SERVERCONV", Count), ("SRVCONVERT", Bare), ("NOSRVCONVERT", Bare),
        ("CHARACTERSET", Named(40)), ("CLNTCODEPAGE", Named(40)), ("HOSTCODEPAGE", Named(8)), ("STATUSCODE", Count), ("STATUSTEXT", Bytes),
        ("STATUSLEN", Count), ("LENGTH", Count), ("ACTION", Count), ("IMMEDIATE", Bare), ("EVENTUAL", Bare), ("CLOSESTATUS", Count),
        ("CLOSE", Bare), ("NOCLOSE", Bare), ("SESSTOKEN", Bytes),
    ], []),
    form!(["WEB", "STARTBROWSE", "FORMFIELD"], WebStartBrowseFormField, [0x38, 0x08], [
        ("STARTBROWSE", Bare), ("FORMFIELD", OptBytes), ("NAMELENGTH", Count), ("CHARACTERSET", Named(40)), ("CLNTCODEPAGE", Named(40)),
        ("HOSTCODEPAGE", Named(8)),
    ], []),
    form!(["WEB", "STARTBROWSE", "HTTPHEADER"], WebStartBrowseHttpHeader, [0x38, 0x08], [("STARTBROWSE", Bare), ("HTTPHEADER", Bare), ("SESSTOKEN", Bytes)], []),
    form!(["WEB", "STARTBROWSE", "QUERYPARM"], WebStartBrowseQueryParm, [0x38, 0x08], [
        ("STARTBROWSE", Bare), ("QUERYPARM", OptBytes), ("NAMELENGTH", Count), ("HOSTCODEPAGE", Named(8)),
    ], []),
    form!(["WEB", "WRITE", "HTTPHEADER"], WebWriteHttpHeader, [0x38, 0x0e], [
        ("WRITE", Bare), ("HTTPHEADER", Bytes), ("NAMELENGTH", Count), ("SESSTOKEN", Bytes), ("VALUE", Bytes), ("VALUELENGTH", Count),
    ], ["VALUE"]),
    form!(["WRITE"], Write, [0x06, 0x04], [("SYSID", Named(4)),
        ("FILE", Named(8)), ("FROM", Bytes), ("LENGTH", Count), ("RIDFLD", Bytes), ("KEYLENGTH", Count), ("MASSINSERT", Bare),
        ("NOSUSPEND", Bare), ("RRN", Bare), ("RBA", Bare), ("XRBA", Bare),
    ], ["FILE", "FROM", "RIDFLD"]),
    form!(["WRITEQ", "TD"], WriteTd, [0x08, 0x02], [("SYSID", Named(4)),
        ("TD", Bare), ("QUEUE", Named(4)), ("FROM", Bytes), ("LENGTH", Count),
    ], ["QUEUE", "FROM"]),
    form!(["WRITEQ"], WriteTs, [0x0a, 0x02], [("SYSID", Named(4)),
        ("TS", Bare), ("QUEUE", Named(16)), ("FROM", Bytes), ("LENGTH", Count), ("NUMITEMS", Out), ("ITEM", Count), ("REWRITE", Bare),
        ("MAIN", Bare), ("AUXILIARY", Bare), ("NOSUSPEND", Bare),
    ], ["QUEUE", "FROM"]),
    form!(["XCTL"], Xctl, [0x0e, 0x04], [("PROGRAM", Named(8)), ("COMMAREA", Bytes), ("LENGTH", Count), ("CHANNEL", Named(16))], ["PROGRAM"]),
];

/// Whether the command puts something into the area of this option (CICS TS 5.3 Application Programming Reference
/// SC34-7402-00, "data-area").
fn receives(command: CicsCommand, option: &str) -> bool {
    use CicsCommand::*;
    match command {
        ReadNext | ReadPrevious if option == "RIDFLD" => true,
        WebExtract => matches!(option, "HOST" | "HTTPMETHOD" | "HTTPVERSION" | "PATH" | "QUERYSTRING" | "REALM"),
        WebParseUrl => matches!(option, "SCHEMENAME" | "HOST" | "PATH" | "QUERYSTRING"),
        WebReadFormField | WebReadHttpHeader | WebReadQueryParm => option == "VALUE",
        WebReadNextFormField | WebReadNextHttpHeader | WebReadNextQueryParm => matches!(option, "FORMFIELD" | "HTTPHEADER" | "QUERYPARM" | "VALUE"),
        WebReceive => matches!(option, "INTO" | "BODYCHARSET" | "MEDIATYPE" | "STATUSTEXT"),
        _ => option == "INTO",
    }
}

/// The options of WEB EXTRACT and EXTRACT WEB.
const WEB_EXTRACT: [(&str, Want); 20] = [
    ("WEB", Bare), ("EXTRACT", Bare), ("SCHEME", Out), ("HOST", Bytes), ("HOSTLENGTH", Count), ("HOSTTYPE", Out), ("HTTPMETHOD", Bytes),
    ("METHODLENGTH", Count), ("HTTPVERSION", Bytes), ("VERSIONLEN", Count), ("PATH", Bytes), ("PATHLENGTH", Count), ("PORTNUMBER", Out),
    ("QUERYSTRING", Bytes), ("QUERYSTRLEN", Count), ("REQUESTTYPE", Out), ("SESSTOKEN", Bytes), ("URIMAP", Out), ("REALM", Bytes),
    ("REALMLEN", Count),
];

/// Those which exclude each other.
const EITHER: &[&[&str]] = &[
    &["IMMEDIATE", "EVENTUAL"],
    &["CLOSE", "NOCLOSE"],
    &["SRVCONVERT", "NOSRVCONVERT"],
    &["CHUNKNO", "CHUNKYES", "CHUNKEND"],
    &["DOCDELETE", "NODOCDELETE"],
    &["STATUSLEN", "LENGTH"],
    &["EQUAL", "GTEQ"],
    &["NOCC", "ASA", "MCC"],
    &["PRINT", "PUNCH"],
    &["LINE", "PAGE"],
    &["KEEP", "DELETE"],
    &["FROMCCSID", "FROMCODEPAGE"],
    &["INTOCCSID", "INTOCODEPAGE"],
    &["RRN", "RBA", "XRBA"],
    &["DATAONLY", "MAPONLY"],
    &["MAPONLY", "FROM"],
    &["MAIN", "AUXILIARY"],
    &["UOW", "TASK"],
    &["ITEM", "NEXT"],
    &["LENGTH", "FLENGTH"],
    &["MAXLENGTH", "MAXFLENGTH"],
    &["INTERVAL", "TIME", "AFTER", "AT", "FOR", "UNTIL"],
    &["UNCOMMITTED", "CONSISTENT", "REPEATABLE"],
    &["DEFAULT", "ALTERNATE"],
    &["L40", "L64", "L80", "HONEOM"],
    &["LABEL", "PROGRAM", "CANCEL", "RESET"],
    &["USERDATAKEY", "CICSDATAKEY"],
    &["DATA", "DATAPOINTER"],
    &["LENGTH", "BELOW"],
    &["INTO", "SET", "NODATA"],
];

/// The commands which the preprocessor of Enterprise Developer 11.0 does not support: "command not supported" on their
/// pages under CICS サポート コマンド (GUID-D2DCA8F6), with the commands of the SPI on CICS SPI 呼び出し (GUID-8E9BC9BF),
/// as reference/micro-focus/other-books/cics-support.tsv lists them. The words after the first are options. What
/// CICSECM(FUNCTION=...) makes of them is in [`Lowerer::cics`] (HRCORHCPRE02).
const ED_UNSUPPORTED: &[&str] = &[
    "ADD SUBEVENT", "BIF DIGEST", "BUILD ATTACH", "CHANGE PASSWORD", "CHANGE PHRASE", "CHECK ACQACTIVITY",
    "CHECK ACQPROCESS", "CHECK ACTIVITY", "CHECK TIMER", "DEFINE ACTIVITY", "DEFINE COMPOSITE EVENT",
    "DEFINE COUNTER", "DEFINE DCOUNTER", "DEFINE INPUT EVENT", "DEFINE PROCESS", "DEFINE TIMER", "DELETE ACTIVITY",
    "DELETE COUNTER", "DELETE DCOUNTER", "DELETE EVENT", "DELETE TIMER", "ENDBROWSE ACTIVITY", "ENDBROWSE EVENT",
    "ENDBROWSE PROCESS", "FEPI", "FORCE TIMER", "GET COUNTER", "GET DCOUNTER", "GETNEXT ACTIVITY", "GETNEXT EVENT",
    "GETNEXT PROCESS", "ISSUE ABORT", "ISSUE ADD", "ISSUE COPY", "ISSUE END", "ISSUE ENDFILE", "ISSUE ENDOUTPUT",
    "ISSUE EODS", "ISSUE ERASE", "ISSUE LOAD", "ISSUE NOTE", "ISSUE PASS", "ISSUE QUERY", "ISSUE RECEIVE",
    "ISSUE REPLACE", "ISSUE SEND", "ISSUE WAIT", "LINK ACQACTIVITY", "LINK ACQPROCESS", "LINK ACTIVITY", "MONITOR",
    "POINT", "QUERY COUNTER", "QUERY DCOUNTER", "RECEIVE MAP MAPPINGDEV", "RECEIVE PARTN", "REMOVE SUBEVENT",
    "RESET ACQPROCESS", "RESET ACTIVITY", "RESUME", "RETRIEVE REATTACH", "RETRIEVE SUBEVENT", "REWIND COUNTER",
    "REWIND DCOUNTER", "ROUTE", "RUN", "SEND MAP MAPPINGDEV", "SEND PARTNSET", "SIGNAL EVENT", "SPOOLOPEN ESCAPE",
    "SPOOLOPEN INPUT", "SPOOLOPEN MAPNAME", "SPOOLOPEN REPORT SCS", "SPOOLOPEN REPORT T3270", "SPOOLOPEN RESUME",
    "SPOOLREAD", "SPOOLWRITE MAPNAME", "START ATTACH", "STARTBROWSE ACTIVITY", "STARTBROWSE EVENT",
    "STARTBROWSE PROCESS", "TEST EVENT", "TRACE", "UPDATE COUNTER", "UPDATE DCOUNTER", "WAIT EXTERNAL",
    "WAIT JOURNALNAME", "WAIT SIGNAL", "WAIT TERMINAL", "WRITE JOURNALNAME", "WSACONTEXT BUILD",
    "WSACONTEXT DELETE", "WSACONTEXT GET", "WSAEPR CREATE", "ACQUIRE TERMINAL", "COLLECT STATISTICS",
    "CREATE CONNECTION", "CREATE CORBASERVER", "CREATE DB2CONN", "CREATE DB2ENTRY", "CREATE DB2TRAN", "CREATE DJAR",
    "CREATE DOCTEMPLATE", "CREATE ENQMODEL", "CREATE FILE", "CREATE JOURNALMODEL", "CREATE LSRPOOL",
    "CREATE MAPSET", "CREATE PARTITIONSET", "CREATE PARTNER", "CREATE PROCESSTYPE", "CREATE PROFILE",
    "CREATE PROGRAM", "CREATE REQUESTMODEL", "CREATE SESSIONS", "CREATE TCPIPSERVICE", "CREATE TDQUEUE",
    "CREATE TERMINAL", "CREATE TRANCLASS", "CREATE TRANSACTION", "CREATE TSMODEL", "CREATE TYPETERM",
    "DISCARD AUTINSTMODEL", "DISCARD CONNECTION", "DISCARD CORBASERVER", "DISCARD DB2CONN", "DISCARD DB2ENTRY",
    "DISCARD DB2TRAN", "DISCARD DJAR", "DISCARD ENQMODEL", "DISCARD FILE", "DISCARD JOURNALMODEL",
    "DISCARD JOURNALNAME", "DISCARD PARTNER", "DISCARD PROCESSTYPE", "DISCARD PROFILE", "DISCARD REQUESTMODEL",
    "DISCARD TDQUEUE", "DISCARD TERMINAL", "DISCARD TRANCLASS", "DISCARD TRANSACTION", "DISCARD TSMODEL",
    "EXTRACT ATTACH", "EXTRACT LOGONMSG", "EXTRACT TCT", "INQUIRE ACTIVITYID", "INQUIRE ASSOCIATION",
    "INQUIRE AUTINSTMODEL", "INQUIRE AUTOINSTALL", "INQUIRE BEAN", "INQUIRE BRFACILITY", "INQUIRE CFDTPOOL",
    "INQUIRE CONTAINER", "INQUIRE CORBASERVER", "INQUIRE DB2CONN", "INQUIRE DB2ENTRY", "INQUIRE DB2TRAN",
    "INQUIRE DELETSHIPPED", "INQUIRE DISPATCHER", "INQUIRE DJAR", "INQUIRE DSNAME", "INQUIRE DUMPDS", "INQUIRE ENQ",
    "INQUIRE ENQMODEL", "INQUIRE EVENT", "INQUIRE EXCI", "INQUIRE EXITPROGRAM", "INQUIRE IRC",
    "INQUIRE JOURNALMODEL", "INQUIRE JOURNALNAME", "INQUIRE JVMPOOL", "INQUIRE MODENAME", "INQUIRE MONITOR",
    "INQUIRE PARTNER", "INQUIRE PROCESS", "INQUIRE PROCESSTYPE", "INQUIRE PROFILE", "INQUIRE REQUESTMODEL",
    "INQUIRE RRMS", "INQUIRE STATISTICS", "INQUIRE STORAGE", "INQUIRE STREAMNAME", "INQUIRE SYSDUMPCODE",
    "INQUIRE TCPIP", "INQUIRE TIMER", "INQUIRE TRACEDEST", "INQUIRE TRACEFLAG", "INQUIRE TRACETYPE",
    "INQUIRE TRANDUMPCODE", "INQUIRE TSMODEL", "INQUIRE TSPOOL", "INQUIRE TSQNAME", "INQUIRE UOW",
    "INQUIRE UOWDSNFAIL", "INQUIRE UOWENQ", "INQUIRE UOWLINK", "INQUIRE VOLUME", "INQUIRE VTAM", "INQUIRE WEB",
    "PERFORM CORBASERVER", "PERFORM DELETSHIPPED", "PERFORM DJAR", "PERFORM ENDAFFINITY",
    "PERFORM SECURITY REBUILD", "PERFORM STATISTICS RECORD", "RESYNC ENTRYNAME", "SET AUTOINSTALL",
    "SET BRFACILITY", "SET CORBASERVER", "SET DB2CONN", "SET DB2ENTRY", "SET DB2TRAN", "SET DELETSHIPPED",
    "SET DISPATCHER", "SET DSNAME", "SET DUMPDS", "SET ENQMODEL", "SET IRC", "SET JOURNALNAME", "SET JVMPOOL",
    "SET MODENAME", "SET MONITOR", "SET PROCESSTYPE", "SET STATISTICS", "SET SYSDUMPCODE", "SET TCPIP",
    "SET TRACEDEST", "SET TRACEFLAG", "SET TRACETYPE", "SET TRANDUMPCODE", "SET TSQNAME", "SET TSQUEUE", "SET UOW",
    "SET UOWLINK", "SET VOLUME", "SET VTAM", "SET WEB",
];

/// Options which are executed here for IBM as the API reference of CICS has them, but which the page of the command in
/// Enterprise Developer 11.0 does not list (docs/execution/cics.md), with that page: refused for Micro Focus in [`Lowerer::cics`].
fn unlisted_by_enterprise_developer(command: CicsCommand, option: &str) -> Option<&'static str> {
    match (command, option) {
        (CicsCommand::Deq, "UOW") => Some("HRRHCAPIAD0K"),
        (CicsCommand::GetContainer, "BYTEOFFSET") => Some("HRRHCAPIAG0F"),
        (CicsCommand::GetMain, "EXECUTABLE") => Some("HRRHCAPIAG0I"),
        (CicsCommand::ReadNext, "NOSUSPEND") => Some("HRRHCAPIAR02"),
        (CicsCommand::ReadPrevious, "NOSUSPEND") => Some("HRRHCAPIAR03"),
        (CicsCommand::Rewrite, "NOSUSPEND") => Some("HRRHCAPIAR0P"),
        _ => None,
    }
}

pub use cobaltite_runtime::cics::{EibKind, CONDITIONS, EIB_FIELDS, EIB_SIZE, KEYS};

/// For all of the PA and PF keys and CLEAR, but not ENTER.
pub const ANY_KEY: &str = "ANYKEY";

/// The name which the EIB has among the EXTERNAL records.
pub const EIB: &str = "DFHEIBLK";
const COMMAREA: &str = "DFHCOMMAREA";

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
                    let constant = &there.program.constants[i];
                    return self.l.with_codes_of(&constant.node, || self.l.literal_text(&constant.value, node)).map(Value::Operand);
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
        let mut place = self.l.place_in(self.l.resolved(name)?, name, subscripts, Length::Sent)?;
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
            let mut part = Part { start, length, width: 1, may_be_empty: self.l.program.settings.allows_empty_parts, can_leave_item: false };
            part.can_leave_item = self.l.can_leave_item(&place, &part);
            place.part = Some(Box::new(part));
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

/// The text of a refusal at a point of CICS which no manual settles (docs/unspecified-behaviour.md,
/// `crates/cobaltite-rules/unspecified/cics.toml`), decided with the policy of the program: the text the
/// place had, with the code of the point and what was searched. No point of CICS has a level which
/// accepts it (`crates/cobaltite-rules/tests/unspecified_cics.rs`), so every policy refuses them.
fn unsettled(decision: Decision, place: &str) -> String {
    match decision {
        Decision::Refuse(r) => r.with(place),
        Decision::Accept { notice, .. } => unreachable!("{}: no point of CICS has a level which accepts it", notice.code),
    }
}

/// The integer which an expression of literals has; none if it has an item, decimals, or more digits than are counted here:
/// then the command tells it during the run.
fn known_integer(e: &Expression) -> Option<i128> {
    match e {
        Expression::Number(n) => n.to_integer(),
        Expression::Negate(e) => known_integer(e)?.checked_neg(),
        Expression::Binary { operator, left, right, .. } => {
            let (a, b) = (known_integer(left)?, known_integer(right)?);
            match operator {
                Operator::Add => a.checked_add(b),
                Operator::Subtract => a.checked_sub(b),
                Operator::Multiply => a.checked_mul(b),
                _ => None,
            }
        }
        _ => None,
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
        // FUNCTION of CICSECM: what becomes of a command which the preprocessor of Enterprise Developer does not
        // support. Without it, the default, the compiler gives an error, and such a command is refused below.
        if let Some(function) = self.program.settings.cics_ecm_function {
            let is_it = |command: &&&str| {
                let mut words = command.split(' ');
                words.next() == Some(first.as_str()) && words.all(|w| all.iter().any(|o| o.0 == w))
            };
            if ED_UNSUPPORTED.iter().any(|c| is_it(&c)) {
                if function == CicsUnsupported::Noop {
                    // "サポートされていない関数をコメントとして扱う" (HRCORHCPRE02): nothing is done.
                    return Ok(());
                }
                // "実行時に異常終了する" (HRCORHCPRE02), with the abend code FUNC: "これは、プリプロセッサによってサポート
                // 対象外として識別された EXEC CICS コマンドの実行と /CICSECM(FUNCTION=ABEND) ... の指定によって発生します"
                // (HCOMCMDEVES009). An abend is no condition, so RESP and NOHANDLE do not keep it off.
                let code = self.alphanumeric_bytes_of("FUNC", &s)?;
                let options = vec![("ABCODE".to_string(), CicsValue::Name(Operand::Text(code), 4))];
                let command = Cics { text: text_of(&s), command: CicsCommand::Abend, function: [0x0e, 0x0c], options, resp: None, resp2: None, handled: false };
                let then = self.block();
                self.end(End::Cics { command: Box::new(command), then }, exec, then);
                return Ok(());
            }
        }
        let fits = |f: &&Form| f.words[0] == first && f.words[1..].iter().all(|w| all.iter().any(|o| o.0 == *w));
        let Some(form) = COMMANDS.iter().find(fits) else {
            let is_known = COMMANDS.iter().any(|f| f.words[0] == first);
            let second = all.first().filter(|_| is_known).map_or(String::new(), |o| format!(" {}", o.0));
            if first == "WEB" && matches!(second.trim(), "OPEN" | "CLOSE" | "CONVERSE") {
                return error(&s, format!("not supported: EXEC CICS WEB{second}, which is of CICS as an HTTP client, as the description has no server"));
            }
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
                    // An option of the API reference of CICS which the page of the command in Enterprise Developer does
                    // not list. Its preprocessor reports an option which is not valid as an error (COBEC1210E), and one
                    // which it does not support as an error too unless CICSECM has OPTION, which then makes it a comment
                    // or an abend (COBEC1213E, HRCORHCPRE05). No page tells which of the two these are, so they are
                    // refused for Micro Focus, with or without OPTION; IBM takes them as the API reference has them.
                    if let Some(page) = unlisted_by_enterprise_developer(form.command, option).filter(|_| self.dialect().cics_options_of_enterprise_developer) {
                        return error(node, format!(
                            "not supported: the option {option} of EXEC CICS {name} for Micro Focus, as {page} of Enterprise Developer \
                             does not list it, and no page tells whether its preprocessor takes it as an option which is not valid \
                             (COBEC1210E), or as one which it does not support, an error without CICSECM(OPTION=...) and with it a \
                             comment or an abend (COBEC1213E, HRCORHCPRE05)"
                        ));
                    }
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
                    match &value {
                        CicsValue::Target(p) => self.unbounded_received(p, node)?,
                        CicsValue::Area(a) if receives(form.command, option) => self.unbounded_received(&a.place, node)?,
                        _ => {}
                    }
                    // As `count` of cobaltite-description tells of an item during the run.
                    if let CicsValue::Number(e) = &value {
                        if let Some(n) = known_integer(e).filter(|n| i64::try_from(*n).is_err()) {
                            return error(node, format!("{option} of EXEC CICS {name} is {n}, which does not fit into the 8 bytes of a doubleword, the largest binary number of a command"));
                        }
                    }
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
        // With NOLENGTH the translator makes no length for a command which leaves it out but has a data area as its
        // source or target (APG SC34-7401-00, p. 91): the length "must be specified" then, as in C (APR SC34-7402-00,
        // p. 10), and CICS would get none. Each data area has the length options of its page: FROMLENGTH and
        // STATUSLEN or LENGTH of STATUSTEXT, VALUELENGTH, and NAMELENGTH of HTTPHEADER, FORMFIELD and QUERYPARM of WEB;
        // LISTLENGTH of SYMBOLLIST of DOCUMENT CREATE.
        // Without LENGTH, RESOURCE of ENQ and DEQ is the address (APR p. 200), not a data area whose length is made.
        // FLENGTH, of the commands which have no LENGTH, is refused as well: the pages speak of LENGTH, and of
        // "certain lengths" which the translator makes (APR p. 10), but not of whether NOLENGTH keeps it from making
        // FLENGTH.
        if !self.program.settings.cics_default_length {
            let pages = "(CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 91; Application Programming Reference SC34-7402-00, p. 10)";
            let takes = |name: &str| form.options.iter().any(|(o, w)| *o == name && matches!(w, Count | OptCount));
            let is_web = form.words[0] == "WEB";
            // TEXT of SEND TEXT is no data area, but a word of the command.
            let is_area = |name: &str| form.options.iter().any(|(o, w)| *o == name && matches!(w, Bytes | OptBytes));
            let areas = ["FROM", "INTO", "COMMAREA", "TEXT", "BINARY", "VALUE", "SYMBOLLIST", "STATUSTEXT", "HTTPHEADER", "FORMFIELD", "QUERYPARM"];
            for area in areas.into_iter().filter(|a| given(a) && is_area(a)) {
                let lengths: &[&str] = match (area, is_web) {
                    ("FROM", true) => &["FROMLENGTH"],
                    ("HTTPHEADER" | "FORMFIELD" | "QUERYPARM", true) => &["NAMELENGTH"],
                    ("STATUSTEXT", true) => &["STATUSLEN", "LENGTH"],
                    ("VALUE", true) => &["VALUELENGTH"],
                    ("SYMBOLLIST", _) if form.command == CicsCommand::DocumentCreate => &["LISTLENGTH"],
                    _ => &["LENGTH", "FLENGTH"],
                };
                let taken: Vec<&str> = lengths.iter().copied().filter(|l| takes(l)).collect();
                match taken.first() {
                    None => {}
                    Some(_) if taken.iter().any(|l| given(l)) => {}
                    Some(&"FLENGTH") => {
                        return error(&s, format!(
                            "not supported: EXEC CICS {name} without FLENGTH, as with NOLENGTH the translator of CICS makes no LENGTH, \
                             and no page tells whether it makes FLENGTH then {pages}"
                        ));
                    }
                    Some(length) => {
                        return error(&s, format!(
                            "not supported: EXEC CICS {name} without {length}, as with NOLENGTH the translator of CICS makes no length \
                             for {area}, which then has to be given {pages}"
                        ));
                    }
                }
            }
            // Without FROM the name of the data area "defaults to the name of the map suffixed with an O" (APR, SEND MAP),
            // and no page tells whether the translator makes its LENGTH then.
            if form.command == CicsCommand::SendMap && !given("FROM") && !given("MAPONLY") && !given("LENGTH") {
                return error(&s, format!(
                    "not supported: EXEC CICS {name} without FROM and LENGTH, as with NOLENGTH the translator of CICS makes no \
                     length, and no page tells whether it makes one for the record of the map which it takes for FROM {pages}"
                ));
            }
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
            let place = format!("not supported: EXEC CICS {name} with both COMMAREA and CHANNEL, as the API reference does not say what the program gets then");
            return error(&s, unsettled(registry().decide("UCI051", &self.program.settings.rules.unspecified), &place));
        }
        if matches!(form.command, CicsCommand::ReadTs | CicsCommand::ReadTd | CicsCommand::Read | CicsCommand::ReadNext | CicsCommand::ReadPrevious)
            && !given("INTO") && !given("SET") {
            return error(&s, format!("EXEC CICS {} needs INTO or SET", form.command.name()));
        }
        // "If you specify UPDATE, you must also specify TOKEN" (dfhp4_readnext, dfhp4_readprev).
        if matches!(form.command, CicsCommand::ReadNext | CicsCommand::ReadPrevious) && given("UPDATE") && !given("TOKEN") {
            return error(&s, format!("EXEC CICS {} with UPDATE needs TOKEN", form.command.name()));
        }
        if form.command == CicsCommand::Delete && given("TOKEN") && given("RIDFLD") {
            return error(&s, "not supported: EXEC CICS DELETE with both TOKEN and RIDFLD, as the API reference only has TOKEN for the record of a READ UPDATE");
        }
        if given("SET") && form.command == CicsCommand::Retrieve {
            return error(&s, "not supported: EXEC CICS RETRIEVE with SET, as no version of the API reference or of the programming guide of CICS says until when what it addresses stays valid");
        }
        if given("SET") && matches!(form.command, CicsCommand::ReadTs | CicsCommand::ReadTd) {
            let length = out.iter().find(|(o, _)| *o == "LENGTH").map(|(_, v)| v);
            match length {
                // "If you specify the SET option, the LENGTH must be specified"
                None if form.command != CicsCommand::ReadTd => return error(&s, format!("EXEC CICS {} needs LENGTH with SET", form.command.name())),
                Some(_) if form.command == CicsCommand::ReadTd => {
                    return error(&s, "not supported: EXEC CICS READQ TD with SET and LENGTH, as the API reference only tells what LENGTH is with INTO");
                }
                Some(CicsValue::Number(e)) if !matches!(e, Expression::Item(_)) => {
                    return error(&s, format!("LENGTH of EXEC CICS {} with SET needs an item, which it sets", form.command.name()));
                }
                _ => {}
            }
        }
        if form.command == CicsCommand::Cancel && !given("REQID") {
            return error(&s, "not supported: EXEC CICS CANCEL without REQID, which cancels a POST, and POST is not done here");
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
            if receives(form.command, option) {
                self.unbounded_received(&place, &s)?;
            }
            out.push((option, CicsValue::Area(Argument { length: ArgumentLength::OfPlace, end: self.end_of(&place), place, passing: Passing::Reference, is_copy: false, null: false, below_01: false  })));
        }
        let options = out.into_iter().map(|(name, value)| (name.to_string(), value)).collect();
        let command = Cics { text: text_of(&s), command: form.command, function: form.function, options, resp, resp2, handled };
        let then = self.block();
        self.end(End::Cics { command: Box::new(command), then }, exec, then);
        Ok(())
    }

    /// The record of a map which a command uses without saying so.
    fn map_record(&self, options: &[(&'static str, CicsValue)], suffix: &str, s: &Rc<Tree>) -> Result<Place> {
        let name = options.iter().find_map(|o| match o {
            ("MAP", CicsValue::Name(Operand::Text(t), _)) => Some(t),
            _ => None,
        });
        // The characters of the literal in the encoding of the source, as the names of the items.
        let name = name.map(|t| self.name_of(t, "MAP", s)).transpose()?.map(|n| n.trim().to_uppercase());
        let Some(name) = name else { return error(s, "FROM or INTO is needed if the name of the map is not a literal") };
        let name = format!("{name}{suffix}");
        for l in self.outwards() {
            let items = &l.program.items;
            let is_it = |i: &ItemId| items[*i].name.as_deref() == Some(&name) && items[*i].parent.is_none() && !l.program.is_in_type(*i);
            if let Some(i) = (0..items.len()).find(is_it) {
                let target = Target { program: l.id, definition: Definition::Item(i) };
                let place = self.place_in(Some(target), &items[i].node, Vec::new(), Length::Sent)?;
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
            (Bytes | OptBytes, Value::Operand(Operand::Item(p))) => CicsValue::Area(Argument { length: ArgumentLength::OfPlace, end: self.end_of(&p), place: text(p), passing: Passing::Reference, is_copy: false, null: false, below_01: false  }),
            (Bytes | OptBytes, Value::Operand(Operand::Text(t))) => {
                let place = self.temporary(&text_of(node), t.len(), crate::lower::Lifetime::Statement);
                self.add(Operation::Move { from: Operand::Text(t), to: vec![place.clone()] }, exec);
                // It has storage of its own.
                CicsValue::Area(Argument { length: ArgumentLength::OfPlace, end: Some(place.address + place.size), place, passing: Passing::Reference, is_copy: false, null: false, below_01: false  })
            }
            (Count | OptCount, value) => CicsValue::Number(self.integer_of(value, node)?),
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
    /// DFHCOMMAREA is its first parameter then, if it has it. With NOLINKAGE of
    /// the translator, or LINKAGE=NO of CICSECM, the translator does not "supply
    /// missing DFHEIBLK and DFHCOMMAREA statements" nor declare the EIB (CICS TS
    /// 5.3 Application Programming Guide SC34-7401-00, p. 91; HRCORHCPRE04 of
    /// Enterprise Developer 11.0): the parameters are those of its header, and it
    /// reaches the EIB and the COMMAREA with ADDRESS EIB and ADDRESS COMMAREA. What
    /// it reads of the EIB through records of its own is in [`Lowerer::eib_overlays`].
    pub fn cics_header(&self, division: &Rc<Tree>, mut parameters: Vec<ItemId>) -> (Option<CicsArea>, Vec<ItemId>) {
        let items = &self.program.items;
        let is_commarea = |i: &ItemId| {
            let item = &items[*i];
            item.section == Section::Linkage && item.parent.is_none() && item.name.as_deref() == Some(COMMAREA)
        };
        let linkage = self.program.settings.cics_linkage;
        let commarea = (0..items.len()).find(is_commarea).filter(|_| linkage && self.program.parent.is_none());
        let has_names = self.uses_eib(|n| n == EIB || EIB_FIELDS.iter().any(|f| f.0 == n));
        if !has_command(division) && !has_names && commarea.is_none_or(|c| parameters.contains(&c)) {
            return (None, parameters);
        }
        if let Some(c) = commarea {
            parameters.retain(|p| *p != c);
            parameters.insert(0, c);
        }
        let uses = EIB_FIELDS.iter().map(|f| f.0).filter(|f| self.uses_eib(|n| n == *f)).collect();
        (Some(CicsArea { has_commarea: commarea.is_some(), linkage, uses }), parameters)
    }

    /// What a program for CICS which went through the translator with NOLINKAGE
    /// cannot have here: a name of the EIB which it does not declare, as the
    /// translator does not declare it then. Its parameters are refused when CICS
    /// enters it, by the runtime, as CALL gives them as without CICS.
    pub fn without_linkage(&self) -> Vec<Error> {
        if self.program.settings.cics_linkage || self.cics_area.is_none() {
            return Vec::new();
        }
        let is_eib = |n: &str| n == EIB || EIB_FIELDS.iter().any(|f| f.0 == n);
        let names = self.program.references.iter().filter(|r| r.outcome == Outcome::BuiltIn && is_eib(&r.name));
        names
            .map(|r| Error {
                position: position(&r.node),
                text: format!("not supported: {}, which the program does not declare, as with NOLINKAGE or LINKAGE=NO the translator of CICS does not declare the EIB (CICS TS 5.3 Application Programming Guide SC34-7401-00, p. 91; HRCORHCPRE04)", r.name),
            })
            .collect()
    }

    /// The fields of the EIB which the program reads through records of its own,
    /// by where they are in the EIB, not by their names: a record of the LINKAGE
    /// SECTION gets the address of the EIB with `EXEC CICS ADDRESS EIB(ADDRESS OF
    /// record)`, or with `ADDRESS EIB(pointer)` and then `SET ADDRESS OF record TO
    /// pointer` (ADDRESS EIB, CICS TS 5.3 Application Programming Reference
    /// SC34-7402-00, pp. 38-39; "you can provide COBOL copybooks", NOLINKAGE, p. 91 of the
    /// Application Programming Guide). Each name in such a record uses the fields
    /// of the EIB which its bytes, those of the whole table in a table, cover. The
    /// description of the input has to give these, as for the names of the EIB.
    ///
    /// Refused, as which fields are read cannot be told then: the pointer used in
    /// any other way (moved, passed, compared, in the LINKAGE SECTION, GLOBAL or
    /// EXTERNAL), ADDRESS OF such a record used in any other way, such a record
    /// GLOBAL, and the EIB as a whole, `DFHEIBLK` of the translator, other than as
    /// an argument of CALL, whose program for CICS gets it as its EIB.
    pub fn eib_overlays(&self, division: &Rc<Tree>) -> (Vec<&'static str>, Vec<Error>) {
        let p = &self.program;
        let items = &p.items;
        let qualifying = qualifiers(division);
        // The one reference in a part of the program: whether it is to this program, its item, and its node.
        let item_of = |node: &Rc<Tree>| {
            let all = subtree(node);
            let found: Vec<_> = p.references.iter().filter(|r| all.contains(&Rc::as_ptr(&r.node)) && !qualifying.contains(&Rc::as_ptr(&r.node))).collect();
            match found.as_slice() {
                [r] => match r.outcome {
                    Outcome::Resolved(Target { program, definition: Definition::Item(i) }) => Some((program == self.id, i, Rc::as_ptr(&r.node))),
                    _ => None,
                },
                _ => None,
            }
        };
        let mut errors = Vec::new();
        let fail = |node: &Rc<Tree>, text: String| Error { position: position(node), text };
        let why = "as which fields of the EIB are read through it cannot be told here, and the description of the input gives only some (ADDRESS EIB, CICS TS 5.3 Application Programming Reference SC34-7402-00, pp. 38-39)";
        let (mut pointers, mut records, mut allowed) = (HashSet::new(), HashSet::new(), HashSet::new());
        let mut execs = Vec::new();
        all_named(division, "execCICSStatement", &mut execs);
        for exec in &execs {
            let Some(s) = exec.child_named("cicsStatement") else { continue };
            if s.child_named("command").map(|c| upper(&c)).as_deref() != Some("ADDRESS") {
                continue;
            }
            for (_, value, option) in options(&s).into_iter().filter(|o| o.0 == "EIB") {
                let Some(v) = value else { continue };
                let words = v.children_named("cobolWord");
                let names: Vec<String> = words.iter().map(|w| upper(w)).collect();
                let text: String = upper(&v).split_whitespace().collect();
                let (word, is_pointer) = match names.as_slice() {
                    [n] if text == *n => (&words[0], true),
                    [a, o, n] if a == "ADDRESS" && o == "OF" && text == format!("ADDRESSOF{n}") => (&words[2], false),
                    _ => {
                        errors.push(fail(&option, format!("not supported: ADDRESS EIB({}), {why}", text_of(&v).trim())));
                        continue;
                    }
                };
                let node = match item_of(word) {
                    Some((true, i, node)) if is_pointer => {
                        pointers.insert(i);
                        node
                    }
                    Some((true, i, node)) => {
                        records.insert(p.record_of(i));
                        node
                    }
                    Some((false, _, _)) => {
                        errors.push(fail(word, format!("not supported: {}, which is of a program around this one, in ADDRESS EIB, {why}", upper(word))));
                        continue;
                    }
                    // Refused where the command is lowered.
                    None => continue,
                };
                allowed.insert(node);
            }
        }
        // SET ADDRESS OF record ... TO pointer, and [MF] MOVE pointer TO ADDRESS OF record ...
        let mut sets = Vec::new();
        all_named(division, "setStatement", &mut sets);
        all_named(division, "moveStatement", &mut sets);
        for s in &sets {
            // [MF] A coercion of a pointer tells only the type (orn0QZ4XgkL2ETAB_kfGIw of Visual COBOL 10.0).
            let mut all = address_moves(s);
            let Some(of) = all.pop().filter(|_| all.is_empty()) else { continue };
            let pointer_coercion::From::Value(pointer_coercion::End { node: value, .. }) = of.from else { continue };
            let targets: Vec<_> = of.receivers.into_iter().map(|r| r.node).collect();
            if targets.is_empty() || !targets.iter().all(|t| t.is_node_named("addressOf")) {
                continue;
            }
            let plain = below(&value, "subscript").is_none() && below(&value, "referenceModifier").is_none();
            let Some((true, i, name)) = item_of(&value).filter(|_| plain) else { continue };
            if !pointers.contains(&i) {
                continue;
            }
            allowed.insert(name);
            for t in &targets {
                if let Some((true, r, record)) = item_of(t) {
                    records.insert(p.record_of(r));
                    allowed.insert(record);
                }
            }
        }
        if pointers.is_empty() && records.is_empty() {
            return (Vec::new(), [errors, self.whole_eib(division)].concat());
        }
        self.with_redefinitions(&mut records);
        for &r in &records {
            if items[r].global || items[r].external {
                errors.push(fail(&items[r].node, format!("not supported: {}, which gets the address of the EIB and is GLOBAL or EXTERNAL, {why}", items[r].name.as_deref().unwrap_or("FILLER"))));
            }
        }
        // The records which have the bytes of each pointer: its own, and those which redefine it or which it redefines.
        let mut holding = Vec::new();
        for &i in &pointers {
            let mut same = HashSet::from([p.record_of(i)]);
            self.with_redefinitions(&mut same);
            if same.iter().any(|&r| items[r].section == Section::Linkage || items[r].global || items[r].external) {
                errors.push(fail(&items[i].node, format!("not supported: {}, which gets the address of the EIB and is in the LINKAGE SECTION, GLOBAL or EXTERNAL, or redefines or is redefined by such a record, {why}", items[i].name.as_deref().unwrap_or("FILLER"))));
            }
            holding.push((i, same));
        }
        for r in &p.references {
            let node = Rc::as_ptr(&r.node);
            let Outcome::Resolved(Target { program, definition: Definition::Item(j) }) = r.outcome else { continue };
            if program != self.id || allowed.contains(&node) || qualifying.contains(&node) {
                continue;
            }
            let record = p.record_of(j);
            if holding.iter().any(|(i, same)| same.contains(&record) && overlap(self.item_bytes(*i), self.item_bytes(j))) {
                errors.push(fail(&r.node, format!("not supported: {}, which has the address of the EIB from ADDRESS EIB, or is part of what has it or redefines it, used other than in SET ADDRESS OF a record TO it, {why}", r.name)));
            }
        }
        let reads = self.reads_through(division, &records, &allowed);
        for r in reads.addressed {
            errors.push(fail(&r.node, format!("not supported: ADDRESS OF {}, which has the address of the EIB, other than in SET ADDRESS OF ... TO a pointer from ADDRESS EIB, {why}", r.name)));
        }
        for r in reads.unplaced {
            let place = format!("not supported: {}, in a record which has the address of the EIB, as where it is in the record is not known", r.name);
            errors.push(fail(&r.node, unsettled(registry().decide("UCI052", &self.program.settings.rules.unspecified), &place)));
        }
        (reads.fields, [errors, self.whole_eib(division)].concat())
    }

    /// For each parameter: the bytes from its start which the program reads through it, for when the caller passes
    /// the EIB or a field of it there, `CALL ... USING DFHEIBLK` (see `Program::eib_parameters`). None where that
    /// cannot be told: with the address of the parameter, or through a GLOBAL record, the program can reach any byte
    /// of the EIB, also before the field passed.
    pub fn eib_parameters(&self, division: &Rc<Tree>) -> Vec<Option<Vec<(u64, u64)>>> {
        let parameters = self.parameters.clone();
        parameters
            .iter()
            .map(|&i| {
                // [MF] All of it is copied, see `CopiedParameter`.
                if self.copied_parameters.iter().any(|c| c.item == i) {
                    return None;
                }
                let mut records = HashSet::from([self.program.record_of(i)]);
                self.with_redefinitions(&mut records);
                // Programs which it contains read a GLOBAL record, which are not looked at here.
                if records.iter().any(|&r| self.program.items[r].global) {
                    return None;
                }
                let reads = self.reads_through(division, &records, &HashSet::new());
                (reads.addressed.is_empty() && reads.unplaced.is_empty()).then_some(reads.bytes)
            })
            .collect()
    }

    /// Adds the records of level 01 which redefine these, or which these redefine, as they have the same storage.
    fn with_redefinitions(&self, records: &mut HashSet<ItemId>) {
        let items = &self.program.items;
        loop {
            let more: Vec<ItemId> = (0..items.len())
                .filter(|&i| items[i].parent.is_none() && !records.contains(&i))
                .filter(|&i| items[i].redefines.is_some_and(|r| records.contains(&r)) || records.iter().any(|&r| items[r].redefines == Some(i)))
                .collect();
            if more.is_empty() {
                break;
            }
            records.extend(more);
        }
    }

    /// The bytes of an item from the start of its record: those of the whole table in a table, or of the record
    /// if they move.
    fn item_bytes(&self, i: ItemId) -> Option<(u64, u64)> {
        let items = &self.program.items;
        let (mut top, mut at) = (i, i);
        while let Some(parent) = items[at].parent {
            if items[at].occurs.is_some() {
                top = at;
            }
            at = parent;
        }
        let layout = items[top].layout.as_ref()?;
        if layout.moves {
            let whole = items[at].layout.as_ref()?;
            return Some((0, whole.total()));
        }
        Some((layout.offset, layout.offset + layout.total()))
    }

    /// What the program reads through these records if they have the address of the EIB: the fields of the EIB
    /// which the bytes of each name in them cover. A record passed BY REFERENCE to CALL from its first byte reads
    /// nothing here: the program called is checked when the call passes the EIB to it. `skip`: references which
    /// only take or pass on the address.
    fn reads_through<'p>(&'p self, division: &Rc<Tree>, records: &HashSet<ItemId>, skip: &HashSet<*const Tree>) -> Reads<'p> {
        let p = &self.program;
        let items = &p.items;
        let qualifying = qualifiers(division);
        let addressed = addressed(division);
        // The header and ENTRY name the parameters, which reads nothing.
        let mut declaring = Vec::new();
        all_named(division, "entryStatement", &mut declaring);
        declaring.extend(division.child_named("header"));
        let declaring: HashSet<*const Tree> = declaring.iter().flat_map(subtree).collect();
        let passed = passed_by_reference(division);
        let mut reads = Reads { fields: Vec::new(), bytes: Vec::new(), addressed: Vec::new(), unplaced: Vec::new() };
        if records.is_empty() {
            return reads;
        }
        // From the first byte, and not in a table.
        let at_start = |j: ItemId| {
            let mut at = Some(j);
            while let Some(i) = at {
                if items[i].occurs.is_some() {
                    return false;
                }
                at = items[i].parent;
            }
            self.item_bytes(j).is_some_and(|b| b.0 == 0)
        };
        for r in &p.references {
            let node = Rc::as_ptr(&r.node);
            let Outcome::Resolved(Target { program, definition: Definition::Item(j) }) = r.outcome else { continue };
            if program != self.id || skip.contains(&node) || qualifying.contains(&node) || declaring.contains(&node) || !records.contains(&p.record_of(j)) {
                continue;
            }
            if addressed.contains(&node) {
                reads.addressed.push(r);
                continue;
            }
            if passed.contains(&node) && at_start(j) {
                continue;
            }
            match self.item_bytes(j) {
                Some((start, end)) => {
                    if !reads.bytes.contains(&(start, end)) {
                        reads.bytes.push((start, end));
                    }
                    let covered = EIB_FIELDS.iter().filter(|f| f.1 < end as usize && (start as usize) < f.1 + f.2).map(|f| f.0);
                    for f in covered {
                        if !reads.fields.contains(&f) {
                            reads.fields.push(f);
                        }
                    }
                }
                None => reads.unplaced.push(r),
            }
        }
        reads.fields.sort_by_key(|f| EIB_FIELDS.iter().position(|e| e.0 == *f));
        reads
    }

    /// `DFHEIBLK` of the translator other than as an argument which CALL passes BY REFERENCE, and ADDRESS OF a field
    /// of the EIB (`CALL ... BY VALUE ADDRESS OF EIBTRNID`): which of its fields are read then cannot be told. See
    /// [`Lowerer::eib_overlays`].
    fn whole_eib(&self, division: &Rc<Tree>) -> Vec<Error> {
        // With NOLINKAGE it is refused as a name which the program does not declare, see [`Lowerer::without_linkage`].
        if !self.program.settings.cics_linkage {
            return Vec::new();
        }
        let passed = passed_by_reference(division);
        let qualifying = qualifiers(division);
        let is_left = |n: &Rc<Tree>| qualifying.contains(&Rc::as_ptr(n)) || passed.contains(&Rc::as_ptr(n));
        let whole = self.program.references.iter().filter(|r| r.outcome == Outcome::BuiltIn && r.name == EIB && !is_left(&r.node));
        let mut errors: Vec<Error> = whole
            .map(|r| Error {
                position: position(&r.node),
                text: format!("not supported: {EIB} as a whole, other than as an argument which CALL passes BY REFERENCE, as which fields of the EIB are read through it cannot be told here, and the description of the input gives only some (ADDRESS EIB, CICS TS 5.3 Application Programming Reference SC34-7402-00, pp. 38-39)"),
            })
            .collect();
        // ADDRESS OF a field: with the address, what is read from there, also before the field, cannot be told.
        let addressed = addressed(division);
        let fields = self.program.references.iter().filter(|r| r.outcome == Outcome::BuiltIn && EIB_FIELDS.iter().any(|f| f.0 == r.name));
        errors.extend(fields.filter(|r| addressed.contains(&Rc::as_ptr(&r.node))).map(|r| Error {
            position: position(&r.node),
            text: format!("not supported: ADDRESS OF {}, a field of the EIB, as which fields of the EIB are read through its address cannot be told here (ADDRESS EIB, CICS TS 5.3 Application Programming Reference SC34-7402-00, pp. 38-39)", r.name),
        }));
        errors
    }

    /// Adds the EIB to the EXTERNAL records, unless a program around this one
    /// has it.
    pub fn describe_eib(&mut self) {
        if !self.externals.iter().any(|e| e.name == EIB) {
            self.externals.push(External { name: EIB.into(), external_name: EIB.into(), size: EIB_SIZE, of_file: false, first: 0, nulls: Vec::new() });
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
        let own = self.externals.iter().position(|e| e.name == EIB)?;
        let area = Area::External(crate::ExternalId { own, first: own });
        let place = |address, size, kind| {
            let kind = Rc::new(kind);
            Place { name: name.into(), area, address, size, kind, subscripts: Vec::new(), cut: None, slides: None, part: None, item: None }
        };
        if name == EIB {
            return Some(place(0, EIB_SIZE, Kind::Text));
        }
        let &(_, address, size, kind) = EIB_FIELDS.iter().find(|f| f.0 == name)?;
        let number = |repr, digits| Kind::Number(Number { repr, digits, scale: 0, signed: true, signs: Signs::Ascii });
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

/// The parts with this name, not those of a program which it contains.
fn all_named(node: &Rc<Tree>, name: &str, out: &mut Vec<Rc<Tree>>) {
    for c in node.children().iter().filter(|c| c.is_node()) {
        match c.name() {
            Some("sourceUnit") => {}
            Some(n) if n == name => {
                out.push(c.clone());
                all_named(c, name, out);
            }
            _ => all_named(c, name, out),
        }
    }
}

/// A part of the program and all parts in it.
fn subtree(node: &Rc<Tree>) -> HashSet<*const Tree> {
    let mut out = HashSet::from([Rc::as_ptr(node)]);
    for c in node.children() {
        out.extend(subtree(&c));
    }
    out
}

/// The parts of a program which take the address of a record: ADDRESS OF it and the like.
fn addressed(division: &Rc<Tree>) -> HashSet<*const Tree> {
    let mut nodes = Vec::new();
    crate::pointers::with_address(division, &mut nodes);
    nodes.iter().flat_map(subtree).collect()
}

/// The names which qualify others, `OF` or `IN` and what follows: they read nothing themselves.
fn qualifiers(division: &Rc<Tree>) -> HashSet<*const Tree> {
    let mut nodes = Vec::new();
    all_named(division, "qualifier", &mut nodes);
    nodes.iter().flat_map(subtree).collect()
}

/// What [`Lowerer::reads_through`] finds.
struct Reads<'p> {
    fields: Vec<&'static str>,
    /// The bytes of each name read, from the start of its record.
    bytes: Vec<(u64, u64)>,
    /// ADDRESS OF a name in the records, other than where the address is only passed on.
    addressed: Vec<&'p Reference>,
    /// Names whose place in their record is not known.
    unplaced: Vec<&'p Reference>,
}

/// Whether two ranges of bytes overlap; they may if one is not known.
fn overlap(a: Option<(u64, u64)>, b: Option<(u64, u64)>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.0 < b.1 && b.0 < a.1,
        _ => true,
    }
}

/// The parts of the arguments which CALL passes BY REFERENCE, without ADDRESS OF.
fn passed_by_reference(division: &Rc<Tree>) -> HashSet<*const Tree> {
    let mut calls = Vec::new();
    all_named(division, "callStatement", &mut calls);
    let addressed = addressed(division);
    let groups = calls.iter().flat_map(|c| c.children_named("using")).flat_map(|u| u.children_named("byReference"));
    groups.flat_map(|g| subtree(&g)).filter(|n| !addressed.contains(n)).collect()
}
