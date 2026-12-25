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

/// A field of a structure of the MQI, as its COBOL declaration places it.
#[derive(Debug, PartialEq, Eq)]
pub struct Field {
    pub structure: &'static str,
    pub name: &'static str,
    /// Bytes from the start of the structure, counted from the COBOL declaration (the pages give
    /// no offsets).
    pub offset: usize,
    pub length: usize,
    /// How the calls use it, as the field details say.
    pub direction: Direction,
    /// The call, if any, on which it is input/output instead, and when.
    pub except: Option<(&'static str, &'static str)>,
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
}

const fn mqod(name: &'static str, offset: usize, length: usize, direction: Direction, except: Option<(&'static str, &'static str)>) -> Field {
    Field { structure: "MQOD", name, offset, length, direction, except, page: "IBM MQ 9.4 q098105_" }
}

const MODEL_QUEUE: Option<(&'static str, &'static str)> = Some(("MQOPEN", "the name of a model queue"));

/// The fields of MQOD whose place does not depend on the size of a POINTER: StrucId to
/// ResponseRecOffset, as the COBOL declaration of IBM MQ 9.4 q098100_ places them (X(n) n bytes,
/// S9(9) BINARY 4, no SYNCHRONIZED, so no slack bytes; the pages state no offsets), and with the
/// direction of "Field details for MQOD" (q098105_). ObjectName and ObjectQMgrName are "an
/// input/output field for the MQOPEN call when ObjectName is the name of a model queue", "an
/// input-only field in all other cases".
///
/// From ObjectRecPtr on (ObjectRecPtr, ResponseRecPtr, AlternateSecurityId, ResolvedQName,
/// ResolvedQMgrName, ObjectString, SelectionString, ResObjectString, ResolvedType) the offsets
/// depend on the size of a POINTER, which the pages do not give: those fields are not told apart.
pub const MQOD_FIELDS: [Field; 13] = [
    mqod("StrucId", 0, 4, Input, None),
    mqod("Version", 4, 4, Input, None),
    mqod("ObjectType", 8, 4, Input, None),
    mqod("ObjectName", 12, 48, Input, MODEL_QUEUE),
    mqod("ObjectQMgrName", 60, 48, Input, MODEL_QUEUE),
    mqod("DynamicQName", 108, 48, Input, None),
    mqod("AlternateUserId", 156, 12, Input, None),
    mqod("RecsPresent", 168, 4, Input, None),
    mqod("KnownDestCount", 172, 4, Output, None),
    mqod("UnknownDestCount", 176, 4, Output, None),
    mqod("InvalidDestCount", 180, 4, Output, None),
    mqod("ObjectRecOffset", 184, 4, Input, None),
    mqod("ResponseRecOffset", 188, 4, Input, None),
];

/// The fields of the structure that a parameter is, where they are known: MQOD for ObjDesc, the
/// parameter of MQOPEN (q101870_) and MQPUT1 (q101890_) that "The MQOD Object descriptor structure
/// is used to specify" (q098100_).
pub fn fields_of(parameter: &str) -> &'static [Field] {
    match parameter {
        "ObjDesc" => &MQOD_FIELDS,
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

/// The items in `item` of `owner` which lie each inside one known field of the structure that it
/// is passed as (`at`, a call of `caller`): the item, `<parameter>.<field>`, and how the call uses
/// the field. Only where the layouts of the argument and of the item are known and do not move;
/// an item across two fields, or past the known ones, is left out.
pub(crate) fn fields_passed(caller: &Program, at: (usize, usize), owner: &Program, item: usize) -> Vec<(usize, String, Direction)> {
    let Some((mqi, (parameter, _))) = made_with(caller, at) else { return Vec::new() };
    let fields = fields_of(parameter);
    if fields.is_empty() {
        return Vec::new();
    }
    let Some(base) = owner.items.get(item).and_then(|i| i.layout).filter(|l| !l.moves) else { return Vec::new() };
    let mut out = Vec::new();
    let mut todo: Vec<usize> = owner.items[item].children.iter().rev().copied().collect();
    while let Some(i) = todo.pop() {
        let it = &owner.items[i];
        todo.extend(it.children.iter().rev().copied());
        // A REDEFINES or RENAMES describes the same bytes again; a level 66 is no part of it.
        if it.renames.is_some() {
            continue;
        }
        let Some(l) = it.layout.filter(|l| !l.moves && l.offset >= base.offset) else { continue };
        let (from, to) = ((l.offset - base.offset) as usize, (l.offset - base.offset + l.total()) as usize);
        if let Some(f) = fields.iter().find(|f| f.offset <= from && to <= f.offset + f.length && from < to) {
            out.push((i, format!("{parameter}.{}", f.name), f.direction_on(mqi.name)));
        }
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

    /// IBM MQ 9.4 q098105_ (Field details for MQOD) and q098100_ (its COBOL declaration): the
    /// fields StrucId to ResponseRecOffset, each after the last, with their direction; ObjectName
    /// PIC X(48) at bytes 12-59 and ObjectQMgrName input, input/output on MQOPEN (a model queue).
    #[test]
    fn mqod_fields_q098105() {
        let mut at = 0;
        for f in &MQOD_FIELDS {
            assert_eq!((f.structure, f.offset, f.page), ("MQOD", at, "IBM MQ 9.4 q098105_"), "{}", f.name);
            at += f.length;
        }
        assert_eq!(at, 192, "version-1 fields end at 168, then six MQLONG");
        let get = |name: &str| MQOD_FIELDS.iter().find(|f| f.name == name).unwrap();
        assert_eq!((get("ObjectName").offset, get("ObjectName").length), (4 + 4 + 4, 48));
        for name in ["ObjectName", "ObjectQMgrName"] {
            assert_eq!(get(name).except, Some(("MQOPEN", "the name of a model queue")));
            assert_eq!(get(name).direction_on("MQOPEN"), InputOutput);
            assert_eq!(get(name).direction_on("MQPUT1"), Input);
        }
        let outputs: Vec<&str> = MQOD_FIELDS.iter().filter(|f| f.direction == Output).map(|f| f.name).collect();
        assert_eq!(outputs, ["KnownDestCount", "UnknownDestCount", "InvalidDestCount"]);
        assert!(MQOD_FIELDS.iter().all(|f| f.direction != InputOutput));
        assert_eq!(fields_of("ObjDesc").len(), 13);
        assert!(fields_of("MsgDesc").is_empty());
    }
}
