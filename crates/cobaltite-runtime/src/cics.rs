//! Names of CICS which both its programs and descriptions of their input have.

/// The conditions, by the number which EIBRESP has: see "EIBRESP" in the
/// documentation.
pub const CONDITIONS: &[(&str, i32)] = &[
    ("NORMAL", 0), ("ERROR", 1), ("RDATT", 2), ("WRBRK", 3), ("EOF", 4), ("EODS", 5), ("EOC", 6), ("INBFMH", 7), ("ENDINPT", 8),
    ("NONVAL", 9), ("NOSTART", 10), ("TERMIDERR", 11), ("FILENOTFOUND", 12), ("NOTFND", 13), ("DUPREC", 14), ("DUPKEY", 15),
    ("INVREQ", 16), ("IOERR", 17), ("NOSPACE", 18), ("NOTOPEN", 19), ("ENDFILE", 20), ("ILLOGIC", 21), ("LENGERR", 22), ("QZERO", 23),
    ("SIGNAL", 24), ("QBUSY", 25), ("ITEMERR", 26), ("PGMIDERR", 27), ("TRANSIDERR", 28), ("ENDDATA", 29), ("INVTSREQ", 30),
    ("EXPIRED", 31), ("RETPAGE", 32), ("RTEFAIL", 33), ("RTESOME", 34), ("TSIOERR", 35), ("MAPFAIL", 36), ("INVERRTERM", 37),
    ("INVMPSZ", 38), ("IGREQID", 39), ("OVERFLOW", 40), ("INVLDC", 41), ("NOSTG", 42), ("JIDERR", 43), ("QIDERR", 44), ("NOJBUFSP", 45),
    ("DSSTAT", 46), ("SELNERR", 47), ("FUNCERR", 48), ("UNEXPIN", 49), ("NOPASSBKRD", 50), ("NOPASSBKWR", 51), ("SEGIDERR", 52),
    ("SYSIDERR", 53), ("ISCINVREQ", 54), ("ENQBUSY", 55), ("ENVDEFERR", 56), ("IGREQCD", 57), ("SESSIONERR", 58), ("SYSBUSY", 59),
    ("SESSBUSY", 60), ("NOTALLOC", 61), ("CBIDERR", 62), ("INVEXITREQ", 63), ("INVPARTNSET", 64), ("INVPARTN", 65), ("PARTNFAIL", 66),
    ("USERIDERR", 69), ("NOTAUTH", 70), ("VOLIDERR", 71), ("SUPPRESSED", 72), ("RESIDERR", 75), ("NOSPOOL", 80), ("TERMERR", 81),
    ("ROLLEDBACK", 82), ("END", 83), ("DISABLED", 84), ("ALLOCERR", 85), ("STRELERR", 86), ("OPENERR", 87), ("SPOLBUSY", 88),
    ("SPOLERR", 89), ("NODEIDERR", 90), ("TASKIDERR", 91), ("TCIDERR", 92), ("DSNNOTFOUND", 93), ("LOADING", 94), ("MODELIDERR", 95),
    ("OUTDESCRERR", 96), ("PARTNERIDERR", 97), ("PROFILEIDERR", 98), ("NETNAMEIDERR", 99), ("LOCKED", 100), ("RECORDBUSY", 101),
    ("UOWNOTFOUND", 102), ("UOWLNOTFOUND", 103), ("LINKABEND", 104), ("CHANGED", 105), ("PROCESSBUSY", 106), ("ACTIVITYBUSY", 107),
    ("PROCESSERR", 108), ("ACTIVITYERR", 109), ("CONTAINERERR", 110), ("EVENTERR", 111), ("TOKENERR", 112), ("NOTFINISHED", 113),
    ("POOLERR", 114), ("TIMERERR", 115), ("SYMBOLERR", 116), ("TEMPLATERR", 117), ("NOTSUPERUSER", 118), ("CSDERR", 119), ("DUPRES", 120),
    ("RESUNAVAIL", 121), ("CHANNELERR", 122), ("CCSIDERR", 123), ("TIMEDOUT", 124), ("CODEPAGEERR", 125), ("INCOMPLETE", 126),
    ("APPNOTFOUND", 127), ("BUSY", 128),
];

/// The keys which HANDLE AID can have, with the character in EIBAID. It is that
/// which DFHAID has, so there is none for those which are not in ASCII.
pub const KEYS: &[(&str, Option<u8>)] = &[
    ("ENTER", Some(b'\'')), ("CLEAR", Some(b'_')), ("CLRPARTN", None), ("LIGHTPEN", Some(b'=')), ("OPERID", Some(b'W')),
    ("TRIGGER", Some(b'"')), ("PA1", Some(b'%')), ("PA2", Some(b'>')), ("PA3", Some(b',')), ("PF1", Some(b'1')), ("PF2", Some(b'2')),
    ("PF3", Some(b'3')), ("PF4", Some(b'4')), ("PF5", Some(b'5')), ("PF6", Some(b'6')), ("PF7", Some(b'7')), ("PF8", Some(b'8')),
    ("PF9", Some(b'9')), ("PF10", Some(b':')), ("PF11", Some(b'#')), ("PF12", Some(b'@')), ("PF13", Some(b'A')), ("PF14", Some(b'B')),
    ("PF15", Some(b'C')), ("PF16", Some(b'D')), ("PF17", Some(b'E')), ("PF18", Some(b'F')), ("PF19", Some(b'G')), ("PF20", Some(b'H')),
    ("PF21", Some(b'I')), ("PF22", None), ("PF23", Some(b'.')), ("PF24", Some(b'<')),
];

/// What a command is, by the words it starts with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CicsCommand {
    Abend,
    Address,
    AskTime,
    Assign,
    Cancel,
    Delay,
    Delete,
    DeleteContainer,
    DeleteTd,
    DeleteTs,
    DocumentCreate,
    DocumentDelete,
    DocumentInsert,
    DocumentRetrieve,
    DocumentSet,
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
    Load,
    MoveContainer,
    Pop,
    Push,
    PurgeMessage,
    PutContainer,
    Read,
    ReadNext,
    ReadPrevious,
    ReadTd,
    ReadTs,
    Receive,
    Release,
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
    SpoolClose,
    SpoolOpen,
    SpoolWrite,
    Start,
    StartBrowse,
    SyncPoint,
    Unlock,
    WebEndBrowseFormField,
    WebEndBrowseHttpHeader,
    WebEndBrowseQueryParm,
    WebExtract,
    WebParseUrl,
    WebReadFormField,
    WebReadHttpHeader,
    WebReadQueryParm,
    WebReadNextFormField,
    WebReadNextHttpHeader,
    WebReadNextQueryParm,
    WebReceive,
    WebRetrieve,
    WebSend,
    WebStartBrowseFormField,
    WebStartBrowseHttpHeader,
    WebStartBrowseQueryParm,
    WebWriteHttpHeader,
    Write,
    WriteTd,
    WriteTs,
    Xctl,
}

impl CicsCommand {
    /// The words a command starts with.
    pub fn name(self) -> &'static str {
        use CicsCommand::*;
        match self {
            Abend => "ABEND",
            Address => "ADDRESS",
            AskTime => "ASKTIME",
            Assign => "ASSIGN",
            Cancel => "CANCEL",
            Delay => "DELAY",
            Delete => "DELETE",
            DeleteContainer => "DELETE CONTAINER",
            DeleteTd => "DELETEQ TD",
            DocumentCreate => "DOCUMENT CREATE",
            DocumentDelete => "DOCUMENT DELETE",
            DocumentInsert => "DOCUMENT INSERT",
            DocumentRetrieve => "DOCUMENT RETRIEVE",
            DocumentSet => "DOCUMENT SET",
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
            Load => "LOAD",
            MoveContainer => "MOVE CONTAINER",
            Pop => "POP HANDLE",
            Push => "PUSH HANDLE",
            PurgeMessage => "PURGE MESSAGE",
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
            Release => "RELEASE",
            Rewrite => "REWRITE",
            Send => "SEND",
            SendControl => "SEND CONTROL",
            SendMap => "SEND",
            SendPage => "SEND PAGE",
            SendText => "SEND TEXT",
            SpoolClose => "SPOOLCLOSE",
            SpoolOpen => "SPOOLOPEN OUTPUT",
            SpoolWrite => "SPOOLWRITE",
            Start => "START",
            StartBrowse => "STARTBR",
            SyncPoint => "SYNCPOINT",
            Unlock => "UNLOCK",
            WebEndBrowseFormField => "WEB ENDBROWSE FORMFIELD",
            WebEndBrowseHttpHeader => "WEB ENDBROWSE HTTPHEADER",
            WebEndBrowseQueryParm => "WEB ENDBROWSE QUERYPARM",
            WebExtract => "WEB EXTRACT",
            WebParseUrl => "WEB PARSE URL",
            WebReadFormField => "WEB READ FORMFIELD",
            WebReadHttpHeader => "WEB READ HTTPHEADER",
            WebReadQueryParm => "WEB READ QUERYPARM",
            WebReadNextFormField => "WEB READNEXT FORMFIELD",
            WebReadNextHttpHeader => "WEB READNEXT HTTPHEADER",
            WebReadNextQueryParm => "WEB READNEXT QUERYPARM",
            WebReceive => "WEB RECEIVE",
            WebRetrieve => "WEB RETRIEVE",
            WebSend => "WEB SEND",
            WebStartBrowseFormField => "WEB STARTBROWSE FORMFIELD",
            WebStartBrowseHttpHeader => "WEB STARTBROWSE HTTPHEADER",
            WebStartBrowseQueryParm => "WEB STARTBROWSE QUERYPARM",
            WebWriteHttpHeader => "WEB WRITE HTTPHEADER",
            Write => "WRITE",
            WriteTd => "WRITEQ TD",
            WriteTs => "WRITEQ TS",
            Xctl => "XCTL",
        }
    }
}

/// The kinds of what the options of a command have: those of a program, or what the code of a
/// compiled one gives for them.
pub trait Parts {
    /// A name, which is a literal or an item.
    type Name: Clone + std::fmt::Debug;
    /// Characters which are used or set.
    type Area: Clone + std::fmt::Debug;
    /// A number which is used.
    type Number: Clone + std::fmt::Debug;
    /// What is set, whether it is a number or not.
    type Target: Clone + std::fmt::Debug;
}

/// An EXEC CICS command. What a command has is after "CICS API commands" in the documentation of
/// CICS Transaction Server for z/OS.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(bound(
    serialize = "P::Name: serde::Serialize, P::Area: serde::Serialize, P::Number: serde::Serialize, P::Target: serde::Serialize",
    deserialize = "P::Name: serde::Deserialize<'de>, P::Area: serde::Deserialize<'de>, P::Number: serde::Deserialize<'de>, P::Target: serde::Deserialize<'de>"
))]
pub struct Command<P: Parts> {
    /// As it is written, without EXEC CICS, and with single spaces.
    pub text: String,
    pub command: CicsCommand,
    /// What EIBFN has after it.
    pub function: [u8; 2],
    /// In the order of the source. `FILE` is also there for DATASET, and `QUEUE` for QNAME.
    pub options: Vec<(String, Value<P>)>,
    /// What these get.
    pub resp: Option<P::Target>,
    pub resp2: Option<P::Target>,
    /// RESP or NOHANDLE: it goes on whatever happened.
    pub handled: bool,
}

/// What the value of an option is.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(bound(
    serialize = "P::Name: serde::Serialize, P::Area: serde::Serialize, P::Number: serde::Serialize, P::Target: serde::Serialize",
    deserialize = "P::Name: serde::Deserialize<'de>, P::Area: serde::Deserialize<'de>, P::Number: serde::Deserialize<'de>, P::Target: serde::Deserialize<'de>"
))]
pub enum Value<P: Parts> {
    None,
    /// A name, which has this length at most.
    Name(P::Name, usize),
    Area(P::Area),
    Number(P::Number),
    Target(P::Target),
    /// The block of a label of the program.
    Label(usize),
}

/// How many bytes the EIB has.
pub const EIB_SIZE: usize = 85;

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
