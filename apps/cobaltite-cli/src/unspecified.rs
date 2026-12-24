//! Behaviour no manual settles (docs/unspecified-behaviour.md), as the documents of `check`, `run` and
//! `test` give it (docs/using/json.md, "Behaviour no manual settles"): a point decided before the run is a
//! diagnostic of kind `unspecified`, whose ID is the code of the point; the points reached while
//! running are the list `unspecified` of the document of run.

use cobaltite_rules::unspecified::{registry, Decision, Level, Notice, Notices, Point, Policy, Source};
use serde_json::{json, Value};

/// The kind of the diagnostics of points.
pub const KIND: &str = "unspecified";

fn source(source: Option<&Source>) -> Value {
    source.map_or(Value::Null, |s| json!({ "name": s.name, "version": s.version }))
}

/// A point decided before the run: an error when it is refused, which counts for exit code 1, else a
/// warning which names the level, and the source with `measured`.
pub fn diagnostic(decision: &Decision, position: Value) -> Value {
    match decision {
        Decision::Refuse(r) => json!({
            "severity": "error", "kind": KIND, "id": r.code, "name": r.name, "class": r.class.map(|c| c.name()),
            "level": r.level.name(), "source": null, "text": r.text, "position": position,
        }),
        Decision::Accept { notice, .. } => noticed(notice, position),
    }
}

/// An accepted point, as a warning which names the level, and the source with `measured`.
pub fn noticed(notice: &Notice, position: Value) -> Value {
    json!({
        "severity": "warning", "kind": KIND, "id": notice.code, "name": notice.name, "class": notice.class.name(),
        "level": notice.level.name(), "source": source(notice.source.as_ref()), "text": notice.text, "position": position,
    })
}

/// The point of a code which an error of a back end has (`cobaltite_ir::Error::code`), with the level
/// which `policy` asked for.
pub fn refusal_of(code: &str, policy: &Policy) -> Option<(&'static Point, Level)> {
    registry().point(code).map(|p| (p, policy.level_of(&p.code, Some(p))))
}

/// A refusal which came as an error of a back end (`cobaltite_ir::Error`): an error of kind
/// `unspecified` with the code as its ID; `text` is that of the error, with the place.
pub fn refused(point: &Point, level: Level, text: &str, position: Value) -> Value {
    json!({
        "severity": "error", "kind": KIND, "id": point.code, "name": point.name, "class": point.class.name(),
        "level": level.name(), "source": null, "text": text, "position": position,
    })
}

/// The list `unspecified` of the document of run: each point reached, with its first position and how
/// often it was reached.
pub fn reached<P>(notices: &Notices<P>, position: impl Fn(&P) -> Value) -> Value {
    let entry = |n: &Notice, at: Value, count: u64| {
        json!({ "id": n.code, "name": n.name, "class": n.class.name(), "level": n.level.name(), "source": source(n.source.as_ref()), "count": count, "position": at })
    };
    Value::Array(notices.reached.iter().map(|r| entry(&r.notice, position(&r.position), r.count)).collect())
}

/// The lines of the text output, which come on standard error after what the program wrote.
pub fn lines<P>(notices: &Notices<P>) -> Vec<String> {
    notices.reached.iter().map(|r| format!("warning: {} (reached {} times)", r.notice.text, r.count)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use cobaltite_rules::unspecified::{registry, Policy};

    fn policy(argument: &str) -> Policy {
        let mut p = Policy::default();
        p.take(argument).unwrap();
        p
    }

    /// UDI006 (DBSPACE"MIXED" with CHARSET"EBCDIC", undefined by HRCDRHCDIR2J): refused, an error.
    #[test]
    fn refused_point_is_an_error_hrcdrhcdir2j() {
        let d = diagnostic(&registry().decide("UDI006", &Policy::default()), Value::Null);
        assert_eq!(d["severity"], "error");
        assert_eq!(d["kind"], "unspecified");
        assert_eq!(d["id"], "UDI006");
        assert_eq!(d["name"], "unspecified.directives.dbspace-mixed-ebcdic");
        assert_eq!(d["class"], "undefined");
        assert_eq!(d["level"], "refuse");
        assert_eq!(d["source"], Value::Null);
    }

    /// URR035 (the byte order of Micro Focus, HRLHLHCLANU944): unguaranteed gives a warning with the choice.
    #[test]
    fn accepted_point_is_a_warning_hrlhlhclanu944() {
        let d = diagnostic(&registry().decide("URR035", &policy("URR035=unguaranteed")), json!({"file": "A.cbl"}));
        assert_eq!(d["severity"], "warning");
        assert_eq!(d["level"], "unguaranteed");
        assert_eq!(d["position"]["file"], "A.cbl");
        assert!(d["text"].as_str().unwrap().contains("little-endian is used, which no manual guarantees"), "{d}");
    }

    /// UMQ001: measured, with nothing measured on the MQ developer queue manager yet, is still refused.
    #[test]
    fn measured_without_a_value_is_an_error() {
        let d = diagnostic(&registry().decide("UMQ001", &policy("measured")), Value::Null);
        assert_eq!(d["severity"], "error");
        assert_eq!(d["level"], "measured");
        assert!(d["text"].as_str().unwrap().contains("no value measured on ibm-mq is recorded"), "{d}");
    }

    #[test]
    fn reached_points_are_listed_once_with_their_count() {
        let Decision::Accept { notice, .. } = registry().decide("URR035", &policy("unguaranteed")) else { panic!() };
        let mut notices = Notices::default();
        notices.record(&notice, || 7);
        notices.record(&notice, || 9);
        let list = reached(&notices, |line| json!({ "line": line }));
        assert_eq!(list, json!([{ "id": "URR035", "name": "unspecified.run.byte-order-mf", "class": "unknown", "level": "unguaranteed", "source": null, "count": 2, "position": { "line": 7 } }]));
        assert_eq!(lines(&notices).len(), 1);
    }

    /// UMQ001 refused at `measured`, as an error of the IR (`cobaltite_ir::Error::refused`), is the
    /// same diagnostic as one decided here, with the text of the place: kind `unspecified`, the code
    /// as the ID, the level which was asked.
    /// No manual page: this tests the mechanism. UMQ001 is behaviour no manual settles, and its levels
    /// come from the policy (docs/unspecified-behaviour.md, user decision 2026-12-24).
    #[test]
    fn refusal_of_a_back_end_is_of_kind_unspecified() {
        let policy = policy("measured");
        let Decision::Refuse(r) = registry().decide("UMQ001", &policy) else { panic!("refused") };
        let e = cobaltite_ir::Error::refused(cobaltite_ir::Position::default(), "MQPUT of an MQLONG field", &r);
        let (point, level) = e.code().and_then(|code| refusal_of(code, &policy)).expect("a point");
        let d = refused(point, level, &e.text, json!({ "line": 3 }));
        let mut decided = diagnostic(&Decision::Refuse(r), json!({ "line": 3 }));
        decided["text"] = json!(e.text);
        assert_eq!(d, decided);
        assert!(refusal_of("UZZ001", &policy).is_none());
    }

    /// URR035 accepted with `unguaranteed`: the warning of a notice taken from the sink is that of the decision.
    #[test]
    fn noticed_point_is_the_warning_of_its_decision() {
        let decision = registry().decide("URR035", &policy("unguaranteed"));
        let Decision::Accept { notice, .. } = &decision else { panic!("accepted") };
        assert_eq!(noticed(notice, Value::Null), diagnostic(&decision, Value::Null));
    }

    /// No group of the linter starts with U, so that the codes of the two never meet (docs/unspecified-behaviour.md, "Codes").
    #[test]
    fn no_lint_code_starts_with_u() {
        for r in cobaltite_lint::RULES {
            assert!(!r.code.starts_with('U'), "{}", r.code);
        }
    }
}
