//! `-Dcobaltite.record=<file>`: the Java runtime writes down the lines of the translated classes which an exception leaves, for
//! `cobaltite coverage jacoco` (design/coverage.md, "The record"). What the command makes of it is in apps/cobaltite-cli.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use cobaltite_semantics::Dialect;
use common::{runtime_classes, translated_together};

/// The runtime, whose exceptions all have to be known to the record.
const RUNTIME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src");

/// COV-117: an exception which has no stack trace of its own notes the stack where it is made, and says so. One which is checked stays within
/// the runtime, as the translated code declares none.
#[test]
fn every_exception_without_a_trace_notes_the_stack() {
    let mut seen = 0;
    for file in fs::read_dir(RUNTIME).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "java")) {
        let text = fs::read_to_string(&file).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for (n, _) in lines.iter().enumerate().filter(|(_, l)| l.trim_start().starts_with("super(") && l.ends_with("false, false);")) {
            let class = lines[..n].iter().rev().find(|l| l.contains(" class ") && l.contains(" extends ")).unwrap();
            if class.contains("extends Exception") {
                continue;
            }
            let place = format!("{}:{}: {}", file.display(), n + 1, class.trim());
            assert!(class.contains("implements Noted") || class.contains("implements Cobol.Noted"), "{place}");
            let constructor: Vec<&str> = lines[n..].iter().take_while(|l| l.trim() != "}").map(|l| l.trim()).collect();
            assert!(constructor.iter().any(|l| *l == "Left.here();" || *l == "Cobol.Left.here();"), "{place}");
            seen += 1;
        }
    }
    assert!(seen >= 9, "{seen}");
}

/// The record which these programs leave: how the run ended, and the texts of the lines of Java on the stack, without those of `main`.
fn left(what: &str, sources: &[&str], dialect: Dialect, options: &[&str]) -> (String, Vec<String>) {
    let folder = std::env::temp_dir().join(format!("cobaltite-record-{what}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let sources: Vec<String> = sources.iter().map(|s| s.to_string()).collect();
    let classes = translated_together(&sources, dialect).unwrap();
    let files: Vec<PathBuf> = classes.iter().map(|c| folder.join(format!("{}.java", c.name))).collect();
    classes.iter().zip(&files).for_each(|(c, f)| fs::write(f, &c.source).unwrap());
    let made = Command::new("javac").args(["-J-XX:-UsePerfData", "-nowarn", "-encoding", "UTF-8", "-cp"]).arg(runtime_classes()).arg("-d").arg(&folder).args(&files).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let record = folder.join("left.txt");
    run(&folder, &record, &classes[0].name, options);
    let text = fs::read_to_string(&record).unwrap();
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("cobaltite record 1"));
    let how = lines.next().unwrap().split(' ').nth(2).unwrap().to_string();
    let line_of = |class: &str, n: usize| {
        let c = classes.iter().find(|c| c.name == class.split('$').next().unwrap()).unwrap();
        c.source.lines().nth(n - 1).unwrap().trim().to_string()
    };
    let at = lines.filter_map(|l| l.strip_prefix("at ")?.split_once(' ')).map(|(class, n)| line_of(class, n.parse().unwrap()));
    let mut at: Vec<String> = at.filter(|l| !l.contains("run()") && !l.starts_with("main") && !l.starts_with("Cobol.")).collect();
    at.sort();
    let _ = fs::remove_dir_all(&folder);
    (how, at)
}

fn run(folder: &Path, record: &Path, class: &str, options: &[&str]) -> std::process::Output {
    let path = std::env::join_paths([folder, runtime_classes()]).unwrap();
    Command::new("java").arg("-XX:-UsePerfData").arg(format!("-Dcobaltite.record={}", record.display())).args(options).arg("-cp").arg(path).arg(class).output().unwrap()
}

fn program(name: &str, data: &str, procedure: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC 9(5) VALUE 0.\n01 T.\n 02 X PIC 9 OCCURS 3 VALUE 1.\n{data}PROCEDURE DIVISION.\n{procedure}END PROGRAM {name}.\n")
}

/// COV-030, COV-031, COV-032: the PERFORMs around what ends the run, a called program, or fails are on the stack; one which came back is not.
#[test]
fn lines_which_an_exception_leaves() {
    let ends = |last: &str| program("RECMAIN", "", &format!("MAIN.\n    PERFORM P.\n    PERFORM Q.\n    DISPLAY 'never'.\nP.\n    ADD 1 TO K.\nQ.\n    PERFORM R.\nR.\n    {last}.\nZ.\n    DISPLAY 'z'.\n"));
    let (how, at) = left("stop", &[&ends("STOP RUN")], Dialect::Ibm, &[]);
    assert_eq!((how.as_str(), at), ("whole", ["q();", "r();", "throw new Cobol.StopRun();"].map(String::from).to_vec()));
    let (how, at) = left("error", &[&ends("MOVE X(K + 8) TO K")], Dialect::Ibm, &[]);
    assert_eq!((how.as_str(), at.len()), ("whole", 3), "{at:?}");
    assert!(at.contains(&"q();".to_string()) && at.contains(&"r();".to_string()) && at.iter().any(|l| l.contains("t.x[")), "{at:?}");
    let caller = program("RECMAIN", "", "MAIN.\n    PERFORM P.\n    DISPLAY 'back'.\n    STOP RUN.\nP.\n    CALL 'RECSUB'.\n");
    let called = |last: &str| program("RECSUB", "", &format!("MAIN.\n    PERFORM S.\n    DISPLAY 'never'.\nS.\n    {last}.\nZ.\n    DISPLAY 'z'.\n"));
    for last in ["EXIT PROGRAM", "STOP RUN"] {
        let (how, at) = left("called", &[&caller, &called(last)], Dialect::Ibm, &[]);
        assert_eq!(how, "whole", "{last}");
        assert!(at.contains(&"p();".to_string()) && at.contains(&"s();".to_string()), "{last}: {at:?}");
    }
}

/// COV-064: nothing leaves a line of a program which comes to its end.
#[test]
fn nothing_is_left_in_a_run_which_comes_back() {
    let (how, at) = left("end", &[&program("RECMAIN", "", "MAIN.\n    PERFORM P.\n    STOP RUN.\nP.\n    ADD 1 TO K.\n")], Dialect::Ibm, &[]);
    assert_eq!(how, "whole");
    assert!(!at.contains(&"p();".to_string()), "{at:?}");
}

/// COV-110, COV-111, COV-119: how deep a run was when it ended.
#[test]
fn a_trace_which_is_cut_is_told() {
    let caller = program("RECMAIN", "", "MAIN.\n    CALL 'RECSUB'.\n    DISPLAY 'never'.\n");
    let called = |last: &str| program("RECSUB RECURSIVE", "", &format!("MAIN.\n    ADD 1 TO K.\n    IF K > 3000 {last}.\n    CALL 'RECSUB'.\n    DISPLAY 'never'.\nZ.\n    DISPLAY 'z'.\n")).replace("END PROGRAM RECSUB RECURSIVE", "END PROGRAM RECSUB");
    let how = |last: &str, options: &[&str]| left("deep", &[&caller, &called(last)], Dialect::Ibm, options).0;
    assert_eq!(how("MOVE X(K) TO K", &[]), "cut");
    assert_eq!(how("MOVE X(K) TO K", &["-XX:MaxJavaStackTraceDepth=1000000"]), "whole");
    assert_eq!(how("STOP RUN", &[]), "whole");
}

/// COV-113, COV-114, COV-118: a file which is no record stays as it is; without the agent of JaCoCo there is no session; and without the property
/// the program does the same.
#[test]
fn the_file_and_a_run_without_the_property() {
    let folder = std::env::temp_dir().join(format!("cobaltite-record-file-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let source = program("RECMAIN", "", "MAIN.\n    PERFORM P.\nP.\n    DISPLAY 'p'.\n    STOP RUN.\nZ.\n    DISPLAY 'z'.\n");
    let classes = translated_together(&[source], Dialect::Ibm).unwrap();
    let file = folder.join(format!("{}.java", classes[0].name));
    fs::write(&file, &classes[0].source).unwrap();
    assert!(Command::new("javac").args(["-J-XX:-UsePerfData", "-nowarn", "-encoding", "UTF-8", "-cp"]).arg(runtime_classes()).arg("-d").arg(&folder).arg(&file).status().unwrap().success());
    let record = folder.join("left.txt");
    fs::write(&record, "mine\n").unwrap();
    let out = run(&folder, &record, &classes[0].name, &[]);
    let path = std::env::join_paths([folder.as_path(), runtime_classes()]).unwrap();
    let without = Command::new("java").arg("-XX:-UsePerfData").arg("-cp").arg(path).arg(&classes[0].name).current_dir(&folder).output().unwrap();
    assert_eq!((out.status.code(), &out.stdout), (without.status.code(), &without.stdout));
    assert!(String::from_utf8_lossy(&out.stderr).contains("not a record of cobaltite"), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!((without.stderr, fs::read_to_string(&record).unwrap().as_str()), (Vec::new(), "mine\n"));
    fs::remove_file(&record).unwrap();
    for _ in 0..2 {
        run(&folder, &record, &classes[0].name, &[]);
    }
    let text = fs::read_to_string(&record).unwrap();
    assert_eq!((text.matches("cobaltite record 1").count(), text.matches("\nrun - whole ").count()), (1, 2), "{text}");
    let _ = fs::remove_dir_all(&folder);
}
