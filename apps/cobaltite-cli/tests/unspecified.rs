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
