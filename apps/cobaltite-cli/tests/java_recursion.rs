//! Programs which call themselves or each other, translated to Java (docs/translation/java.md, "Recursive programs").

use std::process::{Command, Output};

const DEEP: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. deep RECURSIVE.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC 9 VALUE 0.\nLOCAL-STORAGE SECTION.\n01 L PIC 9.\nPROCEDURE DIVISION.\n    ADD 1 TO K.\n    IF K < 3 CALL 'DEEP'.\n    DISPLAY K.\n    GOBACK.\nEND PROGRAM deep.\n";
const ENDS: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. ends.\nPROCEDURE DIVISION.\n    CALL 'DEEP'.\n    DISPLAY 'back'.\n    STOP RUN.\nEND PROGRAM ends.\n";
const NOTE: &str = "note: DEEP is called by a program of the run, so no class has a main and none can start a run; start it by a program which calls it";
/// The word of the note which says that no class has a `main`.
const NO_MAIN: &str = "is called by a program of the run, so no class has a main and none can start a run";
/// A calls B, which calls A.
const EACH_OTHER: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. a RECURSIVE.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC 9 VALUE 0.\nLOCAL-STORAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION.\n    ADD 1 TO K.\n    IF K < 3 CALL 'B'.\n    GOBACK.\nEND PROGRAM a.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. b RECURSIVE.\nDATA DIVISION.\nLOCAL-STORAGE SECTION.\n01 L PIC X.\nPROCEDURE DIVISION.\n    CALL 'A'.\n    GOBACK.\nEND PROGRAM b.\n";

/// Alone, a program which calls itself is translated without the note and its class has `main`, and the run is that of `run`; two
/// which call each other get the note and no `main`; with a program which calls it, there is no note and the run is that of `run`.
#[test]
fn a_run_without_a_class_to_start_is_told() {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("java-recursion-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("deep.cbl"), DEEP).unwrap();
    std::fs::write(dir.join("ends.cbl"), ENDS).unwrap();
    let cobaltite = |args: &[&str]| -> Output { Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).current_dir(&dir).output().unwrap() };
    let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    let alone = cobaltite(&["java", "--dialect", "MF", "--format", "FREE", "--classes", "deep.cbl", "-o", "alone"]);
    assert!(alone.status.success() && !text(&alone.stderr).contains("no class has a main"), "{}", text(&alone.stderr));
    assert!(std::fs::read_to_string(dir.join("alone/Deep.java")).unwrap().contains("static void main("));
    std::fs::write(dir.join("each.cbl"), EACH_OTHER).unwrap();
    let each = cobaltite(&["java", "--dialect", "MF", "--format", "FREE", "each.cbl", "-o", "each"]);
    assert!(each.status.success() && text(&each.stderr).contains(&format!("note: A {NO_MAIN}")), "{}", text(&each.stderr));
    assert!(["A", "B"].iter().all(|c| !std::fs::read_to_string(dir.join(format!("each/{c}.java"))).unwrap().contains("static void main(")));
    let both = cobaltite(&["java", "--dialect", "MF", "--format", "FREE", "--classes", "-o", "both", "ends.cbl", "deep.cbl"]);
    assert!(both.status.success() && !text(&both.stderr).contains(NOTE), "{}", text(&both.stderr));
    let run = cobaltite(&["run", "--dialect", "MF", "--format", "FREE", "ends.cbl", "deep.cbl"]);
    assert_eq!(text(&run.stdout), "3\n3\n3\nback\n", "{}", text(&run.stderr));
    if Command::new("javac").arg("-version").output().is_err() {
        return eprintln!("Skipped: javac is not there.");
    }
    let alone_run = cobaltite(&["run", "--dialect", "MF", "--format", "FREE", "deep.cbl"]);
    assert_eq!(text(&alone_run.stdout), "3\n3\n3\n", "{}", text(&alone_run.stderr));
    let java_alone = Command::new("java").args(["-XX:-UsePerfData", "-cp", "alone", "Deep"]).current_dir(&dir).output().unwrap();
    assert_eq!(text(&java_alone.stdout), text(&alone_run.stdout), "{}", text(&java_alone.stderr));
    let java = Command::new("java").args(["-XX:-UsePerfData", "-cp", "both", "Ends"]).current_dir(&dir).output().unwrap();
    assert_eq!(text(&java.stdout), text(&run.stdout), "{}", text(&java.stderr));
    let _ = std::fs::remove_dir_all(&dir);
}
