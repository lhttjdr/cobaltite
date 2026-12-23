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
