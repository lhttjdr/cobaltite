//! `cobaltite lint` with files and FILE STATUS (docs/lint.md, the group of `lint.file`).

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let f = Folder(std::env::temp_dir().join(format!("cobaltite-lint-file-{name}-{}", std::process::id())));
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

/// The program of the test: OPEN at line 14 is followed by a test of WS-FS at line 15; READ at
/// line 18 is followed by CLOSE at line 19, and CLOSE by STOP RUN, without a test of the status.
const SOURCE: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. F.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO 'f' FILE STATUS IS WS-FS.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 F-REC PIC X(10).\nWORKING-STORAGE SECTION.\n01 WS-FS PIC X(2).\nPROCEDURE DIVISION.\n    OPEN INPUT F.\n    IF WS-FS NOT = '00'\n        DISPLAY 'OPEN ERROR'\n    END-IF.\n    READ F AT END DISPLAY 'E' END-READ.\n    CLOSE F.\n    STOP RUN.\n";

/// `lint.file.status-unchecked`: the place of each finding, the rule turned off, and `--json`
/// with the rule as `id` and `lint` as `kind`.
#[test]
fn file_status_rule() {
    let folder = Folder::new("status");
    std::fs::write(folder.0.join("F.cob"), SOURCE).unwrap();
    let (out, errors, code) = text(&folder.0, &["F.cob"]);
    assert_eq!(errors, "", "{out}");
    let ours: Vec<&str> = out.lines().filter(|l| l.contains("[lint.file.status-unchecked]")).collect();
    assert_eq!(ours.len(), 2, "{out}");
    assert!(
        ours[0].ends_with("F.cob:18:5: warning: READ of file F has no test of FILE STATUS WS-FS which control reaches after it [lint.file.status-unchecked]"),
        "{out}"
    );
    assert!(
        ours[1].ends_with("F.cob:19:5: warning: CLOSE of file F has no test of FILE STATUS WS-FS which control reaches after it [lint.file.status-unchecked]"),
        "{out}"
    );
    assert_eq!(code, Some(1));
    // Off: no finding of the rule, and nothing which fails.
    let (out, _, code) = text(&folder.0, &["--rule", "lint.file.status-unchecked=off", "F.cob"]);
    assert!(out.lines().all(|l| !l.contains("[lint.file.status-unchecked]")), "{out}");
    assert_eq!(code, Some(0));
    // JSON: the findings with their positions.
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&folder.0).args(["lint", "--json", "--format", "FREE", "F.cob"]).output().unwrap();
    let document: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!((&document["command"], &document["exit"]), (&json!("lint"), &json!(1)));
    let findings: Vec<&Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"] == json!("lint.file.status-unchecked")).collect();
    assert_eq!(findings.len(), 2, "{document}");
    assert_eq!(findings[0]["kind"], json!("lint"));
    assert_eq!(findings[0]["severity"], json!("warning"));
    assert_eq!((&findings[0]["position"]["file"], &findings[0]["position"]["line"], &findings[0]["position"]["column"]), (&json!("F.cob"), &json!(18), &json!(5)));
}
