//! Which release has which directives and which of their values, where in a source they can be, and their defaults, in `directives/*.toml` (docs/execution/semantic-rules.md).
//! The releases here are written by hand, from the books which each test names. What every directive does at every release
//! is compared by the test of src/options/dump.rs.

use cobaltite_rules::directive_files::{micro_focus, Directives, InSource};
use cobaltite_rules::releases;

/// The releases of Micro Focus, without the names of levels alone, for which `is` holds.
fn releases_where(is: impl Fn(&str) -> bool) -> Vec<&'static str> {
    releases::micro_focus().versions().iter().copied().filter(|r| is(r)).collect()
}

/// All releases from one on, up to another one, in the order of releases/MF.toml.
fn from_to(first: &str, last: &str) -> Vec<&'static str> {
    let all = releases::micro_focus().versions();
    let at = |name: &str| all.iter().position(|r| *r == name).unwrap_or_else(|| panic!("{name}"));
    all[at(first)..=at(last)].to_vec()
}

/// The first and the last release which has a directive: by the lists of the directives (HRCDRHCDIR0W) and their pages for
/// levels 16 to 19, by cyadir up to level 12, and by the contents of Visual COBOL from 5.0 on.
#[test]
fn releases_of_directives_hrcdrhcdir0w_hrcdrhcdircd() {
    for (name, first, last) in [
        // Only in cyadir.
        ("ANALYZE", "LEVEL-1", "NE-5.1"),
        // cyadir and the list of 2.1 and 2.2; the levels 13 to 15 are taken to have what both have.
        ("FLAGCD", "LEVEL-1", "VC-2.2"),
        ("TRUNCALLNAME", "LEVEL-1", "VC-2.3-U2"),
        ("COMS85", "LEVEL-1", "VC-4.0"),
        ("INITPTR", "VC-2.1", "VC-12.0"),
        ("CHECKREFMOD", "VC-2.2", "VC-12.0"),
        ("ILPARAMS", "VC-2.2-U1", "VC-12.0"),
        ("EOF-1A", "VC-2.2-U2", "VC-12.0"),
        ("NATIONAL", "VC-2.3-U2", "VC-12.0"),
        ("COMMAND-LINE-LINKAGE", "VC-2.3-U2", "VC-12.0"),
        ("EBC-COL-SEQ", "VC-2.3-U2", "VC-12.0"),
        ("DISPSIGN", "VC-3.0", "VC-12.0"),
        ("DPC-IN-DATA", "VC-6.0", "VC-12.0"),
        // Its page, HRCDRHCDIRCD, is in the books of 2.1 to 2.2 Update 2 alone.
        ("COMP5-BYTE-ORDER", "VC-2.1", "VC-2.2-U2"),
    ] {
        for name in [name.to_string(), name.replace('-', ""), format!("NO{name}")] {
            assert_eq!(releases_where(|r| micro_focus().has(&name, r) == Some(true)), from_to(first, last), "{name}");
            // Where it is missing it is refused, but at level 24, where the options say what is known of each.
            let mut missing = releases_where(|r| micro_focus().has(&name, r) == Some(false));
            missing.retain(|r| !["VC-11.0", "VC-12.0"].contains(r));
            assert_eq!(releases_where(|r| micro_focus().missing(&name, r).is_some()), missing, "{name}");
        }
    }
    // A level alone is the release for which it stands.
    assert!(micro_focus().missing("CHECKREFMOD", "LEVEL-16").is_none() && micro_focus().missing("CHECKREFMOD", "VC-2.1").is_some());
    // TRUNC is in every book. Of LIST nothing has to be said, so it is not in the file.
    assert_eq!(releases_where(|r| micro_focus().has("TRUNC", r) == Some(true)), releases::micro_focus().versions());
    assert_eq!((micro_focus().has("LIST", "VC-2.1"), micro_focus().missing("LIST", "VC-2.1")), (None, None));
}

/// The releases which have a value or a form: SIGN (HRCDRHCDIR61), RECMODE (HRCDRHCDIR5H), PERFORM-TYPE (HRCDRHCDIR53), DIALECT
/// (HRCDRHCDIR2P, HRCDRHCDIRB3), COMP (HRCDRHCDIR1Z), SOURCETABSTOP (HRCDRHCDIRCE) and DBSPACE (HRCDRHCDIR2J).
#[test]
fn releases_of_values_hrcdrhcdir61_hrcdrhcdir5h_hrcdrhcdir53_hrcdrhcdir2p_hrcdrhcdirb3_hrcdrhcdir1z_hrcdrhcdirce() {
    for (name, value, first, last) in [
        ("SIGN", Some("EBCDIC"), "LEVEL-1", "VC-12.0"),
        ("SIGN", Some("ACU"), "VC-2.3-U1", "VC-12.0"),
        ("SIGN", Some("ROCKET"), "VC-11.0", "VC-12.0"),
        ("RECMODE", Some("COB370"), "NE-4.0", "VC-2.3"),
        ("RECMODE", Some("COBOL370"), "VC-2.3-U1", "VC-12.0"),
        // On both lines of level 12, Net Express and Server Express.
        ("RECMODE", Some("MVS"), "NE-4.0", "VC-12.0"),
        ("RECMODE", Some("VSC23"), "LEVEL-1", "VC-12.0"),
        ("PERFORM-TYPE", Some("COB370"), "NE-4.0", "VC-4.0"),
        ("PERFORM-TYPE", Some("OS390"), "VC-5.0", "VC-12.0"),
        ("DIALECT", Some("COB370"), "VC-2.1", "VC-2.3-U2"),
        // There is no DIALECT up to level 10.
        ("DIALECT", Some("MF"), "NE-3.0", "VC-12.0"),
        ("DIALECT", Some("RM"), "VC-2.3-U1", "VC-12.0"),
        ("DBSPACE", Some("MIXED"), "VC-2.3-U1", "VC-12.0"),
        ("DBSPACE", None, "LEVEL-1", "VC-12.0"),
        ("COMP", Some("PACKED"), "VC-2.3-U2", "VC-12.0"),
        ("COMP", None, "LEVEL-1", "VC-12.0"),
        ("NOSOURCETABSTOP", None, "VC-2.3-U1", "VC-12.0"),
        ("SOURCETABSTOP", None, "LEVEL-1", "VC-12.0"),
    ] {
        assert_eq!(releases_where(|r| micro_focus().missing_form(name, value, r).is_none()), from_to(first, last), "{name} {value:?}");
    }
}

/// The releases of which no page tells whether they have a value: SSRANGE"2" before 3.0 (HRCDRHCDIR6Q), the point UDI073, and
/// COMP-6"3" before 2.2 Update 2 (HRCDRHCDIR21, GUID-338E190E), UDI074.
#[test]
fn untold_values_hrcdrhcdir6q_hrcdrhcdir21_guid_338e190e() {
    for (name, value, code, last) in [("SSRANGE", "2", "UDI073", "VC-2.3-U2"), ("COMP6", "3", "UDI074", "VC-2.2-U1")] {
        let untold = |r: &str| micro_focus().untold_form(name, Some(value), r).is_some_and(|(c, why)| c == code && !why.is_empty());
        assert_eq!(releases_where(untold), from_to("LEVEL-1", last), "{name}");
        // Neither missing nor untold with another value, without one or with NO.
        assert!(releases_where(|r| micro_focus().missing_form(name, Some(value), r).is_some()).is_empty(), "{name}");
        assert!(releases_where(|r| micro_focus().untold_form(name, Some("1"), r).or(micro_focus().untold_form(name, None, r)).is_some()).is_empty(), "{name}");
        assert!(releases_where(|r| micro_focus().untold_form(&format!("NO{name}"), Some(value), r).is_some()).is_empty(), "{name}");
    }
}

/// Where in a source a directive can be, by "$SET" on its page: ARITHMETIC (HRCDRHCDIR1A), DBSPACE (HRCDRHCDIR2J), INTLEVEL
/// (HRCDRHCDIR3T), and by the page of 11.0 alone KEYCHECK (HRCDRHCDIR3Z), BELL (HRCDRHCDIR1G) and TRUNC (HRCDRHCDIR73).
#[test]
fn places_in_a_source_hrcdrhcdir1a_hrcdrhcdir2j_hrcdrhcdir3t_hrcdrhcdir3z_hrcdrhcdir1g_hrcdrhcdir73() {
    let at = |name: &str, is: fn(InSource) -> bool| releases_where(|r| is(micro_focus().in_source(name, r)));
    let all = releases::micro_focus().versions();
    let never = |p: InSource| p.never().is_some();
    assert_eq!(at("ARITHMETIC", never), [from_to("LEVEL-1", "LEVEL-15"), from_to("VC-2.2", "VC-2.2-U1")].concat());
    assert_eq!(at("ARITHMETIC", |p| p == InSource::FirstLine(None)), [from_to("VC-2.1", "VC-2.1"), from_to("VC-2.2-U2", "VC-12.0")].concat());
    for name in ["INTLEVEL", "NOINTLEVEL"] {
        assert_eq!(at(name, never), from_to("NE-3.0", "VC-2.2-U1"), "{name}");
        assert_eq!(at(name, |p| p == InSource::BeforeProgram), [from_to("LEVEL-1", "OC-4.1"), from_to("VC-2.2-U2", "VC-12.0")].concat(), "{name}");
    }
    for name in ["DBSPACE", "NODBSPACE"] {
        assert_eq!(at(name, |p| p == InSource::Anywhere), from_to("LEVEL-1", "VC-2.3"), "{name}");
        assert_eq!(at(name, |p| p == InSource::Initial(None)), from_to("VC-2.3-U1", "VC-4.0"), "{name}");
        assert_eq!(at(name, |p| p == InSource::FirstLine(None)), from_to("VC-5.0", "VC-12.0"), "{name}");
    }
    assert_eq!(at("NOKEYCHECK", |p| p == InSource::Anywhere), all);
    assert_eq!(at("BELL", |p| p == InSource::Initial(None)), all);
    assert_eq!(at("NO-TRUNC", |p| p == InSource::FirstLine(None)), all);
    // Not in the file.
    assert_eq!(at("LIST", |p| p == InSource::BeforeProgram), all);
    assert_eq!([micro_focus().page("NOTRUNC"), micro_focus().page("LIST")], [Some("HRCDRHCDIR73"), None]);
}

/// The defaults which differ by release: PRESERVECASE (HRCDRHCDIRC9), FASTINIT (GUID-4ADDAE29), SOURCE-ENCODING (GUID-8D8BB85B)
/// and DBCS (HRCDRHCDIR2I), of which the file says nothing where the platform counts.
#[test]
fn defaults_by_release_hrcdrhcdirc9_guid_4addae29_guid_8d8bb85b_hrcdrhcdir2i() {
    for (name, default, first, last) in [
        ("PRESERVECASE", None, "LEVEL-1", "LEVEL-15"),
        ("PRESERVECASE", Some("NOPRESERVECASE"), "VC-2.1", "VC-2.3"),
        ("PRESERVECASE", Some("PRESERVECASE"), "VC-2.3-U1", "VC-12.0"),
        ("FASTINIT", Some("NOFASTINIT"), "LEVEL-1", "VC-2.3-U2"),
        ("FASTINIT", Some("FASTINIT"), "VC-3.0", "VC-12.0"),
        ("SOURCEENCODING", Some("SOURCE-ENCODING\"OEM\""), "VC-2.1", "VC-2.3-U1"),
        ("SOURCEENCODING", Some("SOURCE-ENCODING\"ANSI\""), "VC-2.3-U2", "VC-12.0"),
        ("DBCS", Some("NODBCS"), "VC-2.1", "VC-4.0"),
        ("TRUNC", None, "LEVEL-1", "VC-12.0"),
    ] {
        assert_eq!(releases_where(|r| micro_focus().default_form(name, r) == default), from_to(first, last), "{name} {default:?}");
    }
}

/// What is wrong with a file of directives is told with its line; nothing in it is passed over.
#[test]
fn mistakes_in_a_file_of_directives() {
    let head = "format = 1\nvendor = 'MF'\n[why]\nold = 'is old'\n";
    let body = |text: &str| format!("{head}{text}");
    let good = body(
        "[missing]\nsince.'LEVEL-1' = 'is not there'\nsince.'VC-11.0' = false\n[A-B]\nhas = false\nsince.'VC-2.1' = { has = true }\nsince.'VC-3.0' = { has = false, why = 'old' }\n\
         [[A-B.form]]\nvalue = ['X', 'Y']\nhas = false\nwhy = 'old'\nsince.'level 12' = { has = true }\n[[A-B.form]]\nother-than = ['Z']\nsince.'VC-2.2' = { has = false, why = 'old' }\n",
    );
    let d = Directives::parse("directives/MF.toml", &good).unwrap();
    assert_eq!((d.names().collect::<Vec<_>>(), d.why("old"), d.why("new")), (vec!["A-B"], Some("is old"), None));
    assert_eq!(["NE-5.1", "VC-2.1", "VC-4.0", "VC-12.0"].map(|r| d.missing("AB", r)), [Some("is not there"), None, Some("is old"), Some("is old")]);
    // The form with the value counts, not the one for all others.
    assert_eq!(["SX-2.2", "SX-5.0", "NE-4.0", "VC-2.2"].map(|r| d.missing_form("A-B", Some("X"), r)), [Some("is old"), None, None, None]);
    assert_eq!([Some("W"), Some("Z"), None].map(|v| d.missing_form("AB", v, "VC-2.2")), [Some("is old"), None, None]);

    // What an entry of `since` does not say stays as it was; the forms and defaults are those which a list of tests has to have.
    let good = body(
        "[A-B]\npage = 'P1'\nset = 'initial'\ndefault = 'NOA-B'\nsince.'VC-2.1' = { has = false, why = 'old' }\nsince.'VC-3.0' = { set = 'never', set-why = 'old' }\n\
         since.'VC-5.0' = { has = true, set = 'first-line', set-why = 'old', default = 'A-B\"1\"' }\nsince.'VC-6.0' = { set = 'any', default = false }\n\
         [[A-B.form]]\nvalue = ['2', '3']\npoint = 'UDI073'\nwhy = 'old'\n[[A-B.form]]\nno = true\n",
    );
    let d = Directives::parse("MF.toml", &good).unwrap();
    let releases = ["LEVEL-1", "VC-2.1", "VC-3.0", "VC-5.0", "VC-6.0"];
    assert_eq!(releases.map(|r| d.has("NOAB", r)), [Some(true), Some(false), Some(false), Some(true), Some(true)]);
    let initial = InSource::Initial(None);
    assert_eq!(releases.map(|r| d.in_source("NOAB", r)), [initial, initial, InSource::Never("is old"), InSource::FirstLine(Some("is old")), InSource::Anywhere]);
    assert_eq!(releases.map(|r| d.default_form("AB", r)), [Some("NOA-B"), Some("NOA-B"), Some("NOA-B"), Some("A-B\"1\""), None]);
    assert_eq!((d.untold_form("AB", Some("3"), "MF"), d.page("AB")), (Some(("UDI073", "is old")), Some("P1")));
    assert_eq!(d.forms_and_defaults(), ["AB\"2\"", "AB\"3\"", "NOAB", "NOAB", "AB\"1\""]);

    let used = "[A]\nhas = false\nwhy = 'old'\n";
    for (text, message, line) in [
        ("vendor = 'MF'\n".to_string(), "a file of directives must say which format it has: format = 1", None),
        ("format = 1\n".to_string(), "a file of directives must have vendor, a text", None),
        ("format = 1\nvendor = 'GC'\n".to_string(), "this file is MF.toml, but its vendor is GC", Some(2)),
        (body("[other]\n"), "a file of directives has no other", Some(5)),
        (body("[missing]\nhas = false\n"), "missing has no has", Some(6)),
        (body("[missing]\nsince.'VC-2.1' = true\n"), "since of missing must be a text or false", Some(6)),
        (body("[A]\nhad = true\n"), "A has no had", Some(6)),
        (body("[A]\nhas = 1\n"), "has of A must be true or false", Some(6)),
        (body("[A]\nhas = true\nwhy = 'old'\n"), "A has a why, but is there", Some(7)),
        (body("[A]\nwhy = 'old'\n"), "A has a why, but does not say what it has", Some(6)),
        (body("[A]\npoint = 'UDI073'\nwhy = 'old'\n"), "A has no point", Some(6)),
        (body("[A]\npage = ''\n"), "page of A must be a text", Some(6)),
        (body("[A]\nset = 'late'\n"), "set of A must be any, initial, first-line, before-program or never", Some(6)),
        (body("[A]\nset = 'initial'\n"), "A needs a page or a set-why for its set", Some(6)),
        (body("[A]\nset = 'never'\n"), "A must have a set-why for its set", Some(6)),
        (body("[A]\nset = 'any'\nset-why = 'old'\n"), "A has a set-why, which its set does not need", Some(6)),
        (body("[A]\nset-why = 'old'\n"), "A has a set-why, but no set", Some(6)),
        (body("[A]\nset = 'never'\nset-why = 'new'\n"), "set-why of A must be a key of [why]", Some(7)),
        (body("[A]\ndefault = 'B'\n"), "default of A must be a form of it, as NOA or A\"1\", or false", Some(6)),
        (body("[A]\ndefault = 'A\"x\"'\n"), "default of A must be a form of it, as NOA or A\"1\", or false", Some(6)),
        (body("[A]\ndefault = true\n"), "default of A must be a form of it, as NOA or A\"1\", or false", Some(6)),
        (body("[A]\nsince.'VC-2.1' = { page = 'P' }\n"), "since of A has no page", Some(6)),
        (body("[A]\nhas = false\nwhy = 'new'\n"), "why of A must be a key of [why]", Some(7)),
        (body("[A]\n"), "no directive uses the text old of why", Some(4)),
        (body(&format!("{used}[A-]\n")), "A- is there already, as A", Some(8)),
        (body(&format!("{used}[NOA]\n")), "NOA is there already, as A", Some(8)),
        // The other way round too.
        (body("[NO-A]\nhas = false\nwhy = 'old'\n[A]\n"), "A is there already, as NO-A", Some(8)),
        (body("[A]\nsince.'VC-2.4' = { has = false }\n"), "since of A names VC-2.4, which is no release of MF", Some(6)),
        (body("[A]\nsince.'level 25' = { has = false }\n"), "since of A names \"level 25\", which no release has", Some(6)),
        // Net Express 5.1, but Server Express has level 12 too.
        (
            body("[A]\nsince.'LEVEL-12' = { has = false }\n"),
            "since of A names LEVEL-12, which only stands for a release: give that release, or \"level 12\"",
            Some(6),
        ),
        (body("[A]\nsince.'VC-2.1' = { why = 'old' }\n"), "since of A has a why, but does not say what it has", Some(6)),
        (body("[A]\nsince.'VC-2.1' = {}\n"), "since of A must say what it has", Some(6)),
        (
            body("[A]\nsince.'VC-3.0' = { has = false }\nsince.'VC-2.1' = { has = true }\n"),
            "since of A must be in the order of the releases, but VC-2.1 is not after the one before it",
            Some(7),
        ),
        (body("[[A.form]]\nhas = false\nwhy = 'old'\n"), "a form of A must have one of value, other-than and no", Some(5)),
        (body("[[A.form]]\nvalue = 'X'\nno = true\n"), "a form of A must have one of value, other-than and no", Some(5)),
        (body("[[A.form]]\nno = false\n"), "no of a form of A can only be true", Some(6)),
        (body("[[A.form]]\nvalue = [1]\n"), "value of a form of A must be a text or a list of texts", Some(6)),
        (body("[[A.form]]\nvalue = 'x'\n"), "value of a form of A must be in capitals: x", Some(6)),
        (body("[[A.form]]\nother-than = ['X', 'Yz']\n"), "other-than of a form of A must be in capitals: Yz", Some(6)),
        (body("[[A.form]]\nvalue = 'X'\nset = 'any'\n"), "a form of A has no set", Some(7)),
        (body("[[A.form]]\nvalue = 'X'\npoint = 'UDI999'\n"), "point of a form of A must be the code of a point of unspecified/*.toml", Some(7)),
        (body("[[A.form]]\nvalue = 'X'\npoint = 'UDI073'\n"), "a form of A must say why no page tells it", Some(7)),
        (body("[[A.form]]\nvalue = 'X'\nhas = true\npoint = 'UDI073'\n"), "a form of A has both has and point", Some(8)),
        (body("[[A.form]]\nvalue = 'X'\nsince.'VC-2.1' = {}\n"), "since of a form of A must say what it has", Some(7)),
        (body("[[A.form]]\nvalue = 'X'\nhas = false\n"), "a form of A must say why where it is missing", Some(5)),
        (body("[[A.form]]\nvalue = 'X'\n[[A.form]]\nvalue = ['Y', 'X']\n"), "a form of A is there twice", Some(7)),
    ] {
        let e = Directives::parse("MF.toml", &text).unwrap_err();
        assert_eq!((e.message.as_str(), e.line, e.file.as_str()), (message, line, "MF.toml"), "{text}");
    }
}
