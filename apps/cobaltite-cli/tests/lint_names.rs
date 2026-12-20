//! `cobaltite lint` with duplicate procedure names (docs/lint.md, the group of `lint.names`).

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let f = Folder(std::env::temp_dir().join(format!("cobaltite-lint-names-{name}-{}", std::process::id())));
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

/// Paragraph P1 twice in section S1: the second P1 is on line 7.
const SOURCE: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. T.\nPROCEDURE DIVISION.\nS1 SECTION.\nP1.\n    DISPLAY 'A'.\nP1.\n    DISPLAY 'B'.\n    STOP RUN.\n";

/// `lint.names.duplicate-procedure`: the place of the finding, the rule turned off, and `--json`
/// with the rule as `id` and `lint` as `kind`.
#[test]
fn duplicate_procedure_rule() {
    let folder = Folder::new("duplicate");
    std::fs::write(folder.0.join("T.cob"), SOURCE).unwrap();
    let (out, errors, code) = text(&folder.0, &["T.cob"]);
    assert_eq!(errors, "", "{out}");
    let ours: Vec<&str> = out.lines().filter(|l| l.contains("[lint.names.duplicate-procedure]")).collect();
    assert_eq!(ours.len(), 1, "{out}");
    assert!(ours[0].ends_with("T.cob:7:1: warning: paragraph P1 is defined more than once in section S1 [lint.names.duplicate-procedure]"), "{out}");
    assert_eq!(code, Some(1));
    // Off: nothing.
    let (out, _, code) = text(&folder.0, &["--rule", "lint.names.duplicate-procedure=off", "T.cob"]);
    assert_eq!((out.as_str(), code), ("", Some(0)));
    // JSON: the finding with its position.
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&folder.0).args(["lint", "--json", "--format", "FREE", "T.cob"]).output().unwrap();
    let document: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!((&document["command"], &document["exit"]), (&json!("lint"), &json!(1)));
    let findings: Vec<&Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == json!("lint.names.duplicate-procedure")).collect();
    assert_eq!(findings.len(), 1, "{document}");
    assert_eq!(findings[0]["kind"], json!("lint"));
    assert_eq!(findings[0]["severity"], json!("warning"));
    assert_eq!((&findings[0]["position"]["file"], &findings[0]["position"]["line"], &findings[0]["position"]["column"]), (&json!("T.cob"), &json!(7), &json!(1)));
}
