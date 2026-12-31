//! IBM MQ: the calls of the MQI. A COBOL program makes them with a plain CALL of the name and the
//! copybooks of IBM MQ (CMQV and the others), with no precompiler: IBM MQ 9.4 q023750_ ("Coding
//! MQI applications in COBOL") and q023730_ ("IBM MQ data definition files").
//!
//! A call is known only where its own page of the IBM MQ 9.4.x reference was read, with its
//! parameters and their direction (input, output, input/output): all 25 calls that "Function
//! calls" (q101640_) lists with a COBOL invocation. MQCB_FUNCTION (q101730_) is none of them: "No
//! entry point called MQCB_FUNCTION is provided by the queue manager", so a CALL of that name is a
//! CALL of a program.

use std::collections::HashMap;
use std::rc::Rc;

use cobaltite_core::trees::Tree;
use cobaltite_semantics::Program;

/// How a call uses a parameter, as the `Type: ... - input` line of its page says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Input,
    Output,
    InputOutput,
}

impl Direction {
    /// The `access` of the `USES` edge.
    pub fn access(self) -> &'static str {
        match self {
            Direction::Input => "read",
            Direction::Output => "write",
            Direction::InputOutput => "update",
        }
    }
}

/// A call of the MQI.
#[derive(Debug)]
pub struct Mqi {
    pub name: &'static str,
    /// The page of the IBM MQ reference which names it a call, or which describes it.
    pub page: &'static str,
    /// Its parameters in order, with their direction.
    pub parameters: &'static [(&'static str, Direction)],
}

use Direction::*;

/// The calls of the MQI that are known, by name: each from its own page of IBM MQ 9.4.x (the
/// children of "Function calls", q101640_), with its COBOL invocation and the `Type: ... - input`
/// line of each parameter. CompCode and Reason are always last and output.
pub const CALLS: [Mqi; 25] = [
    Mqi { name: "MQBACK", page: "IBM MQ 9.4 q101690_", parameters: &[("Hconn", Input), ("CompCode", Output), ("Reason", Output)] },
    Mqi { name: "MQBEGIN", page: "IBM MQ 9.4 q101700_", parameters: &[("Hconn", Input), ("BeginOptions", InputOutput), ("CompCode", Output), ("Reason", Output)] },
    Mqi {
        name: "MQBUFMH",
        page: "IBM MQ 9.4 q101710_",
        parameters: &[
            ("Hconn", Input),
            ("Hmsg", Input),
            ("BufMsgHOpts", Input),
            ("MsgDesc", InputOutput),
            ("BufferLength", Input),
            ("Buffer", InputOutput),
            ("DataLength", Output),
            ("CompCode", Output),
            ("Reason", Output),
        ],
    },
    Mqi {
        name: "MQCB",
        page: "IBM MQ 9.4 q101720_",
        parameters: &[
            ("Hconn", Input),
            ("Operation", Input),
            ("CallbackDesc", Input),
            ("Hobj", Input),
            ("MsgDesc", Input),
            ("GetMsgOpts", Input),
            ("CompCode", Output),
            ("Reason", Output),
        ],
    },
    Mqi {
        name: "MQCLOSE",
        page: "IBM MQ 9.4 q101740_",
        parameters: &[("Hconn", Input), ("Hobj", InputOutput), ("Options", Input), ("CompCode", Output), ("Reason", Output)],
    },
    Mqi { name: "MQCMIT", page: "IBM MQ 9.4 q101750_", parameters: &[("Hconn", Input), ("CompCode", Output), ("Reason", Output)] },
    Mqi { name: "MQCONN", page: "IBM MQ 9.4 q101760_", parameters: &[("QMgrName", Input), ("Hconn", Output), ("CompCode", Output), ("Reason", Output)] },
    Mqi {
        name: "MQCONNX",
        page: "IBM MQ 9.4 q101770_",
        parameters: &[("QMgrName", Input), ("ConnectOpts", InputOutput), ("Hconn", Output), ("CompCode", Output), ("Reason", Output)],
    },
    Mqi {
        name: "MQCRTMH",
        page: "IBM MQ 9.4 q101780_",
        parameters: &[("Hconn", Input), ("CrtMsgHOpts", Input), ("Hmsg", Output), ("CompCode", Output), ("Reason", Output)],
    },
    Mqi {
        name: "MQCTL",
        page: "IBM MQ 9.4 q101790_",
        parameters: &[("Hconn", Input), ("Operation", Input), ("ControlOpts", Input), ("CompCode", Output), ("Reason", Output)],
    },
    Mqi { name: "MQDISC", page: "IBM MQ 9.4 q101800_", parameters: &[("Hconn", InputOutput), ("CompCode", Output), ("Reason", Output)] },
    Mqi {
        name: "MQDLTMH",
        page: "IBM MQ 9.4 q101810_",
        parameters: &[("Hconn", Input), ("Hmsg", InputOutput), ("DltMsgHOpts", Input), ("CompCode", Output), ("Reason", Output)],
    },
    Mqi {
        name: "MQDLTMP",
        page: "IBM MQ 9.4 q101820_",
        parameters: &[("Hconn", Input), ("Hmsg", Input), ("DltPropOpts", Input), ("Name", Input), ("CompCode", Output), ("Reason", Output)],
    },
    Mqi {
        name: "MQGET",
        page: "IBM MQ 9.4 q101830_",
        parameters: &[
            ("Hconn", Input),
            ("Hobj", Input),
            ("MsgDesc", InputOutput),
            ("GetMsgOpts", InputOutput),
            ("BufferLength", Input),
            ("Buffer", Output),
            ("DataLength", Output),
            ("CompCode", Output),
            ("Reason", Output),
        ],
    },
    Mqi {
        name: "MQINQ",
        page: "IBM MQ 9.4 q101840_",
        parameters: &[
            ("Hconn", Input),
            ("Hobj", Input),
            ("SelectorCount", Input),
            ("Selectors", Input),
            ("IntAttrCount", Input),
            ("IntAttrs", Output),
            ("CharAttrLength", Input),
            ("CharAttrs", Output),
            ("CompCode", Output),
            ("Reason", Output),
        ],
    },
    Mqi {
        name: "MQINQMP",
        page: "IBM MQ 9.4 q101850_",
        parameters: &[
            ("Hconn", Input),
            ("Hmsg", Input),
            ("InqPropOpts", InputOutput),
            ("Name", InputOutput),
            ("PropDesc", Output),
            ("Type", InputOutput),
            ("ValueLength", Input),
            ("Value", Output),
            ("DataLength", Output),
            ("CompCode", Output),
            ("Reason", Output),
        ],
    },
    Mqi {
        name: "MQMHBUF",
        page: "IBM MQ 9.4 q101860_",
        parameters: &[
            ("Hconn", Input),
            ("Hmsg", Input),
            ("MsgHBufOpts", Input),
            ("Name", Input),
            ("MsgDesc", InputOutput),
            ("BufferLength", Input),
            ("Buffer", Output),
            ("DataLength", Output),
            ("CompCode", Output),
            ("Reason", Output),
        ],
    },
    Mqi {
        name: "MQOPEN",
        page: "IBM MQ 9.4 q101870_",
        parameters: &[("Hconn", Input), ("ObjDesc", InputOutput), ("Options", Input), ("Hobj", Output), ("CompCode", Output), ("Reason", Output)],
    },
    Mqi {
        name: "MQPUT",
        page: "IBM MQ 9.4 q101880_",
        parameters: &[
            ("Hconn", Input),
            ("Hobj", Input),
            ("MsgDesc", InputOutput),
            ("PutMsgOpts", InputOutput),
            ("BufferLength", Input),
            ("Buffer", Input),
            ("CompCode", Output),
            ("Reason", Output),
        ],
    },
    Mqi {
        name: "MQPUT1",
        page: "IBM MQ 9.4 q101890_",
        parameters: &[
            ("Hconn", Input),
            ("ObjDesc", InputOutput),
            ("MsgDesc", InputOutput),
            ("PutMsgOpts", InputOutput),
            ("BufferLength", Input),
            ("Buffer", Input),
            ("CompCode", Output),
            ("Reason", Output),
        ],
    },
    Mqi {
        name: "MQSET",
        page: "IBM MQ 9.4 q101900_",
        parameters: &[
            ("Hconn", Input),
            ("Hobj", Input),
            ("SelectorCount", Input),
            ("Selectors", Input),
            ("IntAttrCount", Input),
            ("IntAttrs", Input),
            ("CharAttrLength", Input),
            ("CharAttrs", Input),
            ("CompCode", Output),
            ("Reason", Output),
        ],
    },
    Mqi {
        name: "MQSETMP",
        page: "IBM MQ 9.4 q101910_",
        parameters: &[
            ("Hconn", Input),
            ("Hmsg", Input),
            ("SetPropOpts", Input),
            ("Name", Input),
            ("PropDesc", InputOutput),
            ("Type", Input),
            ("ValueLength", Input),
            ("Value", Input),
            ("CompCode", Output),
            ("Reason", Output),
        ],
    },
    Mqi { name: "MQSTAT", page: "IBM MQ 9.4 q101920_", parameters: &[("Hconn", Input), ("Type", Input), ("Stat", InputOutput), ("CompCode", Output), ("Reason", Output)] },
    Mqi {
        name: "MQSUB",
        page: "IBM MQ 9.4 q101930_",
        parameters: &[("Hconn", Input), ("SubDesc", InputOutput), ("Hobj", InputOutput), ("Hsub", Output), ("CompCode", Output), ("Reason", Output)],
    },
    Mqi {
        name: "MQSUBRQ",
        page: "IBM MQ 9.4 q101940_",
        parameters: &[("Hconn", Input), ("Hsub", Input), ("Action", Input), ("SubRqOpts", InputOutput), ("CompCode", Output), ("Reason", Output)],
    },
];

/// How many bytes a field of a structure of the MQI takes in its COBOL declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    /// `PIC X(n)` n bytes, `PIC S9(9) BINARY` 4.
    Bytes(usize),
    /// `POINTER`: as long as an address in the storage rules of the program. The pages give no one
    /// size: MQOD_CURRENT_LENGTH "(value differs by platform or version)" (refdev p. 100); a
    /// pointer is 4 bytes in 32-bit and 8 in 64-bit applications ("Coding standards on 64-bit
    /// platforms", refdev p. 972) and is aligned on 16 bytes on IBM i (MQPTR, refdev p. 182).
    Pointer,
    /// An MQCHARV (q094690_), whose COBOL declaration (refdev p. 238) is VSPTR POINTER and four PIC S9(9) BINARY:
    /// a pointer and 16 bytes.
    CharV,
}

impl Size {
    /// Its bytes, where a pointer has `pointer` bytes; none where that is not known.
    pub fn bytes(self, pointer: Option<usize>) -> Option<usize> {
        match self {
            Size::Bytes(n) => Some(n),
            Size::Pointer => pointer,
            Size::CharV => pointer.map(|p| p + 16),
        }
    }
}

/// A field of a structure of the MQI, as its COBOL declaration places it.
#[derive(Debug, PartialEq, Eq)]
pub struct Field {
    pub structure: &'static str,
    pub name: &'static str,
    pub size: Size,
    /// How the calls use it, as the field details say or, where they do not call it an input or an
    /// output field, as their wording implies (noted at the structure).
    pub direction: Direction,
    /// The call, if any, on which it is input/output instead, and when.
    pub except: Option<(&'static str, &'static str)>,
    /// The least Version of the structure at which the queue manager uses it: "The remaining
    /// fields are ignored if Version is less than ..." of the field table.
    pub version: u32,
    pub page: &'static str,
}

impl Field {
    /// How `call` uses it. Where the field details make it input/output on that call only in a
    /// case the source cannot tell (ObjectName of a model queue), it may be written: input/output.
    pub fn direction_on(&self, call: &str) -> Direction {
        match self.except {
            Some((on, _)) if on == call => InputOutput,
            _ => self.direction,
        }
    }

    /// How `call` uses the bytes `from..to` of it, where a pointer has `pointer` bytes. An MQCHARV
    /// which is an output field returns a string, but into the buffer that the caller describes in
    /// it ("Field details for MQCHARV", q094690_, refdev pp. 239-240):
    /// - VSPtr and VSOffset "specify the variable length string", and VSBufSize "must be initialised
    ///   with the length of the buffer provided": input;
    /// - VSLength is where the length is returned (ResObjectString, refdev p. 451): output;
    /// - VSCCSID, "the character set identifier of the variable length string": the pages do not say
    ///   whether the call reads the caller's or returns its own, so it may do both: input/output;
    /// - more than one of them, such as the whole MQCHARV: input/output.
    pub fn direction_of(&self, call: &str, from: usize, to: usize, pointer: Option<usize>) -> Direction {
        match (self.size, self.direction_on(call), pointer) {
            (Size::CharV, Output, Some(p)) if to <= p + 8 => Input,
            (Size::CharV, Output, Some(p)) if from >= p + 8 && to <= p + 12 => Output,
            (Size::CharV, Output, _) => InputOutput,
            (_, direction, _) => direction,
        }
    }
}

/// A field with its place: offset from the start of the structure and length, in bytes.
#[derive(Debug, PartialEq, Eq)]
pub struct Placed {
    pub field: &'static Field,
    pub offset: usize,
    pub length: usize,
}

/// The fields of a structure each after the last (its COBOL declaration has no SYNCHRONIZED, so
/// no slack bytes; the pages state no offsets), as far as their places are known: up to the first
/// one whose size depends on a pointer if `pointer`, the bytes of an address, is not known.
pub fn placed(fields: &'static [Field], pointer: Option<usize>) -> Vec<Placed> {
    let mut out = Vec::new();
    let mut at = 0;
    for field in fields {
        let Some(length) = field.size.bytes(pointer) else { break };
        out.push(Placed { field, offset: at, length });
        at += length;
    }
    out
}

const fn field(structure: &'static str, page: &'static str, name: &'static str, size: Size, direction: Direction, version: u32) -> Field {
    Field { structure, name, size, direction, except: None, version, page }
}

const X4: Size = Size::Bytes(4);
const X48: Size = Size::Bytes(48);
const LONG: Size = Size::Bytes(4);
const IN: Direction = Input;
const OUT: Direction = Output;

const fn mqod(name: &'static str, size: Size, direction: Direction, version: u32) -> Field {
    field("MQOD", "IBM MQ 9.4 q098105_", name, size, direction, version)
}

const MODEL_QUEUE: Option<(&'static str, &'static str)> = Some(("MQOPEN", "the name of a model queue"));

/// MQOD, as the COBOL declaration of IBM MQ 9.4 q098100_ places it (refdev pp. 439-440), with
/// the direction of "Field details for MQOD" (q098105_, refdev pp. 442-452). ObjectName and ObjectQMgrName are "an
/// input/output field for the MQOPEN call when ObjectName is the name of a model queue", "an
/// input-only field in all other cases".
///
/// From ObjectRecPtr on the places depend on the size of a POINTER, which is that of the program:
/// the copybook declares them POINTER and the program runs on the platform it was compiled for.
/// The field table says from which Version each part is used (2 from RecsPresent, 3 from
/// AlternateSecurityId, 4 from ObjectString); a version-1 MQOD ends at 168.
///
/// Three fields are not called input or output; their direction is inferred from the wording:
/// SelectionString input ("If SelectionString is provided ...", p. 451), ResObjectString output
/// ("the ResObjectString will not be returned, but the length will be returned in
/// ResObjectString.VSLength", pp. 451-452), ResolvedType output ("the type of the resolved (base)
/// object being opened", p. 452).
pub const MQOD_FIELDS: [Field; 22] = [
    mqod("StrucId", X4, IN, 1),
    mqod("Version", LONG, IN, 1),
    mqod("ObjectType", LONG, IN, 1),
    Field { except: MODEL_QUEUE, ..mqod("ObjectName", X48, IN, 1) },
    Field { except: MODEL_QUEUE, ..mqod("ObjectQMgrName", X48, IN, 1) },
    mqod("DynamicQName", X48, IN, 1),
    mqod("AlternateUserId", Size::Bytes(12), IN, 1),
    mqod("RecsPresent", LONG, IN, 2),
    mqod("KnownDestCount", LONG, OUT, 2),
    mqod("UnknownDestCount", LONG, OUT, 2),
    mqod("InvalidDestCount", LONG, OUT, 2),
    mqod("ObjectRecOffset", LONG, IN, 2),
    mqod("ResponseRecOffset", LONG, IN, 2),
    mqod("ObjectRecPtr", Size::Pointer, IN, 2),
    mqod("ResponseRecPtr", Size::Pointer, IN, 2),
    mqod("AlternateSecurityId", Size::Bytes(40), IN, 3),
    mqod("ResolvedQName", X48, OUT, 3),
    mqod("ResolvedQMgrName", X48, OUT, 3),
    mqod("ObjectString", Size::CharV, IN, 4),
    mqod("SelectionString", Size::CharV, IN, 4),
    mqod("ResObjectString", Size::CharV, OUT, 4),
    mqod("ResolvedType", LONG, OUT, 4),
];

/// MQCTLO, the ControlOpts of MQCTL (IBM MQ 9.4 q095800_, refdev pp. 291-294): StrucId, Version
/// and Options are input fields. Not told apart: Reserved ("a reserved field. The value must be
/// zero", no direction) and ConnectionArea, which "is an input and output field to the callback
/// function", a direction for the callback, not for MQCTL.
pub const MQCTLO_FIELDS: [Field; 3] = [
    field("MQCTLO", "IBM MQ 9.4 q095800_", "StrucId", X4, IN, 1),
    field("MQCTLO", "IBM MQ 9.4 q095800_", "Version", LONG, IN, 1),
    field("MQCTLO", "IBM MQ 9.4 q095800_", "Options", LONG, IN, 1),
];

/// MQDMHO, the DltMsgHOpts of MQDLTMH (IBM MQ 9.4 q096320_, refdev pp. 310-312): all three
/// input fields.
pub const MQDMHO_FIELDS: [Field; 3] = [
    field("MQDMHO", "IBM MQ 9.4 q096320_", "StrucId", X4, IN, 1),
    field("MQDMHO", "IBM MQ 9.4 q096320_", "Version", LONG, IN, 1),
    field("MQDMHO", "IBM MQ 9.4 q096320_", "Options", LONG, IN, 1),
];

/// MQDMPO, the DltPropOpts of MQDLTMP (IBM MQ 9.4 q096430_, refdev pp. 312-315): all three
/// input fields.
pub const MQDMPO_FIELDS: [Field; 3] = [
    field("MQDMPO", "IBM MQ 9.4 q096430_", "StrucId", X4, IN, 1),
    field("MQDMPO", "IBM MQ 9.4 q096430_", "Version", LONG, IN, 1),
    field("MQDMPO", "IBM MQ 9.4 q096430_", "Options", LONG, IN, 1),
];

/// MQIMPO, the InqPropOpts of MQINQMP (IBM MQ 9.4 q097210_, refdev pp. 367-376). StrucId, Version
/// and Options are input fields; ReturnedEncoding and ReturnedCCSID are "On output" the encoding
/// and character set of the value. RequestedEncoding and RequestedCCSID are not called input fields
/// where they are described (p. 375), but Options speaks of "the input value of RequestedCCSID and
/// RequestedEncoding" (p. 371): input.
///
/// From Reserved1 on the places are not known: the COBOL declaration (refdev p. 368) gives
/// Reserved1 no PICTURE, ReturnedName only three of the five fields of an MQCHARV, and TypeString,
/// an MQCHAR8, PIC S9(9) BINARY.
pub const MQIMPO_FIELDS: [Field; 7] = [
    field("MQIMPO", "IBM MQ 9.4 q097210_", "StrucId", X4, IN, 1),
    field("MQIMPO", "IBM MQ 9.4 q097210_", "Version", LONG, IN, 1),
    field("MQIMPO", "IBM MQ 9.4 q097210_", "Options", LONG, IN, 1),
    field("MQIMPO", "IBM MQ 9.4 q097210_", "RequestedEncoding", LONG, IN, 1),
    field("MQIMPO", "IBM MQ 9.4 q097210_", "RequestedCCSID", LONG, IN, 1),
    field("MQIMPO", "IBM MQ 9.4 q097210_", "ReturnedEncoding", LONG, OUT, 1),
    field("MQIMPO", "IBM MQ 9.4 q097210_", "ReturnedCCSID", LONG, OUT, 1),
];

/// MQSMPO, the SetPropOpts of MQSETMP (IBM MQ 9.4 q100270_, refdev pp. 555-559): all five
/// "always an input field".
pub const MQSMPO_FIELDS: [Field; 5] = [
    field("MQSMPO", "IBM MQ 9.4 q100270_", "StrucId", X4, IN, 1),
    field("MQSMPO", "IBM MQ 9.4 q100270_", "Version", LONG, IN, 1),
    field("MQSMPO", "IBM MQ 9.4 q100270_", "Options", LONG, IN, 1),
    field("MQSMPO", "IBM MQ 9.4 q100270_", "ValueEncoding", LONG, IN, 1),
    field("MQSMPO", "IBM MQ 9.4 q100270_", "ValueCCSID", LONG, IN, 1),
];

/// MQSRO, the SubRqOpts of MQSUBRQ (IBM MQ 9.4 q100400_, refdev pp. 559-561): StrucId and
/// Version input, NumPubs "an output field". Options is not called an input field; "One of the
/// following options must be specified" implies it: inferred input.
pub const MQSRO_FIELDS: [Field; 4] = [
    field("MQSRO", "IBM MQ 9.4 q100400_", "StrucId", X4, IN, 1),
    field("MQSRO", "IBM MQ 9.4 q100400_", "Version", LONG, IN, 1),
    field("MQSRO", "IBM MQ 9.4 q100400_", "Options", LONG, IN, 1),
    field("MQSRO", "IBM MQ 9.4 q100400_", "NumPubs", LONG, OUT, 1),
];

const fn mqsts(name: &'static str, size: Size, direction: Direction, version: u32) -> Field {
    field("MQSTS", "IBM MQ 9.4 q100520_", name, size, direction, version)
}

/// MQSTS, the Stat of MQSTAT (IBM MQ 9.4 q100520_, refdev pp. 562-571): StrucId and Version
/// input, all others output; from ObjectString on used only from Version 2 ("The remaining fields
/// are ignored if Version is less than MQSTS_VERSION_2"). The members of ObjectString and SubName:
/// [`Field::direction_of`].
pub const MQSTS_FIELDS: [Field; 16] = [
    mqsts("StrucId", X4, IN, 1),
    mqsts("Version", LONG, IN, 1),
    mqsts("CompCode", LONG, OUT, 1),
    mqsts("Reason", LONG, OUT, 1),
    mqsts("PutSuccessCount", LONG, OUT, 1),
    mqsts("PutWarningCount", LONG, OUT, 1),
    mqsts("PutFailureCount", LONG, OUT, 1),
    mqsts("ObjectType", LONG, OUT, 1),
    mqsts("ObjectName", X48, OUT, 1),
    mqsts("ObjectQMgrName", X48, OUT, 1),
    mqsts("ResolvedObjectName", X48, OUT, 1),
    mqsts("ResolvedQMgrName", X48, OUT, 1),
    mqsts("ObjectString", Size::CharV, OUT, 2),
    mqsts("SubName", Size::CharV, OUT, 2),
    mqsts("OpenOptions", LONG, OUT, 2),
    mqsts("SubOptions", LONG, OUT, 2),
];

/// The fields of the structure that a parameter is, where they are known: MQOD for ObjDesc, the
/// parameter of MQOPEN (q101870_) and MQPUT1 (q101890_) that "The MQOD Object descriptor structure
/// is used to specify" (q098100_), and the option structures of MQCTL, MQDLTMH, MQDLTMP, MQINQMP,
/// MQSETMP, MQSTAT and MQSUBRQ, each the parameter of one call.
pub fn fields_of(parameter: &str) -> &'static [Field] {
    match parameter {
        "ObjDesc" => &MQOD_FIELDS,
        "ControlOpts" => &MQCTLO_FIELDS,
        "DltMsgHOpts" => &MQDMHO_FIELDS,
        "DltPropOpts" => &MQDMPO_FIELDS,
        "InqPropOpts" => &MQIMPO_FIELDS,
        "SetPropOpts" => &MQSMPO_FIELDS,
        "Stat" => &MQSTS_FIELDS,
        "SubRqOpts" => &MQSRO_FIELDS,
        _ => &[],
    }
}

/// The call of the MQI of this name, if it is one.
pub fn call(name: &str) -> Option<&'static Mqi> {
    let name = name.trim().to_uppercase();
    CALLS.iter().find(|c| c.name == name)
}

/// A CALL statement of the program that is a call of the MQI: the MQI, and whether its
/// arguments are as its parameters (as many, none omitted).
pub(crate) struct Made {
    pub mqi: &'static Mqi,
    pub fits: bool,
}

/// The calls of the MQI of a program, by their statement node.
pub(crate) fn of_program(p: &Program) -> HashMap<*const Tree, Made> {
    let mut out = HashMap::new();
    for c in &p.calls {
        if c.by_cics || c.is_transaction || c.to.len() != 1 {
            continue;
        }
        let Some(mqi) = call(&c.to[0]) else { continue };
        let Some(statement) = statement_of(&c.place) else { continue };
        let fits = c.arguments.as_ref().is_some_and(|all| all.len() == mqi.parameters.len() && all.iter().all(|a| !a.is_omitted));
        out.insert(Rc::as_ptr(&statement), Made { mqi, fits });
    }
    out
}

/// The reason `mq-arguments` of the statements whose arguments are not as the parameters of the
/// call.
pub(crate) fn unknowns(p: &Program) -> HashMap<*const Tree, Vec<&'static str>> {
    of_program(p).into_iter().filter(|(_, m)| !m.fits).map(|(k, _)| (k, vec!["mq-arguments"])).collect()
}

/// The parameter which an argument of a call of the program is in, if the call is one of the MQI
/// whose arguments fit its parameters.
pub(crate) fn parameter(p: &Program, at: (usize, usize)) -> Option<(&'static str, Direction)> {
    made_with(p, at).map(|(_, parameter)| parameter)
}

/// The call of the MQI and the parameter which an argument of a call of the program is in, as
/// [`parameter`].
pub(crate) fn made_with(p: &Program, (call, argument): (usize, usize)) -> Option<(&'static Mqi, (&'static str, Direction))> {
    let c = p.calls.get(call)?;
    if c.by_cics || c.to.len() != 1 {
        return None;
    }
    let mqi = self::call(&c.to[0])?;
    let all = c.arguments.as_ref()?;
    if all.len() != mqi.parameters.len() || all.iter().any(|a| a.is_omitted) {
        return None;
    }
    Some((mqi, *mqi.parameters.get(argument)?))
}

/// An item in an argument of a call of the MQI that lies inside one known field of the structure
/// the argument is passed as.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct FieldUse {
    pub item: usize,
    /// `<parameter>.<field>`.
    pub name: String,
    /// How the call uses the field.
    pub direction: Direction,
    /// The least Version of the structure at which the queue manager uses the field.
    pub version: u32,
}

/// The bytes of a POINTER in the storage rules of `p`, if they are known.
fn pointer_size(p: &Program) -> Option<usize> {
    cobaltite_semantics::storage::size_of(None, &cobaltite_semantics::Usage::Pointer, None, None, &p.settings.rules).ok().map(|n| n as usize)
}

/// The items in `item` of `owner` which lie each inside one known field of the structure that it
/// is passed as (`at`, a call of `caller`), with how the call uses the field. Only where the
/// layouts of the argument and of the item are known and do not move; an item across two fields, or
/// past the known ones, is left out. A POINTER of the structure is as long as one of `owner`, whose
/// storage the item is.
///
/// From the first POINTER on, a field is known only while the argument has an item exactly where
/// each pointer lies (or each whole MQCHARV). A program may declare "the pointer fields as byte
/// strings of the appropriate length", as with `COPY CMQCHRVV REPLACING POINTER BY ==BINARY PIC
/// S9(9)==` (refdev p. 238); where those have another length than a POINTER of the program, all
/// fields after them lie elsewhere.
pub(crate) fn fields_passed(caller: &Program, at: (usize, usize), owner: &Program, item: usize) -> Vec<FieldUse> {
    let Some((mqi, (parameter, _))) = made_with(caller, at) else { return Vec::new() };
    let pointer = pointer_size(owner);
    let mut fields = placed(fields_of(parameter), pointer);
    if fields.is_empty() {
        return Vec::new();
    }
    let Some(base) = owner.items.get(item).and_then(|i| i.layout).filter(|l| !l.moves) else { return Vec::new() };
    // The items in the argument with their places in it.
    let mut inside: Vec<(usize, usize, usize)> = Vec::new();
    let mut todo: Vec<usize> = owner.items[item].children.iter().rev().copied().collect();
    while let Some(i) = todo.pop() {
        let it = &owner.items[i];
        todo.extend(it.children.iter().rev().copied());
        // A REDEFINES or RENAMES describes the same bytes again; a level 66 is no part of it.
        if it.renames.is_some() {
            continue;
        }
        let Some(l) = it.layout.filter(|l| !l.moves && l.offset >= base.offset) else { continue };
        inside.push((i, (l.offset - base.offset) as usize, (l.offset - base.offset + l.total()) as usize));
    }
    let is_there = |from: usize, to: usize| inside.iter().any(|&(_, a, b)| (a, b) == (from, to));
    let shifted = fields.iter().position(|f| match f.field.size {
        Size::Bytes(_) => false,
        _ => !is_there(f.offset, f.offset + f.length) && !pointer.is_some_and(|p| is_there(f.offset, f.offset + p)),
    });
    fields.truncate(shifted.unwrap_or(fields.len()));
    let mut out = Vec::new();
    for (i, from, to) in inside {
        let Some(f) = fields.iter().find(|f| f.offset <= from && to <= f.offset + f.length && from < to) else { continue };
        let direction = f.field.direction_of(mqi.name, from - f.offset, to - f.offset, pointer);
        out.push(FieldUse { item: i, name: format!("{parameter}.{}", f.field.name), direction, version: f.field.version });
    }
    out
}

fn statement_of(node: &Rc<Tree>) -> Option<Rc<Tree>> {
    let mut at = Some(node.clone());
    while let Some(n) = at {
        if n.is_node_named("statement") {
            return Some(n);
        }
        at = n.parent();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The call `name` rests on `page` and has these parameters in order, with these accesses
    /// (input `read`, output `write`, input/output `update`).
    fn check(name: &str, page: &str, parameters: &[(&str, &str)]) {
        let c = call(name).unwrap_or_else(|| panic!("{name} is no call"));
        assert_eq!(c.page, format!("IBM MQ 9.4 {page}"), "{name}");
        let got: Vec<(&str, &str)> = c.parameters.iter().map(|p| (p.0, p.1.access())).collect();
        assert_eq!(got, parameters, "{name}");
    }

    const CC: (&str, &str) = ("CompCode", "write");
    const RC: (&str, &str) = ("Reason", "write");

    /// IBM MQ 9.4 q101690_ (MQBACK - Back out changes): Hconn input.
    #[test]
    fn mq_back_parameters_q101690() {
        check("MQBACK", "q101690_", &[("Hconn", "read"), CC, RC]);
    }

    /// IBM MQ 9.4 q101700_ (MQBEGIN - Begin unit of work): BeginOptions (MQBO) input/output.
    #[test]
    fn mq_begin_parameters_q101700() {
        check("MQBEGIN", "q101700_", &[("Hconn", "read"), ("BeginOptions", "update"), CC, RC]);
    }

    /// IBM MQ 9.4 q101710_ (MQBUFMH - Convert buffer into message handle): MsgDesc and Buffer
    /// input/output, DataLength output.
    #[test]
    fn mq_bufmh_parameters_q101710() {
        check(
            "mqbufmh",
            "q101710_",
            &[("Hconn", "read"), ("Hmsg", "read"), ("BufMsgHOpts", "read"), ("MsgDesc", "update"), ("BufferLength", "read"), ("Buffer", "update"), ("DataLength", "write"), CC, RC],
        );
    }

    /// IBM MQ 9.4 q101720_ (MQCB - Manage callback): all six input.
    #[test]
    fn mq_cb_parameters_q101720() {
        check(
            "MQCB",
            "q101720_",
            &[("Hconn", "read"), ("Operation", "read"), ("CallbackDesc", "read"), ("Hobj", "read"), ("MsgDesc", "read"), ("GetMsgOpts", "read"), CC, RC],
        );
    }

    /// IBM MQ 9.4 q101740_ (MQCLOSE - Close object): `CALL 'MQCLOSE' USING HCONN, HOBJ, OPTIONS,
    /// COMPCODE, REASON`; Hobj input/output. The 9.1 page of the same ID says the same.
    #[test]
    fn mq_close_parameters_q101740() {
        check("mqclose", "q101740_", &[("Hconn", "read"), ("Hobj", "update"), ("Options", "read"), CC, RC]);
    }

    /// IBM MQ 9.4 q101750_ (MQCMIT - Commit changes): Hconn input.
    #[test]
    fn mq_cmit_parameters_q101750() {
        check("MQCMIT", "q101750_", &[("Hconn", "read"), CC, RC]);
    }

    /// IBM MQ 9.4 q101760_ (MQCONN - Connect queue manager): QMgrName PIC X(48) input, Hconn output.
    #[test]
    fn mq_conn_parameters_q101760() {
        check("MQCONN", "q101760_", &[("QMgrName", "read"), ("Hconn", "write"), CC, RC]);
    }

    /// IBM MQ 9.4 q101770_ (MQCONNX - Connect queue manager (extended)): ConnectOpts (MQCNO)
    /// input/output.
    #[test]
    fn mq_connx_parameters_q101770() {
        check("MQCONNX", "q101770_", &[("QMgrName", "read"), ("ConnectOpts", "update"), ("Hconn", "write"), CC, RC]);
    }

    /// IBM MQ 9.4 q101780_ (MQCRTMH - Create message handle): Hmsg output.
    #[test]
    fn mq_crtmh_parameters_q101780() {
        check("MQCRTMH", "q101780_", &[("Hconn", "read"), ("CrtMsgHOpts", "read"), ("Hmsg", "write"), CC, RC]);
    }

    /// IBM MQ 9.4 q101800_ (MQDISC - Disconnect queue manager): Hconn input/output.
    #[test]
    fn mq_disc_parameters_q101800() {
        check("MQDISC", "q101800_", &[("Hconn", "update"), CC, RC]);
    }

    /// IBM MQ 9.4 q101830_ (MQGET - Get message): MsgDesc and GetMsgOpts input/output, Buffer and
    /// DataLength output.
    #[test]
    fn mq_get_parameters_q101830() {
        check(
            "MQGET",
            "q101830_",
            &[("Hconn", "read"), ("Hobj", "read"), ("MsgDesc", "update"), ("GetMsgOpts", "update"), ("BufferLength", "read"), ("Buffer", "write"), ("DataLength", "write"), CC, RC],
        );
    }

    /// IBM MQ 9.4 q101840_ (MQINQ - Inquire object attributes): IntAttrs and CharAttrs output.
    #[test]
    fn mq_inq_parameters_q101840() {
        check(
            "MQINQ",
            "q101840_",
            &[
                ("Hconn", "read"),
                ("Hobj", "read"),
                ("SelectorCount", "read"),
                ("Selectors", "read"),
                ("IntAttrCount", "read"),
                ("IntAttrs", "write"),
                ("CharAttrLength", "read"),
                ("CharAttrs", "write"),
                CC,
                RC,
            ],
        );
    }

    /// IBM MQ 9.4 q101860_ (MQMHBUF - Convert message handle into buffer): Name (MQCHARV) input,
    /// MsgDesc input/output, Buffer and DataLength output.
    #[test]
    fn mq_mhbuf_parameters_q101860() {
        check(
            "MQMHBUF",
            "q101860_",
            &[
                ("Hconn", "read"),
                ("Hmsg", "read"),
                ("MsgHBufOpts", "read"),
                ("Name", "read"),
                ("MsgDesc", "update"),
                ("BufferLength", "read"),
                ("Buffer", "write"),
                ("DataLength", "write"),
                CC,
                RC,
            ],
        );
    }

    /// IBM MQ 9.4 q101870_ (MQOPEN - Open object): ObjDesc (MQOD) input/output, Hobj output.
    #[test]
    fn mq_open_parameters_q101870() {
        check("MQOPEN", "q101870_", &[("Hconn", "read"), ("ObjDesc", "update"), ("Options", "read"), ("Hobj", "write"), CC, RC]);
    }

    /// IBM MQ 9.4 q101880_ (MQPUT - Put message): MsgDesc and PutMsgOpts input/output, Buffer input.
    #[test]
    fn mq_put_parameters_q101880() {
        check(
            "MQPUT",
            "q101880_",
            &[("Hconn", "read"), ("Hobj", "read"), ("MsgDesc", "update"), ("PutMsgOpts", "update"), ("BufferLength", "read"), ("Buffer", "read"), CC, RC],
        );
    }

    /// IBM MQ 9.4 q101890_ (MQPUT1 - Put one message): ObjDesc, MsgDesc and PutMsgOpts input/output.
    #[test]
    fn mq_put1_parameters_q101890() {
        check(
            "MQPUT1",
            "q101890_",
            &[("Hconn", "read"), ("ObjDesc", "update"), ("MsgDesc", "update"), ("PutMsgOpts", "update"), ("BufferLength", "read"), ("Buffer", "read"), CC, RC],
        );
    }

    /// IBM MQ 9.4 q101900_ (MQSET - Set object attributes): all eight input, IntAttrs and
    /// CharAttrs too (unlike MQINQ).
    #[test]
    fn mq_set_parameters_q101900() {
        check(
            "MQSET",
            "q101900_",
            &[
                ("Hconn", "read"),
                ("Hobj", "read"),
                ("SelectorCount", "read"),
                ("Selectors", "read"),
                ("IntAttrCount", "read"),
                ("IntAttrs", "read"),
                ("CharAttrLength", "read"),
                ("CharAttrs", "read"),
                CC,
                RC,
            ],
        );
    }

    /// IBM MQ 9.4 q101930_ (MQSUB - Register subscription): SubDesc (MQSD) and Hobj input/output,
    /// Hsub output.
    #[test]
    fn mq_sub_parameters_q101930() {
        check("MQSUB", "q101930_", &[("Hconn", "read"), ("SubDesc", "update"), ("Hobj", "update"), ("Hsub", "write"), CC, RC]);
    }

    /// IBM MQ 9.4 q101790_ (MQCTL - Control callbacks): ControlOpts (MQCTLO) input.
    #[test]
    fn mq_ctl_parameters_q101790() {
        check("MQCTL", "q101790_", &[("Hconn", "read"), ("Operation", "read"), ("ControlOpts", "read"), CC, RC]);
    }

    /// IBM MQ 9.4 q101810_ (MQDLTMH - Delete message handle): Hmsg input/output.
    #[test]
    fn mq_dltmh_parameters_q101810() {
        check("MQDLTMH", "q101810_", &[("Hconn", "read"), ("Hmsg", "update"), ("DltMsgHOpts", "read"), CC, RC]);
    }

    /// IBM MQ 9.4 q101820_ (MQDLTMP - Delete message property): all four input.
    #[test]
    fn mq_dltmp_parameters_q101820() {
        check("MQDLTMP", "q101820_", &[("Hconn", "read"), ("Hmsg", "read"), ("DltPropOpts", "read"), ("Name", "read"), CC, RC]);
    }

    /// IBM MQ 9.4 q101850_ (MQINQMP - Inquire message property): InqPropOpts, Name and Type
    /// input/output, PropDesc, Value and DataLength output.
    #[test]
    fn mq_inqmp_parameters_q101850() {
        check(
            "MQINQMP",
            "q101850_",
            &[
                ("Hconn", "read"),
                ("Hmsg", "read"),
                ("InqPropOpts", "update"),
                ("Name", "update"),
                ("PropDesc", "write"),
                ("Type", "update"),
                ("ValueLength", "read"),
                ("Value", "write"),
                ("DataLength", "write"),
                CC,
                RC,
            ],
        );
    }

    /// IBM MQ 9.4 q101910_ (MQSETMP - Set message property): PropDesc input/output, Value input.
    #[test]
    fn mq_setmp_parameters_q101910() {
        check(
            "MQSETMP",
            "q101910_",
            &[
                ("Hconn", "read"),
                ("Hmsg", "read"),
                ("SetPropOpts", "read"),
                ("Name", "read"),
                ("PropDesc", "update"),
                ("Type", "read"),
                ("ValueLength", "read"),
                ("Value", "read"),
                CC,
                RC,
            ],
        );
    }

    /// IBM MQ 9.4 q101920_ (MQSTAT - Retrieve status information): Stat (MQSTS) input/output.
    #[test]
    fn mq_stat_parameters_q101920() {
        check("MQSTAT", "q101920_", &[("Hconn", "read"), ("Type", "read"), ("Stat", "update"), CC, RC]);
    }

    /// IBM MQ 9.4 q101940_ (MQSUBRQ - Subscription request): SubRqOpts (MQSRO) input/output.
    #[test]
    fn mq_subrq_parameters_q101940() {
        check("MQSUBRQ", "q101940_", &[("Hconn", "read"), ("Hsub", "read"), ("Action", "read"), ("SubRqOpts", "update"), CC, RC]);
    }

    /// IBM MQ 9.4 q101640_ (Function calls) lists 25 calls with a COBOL invocation, all known.
    /// MQCB_FUNCTION (q101730_) is not one: "No entry point called MQCB_FUNCTION is provided by
    /// the queue manager", so a CALL of it stays a CALL of a program; nor is a name no page names.
    #[test]
    fn mq_calls_q101640_not_mqcb_function_q101730() {
        assert_eq!(CALLS.len(), 25);
        for name in ["MQCB_FUNCTION", "MQXYZ", "", "MQ"] {
            assert!(call(name).is_none(), "{name}");
        }
        for c in &CALLS {
            assert!(c.parameters.ends_with(&[("CompCode", Output), ("Reason", Output)]), "{}", c.name);
        }
    }

    /// The fields of `fields` with pointers of `pointer` bytes: name, offset, length, access and
    /// version.
    fn layout(fields: &'static [Field], pointer: Option<usize>, call: &str) -> Vec<(&'static str, usize, usize, &'static str, u32)> {
        placed(fields, pointer).iter().map(|p| (p.field.name, p.offset, p.length, p.field.direction_on(call).access(), p.field.version)).collect()
    }

    /// IBM MQ 9.4 q098105_ (Field details for MQOD) and q098100_ (its COBOL declaration): the
    /// fields StrucId to ResponseRecOffset, each after the last, with their direction; ObjectName
    /// PIC X(48) at bytes 12-59 and ObjectQMgrName input, input/output on MQOPEN (a model queue).
    /// The field table: from RecsPresent on used from Version 2, a version-1 MQOD ends at 168.
    #[test]
    fn mqod_fields_q098105() {
        let all = layout(&MQOD_FIELDS, None, "MQPUT1");
        assert_eq!(all.len(), 13, "up to ResponseRecOffset without the size of a POINTER");
        let mut at = 0;
        for (f, (name, offset, length, _, _)) in MQOD_FIELDS.iter().zip(&all) {
            assert_eq!((f.structure, f.page, *name, *offset), ("MQOD", "IBM MQ 9.4 q098105_", f.name, at));
            at += length;
        }
        assert_eq!(at, 192, "version-1 fields end at 168, then six MQLONG");
        assert_eq!(all[3], ("ObjectName", 12, 48, "read", 1));
        assert_eq!(all[6], ("AlternateUserId", 156, 12, "read", 1));
        assert_eq!(all[7], ("RecsPresent", 168, 4, "read", 2));
        let get = |name: &str| MQOD_FIELDS.iter().find(|f| f.name == name).unwrap();
        for name in ["ObjectName", "ObjectQMgrName"] {
            assert_eq!(get(name).except, Some(("MQOPEN", "the name of a model queue")));
            assert_eq!(get(name).direction_on("MQOPEN"), InputOutput);
            assert_eq!(get(name).direction_on("MQPUT1"), Input);
        }
        assert!(MQOD_FIELDS.iter().all(|f| f.direction != InputOutput));
        assert!(MQOD_FIELDS.iter().take(7).all(|f| f.version == 1));
        assert_eq!(fields_of("ObjDesc").len(), 22);
        assert!(fields_of("MsgDesc").is_empty());
    }

    /// IBM MQ 9.4 q098100_ (COBOL declaration: MQOD-OBJECTRECPTR and MQOD-RESPONSERECPTR POINTER,
    /// the MQCHARV groups with VSPTR POINTER, q094690_) and q098105_ (field details): from
    /// ObjectRecPtr on the places follow the size of a POINTER, 8 or 4 bytes ("Coding standards on
    /// 64-bit platforms", refdev p. 972); AlternateSecurityId to ResolvedQMgrName from Version 3,
    /// ObjectString to ResolvedType from Version 4.
    #[test]
    fn mqod_fields_past_the_pointers_q098100_q098105_q094690() {
        let eight = layout(&MQOD_FIELDS, Some(8), "MQOPEN");
        assert_eq!(
            eight[13..],
            [
                ("ObjectRecPtr", 192, 8, "read", 2),
                ("ResponseRecPtr", 200, 8, "read", 2),
                ("AlternateSecurityId", 208, 40, "read", 3),
                ("ResolvedQName", 248, 48, "write", 3),
                ("ResolvedQMgrName", 296, 48, "write", 3),
                ("ObjectString", 344, 24, "read", 4),
                ("SelectionString", 368, 24, "read", 4),
                ("ResObjectString", 392, 24, "write", 4),
                ("ResolvedType", 416, 4, "write", 4),
            ]
        );
        let four = layout(&MQOD_FIELDS, Some(4), "MQOPEN");
        assert_eq!(four.len(), 22);
        assert_eq!((four[15].0, four[15].1), ("AlternateSecurityId", 200));
        assert_eq!(four[21], ("ResolvedType", 396, 4, "write", 4));
    }

    /// IBM MQ 9.4 q094690_ (Field details for MQCHARV, refdev pp. 239-240) and q098105_ (refdev p.
    /// 451): of an MQCHARV that is an output field the call reads VSPtr, VSOffset and VSBufSize
    /// ("must be initialised with the length of the buffer provided") and returns VSLength; VSCCSID
    /// and the whole are input/output. All of an input MQCHARV is input.
    #[test]
    fn mqcharv_members_q094690_q098105() {
        let get = |fields: &'static [Field], name: &str| fields.iter().find(|f| f.name == name).unwrap();
        for p in [4, 8] {
            let members = [(0, p), (p, p + 4), (p + 4, p + 8), (p + 8, p + 12), (p + 12, p + 16), (0, p + 16), (0, p + 8), (p + 4, p + 12)];
            let of = |f: &Field, call: &str| members.map(|(from, to)| f.direction_of(call, from, to, Some(p)).access());
            let output = ["read", "read", "read", "write", "update", "update", "read", "update"];
            assert_eq!(of(get(&MQOD_FIELDS, "ResObjectString"), "MQOPEN"), output);
            assert_eq!(of(get(&MQSTS_FIELDS, "ObjectString"), "MQSTAT"), output);
            assert_eq!(of(get(&MQSTS_FIELDS, "SubName"), "MQSTAT"), output);
            for name in ["ObjectString", "SelectionString"] {
                assert_eq!(of(get(&MQOD_FIELDS, name), "MQOPEN"), ["read"; 8], "{name}");
            }
        }
        assert_eq!(get(&MQOD_FIELDS, "ObjectName").direction_of("MQOPEN", 0, 4, Some(4)), InputOutput);
        assert_eq!(get(&MQOD_FIELDS, "ResolvedQName").direction_of("MQOPEN", 0, 4, Some(4)), Output);
    }

    /// IBM MQ 9.4 q095800_ (MQCTLO, refdev pp. 291-294): StrucId, Version and Options input;
    /// Reserved has no direction and ConnectionArea one for the callback function only, so they
    /// are not told apart. ControlOpts of MQCTL (q101790_).
    #[test]
    fn mqctlo_fields_q095800() {
        assert_eq!(layout(fields_of("ControlOpts"), None, "MQCTL"), [("StrucId", 0, 4, "read", 1), ("Version", 4, 4, "read", 1), ("Options", 8, 4, "read", 1)]);
        assert!(fields_of("ControlOpts").iter().all(|f| (f.structure, f.page) == ("MQCTLO", "IBM MQ 9.4 q095800_")));
    }

    /// IBM MQ 9.4 q096320_ (MQDMHO, refdev pp. 310-312) and q096430_ (MQDMPO, pp. 312-315): three
    /// input fields each. DltMsgHOpts of MQDLTMH (q101810_), DltPropOpts of MQDLTMP (q101820_).
    #[test]
    fn mqdmho_q096320_mqdmpo_q096430_fields() {
        let three = [("StrucId", 0, 4, "read", 1), ("Version", 4, 4, "read", 1), ("Options", 8, 4, "read", 1)];
        assert_eq!(layout(fields_of("DltMsgHOpts"), None, "MQDLTMH"), three);
        assert_eq!(layout(fields_of("DltPropOpts"), None, "MQDLTMP"), three);
        assert!(fields_of("DltMsgHOpts").iter().all(|f| (f.structure, f.page) == ("MQDMHO", "IBM MQ 9.4 q096320_")));
        assert!(fields_of("DltPropOpts").iter().all(|f| (f.structure, f.page) == ("MQDMPO", "IBM MQ 9.4 q096430_")));
    }

    /// IBM MQ 9.4 q097210_ (MQIMPO, refdev pp. 367-376): StrucId, Version, Options input,
    /// ReturnedEncoding and ReturnedCCSID output, RequestedEncoding and RequestedCCSID input ("the
    /// input value of RequestedCCSID and RequestedEncoding", p. 371); nothing from Reserved1 on,
    /// whose COBOL declaration (p. 368) is not complete.
    /// InqPropOpts of MQINQMP (q101850_).
    #[test]
    fn mqimpo_fields_q097210() {
        assert_eq!(
            layout(fields_of("InqPropOpts"), Some(8), "MQINQMP"),
            [
                ("StrucId", 0, 4, "read", 1),
                ("Version", 4, 4, "read", 1),
                ("Options", 8, 4, "read", 1),
                ("RequestedEncoding", 12, 4, "read", 1),
                ("RequestedCCSID", 16, 4, "read", 1),
                ("ReturnedEncoding", 20, 4, "write", 1),
                ("ReturnedCCSID", 24, 4, "write", 1),
            ]
        );
    }

    /// IBM MQ 9.4 q100270_ (MQSMPO, refdev pp. 555-559): five input fields. SetPropOpts of
    /// MQSETMP (q101910_).
    #[test]
    fn mqsmpo_fields_q100270() {
        let all = layout(fields_of("SetPropOpts"), None, "MQSETMP");
        assert_eq!(all.iter().map(|f| (f.0, f.1)).collect::<Vec<_>>(), [("StrucId", 0), ("Version", 4), ("Options", 8), ("ValueEncoding", 12), ("ValueCCSID", 16)]);
        assert!(all.iter().all(|f| f.3 == "read"));
    }

    /// IBM MQ 9.4 q100400_ (MQSRO, refdev pp. 559-561): NumPubs output at 12; Options input,
    /// inferred ("One of the following options must be specified"). SubRqOpts of MQSUBRQ (q101940_).
    #[test]
    fn mqsro_fields_q100400() {
        assert_eq!(
            layout(fields_of("SubRqOpts"), None, "MQSUBRQ"),
            [("StrucId", 0, 4, "read", 1), ("Version", 4, 4, "read", 1), ("Options", 8, 4, "read", 1), ("NumPubs", 12, 4, "write", 1)]
        );
    }

    /// IBM MQ 9.4 q100520_ (MQSTS, refdev pp. 562-571): StrucId and Version input, the others
    /// output; version 1 ends at 224, the MQCHARV fields from Version 2 follow the size of a
    /// POINTER. Stat of MQSTAT (q101920_).
    #[test]
    fn mqsts_fields_q100520() {
        let none = layout(fields_of("Stat"), None, "MQSTAT");
        assert_eq!(none.len(), 12);
        assert_eq!(none[11], ("ResolvedQMgrName", 176, 48, "write", 1));
        assert!(none[2..].iter().all(|f| f.3 == "write") && none[..2].iter().all(|f| f.3 == "read"));
        let eight = layout(fields_of("Stat"), Some(8), "MQSTAT");
        assert_eq!(eight[12..], [("ObjectString", 224, 24, "write", 2), ("SubName", 248, 24, "write", 2), ("OpenOptions", 272, 4, "write", 2), ("SubOptions", 276, 4, "write", 2)]);
    }
}
