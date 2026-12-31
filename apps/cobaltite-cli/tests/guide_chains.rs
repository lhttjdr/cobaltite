//! The example and the quoted messages of the user guide on CHAIN (docs/using/calls.md, the same in the three languages):
//! the COBOL text is written out as it is there, run with `cobaltite run` and as a compiled program, and its output and
//! the messages are those of the guide.

use std::path::PathBuf;
use std::process::Command;

const PAGES: [(&str, &str); 3] = [
    ("english", include_str!("../../../docs/using/calls.md")),
    ("chinese", include_str!("../../../docs/zh/using/calls.md")),
    ("japanese", include_str!("../../../docs/ja/using/calls.md")),
];

/// The ```cobol block of the page which has `CHAIN "S" USING X` in it.
fn example(page: &str) -> String {
    for block in page.replace('\r', "").split("```").skip(1).step_by(2) {
        let (language, text) = block.split_once('\n').unwrap();
        if language.trim() == "cobol" && text.contains("CHAIN \"S\" USING X") {
            return text.to_string();
        }
    }
    panic!("no cobol example of CHAIN in the page");
}

const MESSAGES: [&str; 5] = [
    "not supported: CHAIN of M: the program which CHAIN passes control to can be any program except itself (HRLHLHPDF806)",
    "not supported: CHAIN USING BY CONTENT is not yet executed: CHAIN USING takes identifiers BY REFERENCE here",
    "not supported: CHAIN of a name in an item with USING is not yet executed",
    "not supported: CHAIN in a run with EXTERNAL data or files is not yet executed: HRLHLHPDF805 and HRLHLHPDF806 do not tell whether EXTERNAL data is kept and EXTERNAL files stay open",
    "not supported in Java: CHAIN is not executed yet",
];

#[test]
fn the_example_of_the_page() {
    let examples: Vec<String> = PAGES.iter().map(|(_, page)| example(page)).collect();
    assert_eq!(examples[0], examples[1]);
    assert_eq!(examples[0], examples[2]);
    for (language, page) in PAGES {
        for message in MESSAGES {
            assert!(page.contains(message), "{language}: no {message}");
        }
    }
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-chains-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("chain.cbl"), &examples[0]).unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["run", "--dialect", "MF", "--format", "FREE", "chain.cbl"]).current_dir(&dir).output().unwrap();
    assert_eq!((run.status.code(), String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n")), (Some(0), "M ABC after\n".into()), "{}", String::from_utf8_lossy(&run.stderr));
    let made = Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(["compile", "--dialect", "MF", "--format", "FREE", "chain.cbl", "-o", "program"]).current_dir(&dir).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let compiled = Command::new(dir.join("program")).current_dir(&dir).output().unwrap();
    assert_eq!((compiled.status.code(), String::from_utf8_lossy(&compiled.stdout).replace("\r\n", "\n")), (Some(0), "M ABC after\n".into()), "{}", String::from_utf8_lossy(&compiled.stderr));
    let _ = std::fs::remove_dir_all(&dir);
}
