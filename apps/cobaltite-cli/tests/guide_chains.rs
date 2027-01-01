//! The example and the quoted refusals of the user guide on CHAIN (docs/using/calls.md, the same in the three languages):
//! the COBOL texts are written out as they are there, run with `cobaltite run`, compiled and (for the Java message) given to
//! `cobaltite java`, and what they display and tell is that of the guide.

use std::path::PathBuf;
use std::process::{Command, Output};

mod native;

const PAGES: [(&str, &str); 3] = [
    ("english", include_str!("../../../docs/using/calls.md")),
    ("chinese", include_str!("../../../docs/zh/using/calls.md")),
    ("japanese", include_str!("../../../docs/ja/using/calls.md")),
];

/// The ```cobol block of the page which has `CHAIN "S" USING X` in it, or another operand.
fn example(page: &str, operand: &str) -> String {
    for block in page.replace('\r', "").split("```").skip(1).step_by(2) {
        let (language, text) = block.split_once('\n').unwrap();
        if language.trim() == "cobol" && text.contains(&format!("CHAIN \"S\" USING {operand}")) {
            return text.to_string();
        }
    }
    panic!("no cobol example of CHAIN in the page");
}

fn cobaltite(args: &[&str], folder: &std::path::Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(args).current_dir(folder).output().unwrap()
}

fn failed_with(out: &Output, message: &str) -> bool {
    !out.status.success() && String::from_utf8_lossy(&out.stderr).contains(message)
}

enum Refusal {
    /// Refused by lowering: `run` and `compile` tell the message.
    Lowering,
    /// Compiles, and the program stops at the CHAIN statement with the message.
    Stops,
    /// Run executes it; `java` refuses it with the message.
    Java,
}

struct Quoted {
    message: &'static str,
    source: &'static str,
    kind: Refusal,
}

const SELF: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    CHAIN \"M\".\nEND PROGRAM M.\n";
const CONTENT: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(3) VALUE \"abc\".\nPROCEDURE DIVISION.\n    CHAIN \"S\" USING BY CONTENT X.\nEND PROGRAM M.\n";
const ITEM_USING: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC X(4) VALUE \"S\".\n01 X PIC X(3) VALUE \"abc\".\nPROCEDURE DIVISION.\n    CHAIN N USING X.\nEND PROGRAM M.\n";
const EXTERNAL: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\nSELECT F ASSIGN TO \"f.dat\" ORGANIZATION LINE SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD F EXTERNAL.\n01 FR PIC X.\nWORKING-STORAGE SECTION.\n01 E PIC X EXTERNAL.\nPROCEDURE DIVISION.\n    CHAIN \"S\".\nEND PROGRAM M.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nPROCEDURE DIVISION.\n    GOBACK.\nEND PROGRAM S.\n";
const RETURNING: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    CHAIN \"S\".\nEND PROGRAM M.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 R PIC S9(9) COMP-5.\nPROCEDURE DIVISION RETURNING R.\n    MOVE 8 TO R\n    GOBACK.\nEND PROGRAM S.\n";
const JAVA: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X(3) VALUE \"abc\".\nPROCEDURE DIVISION.\n    CHAIN \"S\" USING X.\nEND PROGRAM M.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 A PIC X(3).\nPROCEDURE DIVISION USING A.\n    DISPLAY A\n    GOBACK.\nEND PROGRAM S.\n";

const QUOTED: [Quoted; 6] = [
    Quoted { message: "CHAIN of M: the program which CHAIN passes control to can be any program except itself (HRLHLHPDF806)", source: SELF, kind: Refusal::Lowering },
    Quoted {
        message: "not supported: CHAIN USING BY CONTENT is not yet executed: CHAIN USING takes identifiers BY REFERENCE here",
        source: CONTENT,
        kind: Refusal::Lowering,
    },
    Quoted {
        message: "not supported: CHAIN of a name in an item with USING is not yet executed",
        source: ITEM_USING,
        kind: Refusal::Lowering,
    },
    Quoted {
        message: "not supported: CHAIN in a run with EXTERNAL data or files is not yet executed: HRLHLHPDF805 and HRLHLHPDF806 do not tell whether EXTERNAL data is kept and EXTERNAL files stay open",
        source: EXTERNAL,
        kind: Refusal::Lowering,
    },
    Quoted { message: "S gives back R with RETURNING, so it has to be called by another program", source: RETURNING, kind: Refusal::Stops },
    Quoted { message: "not supported in Java: CHAIN is not executed yet", source: JAVA, kind: Refusal::Java },
];

#[test]
fn the_example_of_the_page() {
    let examples: Vec<String> = PAGES.iter().map(|(_, page)| example(page, "X")).collect();
    assert_eq!(examples[0], examples[1]);
    assert_eq!(examples[0], examples[2]);
    for (language, page) in PAGES {
        for q in &QUOTED {
            assert!(page.contains(&format!("`{}`", q.message)), "{language}: no quoted `{}`", q.message);
        }
    }
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-chains-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("chain.cbl"), &examples[0]).unwrap();
    let run = cobaltite(&["run", "--dialect", "MF", "--format", "FREE", "chain.cbl"], &dir);
    assert_eq!((run.status.code(), String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n")), (Some(0), "M ABC after\n".into()), "{}", String::from_utf8_lossy(&run.stderr));
    // Builds the runtime of compiled programs, which `cargo test` does not.
    let options = native::options();
    if let Err(why) = options {
        eprintln!("Skipped: compiled programs: {why}.");
    }
    let compile = |source: &str, program: &str| {
        let mut args = vec!["compile", "--dialect", "MF", "--format", "FREE"];
        args.extend(options.ok()?.iter().map(String::as_str));
        args.extend([source, "-o", program]);
        Some(cobaltite(&args, &dir))
    };
    if let Some(made) = compile("chain.cbl", "program") {
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
        let compiled = Command::new(dir.join("program")).current_dir(&dir).output().unwrap();
        assert_eq!((compiled.status.code(), String::from_utf8_lossy(&compiled.stdout).replace("\r\n", "\n")), (Some(0), "M ABC after\n".into()), "{}", String::from_utf8_lossy(&compiled.stderr));
    }
    // A value which MOVE cannot give the parameter (HRLHLHPDFA02), and its remedy.
    let message = "A cannot be moved to P: an item of BINARY-CHAR, BINARY-SHORT, BINARY-LONG or BINARY-DOUBLE can only be moved to a numeric or numeric-edited item (HRLHLHPDFA02)";
    let [stops, remedy] = ["A", "E"].map(|operand| PAGES.map(|(_, page)| example(page, operand)));
    assert!(stops.iter().all(|e| *e == stops[0]) && remedy.iter().all(|e| *e == remedy[0]), "the examples of the three languages differ");
    assert!(PAGES.iter().all(|(_, page)| page.contains(&format!("`{message}`")) && page.contains("`[0000000012  ]`")));
    for (source, is_right) in [(&stops[0], false), (&remedy[0], true)] {
        std::fs::write(dir.join("v.cbl"), source).unwrap();
        let holds = |o: &Output| if is_right { o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "[0000000012  ]" } else { failed_with(o, message) };
        let run = cobaltite(&["run", "--dialect", "MF", "--format", "FREE", "v.cbl"], &dir);
        assert!(holds(&run), "run: {} {}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
        if let Some(made) = compile("v.cbl", "vprog") {
            assert!(made.status.success(), "compile: {}", String::from_utf8_lossy(&made.stderr));
            let compiled = Command::new(dir.join("vprog")).current_dir(&dir).output().unwrap();
            assert!(holds(&compiled), "compiled: {} {}", String::from_utf8_lossy(&compiled.stdout), String::from_utf8_lossy(&compiled.stderr));
        }
    }
    // A longer record which redefines the parameter (HRLHLHDPF602), and the remedies for a number and for characters.
    let message = "Q goes up to byte 10, but the program was called with something of 3 bytes";
    for (operand, shown, is_right) in [("B", "[123]", false), ("C", "[0000000123]", true), ("D", "[abc][abcde     ]", true)] {
        let sources = PAGES.map(|(_, page)| example(page, operand));
        assert!(sources.iter().all(|e| *e == sources[0]), "the examples of the three languages differ");
        assert!(PAGES.iter().all(|(_, page)| page.contains(&format!("`{shown}`")) && page.contains(&format!("`{message}`"))));
        std::fs::write(dir.join("v.cbl"), &sources[0]).unwrap();
        let holds = |o: &Output| String::from_utf8_lossy(&o.stdout).trim() == shown && if is_right { o.status.success() } else { failed_with(o, message) };
        let run = cobaltite(&["run", "--dialect", "MF", "--format", "FREE", "v.cbl"], &dir);
        assert!(holds(&run), "run: {} {}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
        if let Some(made) = compile("v.cbl", "vprog") {
            assert!(made.status.success(), "compile: {}", String::from_utf8_lossy(&made.stderr));
            let compiled = Command::new(dir.join("vprog")).current_dir(&dir).output().unwrap();
            assert!(holds(&compiled), "compiled: {} {}", String::from_utf8_lossy(&compiled.stdout), String::from_utf8_lossy(&compiled.stderr));
        }
    }
    for q in &QUOTED {
        std::fs::write(dir.join("q.cbl"), q.source).unwrap();
        if matches!(q.kind, Refusal::Java) {
            let run = cobaltite(&["run", "--dialect", "MF", "--format", "FREE", "q.cbl"], &dir);
            assert_eq!((run.status.code(), String::from_utf8_lossy(&run.stdout).trim()), (Some(0), "abc"), "{}", String::from_utf8_lossy(&run.stderr));
            let made = cobaltite(&["java", "--dialect", "MF", "--format", "FREE", "q.cbl", "-o", "classes"], &dir);
            assert!(failed_with(&made, q.message), "java: {}", String::from_utf8_lossy(&made.stderr));
            continue;
        }
        let run = cobaltite(&["run", "--dialect", "MF", "--format", "FREE", "q.cbl"], &dir);
        assert!(failed_with(&run, q.message), "run: {} {}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
        let Some(made) = compile("q.cbl", "qprog") else { continue };
        match q.kind {
            Refusal::Lowering => assert!(failed_with(&made, q.message), "compile: {}", String::from_utf8_lossy(&made.stderr)),
            Refusal::Stops => {
                assert!(made.status.success(), "compile: {}", String::from_utf8_lossy(&made.stderr));
                let stopped = Command::new(dir.join("qprog")).current_dir(&dir).output().unwrap();
                assert!(failed_with(&stopped, q.message), "compiled: {}", String::from_utf8_lossy(&stopped.stderr));
            }
            Refusal::Java => unreachable!(),
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}
