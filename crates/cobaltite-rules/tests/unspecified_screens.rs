//! The points of the screen in the registry of behaviour no manual settles (unspecified/screens.toml,
//! docs/unspecified-behaviour.md; ledger T0365). Each names the pages searched; the places which ask
//! for them are tested in crates/cobaltite-interp/tests/unspecified_screens.rs and in the tests of
//! `cobaltite_runtime::screen`.

use cobaltite_rules::unspecified::{registry, Decision, Level, Policy, Why};

/// The points of the screen of Micro Focus. The rows of GnuCOBOL of docs/unspecified-inventory.tsv
/// (USC001, USC002, USC006 to USC014, USC027 to USC029) are no points: cobc 3.2 is their source, and
/// measured they become rules. USC026, BACK and FORE, is no point: the words are in no manual. USC025 is
/// retired: no phrase of DISPLAY WINDOW reaches its place.
const POINTS: &[&str] = &[
    "USC003", "USC004", "USC005", "USC015", "USC016", "USC017", "USC018", "USC019", "USC020", "USC021", "USC022", "USC023", "USC024",
    "USC030", "USC031", "USC032", "USC033", "USC034", "USC035", "USC036", "USC037", "USC038", "USC039", "USC040", "USC041",
    "USC042", "USC043", "USC044", "USC045", "USC046", "USC047", "USC048", "USC049", "USC050",
    "USC051", "USC052", "USC053", "USC054",
];

/// Those which `unguaranteed` accepts, with the value: a clause at a group of the Screen Section which its page allows only for
/// elementary items (HRLHLHPDF501 against HRLHLHPDF504, 505, 50A and 50R).
const ACCEPTED: &[(&str, &str)] = &[("USC051", "once"), ("USC052", "left-out")];

/// Those which go on by default, with the value: where the cursor is at the end of a text with PROMPT, and after Undo (HRLHLHPDF50N, BKCICIADISS043).
const GOES_ON: &[(&str, &str)] = &[("USC053", "behind-last"), ("USC054", "where-it-came-in")];

/// Pages of the manuals of Micro Focus and ACUCOBOL-GT, or a search record, one of which each point names.
const PAGES: &[&str] = &["HRLHLHPDF", "HRLHLHDMSO", "HRLHLHEDBC", "BKUIUIWNSYS", "BKCICIADISS", "GUID-", "uiwnsy", "uikeyc", "docs/evidence/README.md"];

#[test]
fn screen_points_are_those_of_the_list() {
    let all: Vec<&str> = registry().points().filter(|p| p.code.starts_with("USC")).map(|p| p.code.as_str()).collect();
    assert_eq!(all, POINTS);
    for gnucobol in ["USC001", "USC002", "USC006", "USC014", "USC026", "USC027", "USC029"] {
        assert!(registry().point(gnucobol).is_none(), "{gnucobol}");
    }
}

/// Every other point of the screen is of Micro Focus, names the pages searched, and has neither a choice nor a
/// measurement: no source may be measured for MF, and the screen of Cobaltite has no value to take. So it is
/// refused at every level, and the text says why and that no level accepts it.
#[test]
fn screen_points_are_refused_at_every_level_bkuiuiwnsys003f003_bkciciadiss043() {
    for code in POINTS.iter().filter(|c| !ACCEPTED.iter().chain(GOES_ON).any(|a| a.0 == **c)) {
        let p = registry().point(code).unwrap();
        assert_eq!((p.scope.as_str(), p.levels(), p.unguaranteed.is_none(), p.measured.is_empty()), ("MF", vec![], true, true), "{code}");
        assert!(PAGES.iter().any(|page| p.searched.contains(page)), "{code}: {}", p.searched);
        for (level, why) in [(Level::Refuse, Why::Refused), (Level::Measured, Why::NoSource), (Level::Unguaranteed, Why::NoChoice)] {
            let mut policy = Policy::default();
            policy.take(&format!("{code}={}", level.name())).unwrap();
            let Decision::Refuse(r) = registry().decide(code, &policy) else { panic!("{code} accepted at {level}") };
            assert_eq!((r.level, r.why), (level, why), "{code}");
            assert!(r.text.starts_with(&format!("{code} unspecified.screens.")) && r.text.contains(&p.searched) && r.text.ends_with("; no level accepts it"), "{}", r.text);
        }
    }
}

/// The two points of a clause at a group are refused by default and at `measured`, as no source may be measured for MF, and accepted
/// with a warning at `unguaranteed`.
#[test]
fn clauses_of_a_group_are_accepted_at_unguaranteed_hrlhlhpdf501_504_505_50a_50r() {
    for (code, value) in ACCEPTED {
        let p = registry().point(code).unwrap();
        assert!(p.scope == "MF" && p.measured.is_empty() && p.searched.contains("HRLHLHPDF501") && p.searched.contains("#mf-screen-group-clauses"), "{code}");
        for (level, why) in [(Level::Refuse, Why::Refused), (Level::Measured, Why::NoSource)] {
            let mut policy = Policy::default();
            policy.take(&format!("{code}={}", level.name())).unwrap();
            let Decision::Refuse(r) = registry().decide(code, &policy) else { panic!("{code} accepted at {level}") };
            assert_eq!((r.level, r.why), (level, why), "{code}");
            assert!(r.text.ends_with("accepts it with unguaranteed"), "{}", r.text);
        }
        let mut policy = Policy::default();
        policy.take(&format!("{code}=unguaranteed")).unwrap();
        let Decision::Accept { value: accepted, notice } = registry().decide(code, &policy) else { panic!("{code} refused") };
        assert!(accepted == *value && notice.text.contains("which no manual guarantees"), "{code}: {}", notice.text);
    }
}

/// The two points of the keys go on with a warning by default and at `unguaranteed`; `refuse` refuses them, and so does `measured`, as no source may
/// be measured for MF. No other point of the screen has a default like that.
#[test]
fn places_of_the_keys_go_on_by_default_hrlhlhpdf50n_bkciciadiss043() {
    let of = |argument: Option<String>| {
        let mut policy = Policy::default();
        argument.iter().for_each(|a| policy.take(a).unwrap());
        policy
    };
    for (code, value) in GOES_ON {
        let p = registry().point(code).unwrap();
        assert!(p.scope == "MF" && p.measured.is_empty() && p.default == Level::Unguaranteed && p.searched.contains("#mf-end-with-prompt-and-undo"), "{code}");
        for policy in [of(None), of(Some(format!("{code}=unguaranteed")))] {
            let Decision::Accept { value: accepted, notice } = registry().decide(code, &policy) else { panic!("{code} refused") };
            assert!(accepted == *value && notice.text.contains("which no manual guarantees"), "{code}: {}", notice.text);
        }
        for (level, why) in [(Level::Refuse, Why::Refused), (Level::Measured, Why::NoSource)] {
            let Decision::Refuse(r) = registry().decide(code, &of(Some(format!("{code}={}", level.name())))) else { panic!("{code} accepted at {level}") };
            assert_eq!((r.level, r.why), (level, why), "{code}");
            assert!(r.text.ends_with("accepts it with unguaranteed"), "{}", r.text);
        }
    }
    let others: Vec<&str> = registry().points().filter(|p| p.code.starts_with("USC") && p.default != Level::Refuse).map(|p| p.code.as_str()).collect();
    assert_eq!(others, GOES_ON.iter().map(|g| g.0).collect::<Vec<_>>());
}
