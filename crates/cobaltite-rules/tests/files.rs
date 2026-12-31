//! Reading rule files, and what is wrong with them.

use std::path::{Path, PathBuf};

use cobaltite_rules::options::Settings;
use cobaltite_rules::{built_in, AssignDevices, Boundaries, Dialect, Evidence, GivenBytes, GroupBytes, ImplicitItems, ItemKind, Platform, ProgramNames, Rules, SignOfZero, Sizes, Shown, Word};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("cobaltite-rules-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Folder(path)
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    fn load(&self, names: &[&str]) -> Result<Rules, String> {
        let names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
        Rules::load(&names, &self.0).map_err(|e| {
            // Without the folder, which differs each time.
            let file = Path::new(&e.file).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            format!("{file}:{}: {}", e.line.unwrap_or(0), e.message)
        })
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn built_in_rules_are_valid() {
    for (name, _) in built_in() {
        let rules = Rules::load(&[name.to_string()], Path::new("")).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(rules.name, name);
    }
    for d in Dialect::ALL {
        let rules = Rules::of(d);
        assert_eq!(rules.name, d.name());
        let s = &rules.storage;
        // With even boundaries nothing is placed by `placing` (RM/COBOL).
        let is_placed = s.placing.is_some() || s.sync.boundaries == Some(Boundaries::Even);
        assert!(rules.syntax.is_some() && is_placed && s.address.is_some() && s.signed_binary.is_some(), "{}", d.name());
    }
}

#[test]
fn extending() {
    let f = Folder::new("extending");
    f.write("option.toml", "format = 1\nname = 'option'\n[storage.binary]\nsigned = { 4 = 2, 9 = 4 }\n");
    f.write("our.toml", "format = 1\nname = 'our'\nextends = ['MF', 'option.toml']\n[storage]\naddress = 8\nindex = 'unknown'\n");
    let r = f.load(&["our.toml"]).unwrap();
    assert_eq!((r.name.as_str(), r.syntax.as_deref()), ("our", Some("MF")));
    // As a whole: nothing of the sizes of MF is left.
    assert_eq!(r.storage.signed_binary, Some(Sizes::Table(vec![(4, 2), (9, 4)], None)));
    assert_eq!(r.storage.unsigned_binary, Rules::of(Dialect::MicroFocus).storage.unsigned_binary);
    assert_eq!((r.storage.address, r.storage.index, r.storage.procedure_pointer), (Some(8), None, Some(4)));
    // Later ones win.
    assert_eq!(f.load(&["our.toml", "ibm"]).unwrap().storage.signed_binary, Rules::of(Dialect::Ibm).storage.signed_binary);
}

/// The version in `syntax` is one of `releases/*.toml`, in the names of that file; another one is an error with its line,
/// not the latest version (docs/execution/semantic-rules.md).
#[test]
fn versions_in_syntax() {
    let f = Folder::new("versions");
    let with = |syntax: &str| {
        f.write("v.toml", &format!("format = 1\nname = 'v'\nextends = ['MF']\nsyntax = '{syntax}'\n"));
        f.load(&["v.toml"]).map(|r| r.syntax)
    };
    for (given, name) in [
        ("MF:SX-4.0-SP2", "MF:SX-4.0-SP2"), ("mf:sx-4.0-sp2", "MF:SX-4.0-SP2"), ("MF:LEVEL-12", "MF:LEVEL-12"), ("mf:level-12", "MF:LEVEL-12"), ("mf", "MF"),
        ("ibm:6.2", "IBM:6.2"), ("ISO:2002", "ISO:2002"), ("FUJITSU:11", "FUJITSU:11"), ("GC", "GC"),
    ] {
        assert_eq!(with(given), Ok(Some(name.to_string())), "{given}");
    }
    assert_eq!(with("unknown"), Ok(None));
    assert_eq!(with("IBM:7"), Err("v.toml:4: syntax is IBM:7, but IBM has no version \"7\": it has 4.2, 5.1, 5.2, 6.1, 6.2, 6.3, 6.4".into()));
    assert_eq!(with("ISO:"), Err("v.toml:4: syntax is ISO:, but ISO has no version \"\": it has 1985, 2002, 2014, 2023".into()));
    assert_eq!(with("GC:3.2"), Err("v.toml:4: syntax is GC:3.2, but the versions of GC are not told apart: give GC alone".into()));
    // The products and the levels of Micro Focus.
    for wrong in ["MF:2.4", "MF:25", "MF:0", "MF:012"] {
        let e = with(wrong).unwrap_err();
        assert!(e.starts_with(&format!("v.toml:4: syntax is {wrong}, but MF has no version ")) && e.contains(", SX-4.0-SP2, ") && e.ends_with(", LEVEL-24"), "{e}");
    }
    // In a file which another one extends.
    f.write("old.toml", "format = 1\nname = 'old'\n\nsyntax = 'IBM:7'\n");
    f.write("our.toml", "format = 1\nname = 'our'\nextends = ['old.toml']\nsyntax = 'IBM'\n");
    let e = f.load(&["our.toml"]).unwrap_err();
    assert!(e.starts_with("old.toml:4: syntax is IBM:7,"), "{e}");
}

/// `platform`, which no built-in rules have: the user's (HRCDRHCDIR2I, GUID-F58A04C3).
#[test]
fn platform() {
    let f = Folder::new("platform");
    f.write("win.toml", "format = 1\nname = 'win'\nextends = ['MF']\nplatform = 'windows'\n");
    f.write("unix.toml", "format = 1\nname = 'unix'\nextends = ['win.toml']\nplatform = 'unix'\n");
    f.write("none.toml", "format = 1\nname = 'none'\nextends = ['win.toml']\nplatform = 'unknown'\n");
    f.write("bad.toml", "format = 1\nname = 'bad'\nplatform = 'dos'\n");
    assert_eq!(f.load(&["win.toml"]).unwrap().platform, Some(Platform::Windows));
    assert_eq!(f.load(&["unix.toml"]).unwrap().platform, Some(Platform::Unix));
    assert_eq!(f.load(&["none.toml"]).unwrap().platform, None);
    assert!(f.load(&["bad.toml"]).unwrap_err().contains("\"windows\", \"unix\""));
    for (name, _) in built_in() {
        assert_eq!(Rules::load(&[name.to_string()], Path::new("")).unwrap().platform, None, "{name}");
    }
    // The user's fact, so it is not among the known rules.
    assert!(!f.load(&["win.toml"]).unwrap().known.contains_key("platform"));
}

/// `storage.binary.given-bytes`: the bytes of BINARY (n), or the next word of IBMCOMP (HRLHLHPDF40Q); and
/// `storage.sync.boundaries`: those of each usage, or an even byte for all (RM/COBOL Language Reference 12, pp. 139-140).
#[test]
fn given_bytes_and_boundaries_hrlhlhpdf40q() {
    let f = Folder::new("given-bytes");
    let load = |key: &str, value: &str| {
        f.write("x.toml", &format!("format = 1\nname = 'x'\nextends = ['MF']\n[storage]\n{key} = {value}\n"));
        f.load(&["x.toml"]).map(|r| r.storage)
    };
    for (value, expected) in [("true", Some(GivenBytes::Exact)), ("false", Some(GivenBytes::None)), ("'next-word'", Some(GivenBytes::NextWord)), ("'unknown'", None)] {
        assert_eq!(load("binary.given-bytes", value).unwrap().given_binary_bytes, expected, "{value}");
    }
    assert!(load("binary.given-bytes", "'word'").unwrap_err().contains("must be true, false or \"next-word\""));
    for (value, expected) in [("'even'", Some(Boundaries::Even)), ("'by-usage'", Some(Boundaries::ByUsage)), ("'unknown'", None)] {
        assert_eq!(load("sync.boundaries", value).unwrap().sync.boundaries, expected, "{value}");
    }
    assert!(load("sync.boundaries", "'odd'").unwrap_err().contains("\"by-usage\", \"even\""));
}

/// `storage.binary.group-bytes`: the number of bytes of a group goes to each binary item without one with Micro Focus (HRLHLHPDF40Q), and to
/// the items without a USAGE clause with RM/COBOL (Language Reference 12, p. 141). The other rules do not have it, as their
/// dialects have no such number: a rule file on one of them, or with 'unknown', leaves the length of such an item unknown
/// (UBY-037, UBY-038). UBY-010: the message for another word.
#[test]
fn bytes_of_a_group_hrlhlhpdf40q_lrm_p141() {
    let f = Folder::new("group-bytes");
    let load = |value: &str| {
        f.write("x.toml", &format!("format = 1\nname = 'x'\nextends = ['MF']\n[storage.binary]\ngroup-bytes = {value}\n"));
        f.load(&["x.toml"]).map(|r| r.storage.group_binary_bytes)
    };
    for (value, expected) in [("'binary-items'", Some(GroupBytes::BinaryItems)), ("'items-without-usage'", Some(GroupBytes::ItemsWithoutUsage)), ("'unknown'", None)] {
        assert_eq!(load(value).unwrap(), expected, "{value}");
    }
    assert!(load("'all'").unwrap_err().contains("\"binary-items\", \"items-without-usage\""));
    for (name, _) in built_in() {
        let r = Rules::load(&[name.to_string()], Path::new("")).unwrap();
        if r.syntax.is_none() {
            continue;
        }
        let has_number = r.storage.given_binary_bytes == Some(GivenBytes::Exact);
        assert_eq!(r.storage.group_binary_bytes.is_some(), has_number, "{name}");
        match name {
            "MF" => assert_eq!(r.storage.group_binary_bytes, Some(GroupBytes::BinaryItems)),
            "RM" => assert_eq!(r.storage.group_binary_bytes, Some(GroupBytes::ItemsWithoutUsage)),
            _ => assert_eq!(r.storage.group_binary_bytes, None, "{name}"),
        }
    }
}

/// The rules for what RM/COBOL and DIALECT"RM" have of their own: `names.assign-devices` (Language Reference 12, p. 79;
/// sjz1742952238557), `names.implicit-items` (p. 120), `names.keys-qualified-by-file` (p. 86; rdi1742952335634),
/// `storage.empty-groups` (sjz1742952238557) and `types.stop-run-number` (p. 424). No other built-in rules have them.
#[test]
fn what_rm_has_of_its_own_sjz1742952238557_rdi1742952335634() {
    let f = Folder::new("rm-own");
    let load = |section: &str, key: &str, value: &str| {
        f.write("x.toml", &format!("format = 1\nname = 'x'\nextends = ['MF']\n[{section}]\n{key} = {value}\n"));
        f.load(&["x.toml"])
    };
    for (value, expected) in [("'none'", Some(AssignDevices::None)), ("'rm'", Some(AssignDevices::Rm)), ("'rm-and-printers'", Some(AssignDevices::RmAndPrinters)), ("'unknown'", None)] {
        assert_eq!(load("names", "assign-devices", value).unwrap().assign_devices, expected, "{value}");
    }
    for (value, expected) in [
        ("'none'", Some(ImplicitItems::None)),
        ("'assumed'", Some(ImplicitItems::Assumed)),
        ("'assumed-with-message'", Some(ImplicitItems::AssumedWithMessage)),
        ("'unknown'", None),
    ] {
        assert_eq!(load("names", "implicit-items", value).unwrap().implicit_items, expected, "{value}");
    }
    for (value, expected) in [("true", Some(true)), ("false", Some(false)), ("'unknown'", None)] {
        assert_eq!(load("names", "keys-qualified-by-file", value).unwrap().keys_qualified_by_file, expected, "{value}");
        assert_eq!(load("types", "stop-run-number", value).unwrap().stop_run_number, expected, "{value}");
    }
    for (value, expected) in [("'zero-length'", Some(true)), ("'error'", Some(false)), ("'unknown'", None)] {
        assert_eq!(load("storage", "empty-groups", value).unwrap().storage.empty_groups, expected, "{value}");
    }
    assert!(load("names", "assign-devices", "'acu'").unwrap_err().contains("\"none\", \"rm\", \"rm-and-printers\""));
    assert!(load("names", "implicit-items", "true").unwrap_err().contains("\"none\", \"assumed\", \"assumed-with-message\""));
    assert!(load("storage", "empty-groups", "'none'").unwrap_err().contains("\"error\", \"zero-length\""));
    for (name, _) in built_in() {
        let r = Rules::load(&[name.to_string()], Path::new("")).unwrap();
        // Those of parts, such as common and RM-run, are not for programs.
        if r.syntax.is_none() {
            continue;
        }
        let found = (r.assign_devices, r.implicit_items, r.keys_qualified_by_file, r.stop_run_number, r.storage.empty_groups);
        let expected = match name {
            "RM" => (Some(AssignDevices::Rm), Some(ImplicitItems::Assumed), Some(true), Some(true), Some(false)),
            _ => (Some(AssignDevices::None), Some(ImplicitItems::None), Some(false), Some(false), Some(false)),
        };
        assert_eq!(found, expected, "{name}");
    }
    // cobc 3.2 takes STOP RUN with a number, with each -std, and some of the device words, which is not executed here:
    // these two are not said to be measured. The other three are.
    for with in ["GC+ACU", "GC+RM", "GC+COBOL85", "GC+MVS", "GC+BS2000"] {
        let r = Rules::load(&["GC".to_string(), with.to_string()], Path::new("")).unwrap();
        let how = |key: &str| r.known.get(key).unwrap_or_else(|| panic!("{with} {key}")).evidence;
        assert_eq!((how("types.stop-run-number"), how("names.assign-devices")), (None, None), "{with}");
        for key in ["names.implicit-items", "names.keys-qualified-by-file", "storage.empty-groups", "types.move-spaces-to-edited", "types.numbers-for-edited", "names.length"] {
            assert_eq!(how(key), Some(Evidence::Measured), "{with} {key}");
        }
    }
}

/// What a subscript which is an arithmetic expression can have (HRLHLHCLANU045F002; cobc 3.2 by measurement), SORT of a table in a table
/// (HRLHLHPDFC04), and the places where SORT and MERGE of files cannot be (HRLHLHPDFC04, HRLHLHPDFA01; Enterprise COBOL 6.4 Language Reference,
/// pp. 396 and 453; LRM p. 410 of RM/COBOL; X3.23-1985, XI-16).
#[test]
fn subscripts_and_sort_by_dialect_hrlhlhclanu045f002_hrlhlhpdfc04() {
    use cobaltite_rules::ComputedSubscripts::{self, OfIntegers, Truncated};
    use cobaltite_rules::SortRegisters::{Constant, ReadBySort};
    use cobaltite_rules::UnboundedReceiver::{ActualLength, BeyondStorage, NotTold};
    let f = Folder::new("subscripts-and-sort");
    let load = |key: &str, value: &str| {
        f.write("x.toml", &format!("format = 1\nname = 'x'\nextends = ['MF']\n[types]\n{key} = {value}\n"));
        f.load(&["x.toml"])
    };
    for (value, expected) in [("'none'", Some(ComputedSubscripts::None)), ("'truncated'", Some(Truncated)), ("'of-integers'", Some(OfIntegers)), ("'unknown'", None)] {
        assert_eq!(load("computed-subscripts", value).unwrap().computed_subscripts, expected, "{value}");
    }
    assert!(load("computed-subscripts", "true").unwrap_err().contains("\"none\", \"truncated\", \"of-integers\""));
    for (value, expected) in [("true", Some(true)), ("false", Some(false)), ("'unknown'", None)] {
        assert_eq!(load("sort-table-by-indexes", value).unwrap().sort_table_by_indexes, expected, "{value}");
    }
    for (value, expected) in [("'restricted'", Some(true)), ("'any'", Some(false)), ("'unknown'", None)] {
        assert_eq!(load("sort-places", value).unwrap().restricts_sort_places, expected, "{value}");
    }
    assert!(load("sort-places", "true").unwrap_err().contains("\"any\", \"restricted\""));
    // Enterprise COBOL 6.4 Language Reference, pp. 21 to 30; HRLHLHCLANU020. What the graph does by them is DFL-687 to 690.
    for (value, expected) in [("'read-by-sort'", Some(ReadBySort)), ("'constant'", Some(Constant)), ("'unknown'", None)] {
        assert_eq!(load("sort-registers", value).unwrap().sort_registers, expected, "{value}");
    }
    assert!(load("sort-registers", "true").unwrap_err().contains("\"read-by-sort\", \"constant\""));
    // OCCURS UNBOUNDED: p. 210 of the Language Reference of Enterprise COBOL 6.5; HRLHLHPDF40F tells only of the greatest length.
    for (value, expected) in [("'actual-length'", Some(ActualLength)), ("'not-told'", Some(NotTold)), ("'beyond-storage'", Some(BeyondStorage)), ("'unknown'", None)] {
        assert_eq!(load("unbounded-receiver", value).unwrap().unbounded_receiver, expected, "{value}");
    }
    assert!(load("unbounded-receiver", "true").unwrap_err().contains("\"not-told\", \"actual-length\", \"beyond-storage\""));
    for (name, _) in built_in() {
        let r = Rules::load(&[name.to_string()], Path::new("")).unwrap();
        if r.syntax.is_none() {
            continue;
        }
        let receiver = match name {
            "IBM" => ActualLength,
            "GC" => BeyondStorage,
            _ => NotTold,
        };
        assert_eq!(r.unbounded_receiver, Some(receiver), "{name}");
        assert_eq!(r.length_of_element_alone, Some(name == "IBM"), "{name}");
        assert_eq!(r.has_occurs_unbounded, Some(["MF", "IBM", "GC"].contains(&name)), "{name}");
        assert_eq!(r.byte_length_takes_unbounded, Some(["IBM", "GC"].contains(&name)), "{name}");
        let expected = match name {
            "MF" => (Truncated, true, true),
            "GC" => (OfIntegers, false, false),
            "ISO1985" => (Truncated, false, true),
            "IBM" | "RM" => (ComputedSubscripts::None, false, true),
            _ => (ComputedSubscripts::None, false, false),
        };
        assert_eq!((r.computed_subscripts, r.sort_table_by_indexes, r.restricts_sort_places), (Some(expected.0), Some(expected.1), Some(expected.2)), "{name}");
    }
}

/// The check of all subscripts together (HRCDRHCDIR1H), FILLER, VALUE and DEFAULT of INITIALIZE (HRLHLHPDF90B), and an alphabet which IS
/// EBCDIC in SORT and MERGE (HRLHLHPDF205): of Micro Focus.
#[test]
fn composite_subscripts_initialize_and_ebcdic_alphabets_hrcdrhcdir1h_hrlhlhpdf90b_hrlhlhpdf205() {
    let f = Folder::new("composite-subscripts");
    let all = |r: &Rules| [r.composite_subscripts, r.initialize_phrases, r.sort_by_ebcdic_alphabet];
    for (value, expected) in [("true", Some(true)), ("false", Some(false)), ("'unknown'", None)] {
        for (i, key) in ["composite-subscripts", "initialize-phrases", "sort-by-ebcdic-alphabet"].into_iter().enumerate() {
            f.write("x.toml", &format!("format = 1\nname = 'x'\nextends = ['MF']\n[types]\n{key} = {value}\n"));
            let mut wanted = [Some(true); 3];
            wanted[i] = expected;
            assert_eq!(all(&f.load(&["x.toml"]).unwrap()), wanted, "{key} = {value}");
        }
    }
    for (name, _) in built_in() {
        let r = Rules::load(&[name.to_string()], Path::new("")).unwrap();
        if r.syntax.is_some() {
            assert_eq!(all(&r), [Some(name == "MF"); 3], "{name}");
        }
    }
}

/// What Micro Focus takes in the structure of a program and in data descriptions: functions by the REPOSITORY paragraph (HRLHLHPDF206), no
/// Procedure Division (HRLHLHPDF601), no PROGRAM-ID (HRLHLHPDFX01), VALUE with FROM (HRLHLHPDF40R), texts in a group of numbers
/// (HRLHLHPDF40Q), and RENAMES of a level 66 (HRLHLHPDF40L). By their books Object COBOL 4.1, Net Express 3.0 and 3.1 and Server Express
/// 2.0 do not take the last (lrpdf4), and Object COBOL 4.1 and Net Express 3.0 not the first (lrpdf2).
#[test]
fn structure_and_data_of_micro_focus_hrlhlhpdf206_hrlhlhpdf601_hrlhlhpdfx01_hrlhlhpdf40r_hrlhlhpdf40q_hrlhlhpdf40l() {
    let f = Folder::new("structure-and-data");
    let all = |r: &Rules| {
        [r.functions_by_repository, r.optional_procedure_division, r.programs_named_by_file, r.table_values, r.texts_in_binary_groups, r.renames_of_renames]
    };
    let keys = [
        "functions-by-repository", "optional-procedure-division", "programs-named-by-file", "table-values", "texts-in-binary-groups", "renames-of-renames",
    ];
    for (value, expected) in [("true", Some(true)), ("false", Some(false)), ("'unknown'", None)] {
        for (i, key) in keys.into_iter().enumerate() {
            f.write("x.toml", &format!("format = 1\nname = 'x'\nextends = ['MF']\n[types]\n{key} = {value}\n"));
            let mut wanted = [Some(true); 6];
            wanted[i] = expected;
            assert_eq!(all(&f.load(&["x.toml"]).unwrap()), wanted, "{key} = {value}");
        }
    }
    for (name, _) in built_in() {
        let r = Rules::load(&[name.to_string()], Path::new("")).unwrap();
        if r.syntax.is_some() {
            assert_eq!(all(&r), [Some(name == "MF"); 6], "{name}");
        }
    }
    for (release, functions, renames) in [
        ("COBOL-3.2", false, false), ("OC-4.1", false, false), ("LEVEL-10", false, false), ("NE-3.0", false, false), ("NE-3.1", true, false), ("SX-2.0", true, false),
        ("SX-2.2", true, true), ("LEVEL-11", true, true), ("NE-4.0", true, true), ("SX-4.0-SP1", true, true), ("NE-5.1", true, true), ("VC-12.0", true, true),
    ] {
        f.write("x.toml", &format!("format = 1\nname = 'x'\nextends = ['MF']\nsyntax = 'MF:{release}'\n"));
        // The other four are in the oldest books too, or the grammar has the form by release.
        assert_eq!(all(&f.load(&["x.toml"]).unwrap()), [functions, true, true, true, true, renames].map(Some), "{release}");
    }
}

#[test]
fn lists_of_names() {
    let f = Folder::new("names");
    f.write("our.toml", "format = 1\nname = 'our'\nextends = ['GC']\n[names]\ndevices = ['terminal']\nregisters = 'unknown'\n");
    let r = f.load(&["our.toml"]).unwrap();
    assert_eq!(r.provided.devices, ["TERMINAL"]);
    assert_eq!(r.provided.registers, Vec::<String>::new());
    assert_eq!(r.provided.alphabets, Rules::of(Dialect::GnuCobol).provided.alphabets);
    f.write("wrong.toml", "format = 1\nname = 'wrong'\n[names]\ndevices = 'TERMINAL'\n");
    assert_eq!(f.load(&["wrong.toml"]).unwrap_err(), "wrong.toml:4: names.devices must be a list of words");
}

#[test]
fn mistakes() {
    let f = Folder::new("mistakes");
    let wrong = |text: &str| {
        f.write("x.toml", text);
        f.load(&["x.toml"]).map(|_| ()).unwrap_err()
    };
    assert_eq!(wrong("format = 1\n[storage]\naddress = 4\n"), "x.toml:0: a rule file must have a name");
    assert_eq!(wrong("format = 1\nname = 'x'\n[storage]\nadress = 4\n"), "x.toml:4: storage.adress is not a rule");
    assert_eq!(wrong("format = 1\nname = 'x'\n[storage]\naddress = 'four'\n"), "x.toml:4: storage.address must be a number of bytes");
    assert!(wrong("format = 1\nname = 'x'\n[storage.binary]\nsigned = { a = 4 }\n").contains("neither a number nor"));
    assert!(wrong("format = 1\nname = 'x'\n[storage.sync]\naddress = 3\n").contains("a power of two"));
    assert!(wrong("format = 1\nname = 'x'\n[storage]\nplacing = 'left'\n").contains("\"slack-before-group\", \"slack-in-group\""));
    assert!(wrong("format = 1\nname = 'x'\n[storage.usage]\nCOMP-3 = 4\n").starts_with("x.toml:4: storage.usage.COMP-3 cannot be set here"));
    assert!(wrong("format = 1\nname = 'x'\n[run]\ninspect\n").starts_with("x.toml:4:"));
    assert_eq!(wrong("format = 1\nname = 'x'\n[run.files]\nstate = 1\n"), "x.toml:4: run.files.state is not a rule");
    assert!(wrong("format = 1\nname = 'x'\n[run]\nmax-digits = 99\n").contains("must be a number from 1 to 38"));
    assert!(wrong("format = 1\nname = 'x'\n[sizes]\na = 1\n").starts_with("x.toml:3: there is no section sizes"));
    assert!(wrong("format = 1\nname = 'x'\nextends = ['VAX']\n").starts_with("x.toml:3: there are no rules VAX"));
    assert!(wrong("format = 1\nname = 'x'\nextends = ['x.toml']\n").contains("extends itself"));
    assert!(f.load(&["missing.toml"]).unwrap_err().contains("missing.toml"));
}

#[test]
fn rules_for_executing() {
    let f = Folder::new("run");
    // They do not all agree in anything, or it would not be a rule.
    let sets = [&["GC"][..], &["IBM"], &["GC", "GC+IBM"], &["GC", "GC+MF"]];
    let sets = sets.map(|s| format!("{:#?}", f.load(s).unwrap().run.complete().unwrap()));
    let [first, others @ ..] = &sets;
    // These are for Micro Focus, the standard, Hitachi, or for options of IBM.
    let others_have = ["has_big_endian_binaries", "shows_stop_text", "sign_of_zero", "remainder:", "all_suppressed_is_null", "external_records_have_case", "wraps_binaries", "cuts_comp_5_moves", "screens:", "surroundings", "quote_is_apostrophe", "has_lilian_dates", "lines_of_micro_focus", "missing_for_update", "size_errors", "fractional_position", "unstring_items", "numval_comma", "literal_sums_apart", "renames_move_as_groups"];
    let is_other = |a: &str| others_have.iter().any(|k| a.contains(k));
    let same = |(n, a): &(usize, &str)| a.contains(':') && !is_other(a) && others.iter().all(|o| o.lines().nth(*n) == Some(*a));
    let same: Vec<_> = first.lines().enumerate().filter(same).collect();
    assert!(same.is_empty(), "{same:?}");

    // run.configuration too, which is not set for Fujitsu: its manuals were not checked for it. All
    // but run.communication, which B1WD-3304-05ENZ0 chapter 2 tells (see below).
    assert_eq!(Rules::of(Dialect::Fujitsu).run.complete().unwrap_err().len(), 88);
    // Not what the manual does not tell, or where what it tells is none of the values.
    let missing = Rules::of(Dialect::MicroFocus).run.complete().unwrap_err();
    // Since Micro Focus has its own classes, run.objects is known too.
    assert_eq!(missing.len(), 1);
    assert!(!missing.contains(&"run.objects") && !missing.contains(&"run.recursion"), "{missing:?}");
    assert_eq!(Rules::of(Dialect::MicroFocus).run.recursion, Some(cobaltite_rules::Recursion::MicroFocus));
    assert!(missing.contains(&"run.sort.sort-return"), "{missing:?}");
    assert!(!missing.contains(&"run.files.advancing-names"), "{missing:?}");
    // Programs which do not depend on these can be executed. Three of those of Fujitsu have a value where no file says one, and
    // the error of the others names those which every program needs (the 85 which are missing less the 48 of `SELDOM_NEEDED`).
    assert_eq!(Rules::of(Dialect::MicroFocus).for_programs().unwrap().unknown, missing);
    let fujitsu = Rules::of(Dialect::Fujitsu).for_programs().unwrap_err();
    assert_eq!(fujitsu.len(), 37);
    assert!(fujitsu.iter().all(|k| !["run.binary-byte-order", "run.stop-with-text", "run.sign-of-zero"].contains(k)), "{fujitsu:?}");
    f.write("x.toml", "format = 1\nname = 'x'\nextends = ['GC']\n[run]\ninspect = 'by-position'\n[run.sort]\nrecords = 'unknown'\n");
    let run = f.load(&["x.toml"]).unwrap().run;
    assert_eq!((run.inspects_by_phrase, run.complete()), (Some(false), Err(vec!["run.sort.records"])));
}

/// Three rules which files of users that extend no other, or one without them, can leave out (docs/using/rule-files.md). For the sign of a zero the environment
/// of the file counts (HRLHLHDPF60RS005 for Micro Focus). Not with the syntax of Hitachi COBOL2002, whose manual tells something else for
/// each (3021-3-602-50, pp. 225, 824, 837 and 838), not for a rule which the file calls unknown, and not where a dialect is extended.
#[test]
fn rules_which_a_file_of_a_user_leaves_out() {
    const THREE: [&str; 3] = ["run.binary-byte-order", "run.stop-with-text", "run.sign-of-zero"];
    let f = Folder::new("left-out");
    let file = |dialect: Dialect, syntax: &str, more: &str| {
        let rules = Rules::of(dialect);
        let is_told = |key: &str| THREE.contains(&key) || more.lines().any(|l| l.starts_with(&format!("{key} = ")));
        let lines = rules.known.iter().filter(|(key, _)| !is_told(key)).map(|(key, k)| format!("{key} = {}\n", k.value));
        f.write("user.toml", &format!("format = 1\nname = 'user'\nsyntax = '{syntax}'\n{more}{}", lines.collect::<String>()));
        f.load(&["user.toml"]).unwrap()
    };
    for (dialect, syntax, more, sign) in [
        (Dialect::MicroFocus, "MF", "", SignOfZero::Kept),
        (Dialect::MicroFocus, "MF", "run.environment = 'none'\n", SignOfZero::Dropped),
        (Dialect::Ibm, "IBM", "", SignOfZero::Dropped),
        (Dialect::Ibm, "IBM", "run.environment = 'micro-focus'\n", SignOfZero::Kept),
        (Dialect::Ibm, "IBM", "run.sign-of-zero = 'kept'\n", SignOfZero::Kept),
        (Dialect::MicroFocus, "MF", "run.sign-of-zero = 'dropped'\n", SignOfZero::Dropped),
    ] {
        let decided = file(dialect, syntax, more).for_programs().unwrap();
        assert!(!decided.unknown.iter().any(|k| THREE.contains(k)), "{syntax} {more}{:?}", decided.unknown);
        assert_eq!((decided.rules.sign_of_zero, decided.rules.has_big_endian_binaries, decided.rules.shows_stop_text), (sign, true, true), "{syntax} {more}");
    }
    // `common` and FUJITSU have none of the three, so a file which extends one of them is as one which extends no other.
    for (extends, syntax) in [("common", "IBM"), ("FUJITSU", "FUJITSU")] {
        let decided = file(Dialect::Ibm, syntax, &format!("extends = ['{extends}']\n")).for_programs().unwrap();
        assert!(!decided.unknown.iter().any(|k| THREE.contains(k)), "{extends}: {:?}", decided.unknown);
        assert_eq!((decided.rules.sign_of_zero, decided.rules.has_big_endian_binaries, decided.rules.shows_stop_text), (SignOfZero::Dropped, true, true), "{extends}");
    }
    // Every program can come to the sign of a zero, so none runs without that rule. The error names it alone: a rule which
    // few programs need (`run.json-and-xml`) is refused only where a program depends on it.
    assert_eq!(file(Dialect::Ibm, "IBM", "run.sign-of-zero = 'unknown'\n").for_programs().unwrap_err(), ["run.sign-of-zero"]);
    assert_eq!(file(Dialect::Ibm, "IBM", "run.sign-of-zero = 'unknown'\nrun.json-and-xml = 'unknown'\n").for_programs().unwrap_err(), ["run.sign-of-zero"]);
    assert_eq!(file(Dialect::Ibm, "HITACHI", "").for_programs().unwrap_err(), ["run.sign-of-zero"]);
    let of_hitachi = file(Dialect::Ibm, "HITACHI", "run.sign-of-zero = 'kept-by-move'\n").for_programs().unwrap().unknown;
    let unknown = file(Dialect::Ibm, "IBM", "run.binary-byte-order = 'unknown'\nrun.stop-with-text = 'unknown'\n").for_programs().unwrap().unknown;
    assert!(THREE[..2].iter().all(|k| of_hitachi.contains(k) && unknown.contains(k)), "{of_hitachi:?} {unknown:?}");
    // One which extends a dialect has the value of that, whatever its environment is.
    f.write("child.toml", "format = 1\nname = 'child'\nextends = ['IBM']\n[run]\nenvironment = 'micro-focus'\n");
    assert_eq!(f.load(&["child.toml"]).unwrap().for_programs().unwrap().rules.sign_of_zero, SignOfZero::Dropped);
    // The point run.sort.sort-return is refused where a program needs it, so the error of every program names sign-of-zero alone.
    f.write("child.toml", "format = 1\nname = 'child'\nextends = ['MF']\n[run]\nsign-of-zero = 'unknown'\n");
    assert_eq!(f.load(&["child.toml"]).unwrap().for_programs().unwrap_err(), ["run.sign-of-zero"]);
}

/// What becomes of a PERFORM which is left (`run.performs-left`), measured with cobc 3.2 for each layer: only with -std=ibm
/// and -std=mvs the end of any active one comes back (CTL-198 to CTL-217 of design/cases/control-flow.tsv).
#[test]
fn performs_which_were_left() {
    use cobaltite_rules::PerformsLeft;
    let f = Folder::new("performs-left");
    for std in ["GC+ACU", "GC+COBOL85", "GC+GCOS", "GC+MF", "GC+RM", "GC+BS2000"] {
        assert_eq!(f.load(&["GC", std]).unwrap().run.performs_left, Some(PerformsLeft::StayWithOneCount), "{std}");
    }
    for std in ["GC+IBM", "GC+MVS"] {
        let rules = f.load(&["GC", std]).unwrap();
        assert_eq!(rules.run.performs_left, Some(PerformsLeft::AnyEndComesBack), "{std}");
    }
    f.write("x.toml", "format = 1\nname = 'x'\nextends = ['GC']\n[run]\nperforms-left = 'any-end-comes-back'\n");
    assert_eq!(f.load(&["x.toml"]).unwrap().run.performs_left, Some(PerformsLeft::AnyEndComesBack));
}

/// Whether the letters of the external name of a record count (`run.external-record-names`): for Micro Focus, in every release
/// (HRLHLHCLANU005); not for IBM and X3.23-1985, whose clause has no literal, nor for cobc 3.2 (measured).
#[test]
fn letters_of_external_names_hrlhlhclanu005() {
    for (dialect, has_case) in [(Dialect::MicroFocus, true), (Dialect::Ibm, false), (Dialect::GnuCobol, false)] {
        assert_eq!(Rules::of(dialect).run.external_records_have_case, Some(has_case), "{dialect:?}");
    }
    for release in ["MF:OC-4.1", "MF:NE-3.0", "MF:SX-2.0", "MF:VC-2.3-U2", "MF:VC-12.0"] {
        assert_eq!(Rules::of(Dialect::MicroFocus).with_syntax(release).run.external_records_have_case, Some(true), "{release}");
    }
}

/// Whose JSON GENERATE, JSON PARSE, XML GENERATE and XML PARSE a dialect has (`run.json-and-xml`): those of IBM for Micro
/// Focus too (GUID-EA039140, GUID-B0078DBA), and those of cobc 3.2 for GnuCOBOL with each value of -std.
#[test]
fn whose_json_and_xml() {
    for (dialect, is_gnucobol) in [(Dialect::Ibm, Some(false)), (Dialect::MicroFocus, Some(false)), (Dialect::GnuCobol, Some(true)), (Dialect::Iso1985, Some(true)), (Dialect::Fujitsu, None)] {
        assert_eq!(Rules::of(dialect).run.markup_is_gnucobol, is_gnucobol, "{dialect:?}");
    }
    let f = Folder::new("markup");
    for std in ["GC+ACU", "GC+COBOL85", "GC+GCOS", "GC+IBM", "GC+MF", "GC+MVS", "GC+RM", "GC+BS2000"] {
        assert_eq!(f.load(&["GC", std]).unwrap().run.markup_is_gnucobol, Some(true), "{std}");
    }
    f.write("x.toml", "format = 1\nname = 'x'\nextends = ['GC']\n[run]\njson-and-xml = 'ibm'\n");
    assert_eq!(f.load(&["x.toml"]).unwrap().run.markup_is_gnucobol, Some(false));
}

#[test]
fn formats() {
    let f = Folder::new("formats");
    let wrong = |text: &str| {
        f.write("x.toml", text);
        f.load(&["x.toml"]).map(|_| ()).unwrap_err()
    };
    assert_eq!(wrong("name = 'x'\n"), "x.toml:0: a rule file must say which format it has: format = 1");
    // What else is in it may be right there.
    let newer = wrong("format = 2\nname = 'x'\nthings = []\n");
    assert_eq!(newer, "x.toml:1: this file has format 2, for which a newer version of Cobaltite is needed");
    assert_eq!(wrong("name = 'x'\nformat = '1'\n"), "x.toml:2: format must be 1");
}

#[test]
fn how_rules_are_known() {
    let f = Folder::new("evidence");
    f.write(
        "our.toml",
        "format = 1\nname = 'our'\nextends = ['IBM']\n[storage]\naddress = 8\n[compare.pointer]\ngroup = true\n[evidence]\n\
         'storage.sync.index' = 'measured'\n'storage.sync' = 'assumed'\n'compare.pointer.group' = 'assumed'\n",
    );
    let r = f.load(&["our.toml"]).unwrap();
    let how = |key: &str| r.known[key].evidence;
    // Changed here, so what IBM.toml tells of it is no longer about it.
    assert_eq!((how("storage.address"), how("storage.index")), (None, Some(Evidence::Manual)));
    assert_eq!((how("storage.sync.index"), how("storage.sync.float")), (Some(Evidence::Measured), Some(Evidence::Assumed)));
    assert_eq!(how("compare.group.pointer"), Some(Evidence::Assumed));
    assert_eq!((r.known["storage.index"].file.as_str(), r.known["storage.index"].value.as_str()), ("IBM", "4"));
    let without = r.without_assumed().unwrap();
    assert_eq!((without.storage.sync.float.as_ref(), without.storage.address), (None, Some(8)));
    assert_eq!(without.comparisons.get(ItemKind::Pointer, ItemKind::Group), None);
    assert!(without.without_assumed().is_none() && without.missing().contains(&"storage.sync.float"));
    // Not for those of which nothing is known.
    let wrong = |evidence: &str| {
        f.write("x.toml", &format!("format = 1\nname = 'x'\nextends = ['MF']\n[evidence]\n{evidence}\n"));
        f.load(&["x.toml"]).map(|_| ()).unwrap_err()
    };
    assert!(wrong("'storage.comp-1' = 'manual'").contains("there is no such rule with a value"));
    assert!(wrong("'storage.address' = 'guessed'").contains("\"measured\", \"manual\", \"standard\", \"assumed\""));
    assert!(wrong("storage.address = 'manual'").contains("the key in quotes"));
}

/// A value from the standard which the manual of the compiler names is known as one from the manual: nothing calls it uncertain. The
/// five kinds are told where a file has another word.
#[test]
fn the_standard_is_evidence() {
    let f = Folder::new("standard");
    let known = |how: &str| {
        f.write("x.toml", &format!("format = 1\nname = 'x'\nextends = ['ISO1985']\n[storage]\naddress = 8\n[evidence]\n'storage.address' = '{how}'\n"));
        f.load(&["x.toml"])
    };
    let rules = known("standard").unwrap();
    assert_eq!(rules.known["storage.address"].evidence.map(|e| (e, e.name())), Some((Evidence::Standard, "standard")));
    assert!(!rules.assumed().any(|key| key == "storage.address"));
    assert_eq!(rules.without_assumed().unwrap().storage.address, Some(8));
    assert_eq!(known("open").unwrap().without_assumed().unwrap().storage.address, None);
    let wrong = known("norm").map(|_| ()).unwrap_err();
    assert!(wrong.starts_with("x.toml:7: ") && wrong.contains(r#""measured", "manual", "standard", "assumed", "open""#), "{wrong}");
}

/// The reasons why Hitachi COBOL2002 has no value for a rule yet (design/hitachi-execution.md, section 3) are for rules which it has none
/// for, each once, and no other dialect has one.
#[test]
fn reasons_are_for_rules_without_a_value() {
    let missing = Rules::of(Dialect::Hitachi64).missing();
    for (i, (scope, key, why)) in cobaltite_rules::NOT_YET.iter().enumerate() {
        assert_eq!((*scope, missing.contains(key)), ("HI", true), "{key}");
        assert_eq!(cobaltite_rules::not_yet("HI", key), Some(*why));
        assert!(!cobaltite_rules::NOT_YET[..i].iter().any(|(_, k, _)| k == key), "{key} twice");
        assert_eq!(cobaltite_rules::not_yet("RM", key), None);
    }
}

#[test]
fn what_the_standard_leaves_open() {
    let rules = Rules::of(Dialect::Iso1985);
    let how = |key: &str| rules.known[key].evidence;
    assert_eq!((how("storage.address"), how("run.inspect")), (Some(Evidence::Open), Some(Evidence::Manual)));
    // What follows from that is not certain, but there is no need to tell it each time.
    assert!(rules.assumed().all(|key| how(key) == Some(Evidence::Assumed)));
    let without = rules.without_assumed().unwrap();
    assert_eq!((without.storage.address, without.run.max_digits, without.run.precision), (None, Some(18), None));
    // Everything in it is known in some way.
    assert!(rules.known.values().all(|k| k.evidence.is_some()));
    assert!(rules.run.complete().is_ok());
}

/// How the run-time rules of Micro Focus are known which no page of one version tells as a whole, each with the pages: what a page
/// settles is no longer called assumed (docs/execution/semantic-rules.md), and what stays so has its reason in MF-run.toml.
#[test]
fn evidence_of_the_run_rules_of_micro_focus() {
    let mf = Rules::of(Dialect::MicroFocus);
    for (key, evidence, value, _pages) in [
        ("run.files.assigned-name", Evidence::Manual, "\"item-or-name\"", "fhname 3.2.2 of Server Express 5.1, HRCDRHCDIR1D, HRLHLHPDF209"),
        ("run.files.status", Evidence::Manual, "\"ibm\"", "lnq1742953084718, jsg1742952094026, HRLHLHASTA02, HRLHLHASTA03"),
        ("run.pointers", Evidence::Manual, "\"micro-focus\"", "xkg1742953046390, egh1742953021911, HRLHLHPDFC03, HRLHLHPDF90B"),
        ("run.sort.return-after-end", Evidence::Manual, "\"error\"", "ael1742953054297, HRLHLHPDFB04"),
        // The value holds on x86 and x86-64 (prenvi of Object COBOL 4.1, wsr1742952511382), on others by the operating system
        // (bhx1742953021833): the machine is assumed.
        ("run.byte-order", Evidence::Assumed, "\"little-endian\"", "prenvi, wsr1742952511382, bhx1742953021833"),
        // Told for S9(4) and S9(9) (prh2cp, kft1742952402734, vlkfnvUf_D5mIsajCK~khA), else from the forum.
        ("run.display-comp-5", Evidence::Assumed, "\"as-described\"", "prh2cp, kft1742952402734, vlkfnvUf_D5mIsajCK~khA"),
        // Told for USAGE DISPLAY (HRLHLHPDF80D; the place of the sign from 11.0 on, gwe1742953112886_2), else from the forum.
        ("run.display-numbers", Evidence::Assumed, "\"micro-focus\"", "gwe1742953112886_2, HRLHLHPDF80D"),
        // CASE on UNIX from 2.2 Update 2 on (HRCDRHCDIR1R).
        ("run.program-names", Evidence::Assumed, "\"any-case\"", "HRCDRHCDIR1R"),
        // Undefined but for lines (sxw1742952255288; fhcnfg of Server Express 4.0 SP2).
        ("run.files.rest-of-area", Evidence::Open, "\"spaces\"", "sxw1742952255288"),
    ] {
        let known = &mf.known[key];
        assert_eq!((known.evidence, known.value.as_str()), (Some(evidence), value), "{key}");
    }
    let mut left: Vec<&str> = mf.assumed().collect();
    left.sort();
    assert_eq!(left, ["run.byte-order", "run.display-comp-5", "run.display-numbers", "run.program-names"]);
    // IBM: the quotient "is in an intermediate field ... truncated rather than rounded" (Language Reference of 6.5, p. 347), but the page does not
    // tell of a negative one where identifier-3 has no sign.
    let ibm = Rules::of(Dialect::Ibm);
    assert_eq!((ibm.known["run.remainder"].evidence, ibm.known["run.remainder"].value.as_str()), (Some(Evidence::Open), "\"intermediate-field\""));
}

/// The default of CASE by version and platform (HRCDRHCDIR1R; cyadir of Object COBOL 4.1 and Server Express 5.1; rhcdir1r of Reuze
/// Developer 6.0d; docs/evidence/micro-focus.md#mf-case-default): on UNIX from level 16 and with MF alone it is CASE, set by
/// `Settings::new`; on Windows, without a platform and up to level 15 it stays NOCASE. Where the page has NOCASE, the rule
/// `run.program-names` is not called assumed. A value of a user's file is as it says. Rows MDR-629 to MDR-637 and MDR-641.
#[test]
fn case_by_platform_hrcdrhcdir1r() {
    let f = Folder::new("case-by-platform");
    f.write("plain.toml", "format = 1\nname = 'plain'\nextends = ['MF']\n");
    f.write("windows.toml", "format = 1\nname = 'windows'\nextends = ['MF']\nplatform = 'windows'\n");
    f.write("unix.toml", "format = 1\nname = 'unix'\nextends = ['MF']\nplatform = 'unix'\n");
    f.write("own.toml", "format = 1\nname = 'own'\nextends = ['MF']\nplatform = 'unix'\n[run]\nprogram-names = 'any-case'\n[evidence]\n'run.program-names' = 'assumed'\n");
    f.write("iso.toml", "format = 1\nname = 'iso'\nextends = ['ISO1985']\nplatform = 'unix'\n");
    // (rule file, syntax, value after Settings::new, assumed)
    for (file, syntax, value, is_assumed) in [
        // UNIX up to level 15, and its pages, stays NOCASE and is not assumed: MDR-629, MDR-630.
        ("unix", "MF:OC-4.1", "any-case", false),
        ("unix", "MF:LEVEL-12", "any-case", false),
        ("unix", "MF:LEVEL-13", "any-case", false),
        ("unix", "MF:LEVEL-14", "any-case", false),
        ("unix", "MF:LEVEL-15", "any-case", false),
        // UNIX from level 16 and MF alone: the default CASE, not assumed: MDR-631 to MDR-635.
        ("unix", "MF:VC-2.1", "same-case-outside", false),
        ("unix", "MF:VC-2.2", "same-case-outside", false),
        ("unix", "MF:VC-2.2-U1", "same-case-outside", false),
        ("unix", "MF:VC-2.2-U2", "same-case-outside", false),
        ("unix", "MF:LEVEL-24", "same-case-outside", false),
        ("unix", "MF", "same-case-outside", false),
        // A rule file which names run.program-names keeps its value (MDR-641); one without it has the default.
        ("own", "MF:LEVEL-16", "any-case", true),
        // Windows: NOCASE at every level; assumed at 16 and 17 whose page names no platform: MDR-636.
        ("windows", "MF:LEVEL-12", "any-case", false),
        ("windows", "MF:LEVEL-15", "any-case", false),
        ("windows", "MF:VC-2.1", "any-case", true),
        ("windows", "MF:VC-2.2-U1", "any-case", true),
        ("windows", "MF:VC-2.2-U2", "any-case", false),
        ("windows", "MF:LEVEL-24", "any-case", false),
        ("windows", "MF", "any-case", false),
        // No platform: NOCASE at every level; not assumed where the pages give it (up to level 15), else assumed: MDR-637.
        ("plain", "MF:OC-4.1", "any-case", false),
        ("plain", "MF:SX-5.0", "any-case", false),
        ("plain", "MF:LEVEL-15", "any-case", false),
        ("plain", "MF:VC-2.1", "any-case", true),
        ("plain", "MF:VC-2.2-U1", "any-case", true),
        ("plain", "MF:VC-2.2-U2", "any-case", true),
        ("plain", "MF:LEVEL-24", "any-case", true),
        ("plain", "MF", "any-case", true),
        // Other families with platform unix are not Micro Focus and keep their own value: MDR-638.
        ("iso", "ISO:1985", "any-case", false),
    ] {
        let rules = std::sync::Arc::new(f.load(&[&format!("{file}.toml")]).unwrap()).with_syntax(syntax);
        let settings = Settings::new(rules);
        let expected = if value == "same-case-outside" { ProgramNames::OuterCase } else { ProgramNames::AnyCase };
        assert_eq!(settings.rules.run.program_names, Some(expected), "{file} {syntax}");
        assert_eq!(settings.rules.known["run.program-names"].value.trim_matches(['"', '\'']), value, "{file} {syntax}");
        assert_eq!(settings.rules.assumed().any(|k| k == "run.program-names"), is_assumed, "{file} {syntax}");
        if value == "same-case-outside" {
            // Set by the default, with the evidence of a written CASE: the run does not tell it as assumed.
            let known = &settings.rules.known["run.program-names"];
            assert_eq!((known.evidence, known.file.as_str()), (Some(Evidence::Manual), "CASE"), "{file} {syntax}");
        }
    }
    // The default is not applied to a rule whose value is not any-case even where the entry of the built-in file is there (MDR-641).
    let mut rules = (*Rules::of(Dialect::MicroFocus)).clone();
    rules.platform = Some(Platform::Unix);
    rules.run.program_names = Some(ProgramNames::SameCase);
    let settings = Settings::new(std::sync::Arc::new(rules));
    assert_eq!(settings.rules.run.program_names, Some(ProgramNames::SameCase));
    assert_eq!(settings.rules.known["run.program-names"].file, "MF-run");
}

/// Of the rules which are only assumed or open for Micro Focus, none changes what the semantic
/// analysis finds: they are all of what programs do at run time, and `run.pointers` matters to the
/// analysis only where it is that of GnuCOBOL. The standard leaves rules open which the analysis does read.
#[test]
fn when_the_uncertain_rules_change_the_analysis() {
    let mf = Rules::of(Dialect::MicroFocus);
    assert!(!mf.analysis_uncertain());
    assert!(mf.without_assumed().is_some());
    assert!(Rules::of(Dialect::Iso1985).analysis_uncertain());
}

#[test]
fn keys() {
    let empty = Rules::default();
    let all = empty.missing();
    let f = Folder::new("keys");
    for key in &all {
        f.write("x.toml", &format!("format = 1\nname = 'x'\n{key} = 'unknown'\n"));
        f.load(&["x.toml"]).unwrap_or_else(|e| panic!("{e}"));
    }
    // Usages and words can have any name.
    for (name, _) in built_in() {
        let rules = Rules::load(&[name.to_string()], Path::new("")).unwrap();
        for key in rules.known.keys().filter(|k| !k.contains(".usage.") && !k.starts_with("names.words.")) {
            assert!(all.contains(&key.as_str()), "{key}");
        }
    }
}

#[test]
fn moves_and_comparisons() {
    use ItemKind::*;
    let (ibm, gc, mf) = (Rules::of(Dialect::Ibm), Rules::of(Dialect::GnuCobol), Rules::of(Dialect::MicroFocus));
    let both = Rules::load(&["GC".into(), "GC+MF".into()], Path::new("")).unwrap();
    for (from, to, expected) in [
        (Alphanumeric, ComputationalInteger, [Some(true); 4]),
        (Alphabetic, Integer, [Some(false); 4]),
        (Decimal, Alphanumeric, [Some(false), Some(false), None, Some(true)]),
        // HRLHLHPDFA02 of Enterprise Developer 2.1.
        (Pointer, Pointer, [Some(false), Some(true), Some(true), Some(true)]),
    ] {
        assert_eq!([&*ibm, &*gc, &*mf, &both].map(|r| r.moves.get(from, to)), expected, "{from:?} {to:?}");
    }
    let compared = |r: &Rules, a, b| (r.comparisons.get(a, b), r.comparisons.get(b, a));
    assert_eq!(compared(&ibm, ComputationalInteger, Alphanumeric), (Some(false), Some(false)));
    assert_eq!(compared(&gc, ComputationalInteger, Alphanumeric), (Some(true), Some(true)));
    // As if moved to an item of USAGE DISPLAY, whatever the usage of the integer (HRLHLHPDF60C).
    assert_eq!(compared(&mf, ComputationalInteger, Alphanumeric), (Some(true), Some(true)));
    for r in [&ibm, &gc] {
        for (a, b) in ItemKind::ALL.into_iter().flat_map(|a| ItemKind::ALL.map(|b| (a, b))) {
            assert!(r.moves.get(a, b).is_some(), "{} {a:?} {b:?}", r.name);
            let is_open = r.name == "IBM" && a != b && (a == FloatingPoint || b == FloatingPoint);
            assert!(is_open || r.comparisons.get(a, b).is_some(), "{} {a:?} {b:?}", r.name);
        }
    }
}

/// What the documentation shows has to work.
#[test]
fn example_in_the_documentation() {
    let text = include_str!("../../../docs/execution/semantic-rules.md").replace("\r\n", "\n");
    let f = Folder::new("documentation");
    let mut names = Vec::new();
    let blocks = text.split("```toml\n").skip(1).map(|b| b.split("```").next().unwrap());
    for block in blocks.filter(|b| b.starts_with("format = ")) {
        let name = format!("{}.toml", block.split('"').nth(1).unwrap());
        f.write(&name, block);
        names.push(name);
    }
    assert_eq!(names, ["our-mf.toml", "ibmcomp.toml", "our-machine.toml", "our-run.toml", "mf-solaris.toml"]);
    let r = f.load(&["our-mf.toml"]).unwrap();
    assert_eq!(r.storage.signed_binary.as_ref().unwrap().get(3), Some(2));
    assert_eq!(r.storage.address, Some(8));
    let run = f.load(&["our-run.toml"]).unwrap().for_programs().unwrap().rules;
    assert!(run.shown == Shown::DigitsAndSign && !run.inspects_by_phrase);
    // The recipe for COBOL 3.2J on Solaris (user-guide-23.htm): UNIX, the highest byte first.
    let solaris = f.load(&["mf-solaris.toml"]).unwrap();
    assert_eq!((solaris.platform, solaris.run.is_little_endian), (Some(Platform::Unix), Some(false)));
}

/// As -freserved and -fnot-reserved of cobc: each word is a rule, and the last file wins.
#[test]
fn reserved_words() {
    let f = Folder::new("words");
    f.write("a.toml", "format = 1\nname = 'a'\n[names.words]\nexamine = 'reserved'\nFILE = 'not-reserved'\nCOMP-1 = { alias = 'display' }\n");
    f.write("b.toml", "format = 1\nname = 'b'\n[names.words]\nFILE = 'reserved'\nEXAMINE = 'unknown'\n");
    let rules = f.load(&["GC", "a.toml", "b.toml"]).unwrap();
    let words: Vec<(&str, &Word)> = rules.words.iter().map(|(w, x)| (w.as_str(), x)).collect();
    assert_eq!(words, [("COMP-1", &Word::Alias("DISPLAY".into())), ("FILE", &Word::Reserved)]);
    assert_eq!(rules.warns_after_constant_conditions, Some(true));
    for wrong in ["FOO = 'yes'", "FOO = { alias = 'A B' }", "'-FOO' = 'reserved'"] {
        f.write("c.toml", &format!("format = 1\nname = 'c'\n[names.words]\n{wrong}\n"));
        assert!(f.load(&["c.toml"]).is_err(), "{wrong}");
    }
}

#[test]
fn other_standards_of_cobc() {
    // What the programs of the probe could not measure (tests/probe.rs). Those which every program needs refuse them all;
    // the rest are of `SELDOM_NEEDED` and are asked only where a program depends on them. With -std=mvs all are known.
    let not_measured: [(&str, &[&str]); 6] = [
        (
            "GC+COBOL85",
            &[
                "run.return-code",
                "run.byte-order",
                "run.sort.missing-files",
                "run.sort.return-after-end",
            ],
        ),
        ("GC+MVS", &[]),
        ("GC+BS2000", &[]),
        ("GC+ACU", &[]),
        ("GC+RM", &[]),
        ("GC+GCOS", &["run.byte-order"]),
    ];
    for (name, expected) in not_measured {
        let rules = Rules::load(&["GC".into(), name.into()], Path::new("")).unwrap();
        let missing = rules.for_programs().err().unwrap_or_default();
        assert_eq!(missing, expected, "{name}");
    }
    // run.accept is needed only by ACCEPT from the console and SYSIN, which cobaltite-ir refuses with it.
    for name in ["GC+ACU", "GC+RM"] {
        let rules = Rules::load(&["GC".into(), name.into()], Path::new("")).unwrap();
        assert_eq!(rules.for_programs().unwrap().unknown, ["run.accept"], "{name}");
    }
}

/// Hitachi and Fujitsu have no communication module of the standard, so `run.communication` is
/// "none" from their manuals: Hitachi's CD, SEND and RECEIVE are the data communication function
/// whose meaning OpenTP1 defines (COBOL2002 言語 拡張仕様編 3021-3-605-60, chapter 8; OpenTP1 V7
/// プログラム作成リファレンス COBOL 言語編 3000-3-D55-A0, chapter 3, p. 419), and the ten modules of
/// NetCOBOL have none for communication (NetCOBOL V11.1 Language Reference B1WD-3304-05ENZ0,
/// chapter 2). Hitachi COBOL2002 has the values of section 3 of design/hitachi-execution.md, each with
/// the evidence kind that section names; what still has no value is refused where a program depends on it.
#[test]
fn hitachi_and_fujitsu_have_no_communication_module() {
    for d in [Dialect::Hitachi, Dialect::Hitachi64, Dialect::Fujitsu, Dialect::Fujitsu64] {
        let rules = Rules::of(d);
        assert_eq!(rules.run.has_communication, Some(false), "{}", d.name());
        assert_eq!(rules.known.get("run.communication").and_then(|k| k.evidence), Some(Evidence::Manual), "{}", d.name());
        let missing = rules.run.complete().unwrap_err();
        assert!(!missing.contains(&"run.communication") && missing.contains(&"run.arithmetic"), "{}: {missing:?}", d.name());
    }
    // HIT-001 (3021-3-602-50, p. 317; 3021-3-605-60, p. 455): the 50 keys of the first slice, with the kind of evidence of
    // section 3, the seven keys for files not shipped, and the only assumed rule named by `run`.
    let rules = Rules::of(Dialect::Hitachi64);
    let kind = |key: &str| rules.known.get(key).and_then(|k| k.evidence);
    let mut expected = Vec::new();
    for key in ["storage.embedded-sign", "storage.after-variable-table", "run.division-by-zero", "run.remainder", "run.max-digits", "run.return-code", "run.binary", "run.comp-5-moves", "run.size-error-decimal", "run.size-error-binary", "run.size-error-bytes", "run.not-on-size-error-alone", "run.independent-segments", "run.inspect", "run.occurs-count", "run.external-records", "run.byte-order", "run.quote", "run.screens", "run.sign-of-zero", "run.files.variable-contents", "run.files.missing-for-update", "run.files.too-large-length", "run.sort.missing-files", "run.sort.file-status", "run.sort.return-after-end", "run.abbreviated-not"] {
        expected.push((key, Evidence::Manual));
    }
    for key in ["run.invalid-zoned", "run.whole-groups", "run.search-varying", "run.set-condition", "run.collating-sequence", "run.fractional-position", "run.unstring", "run.numval-comma", "run.string-operands", "run.string-subscripts", "run.ord-and-char", "run.initialize-depending", "run.renames-moves", "run.integer-dates", "run.files.external-after-cancel", "run.sort.records", "run.sort.tables"] {
        expected.push((key, Evidence::Standard));
    }
    for key in ["run.separate-signs-without-value", "run.zoned-moves", "run.length-digits", "run.performs-left", "run.configuration"] {
        expected.push((key, Evidence::Open));
    }
    expected.push(("run.data-without-value", Evidence::Assumed));
    assert_eq!(expected.len(), 50);
    for (key, evidence) in expected {
        assert!(rules.known.contains_key(key), "{key}");
        assert_eq!(kind(key), Some(evidence), "{key}");
    }
    for key in ["declaratives-after-close", "first-declarative", "same-area", "assigned-name", "rest-of-area", "record-contains", "status"] {
        let key = format!("run.files.{key}");
        assert!(!rules.known.contains_key(&key), "{key}");
    }
    let decided = rules.for_programs().unwrap();
    for key in ["run.files.declaratives-after-close", "run.files.first-declarative", "run.files.same-area", "run.files.assigned-name", "run.files.rest-of-area", "run.files.record-contains", "run.files.status", "run.files.length-of-record"] {
        assert!(decided.unknown.contains(&key), "{key}: {:?}", decided.unknown);
    }
    assert_eq!(rules.assumed().collect::<Vec<_>>(), ["run.data-without-value"]);
}
