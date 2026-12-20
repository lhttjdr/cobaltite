//! `cobaltite lint` with EXEC CICS (docs/lint.md, the group of `lint.cics`).

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let f = Folder(std::env::temp_dir().join(format!("cobaltite-lint-cics-{name}-{}", std::process::id())));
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

/// The program of the test: line 9 has READ without RESP, line 10 has WRITE with RESP2 and no
/// RESP, line 11 has WRITE with RESP, then both response items are read.
const SOURCE: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. C.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 WS-A PIC X(10).\n01 WS-R PIC S9(8) COMP.\n01 WS-R2 PIC S9(8) COMP.\nPROCEDURE DIVISION.\n    EXEC CICS READ FILE('F') INTO(WS-A) END-EXEC.\n    EXEC CICS WRITE FILE('F') FROM(WS-A) RESP2(WS-R2) END-EXEC.\n    EXEC CICS WRITE FILE('F') FROM(WS-A) RESP(WS-R) END-EXEC.\n    IF WS-R = 0 AND WS-R2 = 0\n        DISPLAY 'OK'\n    END-IF.\n    EXEC CICS RETURN END-EXEC.\n    STOP RUN.\n";

/// The two CICS rules: each tells its command and place, the settings change or turn off one,
/// and `--json` has the rule as `id` and `lint` as `kind`.
#[test]
fn cics_rules() {
    let folder = Folder::new("rules");
    std::fs::write(folder.0.join("C.cob"), SOURCE).unwrap();
    let (out, errors, code) = text(&folder.0, &["C.cob"]);
    assert_eq!(errors, "", "{out}");
    let ours: Vec<&str> = out.lines().filter(|l| l.contains("[lint.cics.")).collect();
    assert_eq!(ours.len(), 2, "{out}");
    assert!(ours[0].ends_with("C.cob:9:5: warning: EXEC CICS READ has no RESP, RESP2 or NOHANDLE, and the program has no HANDLE CONDITION or IGNORE CONDITION [lint.cics.resp-unchecked]"), "{out}");
    assert!(ours[1].ends_with("C.cob:10:5: warning: EXEC CICS WRITE has RESP2 without RESP [lint.cics.resp2-without-resp]"), "{out}");
    assert_eq!(code, Some(1));
    // Turning one rule off leaves the other.
    let (out, errors, code) = text(&folder.0, &["--rule", "lint.cics.resp-unchecked=off", "C.cob"]);
    assert_eq!(errors, "", "{out}");
    assert!(out.lines().all(|l| !l.contains("lint.cics.resp-unchecked")), "{out}");
    assert!(out.contains("[lint.cics.resp2-without-resp]"), "{out}");
    assert_eq!(code, Some(1));
    // Both off: nothing.
    let (out, _, code) = text(&folder.0, &["--rule", "lint.cics.resp-unchecked=off", "--rule", "lint.cics.resp2-without-resp=off", "C.cob"]);
    assert_eq!((out.as_str(), code), ("", Some(0)));
    // JSON: the findings with their positions.
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite")).current_dir(&folder.0).args(["lint", "--json", "--format", "FREE", "C.cob"]).output().unwrap();
    let document: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!((&document["command"], &document["exit"]), (&json!("lint"), &json!(1)));
    let findings: Vec<&Value> = document["diagnostics"].as_array().unwrap().iter().filter(|d| d["id"].as_str().is_some_and(|id| id.starts_with("lint.cics."))).collect();
    assert_eq!(findings.len(), 2, "{document}");
    assert_eq!(findings[0]["id"], json!("lint.cics.resp-unchecked"));
    assert_eq!(findings[0]["kind"], json!("lint"));
    assert_eq!(findings[0]["severity"], json!("warning"));
    assert_eq!((&findings[0]["position"]["file"], &findings[0]["position"]["line"], &findings[0]["position"]["column"]), (&json!("C.cob"), &json!(9), &json!(5)));
    assert_eq!(findings[1]["id"], json!("lint.cics.resp2-without-resp"));
}
