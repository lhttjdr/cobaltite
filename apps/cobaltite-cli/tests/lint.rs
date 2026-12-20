//! `cobaltite lint` (docs/lint.md): the remarks of `check` as findings of rules, `--rule`,
//! `--list-rules`, suppression comments, and the exit code.

use std::path::{Path, PathBuf};
use std::process::Command;

fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("cobaltite-lint-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

fn run(args: &[&str], files: &[&Path]) -> (String, String, Option<i32>) {
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).args(["--format", "FREE"]).args(files).output().unwrap();
    (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap(), out.status.code())
}

/// P1 on line 5 is never executed; `comment` comes before it.
fn program(comment: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\n    STOP RUN.\nP1. {comment}\n    DISPLAY 'X'.\n")
}

#[test]
fn lint_and_check() {
    let folder = folder("remarks");
    let file = folder.join("t.cob");
    std::fs::write(&file, program("")).unwrap();
    // check prints the remark with its rule, and does not fail for it.
    let (text, _, code) = run(&["check"], &[&file]);
    assert!(text.ends_with("t.cob:5:1: remark: paragraph P1 is never executed [lint.flow.never-executed]\n"), "{text}");
    assert_eq!(code, Some(0));
    // lint gives it the severity of its rule, which fails.
    let (text, _, code) = run(&["lint"], &[&file]);
    assert!(text.ends_with("t.cob:5:1: warning: paragraph P1 is never executed [lint.flow.never-executed]\n"), "{text}");
    assert_eq!(code, Some(1));
    // As info it does not fail; off, it is not there.
    let (text, _, code) = run(&["lint", "--rule", "lint.flow.never-executed=info"], &[&file]);
    assert!(text.contains(": info: paragraph P1 is never executed"), "{text}");
    assert_eq!(code, Some(0));
    assert_eq!(run(&["lint", "--rule", "lint.flow.never-executed=off"], &[&file]), (String::new(), String::new(), Some(0)));
    // A comment turns it off.
    std::fs::write(&file, program("*> cobaltite-lint: allow lint.flow.never-executed")).unwrap();
    assert_eq!(run(&["lint"], &[&file]), (String::new(), String::new(), Some(0)));
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn wrong_settings() {
    let folder = folder("settings");
    let file = folder.join("t.cob");
    std::fs::write(&file, program("")).unwrap();
    let (_, errors, code) = run(&["lint", "--rule", "lint.flow.nothing=off"], &[&file]);
    assert!(errors.contains("lint.flow.nothing is not a rule of the linter"), "{errors}");
    assert_eq!(code, Some(2));
    let (_, errors, code) = run(&["lint", "--rule", "lint.flow.never-executed"], &[&file]);
    assert!(errors.contains("Expected <rule>=<severity> instead of lint.flow.never-executed."), "{errors}");
    assert_eq!(code, Some(2));
    let (_, errors, code) = run(&["check", "--rule", "lint.flow.never-executed=off"], &[&file]);
    assert!(errors.contains("--rule and --list-rules are only for lint."), "{errors}");
    assert_eq!(code, Some(2));
    std::fs::remove_dir_all(&folder).unwrap();
}

/// Each rule on a line: its ID, default, what it finds and its basis.
#[test]
fn list_rules() {
    let (text, _, code) = run(&["lint", "--list-rules"], &[]);
    assert_eq!(code, Some(0));
    assert_eq!(text.lines().count(), cobaltite_lint::RULES.len());
    assert!(text.lines().any(|l| l.starts_with("lint.flow.never-executed\twarning\t")), "{text}");
}
