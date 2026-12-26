//! `--unspecified` and `[unspecified]` of a project on the command line (docs/unspecified-behaviour.md,
//! "Configuration"): what is not a policy is refused with exit code 2 before anything is read.

use std::path::PathBuf;
use std::process::{Command, Output};

const PROGRAM: &str = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. A.\n       PROCEDURE DIVISION.\n           DISPLAY 'A'.\n           STOP RUN.\n";

fn folder(name: &str, project: Option<&str>) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("unspecified-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("A.cbl"), PROGRAM).unwrap();
    if let Some(text) = project {
        std::fs::write(dir.join("cobaltite.toml"), text).unwrap();
    }
    dir
}

fn cobaltite(dir: &PathBuf, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).current_dir(dir).output().unwrap()
}

#[test]
fn unspecified_option_takes_levels_and_keys() {
    let dir = folder("option", None);
    for good in [&["check", "--unspecified", "unguaranteed", "A.cbl"][..], &["run", "--unspecified", "URR035=unguaranteed", "--unspecified", "undefined=refuse", "A.cbl"]] {
        let out = cobaltite(&dir, good);
        assert_eq!(out.status.code(), Some(0), "{good:?}: {}", String::from_utf8_lossy(&out.stderr));
    }
    for (bad, told) in [
        (&["check", "--unspecified", "maybe", "A.cbl"][..], "--unspecified maybe"),
        (&["check", "--unspecified", "UZZ001=refuse", "A.cbl"], "--unspecified UZZ001=refuse"),
        (&["lint", "--unspecified", "refuse", "A.cbl"], "--unspecified is only for"),
    ] {
        let out = cobaltite(&dir, bad);
        assert_eq!(out.status.code(), Some(2), "{bad:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains(told), "{bad:?}: {}", String::from_utf8_lossy(&out.stderr));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn unspecified_of_a_project_is_checked() {
    let dir = folder("project-good", Some("[unspecified]\ndefault = \"refuse\"\nrules = { UMQ = \"measured\" }\n"));
    let out = cobaltite(&dir, &["check", "--project", ".", "A.cbl"]);
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    let _ = std::fs::remove_dir_all(&dir);
    let dir = folder("project-bad", Some("[unspecified]\nrules = { UMQ001 = \"sometimes\" }\n"));
    let out = cobaltite(&dir, &["check", "--project", ".", "A.cbl"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("[unspecified]"), "{}", String::from_utf8_lossy(&out.stderr));
    let _ = std::fs::remove_dir_all(&dir);
}

/// URR020: whether a contained program has its own SORT-RETURN is told by no manual of Micro Focus (HRLHLHCLANU020).
/// `run` refuses the program by default, with the code and how to accept it; with `URR020=unguaranteed` it runs
/// with the recorded choice and gives a warning of kind `unspecified`, once for the file.
#[test]
fn run_takes_the_policy_for_run_time_rules_hrlhlhclanu020() {
    let dir = folder("sort-return", None);
    let source = std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../crates/cobaltite-rules/probe/PROBE29.cbl")).unwrap();
    std::fs::write(dir.join("S.cbl"), source).unwrap();
    let out = cobaltite(&dir, &["run", "--dialect", "mf", "S.cbl"]);
    let errors = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{errors}");
    assert!(errors.contains("there is no rule for run.sort.sort-return (URR020 ") && errors.contains("--unspecified URR020=<level>"), "{errors}");
    let out = cobaltite(&dir, &["run", "--dialect", "mf", "--unspecified", "URR020=unguaranteed", "S.cbl"]);
    let errors = String::from_utf8_lossy(&out.stderr);
    assert_eq!((out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned()), (Some(0), "RULE run.sort.sort-return own\n".to_string()), "{errors}");
    assert_eq!(errors.matches("warning: URR020 unspecified.run.sort-return-mf, unknown: ").count(), 1, "{errors}");
    let out = cobaltite(&dir, &["run", "--json", "--dialect", "mf", "--unspecified", "URR020=unguaranteed", "S.cbl"]);
    let document: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let points: Vec<&serde_json::Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["kind"] == "unspecified").collect();
    assert_eq!(points.len(), 1, "{document}");
    let point = &points[0];
    assert_eq!([&point["id"], &point["severity"], &point["level"], &point["position"]["file"]], ["URR020", "warning", "unguaranteed", "S.cbl"], "{point}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `java` takes the same decision for URR020 (HRLHLHCLANU020) and gives the same warning of kind `unspecified`,
/// once for the file, when the policy accepts the point; none while it is refused.
#[test]
fn java_warns_of_accepted_run_time_points_hrlhlhclanu020() {
    let dir = folder("java", None);
    let out = cobaltite(&dir, &["java", "--dialect", "mf", "--unspecified", "URR020=unguaranteed", "A.cbl"]);
    let errors = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{errors}");
    assert_eq!(errors.matches("A.cbl: warning: URR020 unspecified.run.sort-return-mf, unknown: ").count(), 1, "{errors}");
    let out = cobaltite(&dir, &["java", "--dialect", "mf", "A.cbl"]);
    let errors = String::from_utf8_lossy(&out.stderr);
    assert_eq!((out.status.code(), errors.contains("warning: URR")), (Some(0), false), "{errors}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// UAR001: no page of Micro Focus tells which digits a COMP-1 or COMP-2 item gives the register of 40 digits of
/// ARITHMETIC"MF", nor how a result is stored into one (HRLHLPDF603S005). `run` refuses the program by default before it
/// shows anything, with the code, as an error of kind `unspecified`; with `UAR001=unguaranteed` it runs with one warning
/// (the values: `tests/compile/floats-uar001-mf.cbl`, which the compiled program shares).
#[test]
fn run_refuses_floating_items_of_micro_focus_by_default_uar001_hrlhlpdf603s005() {
    let dir = folder("floats", None);
    let source = std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/compile/floats-uar001-mf.cbl")).unwrap();
    std::fs::write(dir.join("F.cbl"), source).unwrap();
    let out = cobaltite(&dir, &["run", "--dialect", "mf", "F.cbl"]);
    let errors = String::from_utf8_lossy(&out.stderr);
    assert_eq!((out.status.code(), out.stdout.is_empty()), (Some(1), true), "{errors}");
    assert!(errors.contains("computing with G, as it is not known how Micro Focus converts COMP-1 and COMP-2 (UAR001 ") && errors.contains("--unspecified UAR001=<level> accepts it with unguaranteed"), "{errors}");
    let out = cobaltite(&dir, &["run", "--json", "--dialect", "mf", "F.cbl"]);
    let document: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let refused: Vec<&serde_json::Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "UAR001").collect();
    assert!(!refused.is_empty() && refused.iter().all(|d| d["kind"] == "unspecified" && d["severity"] == "error"), "{document}");
    let out = cobaltite(&dir, &["run", "--dialect", "mf", "--unspecified", "UAR001=unguaranteed", "F.cbl"]);
    let errors = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{errors}");
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("0047500\nGT\n"), "{}", String::from_utf8_lossy(&out.stdout));
    assert_eq!(errors.matches("F.cbl: warning: UAR001 unspecified.arithmetic.floating-items-mf, unknown: ").count(), 1, "{errors}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The warnings of the points which the policy accepted, as `run` gives them: the lines of its standard error which tell
/// of a point of the registry.
fn warnings(out: &Output) -> Vec<String> {
    let text = String::from_utf8_lossy(&out.stderr).into_owned();
    let point = |l: &&str| l.split_once(": warning: ").is_some_and(|(_, w)| w.get(..6).is_some_and(cobaltite_rules::unspecified::is_code));
    text.lines().filter(point).map(str::to_string).collect()
}

/// `java` warns of the points which the policy accepted as `run` does, the same lines once for each file: one the analysis
/// accepts, INVOKED in a call prototype (UCA017, HRLHLHOOXT08), which is never executed (HRLHLHPDF601), before the program
/// which is; and one the lowering accepts, an alphanumeric item in parentheses (UDT042, HRLHLHPDF60A). Both go on.
#[test]
fn java_warns_as_run_does_uca017_hrlhlhooxt08_udt042_hrlhlhpdf60a() {
    let dir = folder("java-as-run", None);
    let prototype = "       PROGRAM-ID. PROTO IS EXTERNAL.\n       DATA DIVISION.\n       LINKAGE SECTION.\n       01 A PIC X.\n\
                     \x20      PROCEDURE DIVISION USING A\n           INVOKED AS ==SHOW-BOX <a>==.\n       END PROGRAM PROTO.\n\
                     \x20      IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       PROCEDURE DIVISION.\n           DISPLAY 'T'.\n\
                     \x20          STOP RUN.\n       END PROGRAM T.\n";
    let parentheses = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. Q.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n\
                       \x20      01 X PIC X(4) VALUE 'AB'.\n       01 Y PIC X(4) VALUE 'AB'.\n       PROCEDURE DIVISION.\n\
                       \x20          IF (X) = (Y) DISPLAY 'EQ' END-IF.\n           STOP RUN.\n";
    std::fs::write(dir.join("P.cbl"), prototype).unwrap();
    std::fs::write(dir.join("Q.cbl"), parentheses).unwrap();
    for (file, level, code, status) in [("P.cbl", "UCA017=unguaranteed", "UCA017", 0), ("Q.cbl", "UDT042=unguaranteed", "UDT042", 0)] {
        let run = cobaltite(&dir, &["run", "--dialect", "mf", "--unspecified", level, file]);
        let java = cobaltite(&dir, &["java", "--dialect", "mf", "--unspecified", level, file]);
        let told = |o: &Output| String::from_utf8_lossy(&o.stderr).into_owned();
        assert_eq!((run.status.code(), java.status.code()), (Some(status), Some(status)), "{file}: {}\n{}", told(&run), told(&java));
        let (by_run, by_java) = (warnings(&run), warnings(&java));
        assert!(by_run.len() == 1 && by_run[0].starts_with(&format!("{file}: warning: {code} ")), "{file}: {}", told(&run));
        assert_eq!(by_java, by_run, "{file}: {}", told(&java));
        // By default neither warns, and both refuse.
        let (run, java) = (cobaltite(&dir, &["run", "--dialect", "mf", file]), cobaltite(&dir, &["java", "--dialect", "mf", file]));
        assert_eq!((run.status.code(), java.status.code(), warnings(&run), warnings(&java)), (Some(1), Some(1), Vec::new(), Vec::new()), "{file}");
        assert!(told(&run).contains(&format!("({code} ")) && told(&java).contains(&format!("({code} ")), "{file}: {}\n{}", told(&run), told(&java));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A call prototype with INVOKED, in fixed format, as the copybook DSLANG.CPY of Dialog System has them; INVOKED is on
/// line 6, column 12.
const PROTOTYPE: &str = "       PROGRAM-ID. PROTO IS EXTERNAL.\n       DATA DIVISION.\n       LINKAGE SECTION.\n       01 A PIC X.\n\
                         \x20      PROCEDURE DIVISION USING A\n           INVOKED AS ==SHOW-BOX <a>==.\n       END PROGRAM PROTO.\n";

/// `check` refuses INVOKED in a call prototype (UCA017, HRLHLHOOXT08, HRLHLHPDF604IMG) as `run` and the line endings
/// do: by default an error at the phrase, in text with its place and the text of the refusal, in JSON of kind
/// `unspecified` with the code as its ID and the level asked for, and exit code 1; the same with `measured`, which no
/// source may answer for MF; with `unguaranteed` a warning of kind `unspecified` and exit code 0.
#[test]
fn check_refuses_invoked_in_a_call_prototype_uca017_hrlhlhooxt08_hrlhlhpdf604img() {
    let dir = folder("check-uca017", None);
    std::fs::write(dir.join("P.cbl"), PROTOTYPE).unwrap();
    let out = cobaltite(&dir, &["check", "--dialect", "mf", "P.cbl"]);
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(text.contains("P.cbl:6:12: INVOKED in the PROCEDURE DIVISION header of the call prototype PROTO") && text.contains("(UCA017 "), "{text}");
    assert!(!text.contains("uncertain: INVOKED"), "{text}");
    for (levels, level) in [(&[][..], "refuse"), (&["--unspecified", "measured"][..], "measured")] {
        let args = [&["check", "--json", "--dialect", "mf"][..], levels, &["P.cbl"]].concat();
        let out = cobaltite(&dir, &args);
        assert_eq!(out.status.code(), Some(1), "{levels:?}: {}", String::from_utf8_lossy(&out.stderr));
        let document: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        let points: Vec<&serde_json::Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "UCA017").collect();
        assert_eq!(points.len(), 1, "{document}");
        let p = points[0];
        assert_eq!([&p["severity"], &p["kind"], &p["level"], &p["position"]["line"], &p["position"]["column"]], [&serde_json::json!("error"), &serde_json::json!("unspecified"), &serde_json::json!(level), &serde_json::json!(6), &serde_json::json!(12)], "{p}");
        assert!(p["text"].as_str().unwrap().contains("(HRLHLHDPF602, HRLHLHPDF604IMG)"), "{p}");
    }
    let out = cobaltite(&dir, &["check", "--json", "--dialect", "mf", "--unspecified", "UCA017=unguaranteed", "P.cbl"]);
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    let document: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let points: Vec<&serde_json::Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "UCA017").collect();
    assert_eq!(points.len(), 1, "{document}");
    assert_eq!([&points[0]["severity"], &points[0]["kind"], &points[0]["level"]], ["warning", "unspecified", "unguaranteed"], "{document}");
    assert!(points[0]["text"].as_str().unwrap().contains("(HRLHLHOOXT08)"), "{document}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// INVOKED in the header of an ordinary program is in no format: "A method interface definition must be nested within an
/// external class" (HRLHLHOOXT08). Unlike INVOKED in a call prototype (UCA017) it is an error of the program, not a
/// point, so at every level: `check` gives it at the phrase (line 4, column 12) with the ID `check.objects.invoked-place`
/// and exit code 1; `run` and `java` refuse the program with it, and `run` shows nothing of the program.
#[test]
fn invoked_in_an_ordinary_program_is_an_error_for_check_run_and_java_hrlhlhooxt08() {
    let dir = folder("invoked-place", None);
    let program = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       PROCEDURE DIVISION\n           INVOKED AS ==SHOW-BOX <SELF>==.\n\
                   \x20          DISPLAY 'RAN'.\n           STOP RUN.\n";
    std::fs::write(dir.join("P.cbl"), program).unwrap();
    let error = "INVOKED in the PROCEDURE DIVISION header of the program T: the INVOKED phrase is in the header of a method interface \
                 definition, and \"a method interface definition must be nested within an external class\" (HRLHLHOOXT08)";
    let told = |o: &Output| format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    for levels in [&[][..], &["--unspecified", "unguaranteed"]] {
        let with = |command: &'static str, more: &[&'static str]| [&[command, "--dialect", "mf"][..], more, levels, &["P.cbl"]].concat();
        let check = cobaltite(&dir, &with("check", &[]));
        assert_eq!(check.status.code(), Some(1), "{levels:?}: {}", told(&check));
        assert!(told(&check).contains(&format!("P.cbl:4:12: problem: {error}")), "{levels:?}: {}", told(&check));
        let out = cobaltite(&dir, &with("check", &["--json"]));
        assert_eq!(out.status.code(), Some(1), "{levels:?}: {}", told(&out));
        let document: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        let found: Vec<&serde_json::Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "check.objects.invoked-place").collect();
        assert_eq!(found.len(), 1, "{document}");
        let d = found[0];
        assert_eq!([&d["severity"], &d["position"]["line"], &d["position"]["column"]], [&serde_json::json!("error"), &serde_json::json!(4), &serde_json::json!(12)], "{d}");
        assert!(d["text"].as_str().unwrap().contains(error), "{d}");
        let (run, java) = (cobaltite(&dir, &with("run", &[])), cobaltite(&dir, &with("java", &[])));
        assert_eq!((run.status.code(), java.status.code()), (Some(1), Some(1)), "{levels:?}: {}\n{}", told(&run), told(&java));
        assert!(told(&run).contains(error) && told(&java).contains(error), "{levels:?}: {}\n{}", told(&run), told(&java));
        assert!(!String::from_utf8_lossy(&run.stdout).contains("RAN"), "{levels:?}: {}", told(&run));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// With two files `java` gives the warnings file by file, in the order of `run`: those of the first (UCA017), which both
/// then refuse, as it has only a prototype and no program, before those of the second, whose lowering accepts UDT042 (HRLHLHPDF60A); `java` gives
/// those of the second although the translation fails, as `run` does.
#[test]
fn java_warns_file_by_file_as_run_does_uca017_udt042_hrlhlhpdf60a() {
    let dir = folder("java-two-files", None);
    let parentheses = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. Q.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n\
                       \x20      01 X PIC X(4) VALUE 'AB'.\n       01 Y PIC X(4) VALUE 'AB'.\n       PROCEDURE DIVISION.\n\
                       \x20          IF (X) = (Y) DISPLAY 'EQ' END-IF.\n           STOP RUN.\n";
    std::fs::write(dir.join("P.cbl"), PROTOTYPE).unwrap();
    std::fs::write(dir.join("Q.cbl"), parentheses).unwrap();
    let args = |command: &'static str| ["--dialect", "mf", "--unspecified", "UCA017=unguaranteed", "--unspecified", "UDT042=unguaranteed", "P.cbl", "Q.cbl"].into_iter().fold(vec![command], |mut a, w| { a.push(w); a });
    let (run, java) = (cobaltite(&dir, &args("run")), cobaltite(&dir, &args("java")));
    assert_eq!((run.status.code(), java.status.code()), (Some(1), Some(1)));
    let by_run = warnings(&run);
    assert!(by_run.len() == 2 && by_run[0].starts_with("P.cbl: warning: UCA017 ") && by_run[1].starts_with("Q.cbl: warning: UDT042 "), "{}", String::from_utf8_lossy(&run.stderr));
    assert_eq!(warnings(&java), by_run, "{}", String::from_utf8_lossy(&java.stderr));
    let _ = std::fs::remove_dir_all(&dir);
}

/// `$SET CHECKREFMOD` of Enterprise Developer 2.3: its page turns on the check of the bounds of reference modification
/// but does not tell what a failed check does (GUID-874F9C72), the point UDI008, which no level accepts. `check` gives the
/// refusal of the directive as an error of kind `unspecified`, with exit code 1, at the default and at `measured`, as
/// every refusal of a registered point (docs/dialects/compatibility/option-effects.md).
#[test]
fn check_refuses_checkrefmod_of_2_3_udi008_guid_874f9c72() {
    let dir = folder("check-udi008", None);
    let source = "      $SET CHECKREFMOD\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n\
                  \x20      WORKING-STORAGE SECTION.\n       01 X PIC X(3) VALUE 'abc'.\n       PROCEDURE DIVISION.\n\
                  \x20          DISPLAY X(2:1)\n           STOP RUN.\n";
    std::fs::write(dir.join("C.cbl"), source).unwrap();
    for (levels, level) in [(&[][..], "refuse"), (&["--unspecified", "measured"][..], "measured")] {
        let args = [&["check", "--dialect", "MF:2.3"][..], levels, &["C.cbl"]].concat();
        let out = cobaltite(&dir, &args);
        let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert_eq!(out.status.code(), Some(1), "{levels:?}: {text}");
        assert!(text.contains("not supported: the option CHECKREFMOD") && text.contains("(UDI008 ") && !text.contains("uncertain: not supported: the option CHECKREFMOD"), "{levels:?}: {text}");
        let args = [&["check", "--json", "--dialect", "MF:2.3"][..], levels, &["C.cbl"]].concat();
        let out = cobaltite(&dir, &args);
        assert_eq!(out.status.code(), Some(1), "{levels:?}: {}", String::from_utf8_lossy(&out.stderr));
        let document: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        let points: Vec<&serde_json::Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "UDI008").collect();
        assert_eq!(points.len(), 1, "{document}");
        assert_eq!([&points[0]["severity"], &points[0]["kind"], &points[0]["level"]], ["error", "unspecified", level], "{document}");
        assert!(points[0]["text"].as_str().unwrap().contains("GUID-874F9C72"), "{document}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Directives and options no manual settles (ledger T0361): `$SET OLDCOPY` of Micro Focus (UDI031, HRCDRHCDIR90) and
/// `CBL NUMCHECK(ABD)` of IBM, which checks binary items too (UDI009, SC27-8714-03, pp. 388-392). `check` gives each as an
/// error of kind `unspecified` with exit code 1, at the default level and at `unguaranteed`, where it was an uncertain
/// warning before they were points; `run` executes nothing.
#[test]
fn check_refuses_directives_no_page_tells_udi031_hrcdrhcdir90_udi009_sc27_8714_03() {
    let dir = folder("check-udi031", None);
    let body = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       PROCEDURE DIVISION.\n           DISPLAY 'NOT HERE'\n           STOP RUN.\n";
    std::fs::write(dir.join("M.cbl"), format!("      $SET OLDCOPY\n{body}")).unwrap();
    std::fs::write(dir.join("I.cbl"), format!("       CBL NUMCHECK(ABD)\n{body}")).unwrap();
    for (file, dialect, code, page) in [("M.cbl", "mf", "UDI031", "HRCDRHCDIR90"), ("I.cbl", "ibm", "UDI009", "SC27-8714-03")] {
        for (levels, level) in [(&[][..], "refuse"), (&["--unspecified", "unguaranteed"][..], "unguaranteed")] {
            let args = [&["check", "--json", "--dialect", dialect][..], levels, &[file]].concat();
            let out = cobaltite(&dir, &args);
            assert_eq!(out.status.code(), Some(1), "{code} {levels:?}: {}", String::from_utf8_lossy(&out.stderr));
            let document: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
            let points: Vec<&serde_json::Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == code).collect();
            assert_eq!(points.len(), 1, "{document}");
            assert_eq!([&points[0]["severity"], &points[0]["kind"], &points[0]["level"]], ["error", "unspecified", level], "{document}");
            let text = points[0]["text"].as_str().unwrap();
            assert!(text.contains(page) && text.ends_with("; no level accepts it)"), "{document}");
            let args = [&["run", "--dialect", dialect][..], levels, &[file]].concat();
            let out = cobaltite(&dir, &args);
            assert_eq!((out.status.code(), out.stdout.is_empty()), (Some(1), true), "{code} {levels:?}: {}", String::from_utf8_lossy(&out.stderr));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// ASSIGN TO PRINTER without the name of a file (Micro Focus): `run`, `java` and `compile` refuse it alike before anything
/// runs or is written, with NOASSIGN-PRINTER, the default (HRCDRHCDIR1E), and at the points UFI016 (the case of the letters
/// of the name, HRCDRHCDIR1E) and UFI018 (PRINT-EXT with a period, HRCDRHCDIR58), the latter at `unguaranteed` too.
#[test]
fn run_java_and_compile_refuse_assign_printer_ufi016_hrcdrhcdir1e_ufi018_hrcdrhcdir58() {
    let dir = folder("assign-printer", None);
    let before = std::fs::read_dir(&dir).unwrap().count() + 1;
    let program = |set: &str, name: &str| {
        format!(
            "{set}       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n\
             \x20      FILE-CONTROL.\n           SELECT {name} ASSIGN TO PRINTER.\n       DATA DIVISION.\n       FILE SECTION.\n       FD {name}.\n\
             \x20      01 R PIC X.\n       PROCEDURE DIVISION.\n           DISPLAY 'STARTED'\n           OPEN OUTPUT {name}\n           CLOSE {name}\n           STOP RUN.\n"
        )
    };
    for (set, name, level, why) in [
        ("", "PRTOUT", "refuse", "whose output NOASSIGN-PRINTER, the default, sends to the device LST: on Windows (HRCDRHCDIR1E) and to the file LPT1 on UNIX (BKCGCGRMCIS002F004), and the platform is not known: "),
        ("      $SET ASSIGN-PRINTER()\n", "PrtOut", "refuse", "(UFI016 unspecified.files.assign-printer-letter-case, unknown:"),
        ("      $SET ASSIGN-PRINTER() PRINT-EXT\".PRN\"\n", "PRTOUT", "refuse", "(UFI018 unspecified.files.assign-printer-print-ext, unknown:"),
        ("      $SET ASSIGN-PRINTER() PRINT-EXT\".PRN\"\n", "PRTOUT", "unguaranteed", "(UFI018 unspecified.files.assign-printer-print-ext, unknown:"),
    ] {
        std::fs::write(dir.join("P.cbl"), program(set, name)).unwrap();
        for command in ["run", "java", "compile"] {
            // The refusal comes before clang is looked for.
            let output: &[&str] = if command == "compile" { &["-o", "P"] } else { &[] };
            let out = cobaltite(&dir, &[&[command, "--dialect", "mf", "--unspecified", level, "P.cbl"][..], output].concat());
            let errors = String::from_utf8_lossy(&out.stderr);
            assert_eq!((out.status.code(), String::from_utf8_lossy(&out.stdout).contains("STARTED")), (Some(1), false), "{command} {set} {level}: {errors}");
            assert!(errors.contains("not supported: ASSIGN TO PRINTER ") && errors.contains(why), "{command} {set} {level}: {errors}");
            assert_eq!(std::fs::read_dir(&dir).unwrap().count(), before, "{command} {set} {level}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A READ of a two-way pipe (BKFHFHNAMES015) waits as long as the command runs, and warns once that the command may wait for the
/// end of its input, as sort does (3.4.1.3 of fhname, Server Express 1.0 and 2.0). Only COBALTITE_PIPE_WAIT, which the user sets,
/// ends the READ; what is no number of seconds is refused before the command starts.
#[cfg(unix)]
#[test]
fn run_waits_for_a_two_way_pipe_bkfhfhnames015_fhname() {
    let dir = folder("pipe-wait", None);
    std::fs::write(dir.join("unix.toml"), "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n").unwrap();
    let program = |command: &str| {
        format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n\
             \x20          SELECT F ASSIGN TO \"| touch started; {command}\"\n           LINE SEQUENTIAL FILE STATUS S.\n       DATA DIVISION.\n\
             \x20      FILE SECTION.\n       FD F.\n       01 R PIC X(5).\n       WORKING-STORAGE SECTION.\n       01 S PIC XX.\n       PROCEDURE DIVISION.\n\
             \x20          OPEN I-O F\n           WRITE R FROM 'one'\n           READ F\n           DISPLAY R S\n           CLOSE F\n           STOP RUN.\n"
        )
    };
    let (slow, warning) = ("sleep 3; echo late", "has written nothing for 1 seconds; it may wait for the end of its input, which the marker X\"1A\" gives (BKFHFHNAMES015; on UNIX with UFI021=unguaranteed)");
    let not_seconds = |variable: &str, value: &str| format!("not supported: the file F, as {variable} is {value}, which is no number of seconds from 1 on");
    for (command, variables, code, out, told, warnings, starts) in [
        (slow, &[][..], 0, "late 00\n", String::new(), 0, true),
        (slow, &[("COBALTITE_PIPE_WARNING", "1")][..], 0, "late 00\n", format!("warning: the command touch started; {slow} of the file F {warning}"), 1, true),
        ("sort", &[("COBALTITE_PIPE_WAIT", "2"), ("COBALTITE_PIPE_WARNING", "1")], 3, "", "reading F: the command touch started; sort of the file F has written nothing for 2 seconds, the longest time which COBALTITE_PIPE_WAIT allows".into(), 1, true),
        (slow, &[("COBALTITE_PIPE_WAIT", "soon")], 3, "", not_seconds("COBALTITE_PIPE_WAIT", "soon"), 0, false),
        (slow, &[("COBALTITE_PIPE_WARNING", "soon")], 3, "", not_seconds("COBALTITE_PIPE_WARNING", "soon"), 0, false),
        (slow, &[("COBALTITE_PIPE_WAIT", "0")], 3, "", not_seconds("COBALTITE_PIPE_WAIT", "0"), 0, false),
    ] {
        let _ = std::fs::remove_file(dir.join("started"));
        std::fs::write(dir.join("P.cbl"), program(command)).unwrap();
        let ran = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--dialect", "mf", "--rules", "unix.toml", "P.cbl"]).current_dir(&dir).envs(variables.iter().copied()).output().unwrap();
        let errors = String::from_utf8_lossy(&ran.stderr);
        assert_eq!((ran.status.code(), String::from_utf8_lossy(&ran.stdout).as_ref(), dir.join("started").exists()), (Some(code), out, starts), "{command} {variables:?}: {errors}");
        assert!(errors.contains(&told) && errors.matches(warning).count() == warnings, "{command} {variables:?}: {errors}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A file whose name starts a process on UNIX (BKFHFHNAMES013): what the command writes to the standard output comes between what
/// the program displays before OPEN and after CLOSE. Its exit code is refused at CLOSE by default (UFI020), after what was
/// done before; `UFI020=unguaranteed` goes on with the status 00 and gives the warning.
#[cfg(unix)]
#[test]
fn run_keeps_the_order_of_a_pipe_bkfhfhnames013_ufi020() {
    let dir = folder("pipe", None);
    std::fs::write(dir.join("unix.toml"), "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n").unwrap();
    let program = |command: &str| {
        format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P.\n       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n\
             \x20          SELECT F ASSIGN TO \"{command}\"\n           LINE SEQUENTIAL FILE STATUS S.\n       DATA DIVISION.\n       FILE SECTION.\n       FD F.\n\
             \x20      01 R PIC X(5).\n       WORKING-STORAGE SECTION.\n       01 S PIC XX.\n       PROCEDURE DIVISION.\n           DISPLAY 'BEFORE'\n\
             \x20          OPEN OUTPUT F\n           WRITE R FROM 'PIPED'\n           CLOSE F\n           DISPLAY 'AFTER ' S\n           STOP RUN.\n"
        )
    };
    for (command, level, code, out, told) in [
        (">cat", "refuse", 0, "BEFORE\nPIPED\nAFTER 00\n", ""),
        (">cat; exit 3", "refuse", 3, "BEFORE\nPIPED\n", "not supported: closing the file F, whose command cat; exit 3, which has done its work and does it again when the program is run again, ended with the exit code 3 (UFI020 unspecified.files.pipe-exit-status, unknown:"),
        (">cat; exit 3", "UFI020=unguaranteed", 0, "BEFORE\nPIPED\nAFTER 00\n", "UFI020 unspecified.files.pipe-exit-status"),
    ] {
        std::fs::write(dir.join("P.cbl"), program(command)).unwrap();
        let ran = cobaltite(&dir, &["run", "--dialect", "mf", "--rules", "unix.toml", "--unspecified", level, "P.cbl"]);
        let errors = String::from_utf8_lossy(&ran.stderr);
        assert_eq!((ran.status.code(), String::from_utf8_lossy(&ran.stdout).as_ref()), (Some(code), out), "{command} {level}: {errors}");
        assert!(errors.contains(told), "{command} {level}: {errors}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Call prototypes of Micro Focus (HRLHLHPDF601, HRLHLHDPF602): `run`, also with `--coverage`, and `java` leave the prototype out and take the
/// program after it. A CALL which does not fit it is the point UCA030 (HRLHLHCPRO01U905): `check` has it at the argument as an error of
/// kind `unspecified`, and `run` and `java` refuse the program before it shows anything, at the default and with `measured`; with
/// `unguaranteed` it is a warning, and the CALL is executed as it is written.
#[test]
fn call_prototypes_and_uca030_hrlhlhdpf602_hrlhlhcpro01u905() {
    let dir = folder("prototypes", None);
    let source = |argument: &str| {
        let lines = ["PROGRAM-ID. PROTOSUB IS EXTERNAL.", "DATA DIVISION.", "LINKAGE SECTION.", "01 L PIC 9(4).", "PROCEDURE DIVISION USING L.", "    DISPLAY 'NEVER'.", "END PROGRAM PROTOSUB.",
            "IDENTIFICATION DIVISION.", "PROGRAM-ID. PROTOMAIN.", "DATA DIVISION.", "WORKING-STORAGE SECTION.", "01 N PIC 9(4) VALUE 12.", "01 X PIC X(4) VALUE '0034'.",
            "PROCEDURE DIVISION.", "    DISPLAY 'start'", argument, "    STOP RUN.", "END PROGRAM PROTOMAIN.",
            "IDENTIFICATION DIVISION.", "PROGRAM-ID. PROTOSUB.", "DATA DIVISION.", "LINKAGE SECTION.", "01 L PIC 9(4).", "PROCEDURE DIVISION USING L.", "    DISPLAY L", "    GOBACK.", "END PROGRAM PROTOSUB."];
        lines.iter().map(|l| format!("       {l}\n")).collect::<String>()
    };
    std::fs::write(dir.join("P.cbl"), source("    CALL 'PROTOSUB' USING N")).unwrap();
    std::fs::write(dir.join("Q.cbl"), source("    CALL 'PROTOSUB' USING X")).unwrap();
    let told = |o: &Output| format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    for args in [&["run", "--dialect", "mf", "P.cbl"][..], &["run", "--dialect", "mf", "--coverage=cov.json", "P.cbl"]] {
        let out = cobaltite(&dir, args);
        assert_eq!((out.status.code(), String::from_utf8_lossy(&out.stdout).replace('\r', "").as_str()), (Some(0), "start\n0012\n"), "{args:?}: {}", told(&out));
    }
    assert!(std::fs::read_to_string(dir.join("cov.json")).unwrap().contains("PROTOMAIN"));
    for command in ["check", "java"] {
        let out = cobaltite(&dir, &[command, "--dialect", "mf", "P.cbl"]);
        assert_eq!(out.status.code(), Some(0), "{command}: {}", told(&out));
    }
    let error = "the CALL of PROTOSUB does not fit its call prototype: X is not described as the parameter L of its prototype";
    for level in ["refuse", "measured"] {
        for command in ["check", "run", "java"] {
            let out = cobaltite(&dir, &[command, "--dialect", "mf", "--unspecified", level, "Q.cbl"]);
            assert_eq!(out.status.code(), Some(1), "{command} {level}: {}", told(&out));
            assert!(told(&out).contains(error) && told(&out).contains("(UCA030 ") && !told(&out).contains("start\n"), "{command} {level}: {}", told(&out));
        }
        let out = cobaltite(&dir, &["check", "--json", "--dialect", "mf", "--unspecified", level, "Q.cbl"]);
        let document: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        let points: Vec<&serde_json::Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == "UCA030").collect();
        assert_eq!(points.len(), 1, "{document}");
        assert_eq!([&points[0]["severity"], &points[0]["kind"], &points[0]["position"]["line"]], [&serde_json::json!("error"), &serde_json::json!("unspecified"), &serde_json::json!(16)], "{document}");
    }
    let run = cobaltite(&dir, &["run", "--dialect", "mf", "--unspecified", "UCA030=unguaranteed", "Q.cbl"]);
    assert_eq!((run.status.code(), String::from_utf8_lossy(&run.stdout).replace('\r', "").as_str()), (Some(0), "start\n0034\n"), "{}", told(&run));
    assert!(warnings(&run).len() == 1 && warnings(&run)[0].starts_with("Q.cbl: warning: UCA030 "), "{}", told(&run));
    let _ = std::fs::remove_dir_all(&dir);
}

/// The settings and commands of docs/using/calls.md as a user copies them: the directive PROTOTYPE (HRCDRHCDIR7K) in cobaltite.toml, by
/// $SET and on the command line, and the points UCA030 and UCA031 (HRLHLHDPF602) accepted by each of the three ways.
#[test]
fn settings_and_commands_of_the_guide_on_calls_hrcdrhcdir7k_hrlhlhdpf602() {
    let page = std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/using/calls.md")).unwrap().replace('\r', "");
    let blocks: Vec<&str> = page.split("```").skip(1).step_by(2).collect();
    fn of<'a>(blocks: &[&'a str], kind: &str) -> Vec<&'a str> {
        blocks.iter().filter_map(|b| b.strip_prefix(kind)).collect()
    }
    let sources = of(&blocks, "cobol\n");
    let settings = of(&blocks, "toml\n");
    let [directive, points, of_files] = settings[..] else { panic!("the settings of the guide: {settings:?}") };
    let commands: Vec<Vec<String>> = of(&blocks, "\ncobaltite ").iter()
        .map(|c| c.trim().split('\'').enumerate().flat_map(|(i, part)| if i % 2 == 1 { vec![part.to_string()] } else { part.split_whitespace().map(str::to_string).collect() }).collect()).collect();
    let [check, run] = &commands[..] else { panic!("the commands of the guide: {commands:?}") };
    let set = of(&blocks, "\n").into_iter().find(|b| b.contains("$SET")).unwrap();

    let dir = folder("guide-calls", None);
    let ran = |args: &[String], source: &str| {
        std::fs::write(dir.join("PROG.cbl"), source).unwrap();
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let out = cobaltite(&dir, &args);
        (out.status.code(), String::from_utf8_lossy(&out.stdout).replace('\r', ""), String::from_utf8_lossy(&out.stderr).into_owned())
    };
    let words = |text: &str| -> Vec<String> { text.split(' ').map(str::to_string).collect() };
    let as_run = |command: &[String]| -> Vec<String> { std::iter::once("run".to_string()).chain(command[1..].iter().cloned()).collect() };
    let project = |text: &str| std::fs::write(dir.join("cobaltite.toml"), text).unwrap();

    // A CALL without a prototype: an error with REQUIRED, none with REQUIRED WARNING.
    let other = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MAIN.\n       PROCEDURE DIVISION.\n           CALL \"OTHER\"\n           STOP RUN.\n       END PROGRAM MAIN.\n\
                 \x20      IDENTIFICATION DIVISION.\n       PROGRAM-ID. OTHER.\n       PROCEDURE DIVISION.\n           DISPLAY \"other\"\n           GOBACK.\n       END PROGRAM OTHER.\n";
    let (code, _, errors) = ran(check, other);
    assert_eq!(code, Some(0), "{errors}");
    let required = |text: &str| text.replacen("REQUIRED WARNING", "REQUIRED", 1);
    let (code, out, errors) = ran(&as_run(check), other);
    assert_eq!((code, out.as_str()), (Some(0), "other\n"), "{errors}");
    let of_required: Vec<String> = as_run(check).iter().map(|a| required(a)).collect();
    let (code, out, errors) = ran(&of_required, other);
    assert_eq!((code, out.as_str(), errors.contains("(UCA030 ")), (Some(1), "", true), "{errors}");
    let (code, out, errors) = ran(&words("run --dialect MF PROG.cbl"), &format!("{}{other}", set.trim_start_matches('\n')));
    assert_eq!((code, out.as_str()), (Some(0), "other\n"), "{errors}");
    let (code, _, errors) = ran(&words("run --dialect MF PROG.cbl"), &format!("{}{other}", required(set.trim_start_matches('\n'))));
    assert_eq!((code, errors.contains("(UCA030 ")), (Some(1), true), "{errors}");
    project(directive);
    let (code, out, errors) = ran(&words("run --project . PROG.cbl"), other);
    assert_eq!((code, out.as_str()), (Some(0), "other\n"), "{errors}");
    project(&required(directive));
    let (code, _, errors) = ran(&words("run --project . PROG.cbl"), other);
    assert_eq!((code, errors.contains("(UCA030 ")), (Some(1), true), "{errors}");
    std::fs::remove_file(dir.join("cobaltite.toml")).unwrap();

    // UCA030: the first example, with the program which it calls.
    let getpet = sources[1].replacen(" IS EXTERNAL", "", 1).replace("Dog", "Animal").replace("dog", "animal");
    let getpet = getpet.replacen("       END PROGRAM", "           SET L TO NULL\n           GOBACK.\n       END PROGRAM", 1);
    let pets = format!("{}{getpet}", sources[0]);
    let (code, _, errors) = ran(&words("run --dialect MF PROG.cbl"), &pets);
    assert_eq!((code, errors.contains("(UCA030 ")), (Some(1), true), "{errors}");
    let (code, out, errors) = ran(run, &pets);
    assert_eq!((code, out.as_str(), errors.contains("warning: UCA030 ")), (Some(0), "done\n", true), "{errors}");
    let mf = "[source]\ndialect = \"mf\"\n\n";
    project(&format!("{mf}{points}"));
    let (code, out, errors) = ran(&words("run --project . PROG.cbl"), &pets);
    assert_eq!((code, out.as_str()), (Some(0), "done\n"), "{errors}");

    // UCA031 for the files of a folder only.
    project(&format!("{mf}{of_files}"));
    std::fs::create_dir_all(dir.join("src/old")).unwrap();
    std::fs::write(dir.join("src/old/PROG.cbl"), sources[2]).unwrap();
    let (code, out, errors) = ran(&words("run --project . src/old/PROG.cbl"), sources[2]);
    assert_eq!((code, out.as_str()), (Some(0), "0007\n"), "{errors}");
    let (code, _, errors) = ran(&words("run --project . PROG.cbl"), sources[2]);
    assert_eq!((code, errors.contains("(UCA031 ")), (Some(1), true), "{errors}");
    let _ = std::fs::remove_dir_all(&dir);
}
