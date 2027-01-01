//! The releases of compilers in `releases/*.toml` (docs/execution/semantic-rules.md). The lists here are written by
//! hand, apart from the files: they are those which were in the code before, and what each rests on is in
//! docs/dialects/dialect-versions.md.

use cobaltite_rules::releases::{micro_focus, vendor, vendors, Vendor};
use cobaltite_rules::{micro_focus_level, micro_focus_product_before};

/// The versions of each dialect, oldest first, and that the last one is what its name alone means.
#[test]
fn versions_of_each_vendor() {
    let all: [(&str, &[&str]); 4] = [
        ("IBM", &["4.2", "5.1", "5.2", "6.1", "6.2", "6.3", "6.4"]),
        ("MF", &[
            "LEVEL-1", "LEVEL-2", "LEVEL-3", "LEVEL-4", "LEVEL-5", "LEVEL-6", "LEVEL-7", "LEVEL-8", "LEVEL-9", "COBOL-3.2", "OC-4.1", "NE-3.0", "NE-3.1", "SX-2.0", "SX-2.2", "NE-4.0", "SX-4.0-SP1",
            "SX-4.0-SP2", "NE-5.0", "SX-5.0", "NE-5.1", "LEVEL-13", "LEVEL-14", "LEVEL-15", "VC-2.1", "VC-2.2", "VC-2.2-U1", "VC-2.2-U2", "VC-2.3", "VC-2.3-U1", "VC-2.3-U2", "VC-3.0", "VC-4.0",
            "VC-5.0", "VC-6.0", "VC-7.0", "VC-8.0", "VC-9.0", "VC-10.0", "VC-11.0", "VC-12.0",
        ]),
        ("FUJITSU", &["10.2", "10.4", "11", "11.1", "12", "13"]),
        ("ISO", &["1985", "2002", "2014", "2023"]),
    ];
    assert_eq!(vendors().len(), all.len());
    for (name, versions) in all {
        let v = vendor(name).unwrap();
        assert_eq!(v.versions(), versions, "{name}");
        assert_eq!(v.latest, *versions.last().unwrap(), "{name}");
    }
    assert!(vendor("mf").is_some() && vendor("GC").is_none());
}

/// The level of `MFLEVEL` (HRCDRHCDIR4E of 2.2 Update 2 and 11.0) of each product of Micro Focus, and the product for
/// which a level stands.
#[test]
fn levels_of_micro_focus_hrcdrhcdir4e() {
    let products = [
        ("COBOL-3.2", 10), ("OC-4.1", 10), ("NE-3.0", 11), ("NE-3.1", 11), ("SX-2.0", 11), ("SX-2.2", 11), ("NE-4.0", 12), ("SX-4.0-SP1", 12),
        ("SX-4.0-SP2", 12), ("NE-5.0", 12), ("SX-5.0", 12), ("NE-5.1", 12), ("VC-2.1", 16), ("VC-2.2", 16), ("VC-2.2-U1", 17), ("VC-2.2-U2", 18),
        ("VC-2.3", 18), ("VC-2.3-U1", 18), ("VC-2.3-U2", 18), ("VC-3.0", 19), ("VC-4.0", 19), ("VC-5.0", 20), ("VC-6.0", 21), ("VC-7.0", 21), ("VC-8.0", 22),
        ("VC-9.0", 22), ("VC-10.0", 23), ("VC-11.0", 24), ("VC-12.0", 24),
    ];
    for (version, level) in products {
        assert_eq!(micro_focus_level(version), Some(level), "{version}");
    }
    assert_eq!(micro_focus_level("sx-4.0-sp2"), Some(12));
    for level in 1..=24 {
        assert_eq!(micro_focus_level(&level.to_string()), Some(level));
    }
    for none in ["0", "25", "2.4", "SX5.1", ""] {
        assert_eq!(micro_focus_level(none), None, "{none}");
    }
    let levels: Vec<String> = (1..=24).map(|l| l.to_string()).collect();
    assert_eq!(micro_focus().levels(), levels);
    let latest = [
        ("LEVEL-10", "OC-4.1"), ("LEVEL-11", "SX-2.2"), ("LEVEL-12", "NE-5.1"), ("LEVEL-16", "VC-2.2"), ("LEVEL-17", "VC-2.2-U1"), ("LEVEL-18", "VC-2.3-U2"), ("LEVEL-19", "VC-4.0"), ("LEVEL-20", "VC-5.0"),
        ("LEVEL-21", "VC-7.0"), ("LEVEL-22", "VC-9.0"), ("LEVEL-23", "VC-10.0"), ("LEVEL-24", "VC-12.0"),
    ];
    let found: Vec<(&str, &str)> = micro_focus().releases().iter().filter_map(|r| Some((r.name, r.stands_for?))).collect();
    assert_eq!(found, latest);
}

/// The versions whose chapter on devices (prdevc) makes a file with KEYBOARD or DISPLAY line sequential, against their language
/// reference (lrpdf2, lhpdf209), and those whose pages only say that the word is ignored (HRLHLHPDF209).
#[test]
fn versions_which_disagree_on_console_devices_prdevc_hrlhlhpdf209() {
    let disagrees = |version: Option<&str>| {
        let mut rules = (*cobaltite_rules::Rules::of(cobaltite_rules::Dialect::MicroFocus)).clone();
        rules.syntax = Some(version.map_or("MF".into(), |v| format!("MF:{v}")));
        rules.mf_console_devices_disagree()
    };
    let with_both = ["OC-4.1", "LEVEL-10", "SX-2.0", "SX-2.2", "LEVEL-11", "SX-4.0-SP1", "SX-4.0-SP2", "SX-5.0"];
    for release in micro_focus().releases() {
        assert_eq!(disagrees(Some(release.name)), with_both.contains(&release.name), "{}", release.name);
    }
    assert!(!disagrees(None));
}

/// INITIALIZE of a group with OCCURS DEPENDING ON: all occurrences from 7.0 on (HRLHLHPDF90B), which has the level of 6.0; as many as
/// a receiver has from Net Express 4.0 and Server Express 4.0 SP1 on (lrpdf9, lhpdf90b); before that DEPENDING is only forbidden
/// (lrpdf9 of Net Express 3.1 and Server Express 2.2 SP1, language-reference-55.htm of COBOL for UNIX 5.0). IBM does not have it for a group
/// (Enterprise COBOL 6.4 Language Reference, p. 351), and X3.23-1985 not at all (VI-91).
#[test]
fn initialize_of_variable_groups_by_release_hrlhlhpdf90b() {
    use cobaltite_rules::{Dialect, InitializeDepending::*};
    let rule = |dialect: Dialect, syntax: &str| cobaltite_rules::Rules::of(dialect).with_syntax(syntax).run.initialize_depending;
    for (value, all) in [
        (All, &["MF", "MF:VC-7.0", "MF:VC-8.0", "MF:VC-11.0", "MF:VC-12.0", "MF:LEVEL-21"][..]),
        (AsReceiver, &["MF:VC-6.0", "MF:VC-2.3-U2", "MF:SX-4.0-SP2", "MF:SX-4.0-SP1", "MF:NE-4.0", "MF:NE-5.1", "MF:LEVEL-12", "MF:LEVEL-20"]),
        (Forbidden, &["MF:NE-3.1", "MF:NE-3.0", "MF:SX-2.2", "MF:SX-2.0", "MF:OC-4.1", "MF:COBOL-3.2", "MF:LEVEL-11"]),
    ] {
        for syntax in all {
            assert_eq!(rule(Dialect::MicroFocus, syntax), Some(value), "{syntax}");
        }
    }
    for syntax in ["IBM", "IBM:4.2", "IBM:6.4"] {
        assert_eq!(rule(Dialect::Ibm, syntax), Some(ForbiddenForGroups), "{syntax}");
    }
}

/// JSON GENERATE whose SUPPRESS leaves nothing: null in 3.0, and an empty object from 4.0 on, which has the same level (GUID-EA039140 of
/// Visual COBOL and Enterprise Developer 3.0 and 4.0; bo4qNheOXKz7ZQdSPlaI1g of 12.0). The releases before 3.0 do not have the statement
/// and the value of the first one which has it. IBM: Enterprise COBOL 6.4 Language Reference, p. 377.
#[test]
fn json_all_suppressed_by_release_guid_ea039140() {
    use cobaltite_rules::Dialect;
    let rule = |dialect: Dialect, syntax: &str| cobaltite_rules::Rules::of(dialect).with_syntax(syntax).run.all_suppressed_is_null;
    for syntax in ["MF", "MF:VC-4.0", "MF:VC-5.0", "MF:VC-6.0", "MF:VC-7.0", "MF:VC-8.0", "MF:VC-9.0", "MF:VC-10.0", "MF:VC-11.0", "MF:VC-12.0", "MF:LEVEL-19", "MF:LEVEL-20"] {
        assert_eq!(rule(Dialect::MicroFocus, syntax), Some(false), "{syntax}");
    }
    for syntax in ["MF:VC-3.0", "MF:VC-2.3-U2", "MF:LEVEL-18"] {
        assert_eq!(rule(Dialect::MicroFocus, syntax), Some(true), "{syntax}");
    }
    assert_eq!((rule(Dialect::Ibm, "IBM:6.4"), rule(Dialect::GnuCobol, "GC")), (Some(false), Some(false)));
}

/// The number of occurrences of a table with OCCURS DEPENDING ON: "must fall within the range of integer-1 through integer-2"
/// (HRLHLHPDF40F, general rule 4b, the same in every edition; Enterprise COBOL 6.4 Language Reference, p. 205; X3.23-1985, VI-27; RM/COBOL
/// LRM p. 121). Micro Focus sets 0 for a table which "occurs 1 to 5" (abk1742952287635, cpb1742952288102). GnuCOBOL does not check it (PROBE68).
#[test]
fn occurs_count_by_dialect_hrlhlhpdf40f() {
    use cobaltite_rules::{Dialect, OccursCount::*};
    let rule = |dialect: Dialect, syntax: &str| cobaltite_rules::Rules::of(dialect).with_syntax(syntax).run.occurs_count;
    for syntax in ["MF", "MF:OC-4.1", "MF:NE-3.1", "MF:SX-2.2", "MF:VC-6.0", "MF:VC-7.0", "MF:VC-11.0", "MF:VC-12.0"] {
        assert_eq!(rule(Dialect::MicroFocus, syntax), Some(ZeroForOne), "{syntax}");
    }
    assert_eq!(rule(Dialect::Ibm, "IBM:6.4"), Some(InRange));
    assert_eq!(rule(Dialect::GnuCobol, "GC"), Some(UpToMaximum));
    let least = |rule: cobaltite_rules::OccursCount| [0, 1, 2].map(|min| rule.least(min));
    assert_eq!((least(InRange), least(InRangeOrEnds), least(ZeroForOne), least(UpToMaximum)), ([0, 1, 2], [0, 1, 2], [0, 0, 2], [0, 0, 0]));
    // Only where the manual does not say that the run ends is a number below the least the point URR060.
    assert_eq!([InRange, ZeroForOne, InRangeOrEnds, UpToMaximum].map(|r| r.below_is_point()), [true, true, false, false]);
}

/// Net Express and Server Express are two lines from Object COBOL 4.1; a release comes from those before it on its line.
#[test]
fn releases_come_from_their_parents() {
    let mf = micro_focus();
    for (release, from) in [("NE-5.1", "NE-3.0"), ("NE-3.0", "OC-4.1"), ("SX-5.0", "SX-2.0"), ("SX-2.0", "OC-4.1"), ("VC-2.1", "LEVEL-15"), ("VC-12.0", "LEVEL-1"), ("VC-3.0", "vc-2.3-u1"), ("VC-2.2", "VC-2.2")] {
        assert!(mf.descends(release, from), "{release} {from}");
    }
    for (release, from) in [("SX-5.0", "NE-3.0"), ("NE-5.1", "SX-2.0"), ("VC-2.3", "VC-2.3-U1"), ("2.4", "VC-2.3"), ("VC-2.3", "2.4")] {
        assert!(!mf.descends(release, from), "{release} {from}");
    }
    // A level alone is the release for which it stands: what holds since 2.3 holds for MF:LEVEL-18, which is 2.3 Update 2.
    assert_eq!((mf.meant("LEVEL-18").unwrap().name, mf.meant("vc-2.3-u1").unwrap().name), ("VC-2.3-U2", "VC-2.3-U1"));
    assert!(mf.meant("2.4").is_none());
    for (release, from) in [("LEVEL-18", "VC-2.3"), ("LEVEL-18", "VC-2.3-U2"), ("VC-2.3-U2", "LEVEL-18"), ("VC-3.0", "LEVEL-18"), ("LEVEL-18", "LEVEL-18"), ("LEVEL-18", "LEVEL-17"), ("LEVEL-24", "LEVEL-1")] {
        assert_eq!((mf.descends(release, from), mf.descends(from, release)), (true, mf.meant(release) == mf.meant(from)), "{release} {from}");
    }
    assert!(!mf.descends("VC-2.3-U1", "LEVEL-18") && !mf.descends("LEVEL-18", "VC-3.0"));
    // Level 12 is Net Express 5.1, and level 11 Server Express 2.2: two lines, so neither comes from the other.
    assert!(!mf.descends("LEVEL-12", "LEVEL-11") && mf.descends("LEVEL-12", "NE-3.1") && mf.descends("LEVEL-13", "LEVEL-12"));
    // Of one level only; a level alone stands for its latest product, so it is before none.
    for (before, first) in [("VC-2.2-U2", "VC-2.3"), ("VC-2.2-U2", "VC-2.3-U2"), ("VC-2.3", "VC-2.3-U1"), ("VC-2.1", "VC-2.2"), ("VC-3.0", "VC-4.0")] {
        assert!(micro_focus_product_before(before, first), "{before} {first}");
    }
    for (other, first) in [("VC-2.3-U1", "VC-2.3-U1"), ("VC-2.3-U2", "VC-2.3-U1"), ("LEVEL-18", "VC-2.3-U2"), ("VC-2.3", "LEVEL-18"), ("VC-2.2-U1", "VC-2.3-U1"), ("99", "VC-2.3")] {
        assert!(!micro_focus_product_before(other, first), "{other} {first}");
    }
}

/// What is wrong with a file of releases is told with its line; nothing in it is passed over.
#[test]
fn mistakes_in_a_file_of_releases() {
    let head = "format = 1\nvendor = 'X'\nlatest = '1'\n";
    let good = format!("{head}[release.'1']\nlevel = 1\nwords = 'V'\n[release.'2']\nparent = '1'\nlevel = 2\nwords = 'W'\ntitle = 'Two'\n[release.'L2']\nlevel = 2\nstands-for = '2'\n");
    let x = Vendor::parse("releases/X.toml", &good).unwrap();
    assert_eq!((x.name, x.latest, x.versions(), x.levels()), ("X", "1", &["1", "2"][..], &["1", "2"][..]));
    let two = x.find("2").unwrap();
    assert_eq!((two.parent, two.level, two.words, two.title, two.stands_for), (Some("1"), Some(2), Some("W"), Some("Two"), None));

    let body = |text: &str| format!("{head}{text}");
    for (text, message, line) in [
        ("vendor = 'X'\n".to_string(), "a file of releases must say which format it has: format = 1", None),
        ("format = 2\n".to_string(), "this file has format 2, for which a newer version of Cobaltite is needed", Some(1)),
        ("format = 1\nvendor = 'X'\n".to_string(), "a file of releases must have latest", None),
        (head.to_string(), "a file of releases must have releases", None),
        (body("patches = 'HF'\n[release.'1']\n"), "patches must be a list of letters, as [\"WP\"]", Some(4)),
        (body("patches = ['H1']\n[release.'1']\n"), "patches must be a list of letters, as [\"WP\"]", Some(4)),
        (body("parts = ['U']\n[release.'1']\n"), "a file of releases has no parts", Some(4)),
        (body("[release.'1']\nlevl = 1\n"), "a release has no levl", Some(5)),
        (body("[release.'1']\nlevel = 'x'\n"), "level of 1 must be a number", Some(5)),
        (body("[release.'1']\ntitle = 3\n"), "title of 1 must be a text", Some(5)),
        (body("[release.'1']\n[release.'2']\n"), "the release 2 must have a parent", Some(5)),
        (body("[release.'1']\n[release.'2']\nparent = '3'\n[release.'3']\nparent = '1'\n"), "the parent of 2 is 3, which is no release before it", Some(5)),
        (body("[release.'1']\nlevel = 2\nwords = 'W'\n[release.'2']\nparent = '1'\nlevel = 1\nwords = 'W'\n"), "the level of 2 is below that of its parent 1", Some(7)),
        (body("[release.'1']\nlevel = 1\n"), "the release 1 has a level, so it must name its words", Some(4)),
        (body("[release.'1']\n[release.'a']\nparent = '1'\n[release.'A']\nparent = '1'\n"), "the release A is there twice", Some(7)),
        (body("[release.'1']\n[release.'L']\nstands-for = '1'\ntitle = 'L'\n"), "L stands for another release, so it has only a level", Some(5)),
        (body("[release.'1']\nlevel = 1\nwords = 'W'\n[release.'L']\nlevel = 2\nstands-for = '1'\n"), "L must stand for a release of its level", Some(7)),
        // A later release of the level was added, and the level still stands for the one before it.
        (
            body("[release.'1']\nlevel = 1\nwords = 'W'\n[release.'1.1']\nparent = '1'\nlevel = 1\nwords = 'W'\n[release.'L']\nlevel = 1\nstands-for = '1'\n"),
            "L stands for 1, but the last release of its level is 1.1",
            Some(11),
        ),
        ("format = 1\nvendor = 'Y'\nlatest = '1'\n[release.'1']\n".to_string(), "this file is X.toml, but its vendor is Y", Some(2)),
        (body("[release.'2']\n"), "latest is 1, which is no release", Some(3)),
        // The names before: none which is a name today, and none of two releases.
        (body("[release.'1']\n[release.'2']\nparent = '1'\nwas = '1'\n"), "2 was 1, which is a name of another release", Some(5)),
        (body("[release.'1']\nwas = 'a'\n[release.'2']\nparent = '1'\nwas = 'A'\n"), "2 was A, which is a name of another release", Some(6)),
        (body("[release.'1']\nwas = 1\n"), "was of 1 must be a text", Some(5)),
        // The pages which were read.
        (body("[release.'1']\nchecked = 'p'\n"), "checked of 1 must be a table", Some(5)),
        (body("[release.'1']\nchecked = { words = 'p' }\n"), "checked of 1 has no words", Some(5)),
        (body("[release.'1']\nchecked = { storage = true }\n"), "storage of checked of 1 must be a text", Some(5)),
        (body("[release.'1']\n[release.'L']\nstands-for = '1'\nchecked = { storage = 'p' }\n"), "L stands for another release, so it has only a level", Some(5)),
    ] {
        let e = Vendor::parse("X.toml", &text).unwrap_err();
        assert_eq!((e.message.as_str(), e.line, e.file.as_str()), (message, line, "X.toml"), "{text}");
    }
    // The very same name twice is an error of TOML, in the words of its reader.
    let e = Vendor::parse("X.toml", &body("[release.'1']\n[release.'2']\nparent = '1'\n[release.'2']\nparent = '1'\n")).unwrap_err();
    assert!(e.message.contains("duplicate"), "{e}");
    assert_eq!(e.line, Some(7));
}

/// The releases whose storage pages were read: 2.1 to 2.3 Update 2 (HRCDRHCDIR61, HRCDRHCDIR1T, HRCDRHCDIR83, HRLHLHPDF40N,
/// HRLHLHPDF40Q, HRLHLHCLANU935), 8.0 to 12.0 of Micro Focus (10.0: orn0QZ4XgkL2ETAB_kfGIw, LB42amr2UjmCPsqZYCDhDw), 6.4 of IBM, and V10.2 of Fujitsu (B1WD-1361-03Z0). A level is
/// none of them by its own name; the grammars give its product. The message on another version lists them.
#[test]
fn storage_is_checked_at_the_releases_whose_pages_were_read_hrcdrhcdir61_hrlhlhclanu935() {
    use cobaltite_rules::{storage_checked, storage_unknown};
    let checked = [
        "MF:VC-2.1", "MF:VC-2.2", "MF:VC-2.2-U1", "MF:VC-2.2-U2", "MF:VC-2.3", "MF:VC-2.3-U1", "MF:VC-2.3-U2", "MF:VC-8.0", "MF:VC-9.0", "MF:VC-10.0", "MF:VC-11.0", "MF:VC-12.0",
        "IBM:6.4", "FUJITSU:10.2",
    ];
    for v in vendors() {
        for release in v.releases() {
            let name = format!("{}:{}", v.name, release.name);
            assert_eq!(storage_checked(&name), checked.contains(&name.as_str()), "{name}");
            assert_eq!(storage_checked(&name.to_lowercase()), checked.contains(&name.as_str()), "{name}");
        }
        assert!(storage_checked(v.name));
    }
    assert!(!storage_checked("MF:2.4") && !storage_checked("GC:3.2") && storage_checked("GC"));
    assert_eq!(
        storage_unknown("Visual COBOL 3.0", "MF:VC-3.0", "--rules"),
        "The storage rules of Visual COBOL 3.0 are not known: give them with --rules, as a rule file or the built-in rules of a dialect (IBM, MF, FUJITSU, \
         FUJITSU64, HITACHI, HITACHI64, GC, ISO1985, RM). The built-in ones are known to hold only at MF:VC-2.1, MF:VC-2.2, MF:VC-2.2-U1, MF:VC-2.2-U2, \
         MF:VC-2.3, MF:VC-2.3-U1, MF:VC-2.3-U2, MF:VC-8.0, MF:VC-9.0, MF:VC-10.0, MF:VC-11.0, MF:VC-12.0, IBM:6.4, FUJITSU:10.2, whose storage pages were read."
    );
    assert!(storage_unknown("GnuCOBOL", "GC:3.2", "--rules").ends_with("ISO1985, RM)."));
}

/// `Rules::mf_is_9_0`: Visual COBOL and Enterprise Developer 9.0 (`MF:VC-9.0`, or `MF:LEVEL-22`, which stands for it),
/// not `MF` alone (12.0), other releases, nor 2.3 Update 2 (RAD-123, RAD-130).
#[test]
fn micro_focus_9_0_by_release_mf_is_9_0() {
    use cobaltite_rules::{Dialect, Rules};
    let of = |syntax: &str| Rules::of(Dialect::MicroFocus).with_syntax(syntax).mf_is_9_0();
    for syntax in ["MF:VC-9.0", "MF:LEVEL-22"] {
        assert!(of(syntax), "{syntax}");
    }
    for syntax in ["MF", "MF:VC-8.0", "MF:VC-10.0", "MF:VC-12.0", "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:LEVEL-21", "MF:LEVEL-23", "IBM:6.4", "GC"] {
        assert!(!of(syntax), "{syntax}");
    }
    // A release of a rule file from 9.0 has the syntax of 9.0.
    let folder = std::env::temp_dir().join(format!("cobaltite-rules-9-0-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("our.toml"), "format = 1\nname = 'our'\nextends = ['MF']\nvendor = 'MF'\n[release.'VC-9.0-OURS']\nparent = 'VC-9.0'\n").unwrap();
    let rules = std::sync::Arc::new(Rules::load(&["our.toml".to_string()], &folder).unwrap());
    assert!(rules.with_syntax("MF:VC-9.0-OURS").mf_is_9_0());
    assert!(!rules.with_syntax("MF:VC-8.0").mf_is_9_0());
    let _ = std::fs::remove_dir_all(&folder);
}
