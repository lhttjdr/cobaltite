//! The points of CICS and DL/I in the registry of behaviour no manual settles (docs/unspecified-behaviour.md,
//! `unspecified/cics.toml`, `unspecified/dli.toml`; the search in docs/evidence/cics-mq.md, "CICS and DL/I: points no
//! manual settles"). The places which ask for them are pinned by `crates/cobaltite-interp/tests/cics.rs`.

use cobaltite_rules::unspecified::{registry, Class, Decision, Level, Policy, Why};

/// The points of CICS and DL/I, each with the page of the API reference of CICS TS 5.3 (SC34-7402-00), or the other
/// manual, which was searched first and which its search record names.
const POINTS: &[(&str, &str)] = &[
    ("UCI001", "dfhp473"),
    ("UCI002", "BMSCH1083W"),
    ("UCI003", "dfhp3_dcprep"),
    ("UCI004", "dfhp3_dcprep"),
    ("UCI005", "dfhp4_putcontainer"),
    ("UCI006", "dfhp4_getcontainer"),
    ("UCI007", "dfhp4_getcontainer"),
    ("UCI009", "dfhp4_getcontainer"),
    ("UCI010", "SC33-0514-2"),
    ("UCI013", "dfhp4_documentinsert"),
    ("UCI014", "dfhp4_documentinsert"),
    ("UCI015", "dfhp4_documentinsert"),
    ("UCI016", "dfhp4_documentinsert"),
    ("UCI017", "dfhp4_documentcreate"),
    ("UCI018", "dfhp4_documentset"),
    ("UCI019", "dfhp4_documentset"),
    ("UCI020", "dfhp4_eib"),
    ("UCI021", "dfhp4_eib"),
    ("UCI022", "dfhp4_spoolopenoutput"),
    ("UCI023", "dfhp4_spoolopenoutput"),
    ("UCI029", "dfhp4_rewrite"),
    ("UCI030", "dfhp4_readnext"),
    ("UCI031", "dfhp4_read"),
    ("UCI032", "dfhp4_write"),
    ("UCI033", "dfhp4_rewrite"),
    ("UCI034", "dfhp4_readnext"),
    ("UCI035", "dfhp4_retrieve"),
    ("UCI036", "dfhp4_assign"),
    ("UCI037", "dfhp4_webreadformfield"),
    ("UCI039", "dfhp4_webreadhttpheader"),
    ("UCI040", "dfhp4_webextract"),
    ("UCI041", "dfhp4_webparseurl"),
    ("UCI042", "dfhp4_webparseurl"),
    ("UCI043", "dfhp4_webparseurl"),
    ("UCI044", "dfhp4_webreceiveserver"),
    ("UCI045", "dfhp4_websendserver"),
    ("UCI046", "dfhp4_websendserver"),
    ("UCI047", "dfhp4_websendserver"),
    ("UCI048", "dfhp4_websendserver"),
    ("UCI049", "dfhp4_webwritehttpheader"),
    ("UCI050", "dfhp4_webwritehttpheader"),
    ("UCI051", "dfhp4_link"),
    ("UCI052", "dfhp4_address"),
    ("UCI053", "SC34-7401-00"),
    ("UCI054", "SC34-7402-00"),
    ("UCI056", "SC33-0512-1"),
    ("UDL004", "SC18-7811-02"),
    ("UDL005", "SH20-9026-4"),
];

/// Those which a page calls unpredictable; no page settles the others.
const UNDEFINED: &[&str] = &["UCI054"];

fn class_of(code: &str) -> Class {
    if UNDEFINED.contains(&code) { Class::Undefined } else { Class::Unknown }
}

/// The codes the inventory (T0356) proposed which are no points: limits of Cobaltite, what the description of
/// the input does not tell, and the abend of DL/I which CICS/MVS 2.1.2 Messages and Codes (SC33-0514-2) gives.
const RETIRED: &[&str] = &["UCI008", "UCI011", "UCI012", "UCI024", "UCI025", "UCI026", "UCI027", "UCI028", "UCI038", "UDL001", "UDL002", "UDL003"];

/// The registry has these points of CICS and DL/I, each of its scope and class, with
/// its search record in docs/evidence/cics-mq.md and the page searched; and the retired codes.
#[test]
fn points_of_cics_and_dli_are_these() {
    let all = registry();
    let codes: Vec<&str> = all.points().filter(|p| p.code.starts_with("UCI") || p.code.starts_with("UDL")).map(|p| p.code.as_str()).collect();
    assert_eq!(codes, POINTS.iter().map(|p| p.0).collect::<Vec<_>>());
    for (code, page) in POINTS {
        let p = all.point(code).unwrap();
        let scope = if code.starts_with("UDL") { "DLI" } else { "CICS" };
        assert_eq!((p.scope.as_str(), p.class), (scope, class_of(code)), "{code}");
        let (doc, anchor) = p.searched.split_once('#').unwrap_or((p.searched.as_str(), ""));
        assert_eq!(doc, "docs/evidence/cics-mq.md", "{code}: {}", p.searched);
        assert!(anchor.starts_with("cics-"), "{code}: {}", p.searched);
        assert!(p.searched.contains(page), "{code}: {} does not name {page}", p.searched);
    }
    for code in RETIRED {
        assert!(all.retired.contains_key(*code), "{code}");
        assert!(all.point(code).is_none(), "{code}");
    }
}

/// No point of CICS or DL/I has a level which accepts it: no source may be measured for them, and none has a recorded
/// choice. So every level refuses, and says why; this is what lets the places which run decide without the
/// policy of the program (`decide` of `cobaltite_description::cics::exec`).
#[test]
fn cics_points_are_refused_at_every_level() {
    for (code, _) in POINTS {
        let p = registry().point(code).unwrap();
        assert!(p.levels().is_empty() && p.allowed_sources().is_empty() && p.unguaranteed.is_none() && p.measured.is_empty(), "{code}");
        for (level, why) in [(Level::Refuse, Why::Refused), (Level::Measured, Why::NoSource), (Level::Unguaranteed, Why::NoChoice)] {
            let Decision::Refuse(r) = registry().decide(code, &Policy::all(level)) else { panic!("{code} is accepted with {level}") };
            assert_eq!((r.level, r.why), (level, why), "{code}");
            assert!(r.text.starts_with(&format!("{code} {}, {}: ", p.name, if class_of(code) == Class::Undefined { "undefined" } else { "unknown" })) && r.text.ends_with("; no level accepts it"), "{}", r.text);
        }
        let Decision::Refuse(r) = registry().decide(code, &Policy::default()) else { unreachable!() };
        assert!(!r.text.contains(" was asked"), "{}", r.text);
    }
}
