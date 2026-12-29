//! The routines of the run-time system which a CALL can name and which are executed here: those for unit tests, DL/I,
//! Pro*COBOL, OpenTP1 and the MQI.

use cobaltite_rules::unspecified::{registry, Decision, Notice, Policy};

/// Why a routine of the run-time system has no value for the item after RETURNING or GIVING of its CALL, by the manual of
/// its family; `None` if a CALL of this name is not one of them.
fn no_value(name: &str) -> Option<&'static str> {
    const ORACLE: [&str; 7] = ["SQLADR", "SQLROWIDGET", "SQLPRC", "SQLPR2", "SQLNUL", "SQLGLM", "SQLGLS"];
    if cobaltite_runtime::unit_test::routine(name).is_some() {
        return Some("the pages of the routines for unit tests have a CALL without it, and no output parameter (GUID-4F11D926, GUID-E42A30E9, GUID-7412461D, GUID-655B7E7E)");
    }
    if crate::dli::exec::is_dli_call(name).is_some() {
        return Some("the format of the calls of DL/I for COBOL has none: the status is in the PCB or the AIB (IMS 10 Application Programming Guide, SC18-9698-01, pp. 45-48)");
    }
    if ORACLE.iter().any(|r| r.eq_ignore_ascii_case(name)) {
        return Some("what a function of SQLLIB leaves in RETURN-CODE is unpredictable (Pro*COBOL Programmer's Guide 10.2, A-2)");
    }
    if crate::opentp1::program(name).is_some_and(|p| p.name.starts_with("TP") || p.name.starts_with("TX")) {
        return Some("the calls of XATMI and TX give what they come to in their last parameter, and their forms have no RETURNING (OpenTP1, 3000-3-D55-A0 PCBL0164, PCBL0178)");
    }
    if crate::opentp1::program(name).is_some() {
        return Some("the API of OpenTP1 for COBOL sets no RETURN-CODE, whose value is undefined, and gives a status code in its first argument (3000-3-D55-A0, p. 39)");
    }
    if crate::mq::call(name).is_some() {
        return Some("no parameter of the MQI comes back as the value of the call (IBM MQ 9.4 Developing Applications Reference, p. 201)");
    }
    None
}

/// Whether a CALL of this name is one of a routine of the run-time system. The interpreter and compiled programs both ask
/// this. A program of the description with such a name is taken for the routine too.
fn is_routine(name: &str) -> bool {
    no_value(name).is_some()
}

/// Whether the CALL of `name`, a routine of the run-time system which is executed here, can have `item` after RETURNING or
/// GIVING: the point UCA040, as the routine gives no value back ("It is an error to specify the GIVING phrase for
/// a called program that does not return a value", HRLHLHPDF804). A level which accepts it leaves the item as it is.
pub fn returning_from(name: &str, item: &str, policy: &Policy) -> Result<Notice, String> {
    let name = name.trim_matches([' ', '\0']).to_uppercase();
    let why = no_value(&name).expect("it is a routine of the run-time system");
    match registry().decide("UCA040", policy) {
        Decision::Refuse(r) => Err(r.with(&format!("not supported: {item} after RETURNING of CALL {name:?}, a routine of the run-time system, which gives no value back: {why}"))),
        Decision::Accept { notice, .. } => Ok(notice),
    }
}

/// [MF] Why a CALL of `name` with the call convention 1024 is refused, if it is a routine of the run-time system: the point
/// UCA021 (HHMXCHMIXL19). So is one of its library which is executed.
pub fn refused_with_1024(name: &str, policy: &Policy) -> Option<String> {
    let name = name.trim_matches([' ', '\0']);
    let of_library = cobaltite_rules::libraries::executed(Some(cobaltite_rules::libraries::Library::MicroFocus), name).is_some();
    if !is_routine(name) && !of_library {
        return None;
    }
    let place = format!("not supported: CALL {}, a routine of the run-time system, with the call convention 1024 (HHMXCHMIXL19)", cobaltite_rules::libraries::shown(name));
    Some(match registry().decide("UCA021", policy) {
        Decision::Refuse(r) => r.with(&place),
        Decision::Accept { notice, .. } => unreachable!("{} has no value to accept", notice.code),
    })
}
