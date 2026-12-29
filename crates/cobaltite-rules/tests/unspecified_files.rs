//! The points of files in the registry of behaviour no manual settles (unspecified/files.toml,
//! docs/unspecified-behaviour.md). The place which asks for UFI015 is tested in
//! crates/cobaltite-interp/tests/run_time_names_in_source_encoding.rs and in the tests of
//! `cobaltite_runtime::files`; those for UFI016 to UFI018, UFI023, UFI026, UFI027, UFI029 and UFI032 in
//! crates/cobaltite-interp/tests/mf_assign_printer.rs,
//! those for UFI019 to UFI022 in crates/cobaltite-interp/tests/mf_pipes.rs, those for UFI024, UFI025, UFI028 and UFI030 in mf_one_path.rs, and
//! those for UFI033 to UFI038 in mf_record_locks.rs there, those for UFI039 to UFI041 in mf_hostfd.rs, those for UFI053 in mf_organization.rs, that for
//! UFI054, UFI057 and UFI058, UFI061 to UFI069 in apps/cobaltite-cli/tests/file_cases.txt, and those for UFI045 to UFI051 in
//! apps/cobaltite-cli/tests/indexed_cases.txt, which `file_cases` runs. UFI052 is in
//! apps/cobaltite-cli/tests/compile (external-advancing-mf, external-advancing-level-mf) and crates/cobaltite-java/tests/files_and_calls.rs.

use cobaltite_rules::unspecified::{registry, Decision, Level, Policy, Why};

/// The points of files.
const POINTS: &[&str] = &["UFI009", "UFI015", "UFI016", "UFI017", "UFI018", "UFI019", "UFI020", "UFI021", "UFI022", "UFI023", "UFI024", "UFI025", "UFI026", "UFI027", "UFI028", "UFI029", "UFI030", "UFI032", "UFI033", "UFI034", "UFI035", "UFI036", "UFI037", "UFI038", "UFI039", "UFI040", "UFI041", "UFI042", "UFI043", "UFI044", "UFI045", "UFI046", "UFI047", "UFI049", "UFI050", "UFI051", "UFI052", "UFI053", "UFI054", "UFI055", "UFI056", "UFI057", "UFI058", "UFI060", "UFI061", "UFI062", "UFI064", "UFI065", "UFI066", "UFI067", "UFI069"];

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
    for code in ["UFI015"] {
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

/// UFI016 to UFI018, the name of the file which ASSIGN-PRINTER() gives ASSIGN TO PRINTER without the name of a file
/// (HRCDRHCDIR1E), with PRINT-EXT (HRCDRHCDIR58): of Micro Focus, so `measured` accepts none. Only the case of the letters
/// (UFI016) has a choice for `unguaranteed`; the others are refused at every level.
#[test]
fn assign_printer_points_hrcdrhcdir1e_hrcdrhcdir58() {
    for (code, page, choice) in [("UFI016", "HRCDRHCDIR1E", Some("as-assigned-word")), ("UFI017", "HRLHLHPDF209", None), ("UFI018", "HRCDRHCDIR58", None)] {
        let p = registry().point(code).unwrap();
        assert_eq!((p.scope.as_str(), p.measured.is_empty()), ("MF", true), "{code}");
        assert!(p.searched.contains(page) && p.searched.contains("docs/evidence/README.md#mf-assign-printer-empty-t0604"), "{code}: {}", p.searched);
        for level in [Level::Refuse, Level::Measured, Level::Unguaranteed] {
            let mut policy = Policy::default();
            policy.take(&format!("{code}={}", level.name())).unwrap();
            match (registry().decide(code, &policy), choice.filter(|_| level == Level::Unguaranteed)) {
                (Decision::Accept { value, notice }, Some(expected)) => assert_eq!((value, notice.code.as_str()), (expected, code)),
                (Decision::Refuse(r), None) => {
                    let end = if choice.is_some() { "accepts it with unguaranteed" } else { "; no level accepts it" };
                    assert!(r.level == level && r.text.starts_with(&format!("{code} unspecified.files.assign-printer-")) && r.text.ends_with(end), "{}", r.text);
                }
                (Decision::Accept { value, .. }, None) => panic!("{code} accepted at {level} with {value}"),
                (Decision::Refuse(r), Some(_)) => panic!("{code} refused at {level}: {}", r.text),
            }
        }
    }
}

/// UFI019 to UFI022, a file whose name starts a process (BKFHFHNAMES012 to BKFHFHNAMES015, HRERRHRERR18), and UFI023, PRINTER-1
/// without the name of a file with ASSIGN-PRINTER() (HRCDRHCDIR1E): of Micro Focus, so `measured` accepts none. The exit code at
/// CLOSE (UFI020), the marker which ends the input (UFI021) and PRINTER-1 (UFI023) have a choice for `unguaranteed`.
#[test]
fn pipe_points_bkfhfhnames013_bkfhfhnames015_hrcdrhcdir1e() {
    for (code, name, page, choice) in [
        ("UFI019", "pipe-open-mode", "BKFHFHNAMES015", None),
        ("UFI020", "pipe-exit-status", "HRERRHRERR18", Some("ignored")),
        ("UFI021", "two-way-pipe-end-marker", "BKFHFHNAMES015", Some("ends-input")),
        ("UFI022", "two-way-pipe-rewrite", "BKFHFHNAMES015", None),
        ("UFI023", "assign-printer-second", "HRCDRHCDIR1E", Some("as-printer")),
    ] {
        let p = registry().point(code).unwrap();
        assert_eq!((p.scope.as_str(), p.measured.is_empty()), ("MF", true), "{code}");
        assert!(p.searched.contains(page) && p.searched.contains("docs/evidence/README.md#mf-pipes-t0640"), "{code}: {}", p.searched);
        for level in [Level::Refuse, Level::Measured, Level::Unguaranteed] {
            let mut policy = Policy::default();
            policy.take(&format!("{code}={}", level.name())).unwrap();
            match (registry().decide(code, &policy), choice.filter(|_| level == Level::Unguaranteed)) {
                (Decision::Accept { value, notice }, Some(expected)) => assert_eq!((value, notice.code.as_str()), (expected, code)),
                (Decision::Refuse(r), None) => {
                    let end = if choice.is_some() { "accepts it with unguaranteed" } else { "; no level accepts it" };
                    assert!(r.level == level && r.text.starts_with(&format!("{code} unspecified.files.{name}")) && r.text.ends_with(end), "{}", r.text);
                }
                (Decision::Accept { value, .. }, None) => panic!("{code} accepted at {level} with {value}"),
                (Decision::Refuse(r), Some(_)) => panic!("{code} refused at {level}: {}", r.text),
            }
        }
    }
}

/// UFI026, a file assigned to a qualified name with ASSIGN"EXTERNAL" (HRCDRHCDIR1D), whose external-file-reference is a COBOL word
/// (BKFHFHNAMES006): of Micro Focus, and refused at every level.
#[test]
fn qualified_external_name_point_hrcdrhcdir1d_bkfhfhnames006() {
    let p = registry().point("UFI026").unwrap();
    assert_eq!((p.scope.as_str(), p.name.as_str(), p.levels(), p.measured.is_empty()), ("MF", "unspecified.files.assign-qualified-external", vec![], true));
    assert!(["HRCDRHCDIR1D", "BKFHFHNAMES006", "HRLHLHPDF209", "docs/evidence/README.md#mf-assign-qualified-external"].iter().all(|s| p.searched.contains(s)), "{}", p.searched);
    for level in [Level::Refuse, Level::Measured, Level::Unguaranteed] {
        let mut policy = Policy::default();
        policy.take(&format!("UFI026={}", level.name())).unwrap();
        let Decision::Refuse(r) = registry().decide("UFI026", &policy) else { panic!("accepted at {level}") };
        assert!(r.level == level && r.text.starts_with("UFI026 unspecified.files.assign-qualified-external, unknown:") && r.text.ends_with("; no level accepts it"), "{}", r.text);
    }
}

/// UFI029, KEYBOARD or DISPLAY before the name of a file in ASSIGN, on which prdevc and the language reference of Object COBOL 4.1 and
/// Server Express disagree: of Micro Focus, so `measured` does not accept it; `unguaranteed` takes prdevc.
#[test]
fn console_devices_point_prdevc_lrpdf2() {
    let p = registry().point("UFI029").unwrap();
    assert_eq!((p.scope.as_str(), p.name.as_str(), p.measured.is_empty()), ("MF", "unspecified.files.assign-console-with-name", true));
    assert!(p.searched.contains("prdevc") && p.searched.contains("lrpdf2") && p.searched.contains("docs/evidence/README.md#mf-assign-console-with-name"));
    for (level, accepted) in [(Level::Refuse, false), (Level::Measured, false), (Level::Unguaranteed, true)] {
        let mut policy = Policy::default();
        policy.take(&format!("UFI029={}", level.name())).unwrap();
        match registry().decide("UFI029", &policy) {
            Decision::Accept { value, .. } => assert!(accepted && value == "line-sequential", "{level}: {value}"),
            Decision::Refuse(r) => assert!(!accepted && r.level == level && r.text.ends_with("accepts it with unguaranteed"), "{}", r.text),
        }
    }
}

/// UFI027, ASSIGN TO a word which the program neither declares nor has elsewhere: the pages of ASSIGN disagree by version
/// (HRCDRHCDIR1D), and those of the item which the compiler makes do not tell what OPEN does when it can never be set
/// (HRLHLHPDF209, BKFHFHNAMES005). Of Micro Focus, so `measured` does not accept it; `unguaranteed` takes the word.
#[test]
fn assigned_word_point_hrcdrhcdir1d_hrlhlhpdf209_bkfhfhnames005() {
    let p = registry().point("UFI027").unwrap();
    assert_eq!((p.scope.as_str(), p.name.as_str(), p.measured.is_empty()), ("MF", "unspecified.files.assigned-word-only", true));
    for page in ["docs/evidence/README.md#mf-assign-undeclared-word", "HRCDRHCDIR1D", "HRLHLHPDF209", "BKFHFHNAMES005"] {
        assert!(p.searched.contains(page), "{page}: {}", p.searched);
    }
    for (level, accepted) in [(Level::Refuse, false), (Level::Measured, false), (Level::Unguaranteed, true)] {
        let mut policy = Policy::default();
        policy.take(&format!("UFI027={}", level.name())).unwrap();
        match registry().decide("UFI027", &policy) {
            Decision::Accept { value, .. } => assert!(accepted && value == "as-assigned-word", "{level}: {value}"),
            Decision::Refuse(r) => assert!(!accepted && r.level == level && r.text.ends_with("accepts it with unguaranteed"), "{}", r.text),
        }
    }
}

/// UFI032, the size of the item which the compiler makes for a word after ASSIGN TO, in the levels before 10: PIC X(65) in level 10
/// (B2433-90044, fhname), PIC X(255) later (BKFHFHNAMES005), and no size in the manual of level 1 (09-01991-08). Of Micro Focus,
/// so `measured` does not accept it; `unguaranteed` takes the size of level 10.
#[test]
fn assigned_item_size_point_b2433_90044_fhname_bkfhfhnames005() {
    let p = registry().point("UFI032").unwrap();
    assert_eq!((p.scope.as_str(), p.name.as_str(), p.measured.is_empty()), ("MF", "unspecified.files.assigned-item-size", true));
    for page in ["docs/evidence/README.md#mf-assign-undeclared-word", "B2433-90044", "fhname", "BKFHFHNAMES005", "09-01991-08"] {
        assert!(p.searched.contains(page), "{page}: {}", p.searched);
    }
    for (level, accepted) in [(Level::Refuse, false), (Level::Measured, false), (Level::Unguaranteed, true)] {
        let mut policy = Policy::default();
        policy.take(&format!("UFI032={}", level.name())).unwrap();
        match registry().decide("UFI032", &policy) {
            Decision::Accept { value, .. } => assert!(accepted && value == "x-65", "{level}: {value}"),
            Decision::Refuse(r) => assert!(!accepted && r.level == level && r.text.ends_with("accepts it with unguaranteed"), "{}", r.text),
        }
    }
}

/// UFI024, two files of a run unit open on one path in COBOL 3.2, Object COBOL 4.1 and the levels up to 10, which do not check it
/// (same_proc_excl_detection): of Micro Focus, so `measured` does not accept it; `unguaranteed` opens both.
#[test]
fn one_path_point_same_proc_excl_detection() {
    let p = registry().point("UFI024").unwrap();
    assert_eq!((p.scope.as_str(), p.name.as_str(), p.measured.is_empty()), ("MF", "unspecified.files.one-path-in-run-unit", true));
    assert!(p.searched.contains("same_proc_excl_detection") && p.searched.contains("docs/evidence/README.md#mf-one-path-t0641"));
    for (level, accepted) in [(Level::Refuse, false), (Level::Measured, false), (Level::Unguaranteed, true)] {
        let mut policy = Policy::default();
        policy.take(&format!("UFI024={}", level.name())).unwrap();
        match registry().decide("UFI024", &policy) {
            Decision::Accept { value, .. } => assert!(accepted && value == "opened", "{level}: {value}"),
            Decision::Refuse(r) => assert!(!accepted && r.level == level && r.text.ends_with("accepts it with unguaranteed"), "{}", r.text),
        }
    }
}

/// UFI028, REWRITE and DELETE with sequential access of a record which another file deleted after the READ: 43 is for a last READ which failed and 23 for
/// a record named by a key (pp. 300-302 of SC27-8713-03; HRLHLHPDFB07, HRLHLHPDF80B, HRLHLPDF613U906, HRLHLPDF613U908). It is of every dialect but GnuCOBOL,
/// so `measured` does not accept it, and `unguaranteed` gives 23. UFI030 is the same in GnuCOBOL, with what cobc 3.2 does as its measured value.
#[test]
fn change_of_a_deleted_record_point_hrlhlhpdfb07_hrlhlhpdf80b() {
    let p = registry().point("UFI028").unwrap();
    assert_eq!((p.scope.as_str(), p.name.as_str(), p.measured.is_empty()), ("ISO", "unspecified.files.sequential-change-of-deleted-record", true));
    assert!(p.searched.contains("HRLHLHPDFB07") && p.searched.contains("docs/evidence/README.md#change-of-a-deleted-record"));
    for (level, accepted) in [(Level::Refuse, false), (Level::Measured, false), (Level::Unguaranteed, true)] {
        let mut policy = Policy::default();
        policy.take(&format!("UFI028={}", level.name())).unwrap();
        match registry().decide("UFI028", &policy) {
            Decision::Accept { value, .. } => assert!(accepted && value == "no-record", "{level}: {value}"),
            Decision::Refuse(r) => assert!(!accepted && r.level == level && r.text.ends_with("accepts it with unguaranteed"), "{}", r.text),
        }
    }
    let p = registry().point("UFI030").unwrap();
    assert_eq!((p.scope.as_str(), p.name.as_str(), p.unguaranteed.is_none()), ("GC", "unspecified.files.sequential-change-of-deleted-record-gc", true));
    for (level, accepted) in [(Level::Refuse, false), (Level::Measured, true), (Level::Unguaranteed, false)] {
        let mut policy = Policy::default();
        policy.take(&format!("UFI030={}", level.name())).unwrap();
        match registry().decide("UFI030", &policy) {
            Decision::Accept { value, notice } => assert!(accepted && value == "unchanged" && notice.text.contains("GnuCOBOL cobc 3.2"), "{level}: {}", notice.text),
            Decision::Refuse(r) => assert!(!accepted && r.level == level && r.text.ends_with("accepts it with measured"), "{}", r.text),
        }
    }
}

/// UFI056, a WRITE or REWRITE for which the file is not open, or has no record, of a record whose length is not valid: 48, 49 or 43, or 44. The pages have
/// a condition for each and no order (Language Reference of Enterprise COBOL 6.4, pp. 302, 432, 471; HRLHLHPDFC0E, HRLHLHPDFB05, HRLHLPDF613U908).
/// It is of every dialect but GnuCOBOL, so `measured` does not accept it.
#[test]
fn state_or_length_point_hrlhlhpdfc0e_hrlhlhpdfb05() {
    let p = registry().point("UFI056").unwrap();
    assert_eq!((p.scope.as_str(), p.name.as_str(), p.measured.is_empty()), ("ISO", "unspecified.files.state-or-length", true));
    assert!(p.searched.contains("HRLHLHPDFC0E") && p.searched.contains("docs/evidence/README.md#state-before-length"));
    for (level, accepted) in [(Level::Refuse, false), (Level::Measured, false), (Level::Unguaranteed, true)] {
        let mut policy = Policy::default();
        policy.take(&format!("UFI056={}", level.name())).unwrap();
        match registry().decide("UFI056", &policy) {
            Decision::Accept { value, .. } => assert!(accepted && value == "state-first", "{level}: {value}"),
            Decision::Refuse(r) => assert!(!accepted && r.level == level && r.text.ends_with("accepts it with unguaranteed"), "{}", r.text),
        }
    }
}

/// UFI025, SHARING of a file which is open OUTPUT or, relative or indexed, EXTEND, of which HRLHLHPDFA07 tells two things: of Micro
/// Focus, so `measured` does not accept it; `unguaranteed` gives 9/065.
#[test]
fn output_with_sharing_point_hrlhlhpdfa07() {
    let p = registry().point("UFI025").unwrap();
    assert_eq!((p.scope.as_str(), p.name.as_str(), p.measured.is_empty()), ("MF", "unspecified.files.output-with-sharing", true));
    assert!(p.searched.contains("HRLHLHPDFA07") && p.searched.contains("docs/evidence/README.md#mf-record-locks"));
    for (level, accepted) in [(Level::Refuse, false), (Level::Measured, false), (Level::Unguaranteed, true)] {
        let mut policy = Policy::default();
        policy.take(&format!("UFI025={}", level.name())).unwrap();
        match registry().decide("UFI025", &policy) {
            Decision::Accept { value, .. } => assert!(accepted && value == "locked", "{level}: {value}"),
            Decision::Refuse(r) => assert!(!accepted && r.level == level && r.text.ends_with("accepts it with unguaranteed"), "{}", r.text),
        }
    }
}

/// UFI038, which record READ NEXT reads after READ PREVIOUS was at the start of the file (HRLHLHPDFB03): of Micro Focus, so `measured` does not accept it;
/// `unguaranteed` takes the first one.
#[test]
fn read_next_before_the_first_record_hrlhlhpdfb03() {
    let p = registry().point("UFI038").unwrap();
    assert_eq!((p.scope.as_str(), p.name.as_str(), p.measured.is_empty()), ("MF", "unspecified.files.read-next-before-first-record", true));
    assert!(p.searched.contains("HRLHLHPDFB03") && p.searched.contains("docs/evidence/README.md#mf-read-previous"), "{}", p.searched);
    for (level, accepted) in [(Level::Refuse, false), (Level::Measured, false), (Level::Unguaranteed, true)] {
        let mut policy = Policy::default();
        policy.take(&format!("UFI038={}", level.name())).unwrap();
        match registry().decide("UFI038", &policy) {
            Decision::Accept { value, .. } => assert!(accepted && value == "first-record", "{level}: {value}"),
            Decision::Refuse(r) => assert!(!accepted && r.level == level && r.text.ends_with("accepts it with unguaranteed"), "{}", r.text),
        }
    }
}

/// UFI039 and UFI040, HOSTFD (HRCDRHCDIR8S): a record area used while the file is not open, and the bytes of it which
/// nothing has filled since OPEN. Of Micro Focus, so `measured` does not accept them; `unguaranteed` uses the area as
/// without HOSTFD.
#[test]
fn hostfd_points_hrcdrhcdir8s() {
    for (code, name) in [("UFI039", "hostfd-file-not-open"), ("UFI040", "hostfd-after-open")] {
        let p = registry().point(code).unwrap();
        assert_eq!((p.scope.as_str(), p.name.as_str(), p.class, p.measured.is_empty()), ("MF", format!("unspecified.files.{name}").as_str(), cobaltite_rules::unspecified::Class::Unknown, true), "{code}");
        assert!(p.searched.contains("HRCDRHCDIR8S") && p.searched.contains("docs/evidence/micro-focus.md#mf-entcobol-directives"), "{code}: {}", p.searched);
        for (level, accepted) in [(Level::Refuse, false), (Level::Measured, false), (Level::Unguaranteed, true)] {
            let mut policy = Policy::default();
            policy.take(&format!("{code}={}", level.name())).unwrap();
            match registry().decide(code, &policy) {
                Decision::Accept { value, .. } => assert!(accepted && value == "as-nohostfd", "{code} {level}: {value}"),
                Decision::Refuse(r) => assert!(!accepted && r.level == level && r.text.ends_with("accepts it with unguaranteed"), "{code} {level}: {}", r.text),
            }
        }
    }
}

/// UFI052, an EXTERNAL file which only one program writes with ADVANCING (HRLHLHPDFC0E, HRLHLHPDF409): of Micro Focus, so `measured`
/// does not accept it; `unguaranteed` writes as with AFTER ADVANCING 1 LINE.
#[test]
fn external_advancing_point_hrlhlhpdfc0e_hrlhlhpdf409() {
    let p = registry().point("UFI052").unwrap();
    assert_eq!((p.scope.as_str(), p.name.as_str(), p.measured.is_empty()), ("MF", "unspecified.files.external-advancing-in-one-program", true));
    assert!(["HRLHLHPDFC0E", "HRLHLHPDF409", "docs/evidence/micro-focus.md#mf-external-advancing"].iter().all(|t| p.searched.contains(t)), "{}", p.searched);
    for (level, accepted) in [(Level::Refuse, false), (Level::Measured, false), (Level::Unguaranteed, true)] {
        let mut policy = Policy::default();
        policy.take(&format!("UFI052={}", level.name())).unwrap();
        match registry().decide("UFI052", &policy) {
            Decision::Accept { value, .. } => assert!(accepted && value == "as-after-1", "{level}: {value}"),
            Decision::Refuse(r) => assert!(!accepted && r.level == level && r.text.ends_with("accepts it with unguaranteed"), "{}", r.text),
        }
    }
}

/// UFI041, the rest of the record area after a shorter record with HOSTFD, which READ calls undefined (HRLHLHPDFB02 of
/// Enterprise Developer 2.1, HRLHLHPDFB03 of Visual COBOL 2.3 Update 2): `unguaranteed` has the spaces of
/// run.files.rest-of-area.
#[test]
fn rest_of_area_point_hrlhlhpdfb02_hrlhlhpdfb03() {
    let p = registry().point("UFI041").unwrap();
    assert_eq!((p.scope.as_str(), p.name.as_str(), p.class, p.measured.is_empty()), ("MF", "unspecified.files.rest-of-area", cobaltite_rules::unspecified::Class::Undefined, true));
    assert!(["HRLHLHPDFB02", "HRLHLHPDFB03", "docs/evidence/micro-focus.md#mf-rest-of-area"].iter().all(|s| p.searched.contains(s)), "{}", p.searched);
    for (level, accepted) in [(Level::Refuse, false), (Level::Measured, false), (Level::Unguaranteed, true)] {
        let mut policy = Policy::default();
        policy.take(&format!("UFI041={}", level.name())).unwrap();
        match registry().decide("UFI041", &policy) {
            Decision::Accept { value, .. } => assert!(accepted && value == "spaces", "{level}: {value}"),
            Decision::Refuse(r) => assert!(!accepted && r.level == level && r.text.ends_with("accepts it with unguaranteed"), "{level}: {}", r.text),
        }
    }
}

/// UFI033 to UFI037, what the pages leave open of the locks for records (HRLHLHPDFB03, HRLHLHPDF611, BKFHFHSHAFS008, BKFHFHSHAFS011, HRLHLHPDFC0A): of
/// Micro Focus, so `measured` does not accept them; `unguaranteed` has the record free, and the RELATIVE KEY as it was. UFI033 names the pages which have
/// record locks in effect with SHARING (HRLHLHCPRO01U019, HRLHLHPDF209).
#[test]
fn record_lock_points_hrlhlhpdfb03_bkfhfhshafs008_hrlhlhpdfc0a() {
    for (code, name, page, value) in [
        ("UFI033", "shared-without-lock-mode", "HRLHLHPDFB03", "no-locks"),
        ("UFI034", "ignore-lock-locks", "HRLHLHPDFB03", "none"),
        ("UFI035", "lock-after-failed-operation", "BKFHFHSHAFS008", "freed"),
        ("UFI036", "unlock-of-another-select", "HRLHLHPDFC0A", "freed"),
        ("UFI037", "relative-key-of-locked-record", "HRLHLHPDFB03", "unchanged"),
    ] {
        let p = registry().point(code).unwrap();
        assert_eq!((p.scope.as_str(), p.name.as_str(), p.measured.is_empty()), ("MF", format!("unspecified.files.{name}").as_str(), true));
        assert!(p.searched.contains(page) && p.searched.contains("docs/evidence/README.md#mf-record-locks"), "{code}");
        assert!(code != "UFI033" || ["HRLHLHCPRO01U019", "HRLHLHPDF209"].iter().all(|page| p.searched.contains(page)));
        for (level, accepted) in [(Level::Refuse, false), (Level::Measured, false), (Level::Unguaranteed, true)] {
            let mut policy = Policy::default();
            policy.take(&format!("{code}={}", level.name())).unwrap();
            match registry().decide(code, &policy) {
                Decision::Accept { value: v, .. } => assert!(accepted && v == value, "{code} {level}: {v}"),
                Decision::Refuse(r) => assert!(!accepted && r.level == level && r.text.ends_with("accepts it with unguaranteed"), "{}", r.text),
            }
        }
    }
}

/// UFI042, WRITE with ADVANCING to a file which is LINE SEQUENTIAL: HRLHLHPDFC0E has the statement for it, and no page tells the
/// control characters of AFTER, PAGE and 0 lines, which are there in addition to the end of the line (system-reference-2-54 of COBOL for
/// UNIX 5.0).
#[test]
fn line_sequential_advancing_hrlhlhpdfc0e() {
    let p = registry().point("UFI042").unwrap();
    assert_eq!((p.scope.as_str(), p.name.as_str(), p.class, p.measured.is_empty()), ("MF", "unspecified.files.line-sequential-advancing", cobaltite_rules::unspecified::Class::Unknown, true));
    assert!(p.searched.contains("HRLHLHPDFC0E") && p.searched.contains("system-reference-2-54") && p.searched.contains("docs/evidence/README.md#mf-line-sequential-advancing"), "{}", p.searched);
    for (level, accepted) in [(Level::Refuse, false), (Level::Measured, false), (Level::Unguaranteed, true)] {
        let mut policy = Policy::default();
        policy.take(&format!("UFI042={}", level.name())).unwrap();
        match registry().decide("UFI042", &policy) {
            Decision::Accept { value, .. } => assert!(accepted && value == "with-line-ends", "{level}: {value}"),
            Decision::Refuse(r) => assert!(!accepted && r.level == level && r.text.ends_with("accepts it with unguaranteed"), "{level}: {}", r.text),
        }
    }
}

/// UFI043, what follows a USE procedure for a file of USING or GIVING of SORT or MERGE (HRLHLHPDFC04 tells it for an OPEN or CLOSE of
/// SORT, and HRLHLHPDFA01 only for a WRITE beyond the boundaries of the file), UFI044, a second OPEN with a USE for each of the two modes (X3.23-1985, VII-51),
/// and UFI060, 16 in SORT-RETURN when no RELEASE or RETURN is left (HRLHLHPDFC04).
#[test]
fn use_procedures_of_sort_and_of_a_second_open_hrlhlhpdfc04() {
    for (code, name, value, page, record) in [
        ("UFI043", "unspecified.files.sort-after-use", "file-ends", "HRLHLHPDFC04", "mf-sort-use-procedures"),
        ("UFI044", "unspecified.files.use-for-second-open", "open-mode", "VII-51", "mf-use-second-open"),
        ("UFI060", "unspecified.files.sort-stopped-at-its-end", "ended", "HRLHLHPDFC04", "mf-sort-return-at-the-end"),
    ] {
        let p = registry().point(code).unwrap();
        assert_eq!((p.scope.as_str(), p.name.as_str(), p.class, p.measured.is_empty()), ("MF", name, cobaltite_rules::unspecified::Class::Unknown, true));
        assert!(p.searched.contains(page) && p.searched.contains(&format!("docs/evidence/README.md#{record}")), "{}", p.searched);
        for (level, accepted) in [(Level::Refuse, false), (Level::Measured, false), (Level::Unguaranteed, true)] {
            let mut policy = Policy::default();
            policy.take(&format!("{code}={}", level.name())).unwrap();
            match registry().decide(code, &policy) {
                Decision::Accept { value: v, .. } => assert!(accepted && v == value, "{code} {level}: {v}"),
                Decision::Refuse(r) => assert!(!accepted && r.level == level && r.text.ends_with("accepts it with unguaranteed"), "{code} {level}: {}", r.text),
            }
        }
    }
}

/// UFI049, an indexed file of Micro Focus in a program of GnuCOBOL which has it SEQUENTIAL or LINE SEQUENTIAL: the manual of GnuCOBOL 3.2 is silent, and
/// cobc 3.2 reads its bytes.
#[test]
fn sequential_open_of_an_indexed_file_in_gnucobol_ufi049() {
    let p = registry().point("UFI049").unwrap();
    assert_eq!((p.scope.as_str(), p.name.as_str(), p.values.as_slice()), ("GC", "unspecified.files.sequential-open-of-mf-indexed-gc", ["bytes".to_string()].as_slice()));
    assert!(p.searched.contains("GnuCOBOL Manual 3.2"));
    for level in [Level::Refuse, Level::Measured, Level::Unguaranteed] {
        let mut policy = Policy::default();
        policy.take(&format!("UFI049={}", level.name())).unwrap();
        match registry().decide("UFI049", &policy) {
            Decision::Accept { value, notice } => assert!(level == Level::Measured && value == "bytes" && notice.text.contains("measured on GnuCOBOL cobc 3.2"), "{level}: {value}"),
            Decision::Refuse(r) => assert!(level != Level::Measured && r.level == level && r.text.ends_with("accepts it with measured"), "{}", r.text),
        }
    }
}

/// UFI045 to UFI047, what the pages leave open of the fixed attributes of an indexed file (HRLHLPDF613U907, HRLHLHGLOS01, HRLHLHPDFA07): nothing may be
/// measured for Micro Focus, and what cobc does with its own files is no value for one of ours.
#[test]
fn indexed_file_points_hrlhlpdf613u907_hrlhlhglos01_hrlhlhpdfa07() {
    for (code, scope, name, page, value) in [
        ("UFI045", "MF", "indexed-record-sizes", "HRLHLHGLOS01", Some("open")),
        ("UFI046", "MF", "line-sequential-open-of-indexed", "HRLHLPDF613U907", Some("39")),
        ("UFI047", "GC", "mf-indexed-file-gc", "GnuCOBOL Manual 3.2", None),
    ] {
        let p = registry().point(code).unwrap();
        assert_eq!((p.scope.as_str(), p.name.as_str(), p.measured.is_empty()), (scope, format!("unspecified.files.{name}").as_str(), true));
        assert!(p.searched.contains(page) && p.searched.contains("docs/evidence/micro-focus.md#mf-keys-of-an-indexed-file"), "{code}");
        for level in [Level::Refuse, Level::Measured, Level::Unguaranteed] {
            let mut policy = Policy::default();
            policy.take(&format!("{code}={}", level.name())).unwrap();
            match registry().decide(code, &policy) {
                Decision::Accept { value: v, .. } => assert!(level == Level::Unguaranteed && Some(v) == value, "{code} {level}: {v}"),
                Decision::Refuse(r) => {
                    let way = if value.is_some() { "accepts it with unguaranteed" } else { "no level accepts it" };
                    assert!((level != Level::Unguaranteed || value.is_none()) && r.level == level && r.text.ends_with(way), "{}", r.text);
                }
            }
        }
    }
}

/// UFI050 and UFI051, a directive and the entry of the file handler configuration file where no page tells which one counts: Server Express has the file
/// win (mgdirs), Enterprise Developer the directive IDXFORMAT (HRCDRHCDIR3N), and for KEYCHECK two pages contradict each other (HRCDRHCDIR3Z,
/// HRFLRHEXFH1C). Nothing may be measured for Micro Focus.
#[test]
fn directive_and_handler_file_ufi050_ufi051_hrcdrhcdir3n_hrcdrhcdir3z_hrflrhexfh1c() {
    for (code, name, page) in [("UFI050", "idxformat-of-directive-and-handler", "HRCDRHCDIR3N"), ("UFI051", "nokeycheck-and-handler", "HRFLRHEXFH1C")] {
        let p = registry().point(code).unwrap();
        assert_eq!((p.scope.as_str(), p.name.as_str(), p.measured.is_empty()), ("MF", format!("unspecified.files.{name}").as_str(), true));
        assert!(p.searched.contains(page) && p.searched.contains("docs/evidence/micro-focus.md#mf-directives-and-the-file-handler-configuration"), "{code}");
        for level in [Level::Refuse, Level::Measured, Level::Unguaranteed] {
            let mut policy = Policy::default();
            policy.take(&format!("{code}={}", level.name())).unwrap();
            match registry().decide(code, &policy) {
                Decision::Accept { value, .. } => assert!(level == Level::Unguaranteed && value == "directive", "{code} {level}: {value}"),
                Decision::Refuse(r) => assert!(level != Level::Unguaranteed && r.level == level && r.text.ends_with("accepts it with unguaranteed"), "{}", r.text),
            }
        }
    }
}

/// UFI053, RECORD DELIMITER as another way to tell the organization, on which HRLHLHPDF209 and GUID-DE0AF376 disagree, and UFI054, BINARY SEQUENTIAL with
/// SEQUENTIAL"ADVANCING", on which HRLHLHDRMF01U904 and HRCDRHCDIR5X are silent. Nothing may be measured for Micro Focus.
#[test]
fn organization_points_ufi053_ufi054_hrlhlhpdf209_guid_de0af376_hrlhlhdrmf01u904() {
    let points = [
        ("UFI053", "record-delimiter-organization", ["GUID-DE0AF376", "docs/evidence/micro-focus.md#mf-record-delimiter"], "no-effect"),
        ("UFI054", "binary-sequential-with-advancing-directive", ["HRLHLHDRMF01U904", "docs/evidence/micro-focus.md#mf-binary-sequential"], "record-sequential"),
    ];
    for (code, name, searched, choice) in points {
        let p = registry().point(code).unwrap();
        assert_eq!((p.scope.as_str(), p.name.as_str(), p.measured.is_empty()), ("MF", format!("unspecified.files.{name}").as_str(), true));
        assert!(searched.iter().all(|s| p.searched.contains(s)), "{code}");
        for level in [Level::Refuse, Level::Measured, Level::Unguaranteed] {
            let mut policy = Policy::default();
            policy.take(&format!("{code}={}", level.name())).unwrap();
            match registry().decide(code, &policy) {
                Decision::Accept { value, .. } => assert!(level == Level::Unguaranteed && value == choice, "{code} {level}: {value}"),
                Decision::Refuse(r) => assert!(level != Level::Unguaranteed && r.level == level && r.text.ends_with("accepts it with unguaranteed"), "{}", r.text),
            }
        }
    }
}

/// UFI057 and UFI058, SUPPRESS of ALTERNATE RECORD KEY (HRLHLHPDF209, fhmisc, fhexfh): a value which is not one character, and a key without DUPLICATES.
/// No level accepts them: the rule of the language on the values of such a key (HRLHLHPDF209) speaks against leaving two of them out. Nothing may be measured for Micro Focus. HRLHLPDF613U903 settles the status of a second record with the value: UFI059 is retired.
#[test]
fn sparse_key_points_ufi057_ufi058_hrlhlhpdf209_fhmisc_fhexfh() {
    assert!(registry().point("UFI059").is_none() && registry().retired.get("UFI059").is_some_and(|why| why.contains("HRLHLPDF613U903")));
    let points = [
        ("UFI057", "sparse-key-value", "fhexfh"),
        ("UFI058", "sparse-key-without-duplicates", "fhmisc"),
    ];
    for (code, name, page) in points {
        let p = registry().point(code).unwrap();
        assert_eq!((p.scope.as_str(), p.name.as_str(), p.measured.is_empty()), ("MF", format!("unspecified.files.{name}").as_str(), true));
        assert!(p.searched.contains(page) && p.searched.contains("docs/evidence/micro-focus.md#mf-sparse-keys"), "{code}");
        for level in [Level::Refuse, Level::Measured, Level::Unguaranteed] {
            let mut policy = Policy::default();
            policy.take(&format!("{code}={}", level.name())).unwrap();
            match registry().decide(code, &policy) {
                Decision::Accept { value, .. } => panic!("{code} {level}: {value}"),
                Decision::Refuse(r) => assert_eq!(r.level, level, "{}", r.text),
            }
        }
    }
}

/// UFI061, the statuses which BKCGCGRMSCS003 does not have, and UFI062, line sequential files with INTEROP=RM (GUID-D5474B13), which no level accepts.
#[test]
fn points_of_rm_cobol_ufi061_ufi062_bkcgcgrmscs003_guid_d5474b13() {
    let [statuses, lines] = ["UFI061", "UFI062"].map(|code| registry().point(code).unwrap());
    assert!(statuses.searched.contains("BKCGCGRMSCS003") && statuses.searched.contains("docs/evidence/micro-focus.md#mf-rm-statuses"));
    assert!(lines.searched.contains("GUID-D5474B13") && lines.searched.contains("docs/evidence/micro-focus.md#mf-interop-rm"));
    for level in [Level::Refuse, Level::Measured, Level::Unguaranteed] {
        for (code, accepted) in [("UFI061", Some("rm-cobol")), ("UFI062", None)] {
            let mut policy = Policy::default();
            policy.take(&format!("{code}={}", level.name())).unwrap();
            match registry().decide(code, &policy) {
                Decision::Accept { value, .. } => assert!(level == Level::Unguaranteed && Some(value) == accepted, "{code} {level}: {value}"),
                Decision::Refuse(r) => assert!(level != Level::Unguaranteed || accepted.is_none(), "{code} {level}: {}", r.text),
            }
        }
    }
}

/// UFI009 and UFI055: the rest of a line after REWRITE by a shorter one (HRLHLHPDFB05), and OPEN in a folder which is not there (HRLHLPDF613U907,
/// HRERRHRERR0B). Of Micro Focus, so `measured` does not accept them. The places are driven by FILES-281, 287, 493, 494, 503 and 504 of apps/cobaltite-cli/tests/file_cases.txt.
#[test]
fn status_points_hrlhlhpdfb05_hrlhlpdf613u907() {
    for (code, name, page, value) in [
        ("UFI009", "rest-of-shorter-line", "HRLHLHPDFB05", "spaces"),
        ("UFI055", "open-in-missing-folder", "HRERRHRERR0B", "35"),
    ] {
        let p = registry().point(code).unwrap();
        assert_eq!((p.scope.as_str(), p.name.as_str(), p.measured.is_empty()), ("MF", format!("unspecified.files.{name}").as_str(), true), "{code}");
        assert!(p.searched.contains(page) && p.searched.contains("docs/evidence/micro-focus.md#mf-status-readonly-folder"), "{code}: {}", p.searched);
        for (level, accepted) in [(Level::Refuse, false), (Level::Measured, false), (Level::Unguaranteed, true)] {
            let mut policy = Policy::default();
            policy.take(&format!("{code}={}", level.name())).unwrap();
            match registry().decide(code, &policy) {
                Decision::Accept { value: v, .. } => assert!(accepted && v == value, "{code} {level}: {v}"),
                Decision::Refuse(r) => assert!(!accepted && r.level == level && r.text.ends_with("accepts it with unguaranteed"), "{code} {level}: {}", r.text),
            }
        }
    }
}

/// UFI064 to UFI069: OPEN REVERSED (HRLHLHPDFA07), DELETE FILE (HRLHLHPDF80C), CLOSE WITH LOCK (HRLHLHPDF807), START WITH
/// SIZE (HRLHLHPDFC05) and REWRITE of another length (HRLHLPDF613U908).
#[test]
fn points_of_the_file_statements_ufi064_to_ufi069_hrlhlhpdfa07_hrlhlhpdf80c_hrlhlhpdfc05() {
    let points = [
        ("UFI066", "reversed-part-record", "HRLHLHPDFA07", None),
        ("UFI069", "delete-file-open-elsewhere", "HRLHLHPDF80C", None),
        ("UFI064", "lock-and-another-select", "HRLHLHPDF807", Some("opens")),
        ("UFI065", "start-size-out-of-range", "HRLHLHPDFC05", None),
        ("UFI067", "rewrite-other-length", "HRLHLPDF613U908", Some("status-44")),
    ];
    for (code, name, page, choice) in points {
        let p = registry().point(code).unwrap();
        assert_eq!((p.scope.as_str(), p.name.as_str(), p.measured.is_empty()), ("MF", format!("unspecified.files.{name}").as_str(), true));
        assert!(p.searched.contains(page) && p.searched.contains("docs/evidence/micro-focus.md#mf-refused-file-forms"), "{code}");
        for level in [Level::Refuse, Level::Measured, Level::Unguaranteed] {
            let mut policy = Policy::default();
            policy.take(&format!("{code}={}", level.name())).unwrap();
            match registry().decide(code, &policy) {
                Decision::Accept { value, .. } => assert!(level == Level::Unguaranteed && Some(value) == choice, "{code} {level}: {value}"),
                Decision::Refuse(r) => assert!((level != Level::Unguaranteed || choice.is_none()) && r.level == level, "{}", r.text),
            }
        }
    }
}
