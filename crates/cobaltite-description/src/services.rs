//! The routines of the run-time system which a CALL can name and which are executed here: those for unit tests, DL/I,
//! Pro*COBOL, OpenTP1 and the MQI.

use cobaltite_rules::unspecified::{registry, Decision, Policy};

/// Whether a CALL of this name is one of a routine of the run-time system. The interpreter and compiled programs both ask
/// this. A program of the description with such a name is taken for the routine too.
fn is_routine(name: &str) -> bool {
    const ORACLE: [&str; 7] = ["SQLADR", "SQLROWIDGET", "SQLPRC", "SQLPR2", "SQLNUL", "SQLGLM", "SQLGLS"];
    cobaltite_runtime::unit_test::routine(name).is_some()
        || crate::dli::exec::is_dli_call(name).is_some()
        || ORACLE.iter().any(|r| r.eq_ignore_ascii_case(name))
        || crate::opentp1::program(name).is_some()
        || crate::mq::call(name).is_some()
}

/// [MF] Why a CALL of `name` with the call convention 1024 is refused, if it is a routine of the run-time system: the point
/// UCA021 (HHMXCHMIXL19).
pub fn refused_with_1024(name: &str, policy: &Policy) -> Option<String> {
    let name = name.trim_matches([' ', '\0']);
    if !is_routine(name) {
        return None;
    }
    let place = format!("not supported: CALL {name:?}, a routine of the run-time system, with the call convention 1024 (HHMXCHMIXL19)");
    Some(match registry().decide("UCA021", policy) {
        Decision::Refuse(r) => r.with(&place),
        Decision::Accept { notice, .. } => unreachable!("{} has no value to accept", notice.code),
    })
}
