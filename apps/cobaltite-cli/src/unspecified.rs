//! Behaviour no manual settles (docs/unspecified-behaviour.md), as the documents of `check`, `run` and
//! `test` give it (docs/json.md, "Behaviour no manual settles"): a point decided before the run is a
//! diagnostic of kind `unspecified`, whose ID is the code of the point; the points reached while
//! running are the list `unspecified` of the document of run.

use cobaltite_rules::unspecified::{Decision, Notice, Notices, Source};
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
        Decision::Accept { notice, .. } => json!({
            "severity": "warning", "kind": KIND, "id": notice.code, "name": notice.name, "class": notice.class.name(),
            "level": notice.level.name(), "source": source(notice.source.as_ref()), "text": notice.text, "position": position,
        }),
    }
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

    /// No group of the linter starts with U, so that the codes of the two never meet (docs/unspecified-behaviour.md, "Codes").
    #[test]
    fn no_lint_code_starts_with_u() {
        for r in cobaltite_lint::RULES {
            assert!(!r.code.starts_with('U'), "{}", r.code);
        }
    }
}
