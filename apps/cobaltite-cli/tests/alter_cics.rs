//! CTL-410: ALTER of a recursive program which a CICS LINK starts: each LINK begins with its GO TOs as written, and the
//! changes of the call around come back to it after the call before it (T1351).

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod native;

fn source() -> String {
    let t = r#"
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
LINKAGE SECTION.
01 DFHCOMMAREA PIC X.
PROCEDURE DIVISION.
A1.
EXEC CICS HANDLE ABEND LABEL(A2) END-EXEC
EXEC CICS LINK PROGRAM("R") END-EXEC.
A2.
DISPLAY "END"
EXEC CICS LINK PROGRAM("R") END-EXEC
EXEC CICS RETURN END-EXEC.
END PROGRAM M.
IDENTIFICATION DIVISION.
PROGRAM-ID. R.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 D PIC 9 VALUE 0.
LOCAL-STORAGE SECTION.
01 N PIC 9 VALUE 0.
LINKAGE SECTION.
01 DFHCOMMAREA PIC X.
PROCEDURE DIVISION.
S0.
ADD 1 TO D MOVE D TO N
IF N = 1
ALTER J TO PROCEED TO P2
CALL "R" USING DFHEIBLK DFHCOMMAREA
END-IF
PERFORM J THRU PX
IF N = 2
ALTER J TO PROCEED TO P3
PERFORM J THRU PX
EXEC CICS ABEND ABCODE("AB01") END-EXEC
END-IF
GOBACK.
L1.
DISPLAY N " L1"
PERFORM J THRU PX
GOBACK.
J.
GO TO P1.
P1.
DISPLAY N " P1" GO TO PX.
P2.
DISPLAY N " P2" GO TO PX.
P3.
DISPLAY N " P3".
PX.
EXIT.
END PROGRAM R.
"#;
    t.trim_start_matches('\n').to_string()
}

fn cobaltite(folder: &Path, args: &[&str]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
    c.args(args).current_dir(folder).stdin(Stdio::null());
    c.output().unwrap()
}

fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

#[test]
fn alter_in_create_and_abend_cics_ts_5_3() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("alter-cics-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("m.cbl"), source()).unwrap();
    let mut toml = fs::File::create(root.join("in.toml")).unwrap();
    writeln!(toml, "format = 1\n[cics]").unwrap();
    let expected = "2 P1\n2 P3\nEND\n2 P1\n2 P3";
    let out = cobaltite(&root, &["run", "--format", "FREE", "--dialect", "MF", "--input", "in.toml", "m.cbl"]);
    assert_eq!(out.status.code(), Some(3), "run: {}", shown(&out));
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim_end(), expected, "run: {}", shown(&out));
    assert!(String::from_utf8_lossy(&out.stderr).contains("the task ends with the abend AB01"), "run: {}", shown(&out));
    if let Ok(options) = native::options() {
        let made = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
            .args(["compile", "--format", "FREE", "--dialect", "MF", "m.cbl", "-o", "program"])
            .args(options)
            .current_dir(&root)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert!(made.status.success(), "compile: {}", shown(&made));
        let o = Command::new(root.join("program"))
            .current_dir(&root)
            .stdin(Stdio::null())
            .env("COBALTITE_INPUT", root.join("in.toml"))
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(3), "compiled: {}", shown(&o));
        assert_eq!(String::from_utf8_lossy(&o.stdout).trim_end(), expected, "compiled: {}", shown(&o));
        assert!(String::from_utf8_lossy(&o.stderr).contains("the task ends with the abend AB01"), "compiled: {}", shown(&o));
    } else {
        eprintln!("Skipped: compiled programs.");
    }
    let java = cobaltite(&root, &["java", "--format", "FREE", "--dialect", "MF", "m.cbl", "-o", "."]);
    assert!(shown(&java).contains("not supported in Java: EXEC CICS"), "java: {}", shown(&java));
    let _ = fs::remove_dir_all(&root);
}
