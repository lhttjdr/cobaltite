//! The points of behaviour no manual settles which a run reached (docs/unspecified-behaviour.md):
//! each place which accepts one gives its notice to the sink of `cobaltite_rules::unspecified`
//! ([`Decision::noted`](cobaltite_rules::unspecified::Decision::noted)), wherever it is, in the
//! interpreter, `cobaltite-runtime` or `cobaltite-description`. After each operation the interpreter
//! takes them with the position of the operation, so that `run --json` lists each point with its
//! first position and how often it was reached.

use std::cell::RefCell;

use cobaltite_ir::Position;
use cobaltite_rules::unspecified::{any_reached, take_reached, take_told, Notices};

thread_local! {
    static REACHED: RefCell<Notices<(usize, Position)>> = RefCell::new(Notices::default());
}

/// A run unit starts: nothing is reached yet, and notices given before it, which nobody took, are
/// not of it; nor are the warnings of SQL statements (`cobaltite_description::sql::take_warnings`).
pub(crate) fn begin() {
    take_reached();
    take_told();
    cobaltite_description::sql::take_warnings();
    REACHED.with(|r| *r.borrow_mut() = Notices::default());
}

/// The notices given since the last operation were reached in `program` at `position`.
pub(crate) fn place(program: usize, position: &Position) {
    if !any_reached() {
        return;
    }
    REACHED.with(|r| {
        let mut r = r.borrow_mut();
        for (notice, count) in take_reached() {
            r.record_times(&notice, count, || (program, position.clone()));
        }
        for (id, text, count) in take_told() {
            r.record_told(id, text, count, || (program, position.clone()));
        }
    });
}

/// The points which the last run unit of this thread reached, each with the program and the position
/// where it was first reached; they are gone afterwards.
pub fn reached() -> Notices<(usize, Position)> {
    REACHED.with(|r| std::mem::take(&mut *r.borrow_mut()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cobaltite_rules::unspecified::{registry, Policy};

    /// URR035 (HRLHLHCLANU944): an accepted point reached in two operations is listed once, with the
    /// position of the first and the count of both; one given before the run unit is not of it.
    #[test]
    fn reached_points_have_their_first_position_hrlhlhclanu944() {
        let code = "URR035";
        let mut policy = Policy::default();
        policy.take("URR035=unguaranteed").unwrap();
        let ask = || registry().decide(code, &policy).noted().unwrap();
        ask();
        begin();
        let at = |line| Position { line, column: 12, ..Position::default() };
        place(0, &at(1));
        ask();
        ask();
        place(1, &at(7));
        ask();
        place(0, &at(9));
        let reached = reached();
        assert_eq!(reached.reached.len(), 1);
        let r = &reached.reached[0];
        assert_eq!((r.notice.code.as_str(), r.count, r.position.0, r.position.1.line), (code, 3, 1, 7));
        assert!(super::reached().reached.is_empty());
    }

    /// UMQ001: `measured` with nothing measured on the MQ developer queue manager refuses; a run which
    /// ends with that refusal has its code as the ID of the failure, and other failures have none.
    /// No manual page: this tests the mechanism. UMQ001 is behaviour no manual settles, and its levels
    /// come from the policy (docs/unspecified-behaviour.md, user decision 2026-12-24).
    #[test]
    fn failure_of_a_refused_point_has_its_code() {
        let code = "UMQ001";
        let mut policy = Policy::default();
        policy.take("measured").unwrap();
        let refusal = registry().decide(code, &policy).noted().unwrap_err();
        let failure = crate::Failure::Program { program: 0, position: Position::default(), text: refusal.with("MQPUT of an MQLONG field") };
        assert_eq!(failure.id(), Some(code));
        assert_eq!(crate::Failure::Input(refusal.text.clone()).id(), Some(code));
        assert_eq!(crate::Failure::Program { program: 0, position: Position::default(), text: "there is no program \"NOT-THERE\"".into() }.id(), None);
    }
}
