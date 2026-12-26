//! What `cobaltite detect` tells of the versions of a compiler.

use std::process::Command;

/// The communication module is there up to level 12 of Micro Focus, whose last product is Net Express 5.1 (atcomm of Server
/// Express 4.0 SP2; later levels: COBCH1895), and `$SET` tells that the program is for Micro Focus.
#[test]
fn versions_of_micro_focus_by_their_names() {
    let dir = std::env::temp_dir().join(format!("cobaltite-detect-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let program = "      $SET ANS85\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       COMMUNICATION SECTION.\n       \
                   CD CD-OUT FOR OUTPUT STATUS KEY IS CD-STATE.\n       PROCEDURE DIVISION.\n       MAIN-PARA.\n           STOP RUN.\n";
    std::fs::write(dir.join("t.cbl"), program).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
        .args(["detect", "t.cbl"])
        .current_dir(&dir)
        .env_remove("COBDIR")
        .env_remove("COBOPT")
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let (text, err) = (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(0), "{text}{err}");
    assert!(text.contains("probably Micro Focus (MF)"), "{text}{err}");
    assert!(text.lines().any(|l| l.trim_start().starts_with("Versions") && l.ends_with("up to MFLEVEL NE5.1")), "{text}{err}");
}
