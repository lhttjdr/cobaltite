//! The routines of the run-time system which a CALL can name and which are executed here: those for unit tests, DL/I,
//! Pro*COBOL, OpenTP1 and the MQI.

use cobaltite_rules::unspecified::{registry, Decision, Notice, Policy};

/// The routines of SQLLIB.
const ORACLE: [&str; 7] = ["SQLADR", "SQLROWIDGET", "SQLPRC", "SQLPR2", "SQLNUL", "SQLGLM", "SQLGLS"];

/// Why a routine of the run-time system has no value for the item after RETURNING or GIVING of its CALL, by the manual of
/// its family; `None` if a CALL of this name is not one of them.
fn no_value(name: &str) -> Option<&'static str> {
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

/// The names of all of them, in capitals: Java looks for the name in an item among these.
pub fn routines() -> impl Iterator<Item = &'static str> {
    let of_unit_tests = cobaltite_runtime::unit_test::ROUTINES.iter().map(|r| r.name);
    let of_opentp1 = crate::opentp1::PROGRAMS.iter().map(|p| p.name);
    of_unit_tests.chain(["CBLTDLI", "AIBTDLI"]).chain(ORACLE).chain(of_opentp1).chain(crate::mq::CALLS.iter().map(|c| c.name))
}

/// Whether a CALL of this name is one of a routine of the run-time system. The interpreter and compiled programs both ask
/// this. A program of the description with such a name is taken for the routine too.
pub fn is_routine(name: &str) -> bool {
    no_value(name).is_some()
}

/// [MF] Why ADDRESS OF PROGRAM of `name` ends the run, if it is a routine of the run-time system: it is there, so NULL would be wrong, and no
/// pointer can call it (HRLHLHCLANU045F012).
pub fn no_address(name: &str) -> Option<String> {
    let name = name.trim_matches([' ', '\0']);
    is_routine(&name.to_uppercase()).then(|| format!("not supported: ADDRESS OF PROGRAM {}{NO_POINTER}{NO_ADDRESS}", cobaltite_rules::libraries::shown(name)))
}

/// What comes after the name of such a routine, also in Java. Not that a CALL of the name executes it: some are refused there too.
pub const NO_POINTER: &str = ", a routine of the run-time system, which no pointer can call in Cobaltite";

/// What comes after that for ADDRESS OF PROGRAM.
pub const NO_ADDRESS: &str = ". So there is no address to give";

/// What comes before the name in [`no_call`].
pub const NO_CALL: &str = " is called, but it has the address that SET ... TO ENTRY gave for ";

/// [MF] What a CALL of a pointer says after the name of the pointer, if SET ... TO ENTRY gave it the address for `name`, a routine of the
/// run-time system: the SET goes on, with an address which is not NULL (HRLHLHPDFC03), and no pointer can call the routine.
pub fn no_call(name: &str) -> Option<String> {
    let name = name.trim_matches([' ', '\0']);
    is_routine(&name.to_uppercase()).then(|| format!("{NO_CALL}{}{NO_POINTER}", cobaltite_rules::libraries::shown(name)))
}

/// [MF] The warning of that before the run, for a name in a literal.
pub fn warned_of_entry(name: &str) -> Option<String> {
    let name = name.trim_matches([' ', '\0']);
    is_routine(&name.to_uppercase()).then(|| format!("SET ... TO ENTRY {}{NO_POINTER}. A CALL of this address ends the run", cobaltite_rules::libraries::shown(name)))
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
/// UCA021 (HHMXCHMIXL19). So is one of its library which is executed: only for that the text has a way out, as the CALL which it
/// names executes the routine. The others need more, such as Pro*COBOL or a test case, and with it there may be "no program".
pub fn refused_with_1024(name: &str, policy: &Policy) -> Option<String> {
    let name = name.trim_matches([' ', '\0']);
    let of_library = cobaltite_rules::libraries::executed(Some(cobaltite_rules::libraries::Library::MicroFocus), name).is_some();
    if !is_routine(name) && !of_library {
        return None;
    }
    let place = format!("not supported: CALL {}, a routine of the run-time system, with the call convention 1024 (HHMXCHMIXL19)", cobaltite_rules::libraries::shown(name));
    let way_out = if of_library {
        format!("; with CALL-CONVENTION 0 IS STD in SPECIAL-NAMES, CALL STD {} calls it by the standard call convention", cobaltite_rules::libraries::shown(name))
    } else {
        String::new()
    };
    Some(match registry().decide("UCA021", policy) {
        Decision::Refuse(r) => r.with(&format!("{place}{way_out}")),
        Decision::Accept { notice, .. } => unreachable!("{} has no value to accept", notice.code),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The list of cobaltite-rules, by which check, lint and the graph look for no file (CALLS-1657), has the same names.
    #[test]
    fn the_list_of_the_rules_has_the_same_routines() {
        let of = |all: &mut dyn Iterator<Item = &'static str>| all.collect::<std::collections::BTreeSet<_>>();
        assert_eq!(of(&mut routines()), of(&mut cobaltite_rules::libraries::RUN_TIME_ROUTINES.into_iter()));
        assert!(routines().all(is_routine));
    }

    /// The list which Java gets has the routines which the run knows, in capitals and each once, and ADDRESS OF PROGRAM of each is refused
    /// (HRLHLHCLANU045F012 of Enterprise Developer 2.1): PGA-034.
    #[test]
    fn list_of_the_run_time_system_hrlhlhclanu045f012() {
        let all: Vec<&str> = routines().collect();
        let once: std::collections::HashSet<&str> = all.iter().copied().collect();
        assert!(all.len() == once.len() && all.iter().all(|n| is_routine(n) && *n == n.to_uppercase()), "{all:?}");
        for family in ["MFU_ASSERT_FAIL", "CBLTDLI", "SQLADR", "CBLDCRPC", "MQCONN"] {
            assert!(all.contains(&family), "{family}");
        }
        assert!(no_address("mqconn ").is_some_and(|t| t.starts_with("not supported: ADDRESS OF PROGRAM \"mqconn\", a routine of the run-time system")));
        assert_eq!(no_address("NOWHERE"), None);
        for name in &all {
            assert!(no_call(name).is_some_and(|t| t.contains(name)) && warned_of_entry(name).is_some_and(|t| t.contains(name)), "{name}");
        }
        assert_eq!((no_call("NOWHERE"), warned_of_entry("NOWHERE")), (None, None));
    }
}
