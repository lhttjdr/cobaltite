//! IBM MQ: the calls of the MQI. A COBOL program makes them with a plain CALL of the name and the
//! copybooks of IBM MQ (CMQV and the others), with no precompiler: IBM MQ 9.4 q023750_ ("Coding
//! MQI applications in COBOL") and q023730_ ("IBM MQ data definition files").
//!
//! A call is known as such only where a page of the IBM MQ reference names it a call. Its
//! parameters, with their direction (input, output, input/output), are known only where its own
//! page was read; for the others the arguments stay what any CALL BY REFERENCE is (`update`).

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
    /// Its parameters in order, with their direction; empty where its page was not read.
    pub parameters: &'static [(&'static str, Direction)],
}

use Direction::*;

/// The calls of the MQI that are known, by name.
pub const CALLS: [Mqi; 14] = [
    Mqi { name: "MQBEGIN", page: "IBM MQ 9.3 q101710_", parameters: &[] },
    // "MQBUFMH - Convert buffer into message handle", COBOL invocation and the type of each parameter.
    Mqi {
        name: "MQBUFMH",
        page: "IBM MQ 9.3 q101710_",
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
    Mqi { name: "MQCB", page: "IBM MQ 9.1 q101740_", parameters: &[] },
    // "MQCLOSE - Close object", COBOL invocation and the type of each parameter.
    Mqi {
        name: "MQCLOSE",
        page: "IBM MQ 9.1 q101740_",
        parameters: &[("Hconn", Input), ("Hobj", InputOutput), ("Options", Input), ("CompCode", Output), ("Reason", Output)],
    },
    Mqi { name: "MQCONN", page: "IBM MQ 9.1 q101740_", parameters: &[] },
    Mqi { name: "MQCONNX", page: "IBM MQ 9.1 q101740_", parameters: &[] },
    Mqi { name: "MQCRTMH", page: "IBM MQ 9.3 q101710_", parameters: &[] },
    Mqi { name: "MQDISC", page: "IBM MQ 9.1 q101740_", parameters: &[] },
    Mqi { name: "MQGET", page: "IBM MQ 9.1 q101740_", parameters: &[] },
    Mqi { name: "MQMHBUF", page: "IBM MQ 9.3 q101710_", parameters: &[] },
    Mqi { name: "MQOPEN", page: "IBM MQ 9.1 q101740_", parameters: &[] },
    // "numeric fields in the MQMD structure on the MQPUT, MQPUT1, and MQGET calls".
    Mqi { name: "MQPUT", page: "IBM MQ 9.3 q097780_", parameters: &[] },
    Mqi { name: "MQPUT1", page: "IBM MQ 9.3 q097780_", parameters: &[] },
    Mqi { name: "MQSUB", page: "IBM MQ 9.1 q101740_", parameters: &[] },
];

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
        let fits = !mqi.parameters.is_empty()
            && c.arguments.as_ref().is_some_and(|all| all.len() == mqi.parameters.len() && all.iter().all(|a| !a.is_omitted));
        out.insert(Rc::as_ptr(&statement), Made { mqi, fits });
    }
    out
}

/// The reason `mq-arguments` of the statements whose arguments are not as the parameters of a
/// call whose parameters are known.
pub(crate) fn unknowns(p: &Program) -> HashMap<*const Tree, Vec<&'static str>> {
    of_program(p).into_iter().filter(|(_, m)| !m.mqi.parameters.is_empty() && !m.fits).map(|(k, _)| (k, vec!["mq-arguments"])).collect()
}

/// The parameter which an argument of a call of the program is in, if the call is one of the MQI
/// whose arguments fit its parameters.
pub(crate) fn parameter(p: &Program, (call, argument): (usize, usize)) -> Option<(&'static str, Direction)> {
    let c = p.calls.get(call)?;
    if c.by_cics || c.to.len() != 1 {
        return None;
    }
    let mqi = self::call(&c.to[0])?;
    let all = c.arguments.as_ref()?;
    if all.len() != mqi.parameters.len() || all.iter().any(|a| a.is_omitted) {
        return None;
    }
    mqi.parameters.get(argument).copied()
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

    /// IBM MQ 9.1 q101740_ (MQCLOSE - Close object): `CALL 'MQCLOSE' USING HCONN, HOBJ, OPTIONS,
    /// COMPCODE, REASON`; Hconn input, Hobj input/output, Options input, CompCode and Reason output.
    #[test]
    fn mq_close_parameters_q101740() {
        let c = call("mqclose").unwrap();
        assert_eq!(c.page, "IBM MQ 9.1 q101740_");
        let names: Vec<&str> = c.parameters.iter().map(|p| p.0).collect();
        assert_eq!(names, ["Hconn", "Hobj", "Options", "CompCode", "Reason"]);
        let access: Vec<&str> = c.parameters.iter().map(|p| p.1.access()).collect();
        assert_eq!(access, ["read", "update", "read", "write", "write"]);
    }

    /// IBM MQ 9.3 q101710_ (MQBUFMH - Convert buffer into message handle): nine parameters; MsgDesc
    /// and Buffer input/output, DataLength, CompCode and Reason output.
    #[test]
    fn mq_bufmh_parameters_q101710() {
        let c = call("MQBUFMH").unwrap();
        assert_eq!(c.parameters.len(), 9);
        let access: Vec<&str> = c.parameters.iter().map(|p| p.1.access()).collect();
        assert_eq!(access, ["read", "read", "read", "update", "read", "update", "write", "write", "write"]);
    }

    /// The calls which the pages read name calls (IBM MQ 9.1 q101740_, 9.3 q101710_, 9.3
    /// q097780_); their parameters are open until their own pages are read. A name no page names
    /// is no call of the MQI.
    #[test]
    fn mq_calls_named_by_pages_q101740_q101710_q097780() {
        for name in ["MQCONN", "MQCONNX", "MQDISC", "MQOPEN", "MQGET", "MQSUB", "MQCB"] {
            assert_eq!(call(name).unwrap().page, "IBM MQ 9.1 q101740_", "{name}");
        }
        for name in ["MQCRTMH", "MQMHBUF", "MQBEGIN"] {
            assert_eq!(call(name).unwrap().page, "IBM MQ 9.3 q101710_", "{name}");
        }
        for name in ["MQPUT", "MQPUT1"] {
            assert_eq!(call(name).unwrap().page, "IBM MQ 9.3 q097780_", "{name}");
            assert!(call(name).unwrap().parameters.is_empty());
        }
        assert!(call("MQXYZ").is_none() && call("").is_none() && call("MQ").is_none());
    }
}
