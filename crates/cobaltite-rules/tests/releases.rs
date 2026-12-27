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
            "1", "2", "3", "4", "5", "6", "7", "8", "9", "3.2", "OC4.1", "NE3.0", "NE3.1", "SX2.0", "SX2.2", "NE4.0", "SX4.0SP1",
            "SX4.0SP2", "NE5.0", "SX5.0", "NE5.1", "13", "14", "15", "2.1", "2.2", "2.2U1", "2.2U2", "2.3", "2.3U1", "2.3U2", "3.0", "4.0",
            "5.0", "6.0", "7.0", "8.0", "9.0", "10.0", "11.0", "12.0",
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
        ("3.2", 10), ("OC4.1", 10), ("NE3.0", 11), ("NE3.1", 11), ("SX2.0", 11), ("SX2.2", 11), ("NE4.0", 12), ("SX4.0SP1", 12),
        ("SX4.0SP2", 12), ("NE5.0", 12), ("SX5.0", 12), ("NE5.1", 12), ("2.1", 16), ("2.2", 16), ("2.2U1", 17), ("2.2U2", 18),
        ("2.3", 18), ("2.3U1", 18), ("2.3U2", 18), ("3.0", 19), ("4.0", 19), ("5.0", 20), ("6.0", 21), ("7.0", 21), ("8.0", 22),
        ("9.0", 22), ("10.0", 23), ("11.0", 24), ("12.0", 24),
    ];
    for (version, level) in products {
        assert_eq!(micro_focus_level(version), Some(level), "{version}");
    }
    assert_eq!(micro_focus_level("sx4.0sp2"), Some(12));
    for level in 1..=24 {
        assert_eq!(micro_focus_level(&level.to_string()), Some(level));
    }
    for none in ["0", "25", "2.4", "SX5.1", ""] {
        assert_eq!(micro_focus_level(none), None, "{none}");
    }
    let levels: Vec<String> = (1..=24).map(|l| l.to_string()).collect();
    assert_eq!(micro_focus().levels(), levels);
    let latest = [
        ("10", "OC4.1"), ("11", "SX2.2"), ("12", "NE5.1"), ("16", "2.2"), ("17", "2.2U1"), ("18", "2.3U2"), ("19", "4.0"), ("20", "5.0"),
        ("21", "7.0"), ("22", "9.0"), ("23", "10.0"), ("24", "12.0"),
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
    let with_both = ["OC4.1", "10", "SX2.0", "SX2.2", "11", "SX4.0SP1", "SX4.0SP2", "SX5.0"];
    for release in micro_focus().releases() {
        assert_eq!(disagrees(Some(release.name)), with_both.contains(&release.name), "{}", release.name);
    }
    assert!(!disagrees(None));
}

/// Net Express and Server Express are two lines from Object COBOL 4.1; a release comes from those before it on its line.
#[test]
fn releases_come_from_their_parents() {
    let mf = micro_focus();
    for (release, from) in [("NE5.1", "NE3.0"), ("NE3.0", "OC4.1"), ("SX5.0", "SX2.0"), ("SX2.0", "OC4.1"), ("2.1", "15"), ("12.0", "1"), ("3.0", "2.3u1"), ("2.2", "2.2")] {
        assert!(mf.descends(release, from), "{release} {from}");
    }
    for (release, from) in [("SX5.0", "NE3.0"), ("NE5.1", "SX2.0"), ("2.3", "2.3U1"), ("2.4", "2.3"), ("2.3", "2.4")] {
        assert!(!mf.descends(release, from), "{release} {from}");
    }
    // A level alone is the release for which it stands: what holds since 2.3 holds for MF:18, which is 2.3 Update 2.
    assert_eq!((mf.meant("18").unwrap().name, mf.meant("2.3u1").unwrap().name), ("2.3U2", "2.3U1"));
    assert!(mf.meant("2.4").is_none());
    for (release, from) in [("18", "2.3"), ("18", "2.3U2"), ("2.3U2", "18"), ("3.0", "18"), ("18", "18"), ("18", "17"), ("24", "1")] {
        assert_eq!((mf.descends(release, from), mf.descends(from, release)), (true, mf.meant(release) == mf.meant(from)), "{release} {from}");
    }
    assert!(!mf.descends("2.3U1", "18") && !mf.descends("18", "3.0"));
    // Level 12 is Net Express 5.1, and level 11 Server Express 2.2: two lines, so neither comes from the other.
    assert!(!mf.descends("12", "11") && mf.descends("12", "NE3.1") && mf.descends("13", "12"));
    // Of one level only; a level alone stands for its latest product, so it is before none.
    for (before, first) in [("2.2U2", "2.3"), ("2.2U2", "2.3U2"), ("2.3", "2.3U1"), ("2.1", "2.2"), ("3.0", "4.0")] {
        assert!(micro_focus_product_before(before, first), "{before} {first}");
    }
    for (other, first) in [("2.3U1", "2.3U1"), ("2.3U2", "2.3U1"), ("18", "2.3U2"), ("2.3", "18"), ("2.2U1", "2.3U1"), ("99", "2.3")] {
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
    ] {
        let e = Vendor::parse("X.toml", &text).unwrap_err();
        assert_eq!((e.message.as_str(), e.line, e.file.as_str()), (message, line, "X.toml"), "{text}");
    }
    // The very same name twice is an error of TOML, in the words of its reader.
    let e = Vendor::parse("X.toml", &body("[release.'1']\n[release.'2']\nparent = '1'\n[release.'2']\nparent = '1'\n")).unwrap_err();
    assert!(e.message.contains("duplicate"), "{e}");
    assert_eq!(e.line, Some(7));
}
