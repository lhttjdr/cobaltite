//! `cobaltite lint` with nested programs (docs/lint.md, the group of `lint.scope`).

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let f = Folder(std::env::temp_dir().join(format!("cobaltite-lint-scope-{name}-{}", std::process::id())));
        let _ = std::fs::remove_dir_all(&f.0);
        std::fs::create_dir_all(&f.0).unwrap();
        f
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn text(folder: &Path, args: &[&str]) -> (String, String, Option<i32>) {
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(folder).args(["lint", "--format", "FREE"]).args(args).output().unwrap();
    (String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap(), out.status.code())
}

/// A nested program with no END PROGRAM in either program: lines 1 and 5.
const SOURCE: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. OUTER.\nPROCEDURE DIVISION.\n    STOP RUN.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. INNER.\nPROCEDURE DIVISION.\n    STOP RUN.\n";

/// `lint.scope.missing-end-program`: the places, the rule turned off, and `--json` with the rule
/// as `id` and `lint` as `kind`.
#[test]
fn missing_end_program_rule() {
    let folder = Folder::new("end");
    std::fs::write(folder.0.join("N.cob"), SOURCE).unwrap();
    let (out, errors, code) = text(&folder.0, &["N.cob"]);
    assert_eq!(errors, "", "{out}");
    let ours: Vec<&str> = out.lines().filter(|l| l.contains("[lint.scope.missing-end-program]")).collect();
    assert_eq!(ours.len(), 2, "{out}");
    assert!(ours[0].ends_with("N.cob:1:1: warning: program OUTER has no END PROGRAM [lint.scope.missing-end-program]"), "{out}");
    assert!(ours[1].ends_with("N.cob:5:1: warning: program INNER has no END PROGRAM [lint.scope.missing-end-program]"), "{out}");
    assert_eq!(code, Some(1));
    // With their END PROGRAM markers: nothing.
    let fixed = format!("{SOURCE}END PROGRAM INNER.\nEND PROGRAM OUTER.\n");
    std::fs::write(folder.0.join("N.cob"), fixed).unwrap();
    let (out, errors, code) = text(&folder.0, &["N.cob"]);
    assert_eq!(errors, "", "{out}");
    assert!(out.lines().all(|l| !l.contains("lint.scope.missing-end-program")), "{out}");
    assert_eq!(code, Some(0));
    // Off, and JSON on the program without the markers.
    std::fs::write(folder.0.join("N.cob"), SOURCE).unwrap();
    let (out, _, code) = text(&folder.0, &["--rule", "lint.scope.missing-end-program=off", "N.cob"]);
    assert_eq!((out.as_str(), code), ("", Some(0)));
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&folder.0).args(["lint", "--json", "--format", "FREE", "N.cob"]).output().unwrap();
    let document: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!((&document["command"], &document["exit"]), (&json!("lint"), &json!(1)));
    let findings: Vec<&Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == json!("lint.scope.missing-end-program")).collect();
    assert_eq!(findings.len(), 2, "{document}");
    assert_eq!(findings[0]["kind"], json!("lint"));
    assert_eq!(findings[0]["severity"], json!("warning"));
    assert_eq!((&findings[0]["position"]["file"], &findings[0]["position"]["line"], &findings[0]["position"]["column"]), (&json!("N.cob"), &json!(1), &json!(1)));
}
