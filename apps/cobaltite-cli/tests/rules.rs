//! `--rules`: the rules of a compiler from files.

mod native;
mod parallel;

use std::process::Command;

#[test]
fn rules_from_files() {
    let folder = std::env::temp_dir().join(format!("cobaltite-own-rules-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let write = |name: &str, text: &str| std::fs::write(folder.join(name), text).unwrap();
    write("p.cob", "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC 9(3) COMP.\n01 B POINTER.\n");
    write("our.toml", "format = 1\nname = 'our'\nextends = ['MF']\n[storage]\naddress = 8\n[storage.binary]\nunsigned = { 9 = 4 }\n");
    write("wrong.toml", "format = 1\nname = 'wrong'\n[storage]\nadress = 8\n");
    let run = |command: &str, options: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
            .args([command, "--format", "FREE"])
            .args(options)
            .arg("p.cob")
            .current_dir(&folder)
            .output()
            .unwrap();
        (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
    };
    let sizes = |options: &[&str]| {
        let (out, err) = run("layout", options);
        let of = |name: &str| {
            let line = out.lines().find(|l| l.split_whitespace().any(|w| w == name)).unwrap_or_else(|| panic!("{out}{err}"));
            line.split_whitespace().filter_map(|w| w.parse::<u64>().ok()).nth(1)
        };
        (of("A").unwrap(), of("B").unwrap())
    };
    assert_eq!(sizes(&[]), (2, 4));
    assert_eq!(sizes(&["--rules", "our.toml"]), (4, 8));
    assert_eq!(sizes(&["--rules", "our.toml,GC"]), (2, 8));
    let (_, error) = run("layout", &["--rules", "wrong.toml"]);
    assert!(error.contains("wrong.toml, line 4: storage.adress is not a rule"), "{error}");
    // It does not say how programs behave.
    let (_, error) = run("run", &["--dialect", "FUJITSU"]);
    assert!(error.contains("not known how FUJITSU executes programs"), "{error}");
    write("p.cob", "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 T PIC X(2) VALUE 'AB'.\nPROCEDURE DIVISION.\n    INSPECT T REPLACING ALL 'A' BY 'X' ALL 'B' BY 'A'.\n    DISPLAY T.\n    STOP RUN.\n");
    write("missing.toml", "format = 1\nname = 'missing'\nextends = ['GC']\n[run]\ninspect = 'unknown'\n");
    let (_, error) = run("run", &["--rules", "missing.toml"]);
    assert!(error.contains("not known how missing executes programs: there is no rule for run.inspect"), "{error}");
    let (out, error) = run("run", &["--rules", "MF,IBM-run"]);
    assert_eq!(out.trim(), "XA", "{error}");
    let (out, error) = run("run", &["--rules", "our.toml"]);
    assert_eq!(out.trim(), "XA", "{error}");
    std::fs::remove_dir_all(&folder).unwrap();
}

/// Executed by us with the rules of a compiler, the programs of `probe` find these
/// same rules. For those of GnuCOBOL, cobc displays the same.
#[test]
fn probing_ourselves() {
    let folder = std::env::temp_dir().join(format!("cobaltite-probe-self-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let run = |arguments: &[&str]| Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).current_dir(&folder).output().unwrap();
    assert!(run(&["probe", "-o", "programs"]).status.success());
    let mut programs: Vec<_> = std::fs::read_dir(folder.join("programs")).unwrap().map(|e| e.unwrap().path()).collect();
    // The others only tell what a compiler accepts.
    programs.retain(|p| p.file_name().unwrap().to_str().unwrap().starts_with("PROBE"));
    programs.sort();
    // COMP-X; then for IBM PIC X with COMP-5, numbers which are too long, and
    // USE FOR DEBUGGING for an item, and the rest of the area after a shorter record,
    // which is undefined (PROBE35), and INITIALIZE of a group whose length varies (PROBE67); and for
    // GC what is after an OCCURS DEPENDING ON.
    let programs_not_supported = ["PROBE04", "PROBE05"];
    for (dialect, refused) in [("GC", vec!["PROBE59"]), ("IBM", vec!["PROBE03", "PROBE17", "PROBE18", "PROBE35", "PROBE58", "PROBE67"])] {
        let (mut displayed, mut not_executed) = (String::new(), Vec::new());
        // Some make files where they are executed, and one reads a line: each program has a folder
        // of its own now that they run at once, and the results are taken in the order of their names.
        let place = folder.join(dialect);
        std::fs::create_dir_all(&place).unwrap();
        std::fs::write(folder.join("input.txt"), "5\n").unwrap();
        let input = folder.join("input.txt");
        let results: Vec<(String, Option<(String, String)>)> = parallel::each(&programs, || (), |_, p| {
            let stem = p.file_stem().unwrap().to_str().unwrap().to_string();
            let here = place.join(&stem);
            std::fs::create_dir_all(&here).unwrap();
            let out = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
                // PROBE56 and PROBE58 are about USE FOR DEBUGGING.
                .args(["run", "--debugging", "--dialect", dialect, p.to_str().unwrap()])
                .current_dir(&here)
                .stdin(std::fs::File::open(&input).unwrap())
                .output()
                .unwrap();
            let text = String::from_utf8(out.stdout).unwrap();
            let not_run = (!text.contains("RULE ")).then(|| (stem, String::from_utf8(out.stderr).unwrap()));
            (text, not_run)
        });
        for (text, not_run) in results {
            if let Some(not_run) = not_run {
                not_executed.push(not_run);
            }
            displayed += &text;
        }
        assert!(!displayed.contains("NOT MEASURED"), "{dialect}: {displayed}");
        if refused.contains(&"PROBE58") {
            displayed += "RULE run.debug-subjects procedures\n";
        }
        std::fs::write(folder.join("out.txt"), &displayed).unwrap();
        let file = String::from_utf8(run(&["probe", "out.txt", "--dialect", dialect]).stdout).unwrap();
        assert!(file.contains("name = ") && file.matches("\n[").count() == 1 && file.contains("\n[evidence]"), "{dialect}: {file}\n{displayed}");
        let names: Vec<&str> = not_executed.iter().map(|n| n.0.as_str()).collect();
        let mut refused: Vec<&str> = programs_not_supported.iter().chain(&refused).copied().collect();
        refused.sort();
        assert_eq!(names, refused, "{dialect}: {not_executed:#?}");
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// What cobc 3.2 does otherwise than the COBOL 85 standard.
#[test]
fn the_standard() {
    let folder = std::env::temp_dir().join(format!("cobaltite-standard-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 A PIC X(100).\nPROCEDURE DIVISION.\n\
                  M SECTION 1.\nM1.\n    ACCEPT A.\n    DISPLAY A (81:2).\n    PERFORM S 2 TIMES.\n    STOP RUN.\n\
                  S SECTION 50.\nS1.\n    GO TO S2.\nS2.\n    DISPLAY 'FIRST'.\n    ALTER S1 TO S3.\n    GO TO S4.\nS3.\n    DISPLAY 'ALTERED'.\nS4.\n    EXIT.\n";
    std::fs::write(folder.join("p.cob"), source).unwrap();
    std::fs::write(folder.join("input.txt"), "ONE\nTWO\n").unwrap();
    let run = |dialect: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
            .args(["run", "--format", "FREE", "--dialect", dialect, "p.cob"])
            .current_dir(&folder)
            .stdin(std::fs::File::open(folder.join("input.txt")).unwrap())
            .output()
            .unwrap();
        (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
    };
    let lines = |dialect: &str| run(dialect).0.lines().map(|l| l.trim().to_string()).collect::<Vec<_>>();
    assert_eq!(lines("ISO:1985"), ["TW", "FIRST", "FIRST"], "{}", run("ISO:1985").1);
    // Nothing in its rules is only assumed.
    assert_eq!(run("ISO:1985").1, "");
    assert_eq!(lines("GC"), ["", "FIRST", "ALTERED"], "{}", run("GC").1);
    // The rules of later ones are not known, and the message says what gives them (T0415).
    let (out, error) = run("ISO:2002");
    assert_eq!(out, "");
    assert!(error.contains("The storage rules of ISO standard COBOL 2002 are not known: give them with --rules"), "{error}");
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn showing_rules() {
    let folder = std::env::temp_dir().join(format!("cobaltite-show-rules-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let evidence = "[evidence]\n'storage.address' = 'assumed'\n'run.max-digits' = 'assumed'\n";
    std::fs::write(folder.join("our.toml"), format!("format = 1\nname = 'our'\nextends = ['GC']\n[storage]\naddress = 4\n{evidence}")).unwrap();
    std::fs::write(folder.join("p.cob"), "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G.\n 05 A PIC X.\n 05 B POINTER.\nPROCEDURE DIVISION.\n    DISPLAY 'X'.\n    STOP RUN.\n").unwrap();
    let run = |arguments: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).current_dir(&folder).output().unwrap();
        (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
    };
    let (shown, _) = run(&["rules", "--rules", "our.toml"]);
    let line = |key: &str| shown.lines().find(|l| l.starts_with(&format!("{key} "))).unwrap().split_whitespace().collect::<Vec<_>>();
    let address = line("storage.address");
    assert!(address[1] == "assumed" && address[2].ends_with("our.toml") && address[3] == "4", "{address:?}");
    assert_eq!(line("storage.index")[1..], ["measured", "GC", "4"]);
    let (layout, _) = run(&["layout", "--format", "FREE", "--rules", "our.toml", "p.cob"]);
    let items: Vec<&str> = layout.lines().skip(2).map(|l| l.split_whitespace().next().unwrap()).collect();
    assert_eq!(items, ["0!", "0", "1!"], "{layout}");

    let (mf, _) = run(&["rules", "--dialect", "MF"]);
    assert!(mf.lines().any(|l| l.starts_with("compare.alphanumeric.pointer ") && l.ends_with(" ?")), "{mf}");
    let (out, warning) = run(&["run", "--format", "FREE", "--rules", "our.toml", "p.cob"]);
    assert_eq!((out.trim(), warning.trim().rsplit(": ").next()), ("X", Some("run.max-digits, storage.address")));
    std::fs::remove_dir_all(&folder).unwrap();
}

/// `--dialect MF:VC-2.3-U2` without --rules, and `dialect = "MF:VC-2.3-U2"` in cobaltite.toml (T0415): a version has the
/// storage rules of its dialect where they are known to hold there (cobaltite_rules::storage_checked): the
/// storage pages of Micro Focus 2.1 to 2.3 Update 2 say what MF.toml says (HRCDRHCDIR61, HRCDRHCDIR1T,
/// HRCDRHCDIR83, HRLHLHPDF40N, HRLHLHPDF40Q, HRLHLHCLANU935, HRLHLHCLANU933, HRCDRHCDIR4N, HRLHLHEDBC0O);
/// so do those of 8.0 to 10.0 (10.0: Db5HBKCaSkXQZ2eBDb04gA); IBM.toml is of 6.4. layout,
/// rules, check and run take those, with --json too, as with --dialect MF. Other versions (MF:SX-4.0-SP2,
/// IBM:6.2), and dialects without storage rules, are refused by layout, run and rules before anything is read,
/// on the command line and through a project alike, with the setting which gives them; check goes on.
#[test]
fn dialect_with_a_version_has_its_storage_rules() {
    let folder = std::env::temp_dir().join(format!("cobaltite-dialect-version-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let program = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. P.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9(3) COMP VALUE 250.
       PROCEDURE DIVISION.
           ADD 1 TO A.
           DISPLAY A.
           STOP RUN.
";
    std::fs::write(folder.join("P.cbl"), program).unwrap();
    let cobaltite = |arguments: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).current_dir(&folder).output().unwrap();
        (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap(), out.status.code())
    };
    let json = |arguments: &[&str]| {
        let (out, error, code) = cobaltite(arguments);
        let document: serde_json::Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{arguments:?}: {e}: {out}{error}"));
        (document, code)
    };
    let has_storage_warning = |check: &serde_json::Value| {
        let all = check["diagnostics"].as_array().cloned().unwrap_or_default();
        all.iter().any(|d| d["id"] == "check.dialect.storage-unchecked" && d["kind"] == "uncertain" && d["severity"] == "warning")
    };
    let size_of_a = |out: &str| {
        let line = out.lines().find(|l| l.split_whitespace().any(|w| w == "A")).unwrap_or_else(|| panic!("{out}"));
        line.split_whitespace().filter_map(|w| w.parse::<u64>().ok()).nth(1)
    };
    for dialect in [
        "MF:VC-2.3-U2", "MF:LEVEL-18", "MF:VC-2.1", "MF:VC-2.3-U1", "MF:VC-8.0", "MF:VC-9.0", "MF:VC-9.0-PU3", "MF:VC-10.0", "MF:LEVEL-22", "MF:LEVEL-23", "IBM:6.4",
    ] {
        let plain = dialect.split(':').next().unwrap();
        // layout: the storage rules of the dialect, 2 bytes for PIC 9(3) COMP in both.
        let (out, error, code) = cobaltite(&["layout", "--dialect", dialect, "P.cbl"]);
        assert_eq!((code, size_of_a(&out)), (Some(0), Some(2)), "{dialect}: {out}{error}");
        assert_eq!(out, cobaltite(&["layout", "--dialect", plain, "P.cbl"]).0, "{dialect}");
        let (out, error, code) = cobaltite(&["rules", "--dialect", dialect]);
        assert!(code == Some(0) && out.lines().any(|l| l.starts_with("storage.address ")), "{dialect}: {out}{error}");
        let (check, code) = json(&["check", "--json", "--dialect", dialect, "P.cbl"]);
        assert_eq!((code, &check["summary"]["errors"]), (Some(0), &serde_json::json!(0)), "{dialect}: {check}");
        assert!(!has_storage_warning(&check), "{dialect}: {check}");
        let (run, code) = json(&["run", "--json", "--dialect", dialect, "P.cbl"]);
        assert_eq!((code, &run["end"], &run["output"]), (Some(0), &serde_json::json!("returned"), &serde_json::json!("251\n")), "{dialect}: {run}");
        let (same, _) = json(&["run", "--json", "--dialect", plain, "P.cbl"]);
        assert_eq!((&run["output"], &run["exit"]), (&same["output"], &same["exit"]), "{dialect}");
        // Without --json alike.
        let (out, error, code) = cobaltite(&["run", "--dialect", dialect, "P.cbl"]);
        assert_eq!((code, out.trim()), (Some(0), "251"), "{dialect}: {error}");
        // A patch which is not listed is the release before it, and says so.
        assert_eq!(error.contains("MF:VC-9.0-PU3 is a patch which is not listed: it is taken as MF:VC-9.0"), dialect == "MF:VC-9.0-PU3", "{dialect}: {error}");
    }
    // FUJITSU:10.2, whose COBOL文法書 (B1WD-1361-03Z0, 1.3.5, 5.4.12, 5.4.15) FUJITSU.toml is: laid out as FUJITSU,
    // with no warning of check. Fujitsu has no rules for running.
    let (out, error, code) = cobaltite(&["layout", "--dialect", "FUJITSU:10.2", "P.cbl"]);
    assert_eq!((code, size_of_a(&out)), (Some(0), Some(2)), "{out}{error}");
    assert_eq!(out, cobaltite(&["layout", "--dialect", "FUJITSU", "P.cbl"]).0);
    let (check, code) = json(&["check", "--json", "--dialect", "FUJITSU:10.2", "P.cbl"]);
    assert!(code == Some(0) && !has_storage_warning(&check), "{check}");

    // layout does not take --project at all, so it lays out nothing by the settings of a project.
    std::fs::write(folder.join("cobaltite.toml"), "[source]\ndialect = \"MF:SX-4.0-SP2\"\n").unwrap();
    let (out, error, code) = cobaltite(&["layout", "--project", ".", "P.cbl"]);
    assert_eq!((out.as_str(), code), ("", Some(2)), "{error}");
    assert!(error.starts_with("--project is only for check,"), "{error}");

    // The same from cobaltite.toml.
    for dialect in ["MF:VC-2.3-U2", "MF:VC-9.0"] {
        std::fs::write(folder.join("cobaltite.toml"), format!("[source]\ndialect = \"{dialect}\" # production\n")).unwrap();
        let (check, code) = json(&["check", "--json", "--project", ".", "P.cbl"]);
        assert_eq!((code, &check["summary"]["errors"]), (Some(0), &serde_json::json!(0)), "{dialect}: {check}");
        assert!(!has_storage_warning(&check), "{dialect}: {check}");
        let (run, code) = json(&["run", "--json", "--project", ".", "P.cbl"]);
        assert_eq!((code, &run["end"], &run["output"]), (Some(0), &serde_json::json!("returned"), &serde_json::json!("251\n")), "{dialect}: {run}");
    }
    // A version which is not one: refused with its line, nothing run.
    std::fs::write(folder.join("cobaltite.toml"), "[source]\nformat = \"fixed\"\ndialect = \"MF:2.4\"\n").unwrap();
    let (out, error, code) = cobaltite(&["run", "--project", ".", "P.cbl"]);
    assert_eq!((out.as_str(), code), ("", Some(2)), "{error}");
    assert!(error.contains("line 3: unknown version in dialect = \"MF:2.4\""), "{error}");
    // A version where the storage rules are not known: run refuses it before anything is read or run, with dialect
    // and syntax alike; check goes on.
    for toml in ["[source]\ndialect = \"MF:SX-4.0-SP2\"\n", "[source]\ndialect = \"mf\"\nsyntax = \"MF:LEVEL-12\"\n", "[source]\ndialect = \"IBM:6.2\"\n"] {
        std::fs::write(folder.join("cobaltite.toml"), toml).unwrap();
        let (out, error, code) = cobaltite(&["run", "--project", ".", "P.cbl"]);
        assert_eq!((out.as_str(), code), ("", Some(2)), "{toml}: {error}");
        assert!(error.contains("P.cbl: The storage rules of ") && error.contains("give them with `rules` in cobaltite.toml"), "{toml}: {error}");
        let (check, code) = json(&["check", "--json", "--project", ".", "P.cbl"]);
        assert_eq!((code, &check["summary"]["errors"]), (Some(0), &serde_json::json!(0)), "{toml}: {check}");
        assert!(has_storage_warning(&check), "{toml}: {check}");
    }
    // With rules the project gives them.
    std::fs::write(folder.join("cobaltite.toml"), "[source]\ndialect = \"MF:SX-4.0-SP2\"\nrules = [\"MF\"]\n").unwrap();
    let (out, error, code) = cobaltite(&["run", "--project", ".", "P.cbl"]);
    assert_eq!((code, out.trim()), (Some(0), "251"), "{error}");
    std::fs::remove_file(folder.join("cobaltite.toml")).unwrap();

    // Without storage rules: refused before anything is read or run, naming --rules.
    // A version where they are not known to hold: refused alike, naming the versions where they are; check goes on
    // with those of the dialect, as before.
    for (command, dialect) in [("layout", "MF:SX-4.0-SP2"), ("run", "IBM:6.2"), ("rules", "MF:VC-3.0"), ("run", "MF:LEVEL-12"), ("layout", "FUJITSU:12")] {
        let (out, error, code) = cobaltite(&[command, "--dialect", dialect, "P.cbl"]);
        assert_eq!((out.as_str(), code), ("", Some(2)), "{command} {dialect}: {error}");
        assert!(error.contains(" are not known: give them with --rules") && error.contains("known to hold only at MF:VC-2.1,"), "{command} {dialect}: {error}");
    }
    // The releases of Micro Focus between those which were read, and their levels, by every command which asks.
    for dialect in ["MF:VC-3.0", "MF:VC-4.0", "MF:VC-5.0", "MF:VC-6.0", "MF:VC-7.0", "MF:LEVEL-19", "MF:LEVEL-20", "MF:LEVEL-21"] {
        for command in [&["run"][..], &["compile", "--emit-llvm", "-o", "P"], &["java"], &["layout"], &["rules"]] {
            let (out, error, code) = cobaltite(&[command, &["--dialect", dialect, "P.cbl"]].concat());
            assert_eq!((out.as_str(), code), ("", Some(2)), "{command:?} {dialect}: {error}");
            assert!(error.contains(" are not known: give them with --rules") && error.contains("MF:VC-2.3-U2, MF:VC-8.0, MF:VC-9.0, MF:VC-10.0, MF:VC-11.0, MF:VC-12.0,"), "{command:?} {dialect}: {error}");
        }
        assert!(!folder.join("P.ll").exists(), "{dialect}");
        let (check, code) = json(&["check", "--json", "--dialect", dialect, "P.cbl"]);
        assert!(code == Some(0) && has_storage_warning(&check), "{dialect}: {check}");
        let (out, error, code) = cobaltite(&["run", "--dialect", dialect, "--rules", "MF", "P.cbl"]);
        assert_eq!((code, out.trim()), (Some(0), "251"), "{dialect}: {error}");
    }
    // check warns (check.dialect.storage-unchecked, uncertain), in the text and with --json.
    let (check, code) = json(&["check", "--json", "--dialect", "MF:SX-4.0-SP2", "P.cbl"]);
    assert_eq!((code, &check["summary"]["errors"]), (Some(0), &serde_json::json!(0)), "{check}");
    assert!(has_storage_warning(&check), "{check}");
    let (_, error, code) = cobaltite(&["check", "--dialect", "MF:SX-4.0-SP2", "P.cbl"]);
    assert_eq!(code, Some(0), "{error}");
    assert!(error.contains("P.cbl: warning: The storage rules of Micro Focus Server Express 4.0 SP2") && error.contains("check uses the built-in ones of the dialect"), "{error}");
    // A version of Fujitsu that was not checked: check takes the built-in rules of Fujitsu, not those of IBM, and warns.
    let (check, code) = json(&["check", "--json", "--dialect", "FUJITSU:12", "P.cbl"]);
    assert_eq!((code, &check["summary"]["errors"]), (Some(0), &serde_json::json!(0)), "{check}");
    assert!(has_storage_warning(&check), "{check}");
    for (command, dialect, title) in [("layout", "ILE", "IBM ILE COBOL"), ("run", "ISO:2014", "ISO standard COBOL 2014"), ("rules", "ACU", "ACUCOBOL-GT"), ("layout", "TANDEM", "HP NonStop COBOL")] {
        let (out, error, code) = cobaltite(&[command, "--dialect", dialect, "P.cbl"]);
        assert_eq!((out.as_str(), code), ("", Some(2)), "{command} {dialect}: {error}");
        let message = format!("The storage rules of {title} are not known: give them with --rules, as a rule file or the built-in rules of a dialect");
        assert!(error.contains(&message), "{command} {dialect}: {error}");
    }
    // With --rules they are known.
    let (out, error, code) = cobaltite(&["run", "--dialect", "ISO:2014", "--rules", "MF", "P.cbl"]);
    assert_eq!((code, out.trim()), (Some(0), "251"), "{error}");
    std::fs::remove_dir_all(&folder).unwrap();
}

/// From 8.0 on a release has the storage rules without --rules, and with them its own differences and refusals: with a mainframe dialect a
/// PROCEDURE-POINTER has 8 bytes (HRLHLHCLANU945; 10.0: 0SyDa5msdaPYN38zjsxTmg), which depends on the platform at 2.3; a FUNCTION-POINTER has
/// no size in any page, and DISPSIGN"ROCKET" came with 11.0.
#[test]
fn releases_from_8_0_have_storage_rules_hrlhlhclanu945() {
    let folder = std::env::temp_dir().join(format!("cobaltite-releases-storage-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let program = |set: &str, data: &str, statements: &str| {
        format!("{set}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{data}       PROCEDURE DIVISION.\n{statements}           GOBACK.\n")
    };
    let set = "      $SET DIALECT\"ENTCOBOL\" NOOUTDD\n";
    let pointer = "       01 G.\n         05 P PROCEDURE-POINTER.\n         05 Q PIC X.\n         05 R PIC N(2).\n";
    std::fs::write(folder.join("pointer.cbl"), program(set, pointer, "")).unwrap();
    std::fs::write(folder.join("function.cbl"), program("", "       01 P FUNCTION-POINTER.\n       01 N PIC 99.\n", "           MOVE LENGTH OF P TO N\n           DISPLAY N\n")).unwrap();
    std::fs::write(folder.join("rocket.cbl"), program(&set.replace("NOOUTDD", "NOOUTDD DISPSIGN\"ROCKET\""), "       01 N PIC S9(3) VALUE -12.\n", "           DISPLAY N\n")).unwrap();
    let cobaltite = |arguments: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments).current_dir(&folder).env_remove("COBDIR").env_remove("COBOPT").output().unwrap();
        (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap(), out.status.code())
    };
    // The words in front of the name of the item, below the name of the program: its offset and length.
    let place = |out: &str, item: &str| {
        let line = out.lines().skip(1).find(|l| l.split_whitespace().any(|w| w == item)).unwrap_or_else(|| panic!("{item}: {out}"));
        line.split_whitespace().take(2).map(String::from).collect::<Vec<_>>()
    };
    for dialect in ["MF:VC-8.0", "MF:VC-9.0", "MF:VC-10.0"] {
        let (out, error, code) = cobaltite(&["layout", "--dialect", dialect, "pointer.cbl"]);
        assert_eq!(code, Some(0), "{dialect}: {out}{error}");
        assert_eq!([place(&out, "P"), place(&out, "Q"), place(&out, "R")], [["0", "8"], ["8", "1"], ["9", "4"]], "{dialect}: {out}{error}");
    }
    let (out, error, _) = cobaltite(&["layout", "--dialect", "MF:VC-2.3-U2", "pointer.cbl"]);
    assert_eq!(place(&out, "P")[1], "?", "{out}{error}");

    let (function, rocket) = ("the length of P is not known: the rules of MF do not tell the size of USAGE FUNCTION-POINTER", "which came with Visual COBOL and Enterprise Developer 11.0");
    for (file, dialect, why) in [("function.cbl", "MF:VC-9.0", function), ("rocket.cbl", "MF:VC-9.0", rocket), ("rocket.cbl", "MF:VC-10.0", rocket)] {
        for command in [&["run"][..], &["compile", "--emit-llvm", "-o", "P"], &["java"]] {
            for rules in [&[][..], &["--rules", "MF"]] {
                let (out, error, code) = cobaltite(&[command, &["--dialect", dialect], rules, &[file]].concat());
                assert!(out.is_empty() && code != Some(0), "{command:?} {dialect} {file} {rules:?}: {out}{error}");
                assert!(error.contains(why) && !error.contains("The storage rules of"), "{command:?} {dialect} {file} {rules:?}: {error}");
            }
        }
    }

    // rules --why tells whether the pages of the release were read.
    for (options, checked) in [(&["--dialect", "MF:VC-9.0"][..], true), (&["--dialect", "MF:VC-7.0", "--rules", "MF"], false)] {
        let (out, error, code) = cobaltite(&[&["rules", "--why", "storage.address", "--json"], options].concat());
        let document: serde_json::Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{options:?}: {e}: {out}{error}"));
        assert_eq!((code, &document["storage_checked"]), (Some(0), &serde_json::json!(checked)), "{options:?}: {document}");
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// An unknown version in `syntax` of a rule file is refused with its line, also where `--dialect` gives the dialect, and
/// nothing is run (docs/execution/semantic-rules.md).
#[test]
fn unknown_version_in_a_rule_file() {
    let folder = std::env::temp_dir().join(format!("cobaltite-rules-version-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("p.cob"), "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    DISPLAY 'RUN'.\n    STOP RUN.\n").unwrap();
    let run = |syntax: &str, options: &[&str]| {
        std::fs::write(folder.join("our.toml"), format!("format = 1\nname = 'our'\nextends = ['MF']\nsyntax = '{syntax}'\n")).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
            .args(["run", "--format", "FREE", "--rules", "our.toml"])
            .args(options)
            .arg("p.cob")
            .current_dir(&folder)
            .env_remove("COBDIR")
            .env_remove("COBOPT")
            .output()
            .unwrap();
        (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap(), out.status.code())
    };
    for options in [&["--dialect", "MF"][..], &["--dialect", "MF:VC-2.3-U2"], &[]] {
        let (out, error, code) = run("MF:2.4", options);
        assert_eq!((out.as_str(), code), ("", Some(2)), "{options:?}: {error}");
        assert!(error.contains("our.toml, line 4: syntax is MF:2.4, but MF has no version \"2.4\": it has "), "{options:?}: {error}");
        let (out, error, code) = run("mf:vc-2.3-u2", options);
        assert_eq!((out.trim(), code), ("RUN", Some(0)), "{options:?}: {error}");
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// The run of Micro Focus names a rule as only assumed where the program uses it in a part which no page settles, and not in every run:
/// nothing for DISPLAY of characters and of USAGE DISPLAY (gwe1742953112886_2), for a file and its status (lnq1742953084718, fhname 3.2.2) and
/// for the end of RETURN; the platform for CALL (HRCDRHCDIR1R), the machine for COMP-5 (bhx1742953021833, prenvi), and the digits of what is
/// shown but S9(4) and S9(9) COMP-5 (prh2cp, kft1742952402734). What takes each away is what docs/execution/semantic-rules.md says.
#[test]
fn assumed_rules_are_told_where_a_program_uses_them() {
    let folder = std::env::temp_dir().join(format!("cobaltite-assumed-rules-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let native: Option<Vec<&str>> = native::options().ok().map(|n| n.iter().map(String::as_str).chain(["-o", "program"]).collect());
    let guide = include_str!("../../../docs/execution/semantic-rules.md").replace("\r\n", "\n");
    let blocks: Vec<&str> = guide.split("```toml\n").skip(1).map(|b| b.split("```").next().unwrap()).collect();
    let machine = blocks.iter().find(|b| b.starts_with("format = 1\nname = \"our-machine\"")).expect("the guide has our-machine.toml");
    std::fs::write(folder.join("our-machine.toml"), machine).unwrap();
    let mf = ["--dialect", "MF"];
    let ours = ["--rules", "our-machine.toml"];
    let file = "       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n           SELECT F ASSIGN TO WHERE-IT-IS FILE STATUS IS S.\n       \
                DATA DIVISION.\n       FILE SECTION.\n       FD F.\n       01 R PIC X(5).\n";
    let data = "       DATA DIVISION.\n";
    for (before, items, procedure, options, output, told) in [
        (data, "01 A PIC X(3) VALUE 'AB'.", "DISPLAY A", &mf[..], "AB \n", ""),
        (data, "01 A PIC S9(3) VALUE -5.", "DISPLAY A", &mf, "005-\n", ""),
        (file, "01 S PIC XX.", "MOVE 'no-such' TO WHERE-IT-IS OPEN INPUT F DISPLAY S", &mf, "35\n", ""),
        (data, "01 A PIC S9(4) COMP-5 VALUE 7.", "DISPLAY A", &mf, "+00007\n", "run.byte-order"),
        (data, "01 A PIC S9(9) COMP-5 VALUE -1.", "DISPLAY A", &mf, "-0000000001\n", "run.byte-order"),
        (data, "01 A PIC S9(4) COMP-5 VALUE 7.", "DISPLAY A", &ours, "+00007\n", ""),
        (data, "01 A PIC 9(4) COMP-5 VALUE 7.", "DISPLAY A", &mf, "00007\n", "run.byte-order, run.display-comp-5"),
        (data, "01 A PIC S9(9) COMP VALUE 7.", "DISPLAY A", &mf, "+000000007\n", "run.display-numbers"),
        (data, "01 A PIC S9(3) VALUE -5.", "DISPLAY A", &["--dialect", "MF:VC-2.3-U2"], "005-\n", "run.display-numbers"),
        (data, "01 A PIC S9(3) VALUE -5.", "DISPLAY A", &["--dialect", "MF:VC-11.0"], "005-\n", ""),
        (data, "01 A PIC S9(3) COMP-3 VALUE -5.", "DISPLAY A", &mf, "-005\n", "run.display-numbers"),
        (data, "01 A PIC X COMP-X VALUE 13.", "DISPLAY A", &mf, "013\n", ""),
        (data, "01 A PIC X(2) COMP-X VALUE 13.", "DISPLAY A", &mf, "00013\n", "run.display-comp-5"),
        (data, "01 A PIC X.", "CANCEL 'NONE'", &mf, "", "run.program-names"),
        (data, "01 A PIC X.", "CANCEL 'NONE'", &ours, "", ""),
        (data, "01 A PIC X.", "CANCEL 'NONE'", &["--dialect", "MF", "--directives", "NOCASE"], "", ""),
        (data, "01 A PIC X.", "CANCEL 'NONE'", &["--dialect", "MF", "--directives", "CASE"], "", ""),
    ] {
        let source = format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n{before}       WORKING-STORAGE SECTION.\n       {items}\n       PROCEDURE DIVISION.\n           {}.\n           STOP RUN.\n", procedure.replace(" DISPLAY", "\n           DISPLAY").replace(" OPEN", "\n           OPEN"));
        std::fs::write(folder.join("p.cbl"), source).unwrap();
        let what = format!("{items} {procedure} {options:?}");
        let note = if told.is_empty() { String::new() } else { format!("What the program does may depend on rules which are only assumed: {told}\n") };
        for (command, more) in [("run", Some(vec![])), ("compile", native.clone())] {
            let Some(more) = more else { continue };
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg(command).args(options).arg("p.cbl").args(more).current_dir(&folder).output().unwrap();
            let (out, errors) = (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned());
            assert!(o.status.success() && errors == note, "{command} {what}: {out}{errors}");
            assert!(command == "compile" || out == output, "{command} {what}: {out:?}");
        }
        // Java tells it when it translates, beside notes of its own, as that CANCEL is left out.
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg("java").args(options).args(["p.cbl", "-o", "java"]).current_dir(&folder).output().unwrap();
        let errors = String::from_utf8_lossy(&o.stderr).into_owned();
        let of_rules: String = errors.lines().filter(|l| l.contains("only assumed")).map(|l| format!("{l}\n")).collect();
        assert!(o.status.success() && of_rules == note, "java {what}: {errors}");
        let o = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--json"]).args(options).arg("p.cbl").current_dir(&folder).output().unwrap();
        let json = String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
        assert_eq!(json.contains("run.rules.assumed"), !told.is_empty(), "{what}: {json}");
        assert!(told.is_empty() || json.contains(&format!("{}\"", note.trim_end())), "{what}: {json}");
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// `run.moved-floats`, which is only assumed for IBM (no page tells whether the digits which do not fit into a COMP-1 or COMP-2 item
/// are rounded), is told where the program gives such an item a number, and nowhere else (docs/execution/semantic-rules.md). Where it
/// is unknown, as with GC+COBOL85 (COMP-2 was not measured there), such a program is refused before it runs, and only such a one.
#[test]
fn moved_floats_are_told_where_a_program_has_them() {
    let folder = std::env::temp_dir().join(format!("cobaltite-moved-floats-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let cobaltite = |command: &str, options: &[&str], more: &[&str], data: &str, procedure: &str| {
        let source = format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 N PIC 9V9 VALUE 1.\n{data}       \
             PROCEDURE DIVISION.\n           {procedure}\n           DISPLAY N.\n           STOP RUN.\n"
        );
        std::fs::write(folder.join("p.cbl"), source).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).arg(command).args(options).arg("p.cbl").args(more).current_dir(&folder).output().unwrap();
        (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap(), out.status.success())
    };
    let float = "       01 D COMP-2.\n";
    let with_value = "       01 D COMP-2 VALUE 2.5E0.\n";
    let ibm = ["--dialect", "IBM"];
    let native: Option<Vec<&str>> = native::options().ok().map(|n| n.iter().map(String::as_str).chain(["-o", "program"]).collect());
    let silent = [
        ("", "MOVE 2.3 TO N"),
        // Such an item, but no number is moved into it: a computed one is stored by other rules, and 0 is exact.
        (float, "COMPUTE D = 2.5"),
        (float, "MOVE ZERO TO D MOVE 0 TO D INITIALIZE D"),
    ];
    for (data, procedure) in silent {
        for (command, more) in [("run", Some(vec![])), ("compile", native.clone()), ("java", Some(vec!["-o", "java"])), ("check", Some(vec![]))] {
            let Some(more) = more else { continue };
            let (out, error, is_right) = cobaltite(command, &ibm, &more, data, procedure);
            assert!(is_right && !format!("{out}{error}").contains("assumed"), "{command} {data}{procedure}: {out}{error}");
        }
    }
    // MDN-075: `java` tells it too, when it translates, and once.
    let told = "What the program does may depend on rules which are only assumed: run.moved-floats\n";
    for (data, procedure) in [(float, "MOVE 2.3 TO D MOVE D TO N"), (with_value, "MOVE D TO N")] {
        for (command, more) in [("run", Some(vec![])), ("compile", native.clone()), ("java", Some(vec!["-o", "java"]))] {
            let Some(more) = more else { continue };
            let (out, error, is_right) = cobaltite(command, &ibm, &more, data, procedure);
            // The line on assumed rules appears once, also where a command writes notes of its own on the error output (as Java's translation does).
            let of_rules: String = error.lines().filter(|l| l.contains("only assumed")).map(|l| format!("{l}\n")).collect();
            assert!(is_right && of_rules == told, "{command} {data}{procedure}: {out}{error}");
        }
    }
    // The guide quotes the line, in each language. With RM/COBOL the order of the bytes is assumed, which this program does not use; with
    // GnuCOBOL nothing is.
    for page in [include_str!("../../../docs/using/rule-files.md"), include_str!("../../../docs/zh/using/rule-files.md"), include_str!("../../../docs/ja/using/rule-files.md")] {
        assert!(page.replace('\r', "").contains(&format!("```text\n{told}```")), "{page}");
    }
    let (out, error, is_right) = cobaltite("run", &["--dialect", "RM"], &[], "", "DISPLAY N");
    assert!(is_right && error.is_empty(), "{out}{error}");
    for (command, more) in [("run", vec![]), ("java", vec!["-o", "java"])] {
        let (out, error, is_right) = cobaltite(command, &["--dialect", "GC"], &more, float, "MOVE 2.3 TO D MOVE D TO N");
        assert!(is_right && !error.contains("assumed"), "{command}: {out}{error}");
    }
    // The rules of GC+COBOL85 and GC+GCOS leave more open, which all programs need: here the values of GC for them, and its DISPLAY, which Java has.
    std::fs::write(
        folder.join("rest.toml"),
        "format = 1\nname = 'rest'\n[run]\ndisplay-numbers = 'readable'\nreturn-code = 's9(9)-comp-5'\ncomp-5 = 'by-bytes'\nfloating-point = 'binary'\ndisplay-comp-5 = 'as-integer'\n\
         byte-order = 'little-endian'\n[run.files]\nlength-of-record = 'alone'\n[run.sort]\nmissing-files = 'left-out'\nsort-return = 'own'\nreturn-after-end = 'at-end'\n",
    )
    .unwrap();
    for (rules, float, refusal) in [
        ("GC,GC+COBOL85,rest.toml", "COMP-2", "there is no rule for run.moved-floats"),
        // COMP-2 is BINARY-LONG there, and COMP-9 is FLOAT, which is not executed at all.
        ("GC,GC+GCOS,rest.toml", "COMP-9", "not supported: D has USAGE FLOAT"),
    ] {
        let options = ["--rules", rules];
        for (command, more) in [("run", Some(vec![])), ("compile", native.clone()), ("java", Some(vec!["-o", "java"]))] {
            let Some(more) = more else { continue };
            let (out, error, is_right) = cobaltite(command, &options, &more, "", "MOVE 2.3 TO N");
            assert!(is_right && !error.contains("moved-floats"), "{command} {rules}: {out}{error}");
            let (out, error, is_right) = cobaltite(command, &options, &more, &format!("       01 D {float}.\n"), "MOVE 2.3 TO D MOVE D TO N");
            assert!(!is_right && out.is_empty() && error.contains(refusal), "{command} {rules}: {out}{error}");
        }
    }
    let (_, error, is_right) = cobaltite("run", &["--rules", "GC,GC+COBOL85,rest.toml"], &[], "       01 D COMP-2 VALUE 2.5.\n", "MOVE D TO N");
    assert!(!is_right && error.contains("there is no rule for run.moved-floats"), "{error}");
    std::fs::remove_dir_all(&folder).unwrap();
}
