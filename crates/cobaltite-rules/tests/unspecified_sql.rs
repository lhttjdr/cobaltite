//! The points of EXEC SQL in the registry of behaviour no manual settles (`unspecified/sql.toml`,
//! docs/unspecified-behaviour.md, "Points of EXEC SQL"). Each place which asks for one has its
//! test in crates/cobaltite-interp/tests/sql/cases.rs (interpreter and Java) or in the tests of
//! cobaltite-ir; this file pins what the registry says of them.

use cobaltite_rules::unspecified::{registry, Decision, Level, Policy, Why};

fn sql_points() -> Vec<&'static cobaltite_rules::unspecified::Point> {
    registry().points().filter(|p| p.code.starts_with("USQ")).collect()
}

fn policy(argument: &str) -> Policy {
    let mut p = Policy::default();
    p.take(argument).unwrap();
    p
}

/// The 26 points, with their scopes: SQL for what the precompiler or SQLLIB decides, ORACLE for what
/// the database answers, MF for OpenESQL of Micro Focus, IBM for Db2. Only the three of ORACLE can be
/// measured, on Oracle Database Free (Pro*COBOL Programmer's Guide 10.2, 13-14, 13-16: LOB OPEN of a
/// LOB or BFILE open already, a BFILE read without OPEN).
#[test]
fn sql_points_and_their_scopes() {
    let codes: Vec<(&str, &str)> = sql_points().iter().map(|p| (p.code.as_str(), p.scope.as_str())).collect();
    let of = |scope: &str| codes.iter().filter(|(_, s)| *s == scope).map(|(c, _)| *c).collect::<Vec<_>>();
    assert_eq!(codes.len(), 26);
    assert_eq!(of("ORACLE"), ["USQ006", "USQ007", "USQ008"]);
    assert_eq!(of("MF"), ["USQ033", "USQ044", "USQ046", "USQ047"]);
    assert_eq!(of("IBM"), ["USQ029"]);
    assert_eq!(of("SQL").len(), 18);
    // RETURNING of no row: no place reaches it (Oracle Database Free 23ai, docs/unspecified-behaviour.md).
    assert!(registry().retired.contains_key("USQ013"));
    for p in sql_points() {
        assert!(p.searched.contains("docs/evidence/sql.md, points of EXEC SQL"), "{}: {}", p.code, p.searched);
        let measurable = p.allowed_sources() == ["oracle-free"];
        assert_eq!(measurable, p.scope == "ORACLE", "{}", p.code);
    }
}

/// No point of EXEC SQL has values yet, so no level accepts one: refuse is the default, measured
/// has no source (SQL, MF, IBM) or no measured value (ORACLE), and unguaranteed no choice.
#[test]
fn sql_points_are_refused_at_every_level() {
    for p in sql_points() {
        assert!(p.values.is_empty() && p.levels().is_empty(), "{}", p.code);
        let why = |argument: Option<&str>| match registry().decide(&p.code, &argument.map(policy).unwrap_or_default()) {
            Decision::Refuse(r) => {
                assert!(r.text.starts_with(&format!("{} {}, {}: ", p.code, p.name, p.class)), "{}", r.text);
                assert!(r.text.ends_with("; no level accepts it"), "{}", r.text);
                r.why
            }
            Decision::Accept { .. } => panic!("{} is accepted", p.code),
        };
        assert_eq!(why(None), Why::Refused, "{}", p.code);
        let measured = if p.scope == "ORACLE" { Why::NotMeasured } else { Why::NoSource };
        assert_eq!(why(Some("USQ=measured")), measured, "{}", p.code);
        assert_eq!(why(Some(Level::Unguaranteed.name())), Why::NoChoice, "{}", p.code);
    }
}
