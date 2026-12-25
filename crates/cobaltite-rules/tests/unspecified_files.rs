//! The points of files in the registry of behaviour no manual settles (unspecified/files.toml,
//! docs/unspecified-behaviour.md). The place which asks for UFI015 is tested in
//! crates/cobaltite-interp/tests/run_time_names_in_source_encoding.rs and in the tests of
//! `cobaltite_runtime::files`.

use cobaltite_rules::unspecified::{registry, Decision, Level, Policy, Why};

/// The points of files.
const POINTS: &[&str] = &["UFI015"];

#[test]
fn file_points_are_those_of_the_list() {
    let all: Vec<&str> = registry().points().filter(|p| p.code.starts_with("UFI")).map(|p| p.code.as_str()).collect();
    assert_eq!(all, POINTS);
}

/// UFI015, a file name on UNIX in ISO-2022-JP which keeps a kanji with the byte X'2F' after the filename mapping
/// (BKFHFHNAMEU002), is of Micro Focus, names the search record, and has neither a choice nor a measurement: no source
/// may be measured for MF. So it is refused at every level, and the text says why and that no level accepts it.
#[test]
fn file_points_are_refused_at_every_level_bkfhfhnameu002() {
    for code in POINTS {
        let p = registry().point(code).unwrap();
        assert_eq!((p.scope.as_str(), p.levels(), p.unguaranteed.is_none(), p.measured.is_empty()), ("MF", vec![], true, true), "{code}");
        assert!(p.searched.contains("BKFHFHNAMEU002") && p.searched.contains("docs/evidence/README.md"), "{code}: {}", p.searched);
        for (level, why) in [(Level::Refuse, Why::Refused), (Level::Measured, Why::NoSource), (Level::Unguaranteed, Why::NoChoice)] {
            let mut policy = Policy::default();
            policy.take(&format!("{code}={}", level.name())).unwrap();
            let Decision::Refuse(r) = registry().decide(code, &policy) else { panic!("{code} accepted at {level}") };
            assert_eq!((r.level, r.why), (level, why), "{code}");
            assert!(r.text.starts_with(&format!("{code} unspecified.files.")) && r.text.contains(&p.searched) && r.text.ends_with("; no level accepts it"), "{}", r.text);
        }
    }
}
