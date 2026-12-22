//! --tab-length and --tab-stops with Micro Focus, for check, run and detect alike: Micro Focus
//! has no tab length of a project, only SOURCETABSTOP, "8" on the command line by default
//! (HRCDRHCDIRCE, Visual COBOL 11.0 and 8.0). A --tab-length which differs from it, and any
//! --tab-stops, are refused rather than ignored.

use std::path::{Path, PathBuf};
use std::process::Command;

const PROGRAM: &str = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       PROCEDURE DIVISION.\n           DISPLAY \"OK\".\n           STOP RUN.\n";

/// An empty folder with the program, and a cobol.dir if one is given.
fn folder(name: &str, cobol_dir: Option<&str>) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cobaltite-mf-tabs-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("t.cbl"), PROGRAM).unwrap();
    if let Some(text) = cobol_dir {
        std::fs::write(dir.join("cobol.dir"), text).unwrap();
    }
    dir
}

/// The exit code, standard output and standard error, in `dir`, with no COBDIR or COBOPT of the
/// environment, so that only the directives given count.
fn cobaltite(dir: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
        .args(args)
        .arg("t.cbl")
        .current_dir(dir)
        .env_remove("COBDIR")
        .env_remove("COBOPT")
        .output()
        .unwrap();
    (out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
}

/// The three commands with these options.
fn each(dir: &Path, options: &[&str]) -> Vec<(&'static str, (Option<i32>, String, String))> {
    ["check", "run", "detect"].into_iter().map(|command| (command, cobaltite(dir, &[&[command][..], options].concat()))).collect()
}

#[test]
fn another_tab_length_is_refused_hrcdrhcdirce() {
    let dir = folder("refused", None);
    for (options, given) in [
        (&["--dialect", "MF", "--tab-length", "4"][..], "--tab-length 4:"),
        (&["--dialect", "MF", "--tab-stops", "7,11"][..], "--tab-stops:"),
        // An explicit 8 is told apart from the default: SOURCETABSTOP"4" gives 4.
        (&["--dialect", "MF", "--directives", "SOURCETABSTOP\"4\"", "--tab-length", "8"][..], "--tab-length 8:"),
    ] {
        for (command, (code, _, err)) in each(&dir, options) {
            assert_eq!(code, Some(2), "{command} {options:?}: {err}");
            assert!(err.starts_with(given) && err.contains("SOURCETABSTOP (HRCDRHCDIRCE)"), "{command} {options:?}: {err}");
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_same_tab_length_is_taken_hrcdrhcdirce() {
    let dir = folder("taken", None);
    for options in [
        &["--dialect", "MF"][..],
        &["--dialect", "MF", "--tab-length", "8"][..],
        &["--dialect", "MF", "--directives", "SOURCETABSTOP\"4\"", "--tab-length", "4"][..],
        // Other dialects take both.
        &["--tab-length", "4", "--tab-stops", "7,11"][..],
    ] {
        for (command, (code, out, err)) in each(&dir, options) {
            assert_eq!(code, Some(0), "{command} {options:?}: {out}{err}");
            if command == "run" {
                assert_eq!(out, "OK\n", "{options:?}");
            }
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// SOURCETABSTOP of cobol.dir counts as that of --directives.
#[test]
fn sourcetabstop_of_cobol_dir_hrcdrhcdirce() {
    let dir = folder("cobol-dir", Some("SOURCETABSTOP\"4\"\n"));
    for (command, (code, out, err)) in each(&dir, &["--dialect", "MF", "--tab-length", "4"]) {
        assert_eq!(code, Some(0), "{command}: {out}{err}");
    }
    for (command, (code, _, err)) in each(&dir, &["--dialect", "MF", "--tab-length", "8"]) {
        assert_eq!(code, Some(2), "{command}: {err}");
        assert!(err.starts_with("--tab-length 8:") && err.contains("here every 4 columns"), "{command}: {err}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
