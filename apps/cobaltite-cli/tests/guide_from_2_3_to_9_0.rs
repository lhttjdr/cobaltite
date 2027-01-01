//! The user guide on a program of Micro Focus 2.3 Update 2 at 9.0 (docs/using/from-2-3-to-9-0.md; the same examples in the three
//! languages): each program and command is run at MF:VC-2.3-U2 and at MF:VC-9.0 as it is there, with its output, its message and
//! its exit status, and the remedies and rows of the page are tried. The pages cited: GUID-4ADDAE29 (FASTINIT), HRLHLHPDF90B
//! (INITIALIZE), GUID-D16C5A95 (DISPSIGN), HRLHLHPDF80D (the sign before 4.0), HRCDRHCDIR1D and HRLHLHPDF209 (ASSIGN),
//! HRLHLHPDF40F (the occurrences above the count), HRCDRHCDIR6Q (SSRANGE), HRLHLHCOMP0N (__unix, __windows), HRLHLHPDF40Q
//! (COMP-5 to characters), HRCDRHCDIR4N (a boolean item with ODOSLIDE), HRCDRHCDIR5S and HRCDRHCDIR92 (P64 and RETURN-CODE),
//! HRLHLHPDFC06 (the status of the run), HRCDRHCDIRB3, HRCDRHCDIR53 and HRCDRHCDIR5H (names of dialects and values),
//! HRLHLHARES01U005 (the reserved-word tables of the releases), GUID-9800783A (OPTIMIZECURSORS),
//! HRCDRHCDIR61, HRCDRHCDIR1T, HRCDRHCDIR83, HRLHLHPDF40N and HRLHLHCLANU935 (the storage pages of 8.0 and 9.0), and the
//! Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0 (pp. 123, 133 and 135: COBCH0649, COBCH1888).

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

mod native;

const PAGES: [&str; 3] = [
    include_str!("../../../docs/using/from-2-3-to-9-0.md"),
    include_str!("../../../docs/zh/using/from-2-3-to-9-0.md"),
    include_str!("../../../docs/ja/using/from-2-3-to-9-0.md"),
];

/// The fenced blocks of a page: its language and its text.
fn blocks(page: &str) -> Vec<(String, String)> {
    page.replace('\r', "")
        .split("```")
        .skip(1)
        .step_by(2)
        .map(|b| {
            let (lang, text) = b.split_once('\n').unwrap();
            (lang.trim().to_string(), text.to_string())
        })
        .collect()
}

/// The program with this `PROGRAM-ID`, and its `sh` commands with the `text` each shows.
fn example(blocks: &[(String, String)], id: &str) -> (String, Vec<(String, String)>) {
    let at = blocks.iter().position(|(lang, text)| lang == "cobol" && text.contains(&format!("PROGRAM-ID. {id}."))).unwrap_or_else(|| panic!("no example {id}"));
    let source = blocks[at].1.clone();
    let mut pairs = Vec::new();
    let mut i = at + 1;
    while i + 1 < blocks.len() && blocks[i].0 == "sh" && blocks[i + 1].0 == "text" {
        pairs.push((blocks[i].1.trim().to_string(), blocks[i + 1].1.clone()));
        i += 2;
    }
    assert!(!pairs.is_empty(), "no command for {id}");
    (source, pairs)
}

struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("guide-2-3-to-9-0-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    fn write(&self, name: &str, text: &str) {
        fs::write(self.0.join(name), text).unwrap();
    }

    fn remove(&self, name: &str) {
        let _ = fs::remove_file(self.0.join(name));
    }

    fn exists(&self, name: &str) -> bool {
        self.0.join(name).exists()
    }

    fn run_args(&self, words: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(words).current_dir(&self.0).env_remove("COBDIR").env_remove("COBOPT").output().unwrap()
    }

    fn run(&self, command: &str) -> Output {
        let words: Vec<&str> = command.split_whitespace().collect();
        assert_eq!(words.first(), Some(&"cobaltite"), "{command}");
        self.run_args(&words[1..])
    }
}

/// What a run wrote, its status and its errors.
fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

fn shown(o: &Output) -> String {
    format!("{:?}\n{}{}", o.status.code(), text(&o.stdout), text(&o.stderr))
}

/// The command failed, showed nothing on the output, and its errors have these pieces in order, apart by `…`.
fn told(o: &Output, words: &str) -> bool {
    if o.status.success() || !o.stdout.is_empty() {
        return false;
    }
    let errors = text(&o.stderr);
    let mut rest = errors.as_str();
    words.trim().split('…').filter(|p| !p.is_empty()).all(|piece| match rest.split_once(piece) {
        Some((_, after)) => {
            rest = after;
            true
        }
        None => false,
    })
}

/// The page's code blocks are the same in the three languages.
#[test]
fn the_examples_are_the_same_in_the_three_languages() {
    let [english, chinese, japanese] = PAGES.map(blocks);
    assert_eq!(english, chinese);
    assert_eq!(english, japanese);
}

/// Each program and command between fences runs as the page shows: its output, its message and its exit status.
#[test]
fn the_examples_of_the_page() {
    let b = blocks(PAGES[0]);
    let f = Folder::new("examples");
    for id in ["FAST", "DEP", "SIGNS", "SHOWME", "GONE", "ASGN", "PARTS", "PLACE", "BIG"] {
        let (source, pairs) = example(&b, id);
        let file = pairs[0].0.split_whitespace().last().unwrap().to_string();
        f.write(&file, &source);
        for (command, expected) in &pairs {
            assert!(command.starts_with("cobaltite run ") || command.starts_with("cobaltite check --strict "), "{command}");
            f.remove("DATFIL");
            f.remove("newfile.dat");
            let out = f.run(command);
            if id == "SHOWME" && command.starts_with("cobaltite check --strict ") {
                // The exact single line of the strict warning, stdout empty and exit 1, at both releases.
                assert_eq!(
                    (out.status.code(), text(&out.stdout).as_str(), text(&out.stderr).as_str()),
                    (Some(1), "", expected.as_str()),
                    "{command}: {}",
                    shown(&out)
                );
            }
            if id == "SIGNS" {
                let errors = text(&out.stderr);
                if command.contains("MF:VC-2.3-U2") {
                    assert!(errors.contains("run.display-numbers"), "{command}: {}", shown(&out));
                } else {
                    assert!(!errors.contains("run.display-numbers"), "{command}: {}", shown(&out));
                }
            }
            if id == "PARTS" {
                let errors = text(&out.stderr);
                assert!(errors.contains("run.byte-order") && errors.contains("run.program-names"), "{command}: {}", shown(&out));
            }
            if id == "ASGN" {
                if command.contains("MF:VC-2.3-U2") {
                    assert_eq!(fs::read(f.0.join("DATFIL")).unwrap(), b"abcd".to_vec(), "{command}: {}", shown(&out));
                } else {
                    assert!(!f.exists("DATFIL"), "{command}: the refused program made the file: {}", shown(&out));
                }
            }
            let failure = expected.contains("warning:") || expected.contains("not supported:") || expected.contains("is not within its");
            if failure {
                assert!(told(&out, expected), "{id}: {command}: {}\nexpected: {expected}", shown(&out));
                let code = out.status.code().unwrap();
                // A run-time error of Micro Focus is 255, on Windows 32; a refusal is 1.
                let wanted = if id == "PARTS" { if cfg!(windows) { 32 } else { 255 } } else { 1 };
                assert_eq!(code, wanted, "{id}: {command}: {}", shown(&out));
            } else {
                assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), expected.as_str()), "{id}: {command}: {}", shown(&out));
            }
        }
    }
    // The programs compile and translate to Java at both versions.
    let (fast, _) = example(&b, "FAST");
    let (dep, _) = example(&b, "DEP");
    f.write("FAST.cbl", &fast);
    f.write("DEP.cbl", &dep);
    for (file, dialect) in [("FAST.cbl", "MF:VC-2.3-U2"), ("FAST.cbl", "MF:VC-9.0"), ("DEP.cbl", "MF:VC-2.3-U2"), ("DEP.cbl", "MF:VC-9.0")] {
        let out = f.run(&format!("cobaltite java --dialect {dialect} -o out {file}"));
        assert!(out.status.success(), "java {file} {dialect}: {}", shown(&out));
    }
    match native::options() {
        Ok(options) => {
            for (source, name, old, new) in [("FAST.cbl", "FAST", "[a c e ]\n", "[a a a ]\n"), ("DEP.cbl", "DEP", "00345\n", "00000\n")] {
                for (dialect, program, expected) in [("MF:VC-2.3-U2", format!("{name}23"), old), ("MF:VC-9.0", format!("{name}90"), new)] {
                    let mut args = vec!["compile", "--dialect", dialect];
                    args.extend(options.iter().map(String::as_str));
                    args.extend([source, "-o", program.as_str()]);
                    let made = f.run_args(&args);
                    assert!(made.status.success(), "compile {source} {dialect}: {}", shown(&made));
                    let ran = Command::new(f.0.join(&program)).current_dir(&f.0).output().unwrap();
                    assert_eq!((ran.status.code(), text(&ran.stdout).as_str()), (Some(0), expected), "compiled {source} {dialect}: {}", shown(&ran));
                }
            }
        }
        Err(why) => eprintln!("Skipped: compiled programs: {why}."),
    }
}

/// The remedies the page tells: the settings and programs which give the result of 2.3 Update 2 at 9.0.
#[test]
fn the_remedies_of_the_page() {
    let b = blocks(PAGES[0]);
    let f = Folder::new("remedies");
    let (fast, _) = example(&b, "FAST");
    let (dep, _) = example(&b, "DEP");
    let (signs, _) = example(&b, "SIGNS");
    let (showme, _) = example(&b, "SHOWME");
    let (assign, _) = example(&b, "ASGN");
    let (parts, _) = example(&b, "PARTS");
    let (place, _) = example(&b, "PLACE");

    // NOFASTINIT gives the result of 2.3 Update 2.
    f.write("FAST.cbl", &format!("      $SET NOFASTINIT\n{fast}"));
    let out = f.run("cobaltite run --dialect MF:VC-9.0 FAST.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "[a c e ]\n"), "{}", shown(&out));

    // DEP: the rule run.initialize-depending = "as-receiver" under [run] gives the result of 2.3 Update 2.
    f.write("DEP.cbl", &dep);
    f.write("recv.toml", "format = 1\nname = \"recv\"\nextends = [\"MF\"]\n\n[run]\ninitialize-depending = \"as-receiver\"\n");
    let out = f.run("cobaltite run --dialect MF:VC-9.0 --rules recv.toml DEP.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "00345\n"), "{}", shown(&out));

    // DISPSIGN"SEP" shows -012; SIGN TRAILING SEPARATE shows 012-; an edited item PIC -(2)9 shows -12.
    f.write("SIGNS.cbl", &signs.replace("$SET DIALECT\"ENTCOBOL\"", "$SET DIALECT\"ENTCOBOL\" DISPSIGN\"SEP\""));
    let out = f.run("cobaltite run --dialect MF:VC-9.0 SIGNS.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "-012\n"), "{}", shown(&out));
    f.write("SIGNS.cbl", &signs.replace("01 Z PIC S9(3) VALUE -12.", "01 Z PIC S9(3) SIGN TRAILING SEPARATE VALUE -12."));
    let out = f.run("cobaltite run --dialect MF:VC-9.0 SIGNS.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "012-\n"), "{}", shown(&out));
    f.write("EDITED.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. EDITED.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 Z PIC S9(3) VALUE -12.\n       01 E PIC -(2)9.\n       PROCEDURE DIVISION.\n           MOVE Z TO E\n           DISPLAY E UPON CONSOLE\n           GOBACK.\n");
    let out = f.run("cobaltite run --dialect MF:VC-9.0 EDITED.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "-12\n"), "{}", shown(&out));

    // With --strict, run stops at the reserved name at both releases; without it, the program runs.
    f.write("NAMES.cbl", &showme);
    let out = f.run("cobaltite run --strict --dialect MF:VC-9.0 NAMES.cbl");
    assert!(told(&out, "NAMES.cbl: warning: 5:11: JSON is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22)."), "{}", shown(&out));
    assert_eq!(
        (out.status.code(), text(&out.stdout).as_str(), text(&out.stderr).as_str()),
        (Some(1), "", "NAMES.cbl: warning: 5:11: JSON is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22).\n"),
        "{}",
        shown(&out)
    );
    let out = f.run("cobaltite run --strict --dialect MF:VC-2.3-U2 NAMES.cbl");
    assert_eq!(
        (out.status.code(), text(&out.stdout).as_str(), text(&out.stderr).as_str()),
        (Some(1), "", "NAMES.cbl: warning: 6:11: FIXED is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 2.3 Update 2 (MFLEVEL 18).\n"),
        "{}",
        shown(&out)
    );
    for dialect in ["MF:VC-2.3-U2", "MF:VC-9.0"] {
        let out = f.run(&format!("cobaltite run --dialect {dialect} NAMES.cbl"));
        assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "j f\n"), "{dialect}: {}", shown(&out));
    }
    // compile and java stop at the warning under --strict at 9.0 and write nothing.
    f.remove("out.ll");
    let out = f.run("cobaltite compile --emit-llvm --strict --dialect MF:VC-9.0 -o out NAMES.cbl");
    assert!(told(&out, "NAMES.cbl: warning: 5:11: JSON is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22)."), "{}", shown(&out));
    assert_eq!(out.status.code(), Some(1), "{}", shown(&out));
    assert!(!f.exists("out.ll"), "{}", shown(&out));
    let out = f.run("cobaltite java --strict --dialect MF:VC-9.0 -o outjava NAMES.cbl");
    assert!(told(&out, "NAMES.cbl: warning: 5:11: JSON is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22)."), "{}", shown(&out));
    assert_eq!(out.status.code(), Some(1), "{}", shown(&out));
    assert!(!f.exists("outjava"), "{}", shown(&out));

    // The reserved words of the table: check --strict warns the new ones at 9.0 and the dropped ones at 2.3 Update 2;
    // without --strict the program runs, except that ALLOCATE and FREE at 9.0 are statements too.
    let word_program = |word: &str| {
        format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. W.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 {word} PIC X VALUE \"x\".\n       PROCEDURE DIVISION.\n           DISPLAY {word}\n           GOBACK.\n")
    };
    let new_words = ["ALLOCATE", "FREE", "JSON", "END-JSON", "DECLARE", "JSON-CODE", "JSON-STATUS", "POINTER-32"];
    let dropped_words = ["PARSE", "ENCODING", "SQL", "TIMESTAMP", "CHAR", "BLOB", "FIXED"];
    for (word, new) in new_words.iter().map(|w| (*w, true)).chain(dropped_words.iter().map(|w| (*w, false))) {
        f.write("W.cbl", &word_program(word));
        let at_23 = f.run("cobaltite check --strict --dialect MF:VC-2.3-U2 W.cbl");
        let at_90 = f.run("cobaltite check --strict --dialect MF:VC-9.0 W.cbl");
        let (warned, passed) = if new { (&at_90, &at_23) } else { (&at_23, &at_90) };
        assert_eq!((passed.status.code(), text(&passed.stdout).as_str(), text(&passed.stderr).as_str()), (Some(0), "", ""), "{word}: {}", shown(passed));
        let (level, release) = if new { ("MFLEVEL 22", "9.0") } else { ("MFLEVEL 18", "2.3 Update 2") };
        let expected = format!("W.cbl: warning: 5:11: {word} is a reserved word of Micro Focus Visual COBOL and Enterprise Developer {release} ({level}).\n");
        assert_eq!((warned.status.code(), text(&warned.stdout).as_str(), text(&warned.stderr).as_str()), (Some(1), "", expected.as_str()), "{word}: {}", shown(warned));
        for dialect in ["MF:VC-2.3-U2", "MF:VC-9.0"] {
            let out = f.run(&format!("cobaltite run --dialect {dialect} W.cbl"));
            if new && matches!(word, "ALLOCATE" | "FREE") && dialect == "MF:VC-9.0" {
                assert!(told(&out, &format!("not supported: DISPLAY…not supported: {word}")), "{word} {dialect}: {}", shown(&out));
                assert_eq!(out.status.code(), Some(1), "{word} {dialect}: {}", shown(&out));
            } else {
                assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "x\n"), "{word} {dialect}: {}", shown(&out));
            }
        }
    }
    // At 9.0 MOVE FREE TO X is read as a MOVE statement, with X declared and undeclared.
    f.write("MOVE.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. WFREE.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 X PIC X.\n       PROCEDURE DIVISION.\n           MOVE FREE TO X\n           DISPLAY X\n           GOBACK.\n");
    let out = f.run("cobaltite run --dialect MF:VC-9.0 MOVE.cbl");
    assert!(told(&out, "TO is not defined…not supported: MOVE"), "{}", shown(&out));
    assert_eq!(out.status.code(), Some(1), "{}", shown(&out));
    f.write("MOVE.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. WFREEX.\n       PROCEDURE DIVISION.\n           MOVE FREE TO X\n           GOBACK.\n");
    let out = f.run("cobaltite run --dialect MF:VC-9.0 MOVE.cbl");
    assert!(told(&out, "TO is not defined…X is not defined…not supported: MOVE"), "{}", shown(&out));
    assert_eq!(out.status.code(), Some(1), "{}", shown(&out));

    // ASSIGN: the literal; an item declared and the name moved to it before OPEN; EXTERNAL.
    f.write("ASSIGN.cbl", &assign.replace("ASSIGN TO DATFIL", "ASSIGN TO \"DATFIL\""));
    f.remove("DATFIL");
    let out = f.run("cobaltite run --dialect MF:VC-9.0 ASSIGN.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "written\n"), "{}", shown(&out));
    assert_eq!(fs::read(f.0.join("DATFIL")).unwrap(), b"abcd".to_vec());
    f.remove("DATFIL");
    let declared = assign
        .replace("       PROCEDURE DIVISION.", "       WORKING-STORAGE SECTION.\n       01 DATFIL PIC X(6).\n       PROCEDURE DIVISION.")
        .replace("           OPEN OUTPUT F", "           MOVE \"DATFIL\" TO DATFIL\n           OPEN OUTPUT F");
    assert_eq!(declared.matches("MOVE \"DATFIL\" TO DATFIL").count(), 1);
    f.write("ASSIGN.cbl", &declared);
    let out = f.run("cobaltite run --dialect MF:VC-9.0 ASSIGN.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "written\n"), "{}", shown(&out));
    assert_eq!(fs::read(f.0.join("DATFIL")).unwrap(), b"abcd".to_vec());
    f.remove("DATFIL");
    let external = assign.replace("ASSIGN TO DATFIL", "ASSIGN TO EXTERNAL DATFIL");
    assert_ne!(external, assign);
    f.write("ASSIGN.cbl", &external);
    let out = f.run("cobaltite run --dialect MF:VC-9.0 ASSIGN.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "written\n"), "{}", shown(&out));
    assert_eq!(fs::read(f.0.join("DATFIL")).unwrap(), b"abcd".to_vec());
    f.remove("DATFIL");
    // Cobaltite's own choice: a lower-case word with EXTERNAL is taken in capitals (no page tells the case).
    let external_lower = assign.replace("ASSIGN TO DATFIL", "ASSIGN TO EXTERNAL datfil");
    assert_ne!(external_lower, assign);
    f.write("ASSIGN.cbl", &external_lower);
    let out = f.run("cobaltite run --dialect MF:VC-9.0 ASSIGN.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "written\n"), "{}", shown(&out));
    assert_eq!(fs::read(f.0.join("DATFIL")).unwrap(), b"abcd".to_vec());
    assert!(!f.exists("datfil"), "{}", shown(&out));
    f.remove("DATFIL");

    // SSRANGE"1" gives the result of 2.3 Update 2.
    f.write("PARTS.cbl", &parts.replace("$SET SSRANGE", "$SET SSRANGE\"1\""));
    let out = f.run("cobaltite run --dialect MF:VC-9.0 PARTS.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "ATANAKA\n"), "{}", shown(&out));

    // Without the platform, the condition on __unix is refused; with it, the branch is taken.
    f.write("unix.toml", "format = 1\nname = \"unix\"\nextends = [\"MF\"]\nplatform = \"unix\"\n");
    f.write("windows.toml", "format = 1\nname = \"windows\"\nextends = [\"MF\"]\nplatform = \"windows\"\n");
    f.write("PLACE.cbl", &place);
    let out = f.run("cobaltite run --dialect MF:VC-9.0 PLACE.cbl");
    assert!(told(&out, "not supported: >>IF __unix DEFINED, as Micro Focus defines __windows or __unix by the platform which compiles …"), "{}", shown(&out));
    assert_eq!(out.status.code(), Some(1), "{}", shown(&out));
    let out = f.run("cobaltite run --dialect MF:VC-9.0 --define __windows PLACE.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "windows\n"), "{}", shown(&out));
    let out = f.run("cobaltite run --dialect MF:VC-9.0 --rules unix.toml PLACE.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "unix\n"), "{}", shown(&out));
    let out = f.run("cobaltite run --dialect MF:VC-9.0 --rules windows.toml PLACE.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "windows\n"), "{}", shown(&out));

    // __native: native code prints native at 9.0, and 2.3 Update 2 prints managed. cobaltite java defines __jvm,
    // so the translated program prints managed at both releases.
    f.write("NAT.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. NAT.\n       PROCEDURE DIVISION.\n       >>IF __native DEFINED\n           DISPLAY \"native\"\n       >>ELSE\n           DISPLAY \"managed\"\n       >>END-IF\n           STOP RUN.\n");
    let out = f.run("cobaltite run --dialect MF:VC-2.3-U2 NAT.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "managed\n"), "2.3 Update 2: {}", shown(&out));
    let out = f.run("cobaltite run --dialect MF:VC-9.0 NAT.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "native\n"), "9.0: {}", shown(&out));
    for rule in ["unix.toml", "windows.toml"] {
        let out = f.run(&format!("cobaltite run --dialect MF:VC-9.0 --rules {rule} NAT.cbl"));
        assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "native\n"), "9.0 {rule}: {}", shown(&out));
    }
    for dialect in ["MF:VC-2.3-U2", "MF:VC-9.0"] {
        let _ = fs::remove_dir_all(f.0.join("outnat"));
        let out = f.run(&format!("cobaltite java --dialect {dialect} -o outnat NAT.cbl"));
        assert!(out.status.success(), "java {dialect}: {}", shown(&out));
        assert!(f.0.join("outnat").is_dir(), "java {dialect}: no folder outnat: {}", shown(&out));
        let made = fs::read_to_string(f.0.join("outnat").join("Nat.java")).unwrap();
        assert!(made.contains("Cobol.outPrintln(\"managed\")"), "java {dialect}: {}", made);
        assert!(!made.contains("Cobol.outPrintln(\"native\")"), "java {dialect} printed native: {}", made);
    }
}

/// The directives which 9.0 no longer has, and the dialect and option names which changed.
#[test]
fn the_removed_directives_and_renamed_values() {
    let f = Folder::new("removed");
    let program = |set: &str| format!("      $SET {set}\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. SHOWX.\n       PROCEDURE DIVISION.\n           DISPLAY \"ok\" UPON CONSOLE\n           GOBACK.\n");
    for directive in ["HOSTSIGNS", "DLL", "KEEPINT", "COMS85", "CALLMCS", "EDITOR", "ENSUITE"] {
        f.write("D.cbl", &program(directive));
        let at_23 = f.run("cobaltite run --dialect MF:VC-2.3-U2 D.cbl");
        if matches!(directive, "DLL" | "KEEPINT" | "COMS85") {
            assert_eq!((at_23.status.code(), text(&at_23.stdout).as_str()), (Some(0), "ok\n"), "{directive}: {}", shown(&at_23));
        } else {
            // Each of the four has its own reason at 2.3 Update 2.
            let reason = match directive {
                "HOSTSIGNS" => "UDI021",
                "CALLMCS" => "UDI022",
                "EDITOR" => "in the source, as its page does not let it be in $SET",
                "ENSUITE" => "as its page tells only that it is for internal use",
                _ => unreachable!(),
            };
            assert!(told(&at_23, &format!("not supported: the option {directive}…{reason}")), "{directive}: {}", shown(&at_23));
            assert_eq!(at_23.status.code(), Some(1), "{directive}: {}", shown(&at_23));
        }
        let at_90 = f.run("cobaltite run --dialect MF:VC-9.0 D.cbl");
        assert!(told(&at_90, &format!("not supported: the option {directive}, which is no directive of level 22: …")), "{directive}: {}", shown(&at_90));
        assert_eq!(at_90.status.code(), Some(1), "{directive}: {}", shown(&at_90));
    }
    for (set, runs_23, runs_90, message) in [
        ("DIALECT\"COB370\"", true, false, "the option DIALECT\"COB370\", which is the name of the dialect on its page in Enterprise Developer 2.1 to 2.3 Update 2 only (HRCDRHCDIRB3): from 3.0 on that page names it COBOL370, COBOL371 or COBOL372"),
        ("DIALECT\"COBOL370\"", true, true, ""),
        ("PERFORM-TYPE\"COB370\"", true, false, "the option PERFORM-TYPE\"COB370\", which is the name on the page of PERFORM-TYPE of Visual COBOL and Enterprise Developer 2.1 to 4.0 only (HRCDRHCDIR53): from 5.0 on it is COBOL370 alone"),
        ("PERFORM-TYPE\"COBOL370\"", false, true, ""),
        ("RECMODE\"COB370\"", false, false, "the option RECMODE\"COB370\", which is the name on the page of RECMODE of Enterprise Developer 2.1 to 2.3 only (HRCDRHCDIR5H): from 2.3 Update 1 on it is COBOL370"),
        ("RECMODE\"COBOL370\"", true, true, ""),
    ] {
        f.write("D.cbl", &program(set));
        for (dialect, runs) in [("MF:VC-2.3-U2", runs_23), ("MF:VC-9.0", runs_90)] {
            let out = f.run(&format!("cobaltite run --dialect {dialect} D.cbl"));
            if runs {
                assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "ok\n"), "{set} {dialect}: {}", shown(&out));
            } else {
                assert!(told(&out, &format!("not supported: {message}")), "{set} {dialect}: {}", shown(&out));
                assert_eq!(out.status.code(), Some(1), "{set} {dialect}: {}", shown(&out));
            }
        }
    }
}

/// The rows of the tables which are not examples: the changes of result, refusal and status.
#[test]
fn the_rows_of_the_tables() {
    let f = Folder::new("rows");
    let fixed = |data: &str, procedure: &str| format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{data}\n       PROCEDURE DIVISION.\n{procedure}\n           GOBACK.\n");
    let expect = |label: &str, out: &Output, code: i32, stdout: &str| {
        assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(code), stdout), "{label}: {}", shown(out));
    };
    let expect_told = |label: &str, out: &Output, words: &str| {
        assert!(told(out, words), "{label}: {}", shown(out));
        assert_eq!(out.status.code(), Some(1), "{label}: {}", shown(out));
    };
    f.write("unix.toml", "format = 1\nname = \"unix\"\nextends = [\"MF\"]\nplatform = \"unix\"\n");
    f.write("windows.toml", "format = 1\nname = \"windows\"\nextends = [\"MF\"]\nplatform = \"windows\"\n");
    // The three platform settings: no rules, platform windows, platform unix.
    let cases: [(&str, &str); 3] = [("none", ""), ("windows", " --rules windows.toml"), ("unix", " --rules unix.toml")];
    let give = |dialect: &str, rules: &str| f.run(&format!("cobaltite run --dialect {dialect}{rules} M.cbl"));

    // PIC X(8) COMP-5 moved to characters: 18 digits at 2.3 Update 2, refused at 9.0.
    let comp5 = fixed("       01 A PIC X(8) COMP-5 VALUE 12.\n       01 B PIC X(20).", "           MOVE A TO B\n           DISPLAY \"[\" B \"]\"");
    f.write("M.cbl", &comp5);
    let out = f.run("cobaltite run --dialect MF:VC-2.3-U2 M.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "[000000000000000012  ]\n"), "{}", shown(&out));
    let out = f.run("cobaltite run --dialect MF:VC-9.0 M.cbl");
    assert!(told(&out, "not supported: A, PIC X(8) COMP-X or COMP-5, moved to characters, … (UAR021 …)"), "{}", shown(&out));
    assert_eq!(out.status.code(), Some(1), "{}", shown(&out));

    // RECORD DELIMITER IS LINE-SEQUENTIAL: does nothing at 2.3 Update 2 and makes the file, refused at 9.0 before OPEN.
    let delim = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n           SELECT F ASSIGN TO \"delim.dat\"\n             RECORD DELIMITER IS LINE-SEQUENTIAL.\n       DATA DIVISION.\n       FILE SECTION.\n       FD F.\n       01 R PIC X(4).\n       PROCEDURE DIVISION.\n           OPEN OUTPUT F\n           MOVE \"ab\" TO R\n           WRITE R\n           CLOSE F\n           DISPLAY \"done\"\n           GOBACK.\n";
    f.write("M.cbl", delim);
    f.remove("delim.dat");
    let out = f.run("cobaltite run --dialect MF:VC-2.3-U2 M.cbl");
    expect("RECORD DELIMITER 2.3 Update 2", &out, 0, "done\n");
    assert!(f.exists("delim.dat"), "2.3 Update 2: no delim.dat");
    f.remove("delim.dat");
    let out = f.run("cobaltite run --dialect MF:VC-9.0 M.cbl");
    expect_told("RECORD DELIMITER 9.0", &out, "not supported: RECORD DELIMITER IS LINE-SEQUENTIAL of F, … (UFI053 …)");
    assert!(!f.exists("delim.dat"), "9.0: the refused program made delim.dat: {}", shown(&out));

    // A boolean item before a variable-length table with ODOSLIDE: allowed at 2.3 Update 2, refused at 9.0.
    let flags = "      $SET ODOSLIDE\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 N PIC 9 VALUE 2.\n       01 ORDER-REC.\n          05 IS-PAID PIC 1.\n          05 ITEM-CODE OCCURS 1 TO 3 DEPENDING ON N PIC X.\n       PROCEDURE DIVISION.\n           DISPLAY \"done\"\n           STOP RUN.\n";
    f.write("M.cbl", flags);
    let out = f.run("cobaltite run --dialect MF:VC-2.3-U2 M.cbl");
    expect("ODOSLIDE 2.3 Update 2", &out, 0, "done\n");
    let out = f.run("cobaltite run --dialect MF:VC-9.0 M.cbl");
    expect_told("ODOSLIDE 9.0", &out, "not supported: ITEM-CODE, a variable-length table after the boolean data item IS-PAID in the same record, which ODOSLIDE does not allow (HRCDRHCDIR4N from 5.0 on)");

    // LENGTH OF RETURN-CODE: refused without a platform rule, NOP64 or RTNCODE-SIZE; 8 bytes with unix, 4 with windows.
    let lrc_plain = fixed("       01 N PIC 9(4).", "           COMPUTE N = LENGTH OF RETURN-CODE\n           DISPLAY N");
    f.write("M.cbl", &lrc_plain);
    for dialect in ["MF:VC-2.3-U2", "MF:VC-9.0"] {
        let out = give(dialect, "");
        expect_told(&format!("{dialect} LENGTH OF RETURN-CODE no platform"), &out, "not supported: the length of RETURN-CODE,…and the platform is not known");
        let out = give(dialect, " --rules unix.toml");
        expect(&format!("{dialect} LENGTH OF RETURN-CODE unix"), &out, 0, "0008\n");
        let out = give(dialect, " --rules windows.toml");
        expect(&format!("{dialect} LENGTH OF RETURN-CODE windows"), &out, 0, "0004\n");
    }
    let lrc_set = |set: &str| format!("      $SET {set}\n{lrc_plain}");
    // $SET NOP64 gives 0004 and RTNCODE-SIZE"2"/"4"/"8" give 0002/0004/0008, with no platform rule, unix or windows.
    for (set, expected) in [("NOP64", "0004\n"), ("RTNCODE-SIZE\"2\"", "0002\n"), ("RTNCODE-SIZE\"4\"", "0004\n"), ("RTNCODE-SIZE\"8\"", "0008\n")] {
        f.write("M.cbl", &lrc_set(set));
        for dialect in ["MF:VC-2.3-U2", "MF:VC-9.0"] {
            for (platform, rules) in cases {
                let out = give(dialect, rules);
                expect(&format!("{dialect} $SET {set} LENGTH OF RETURN-CODE {platform}"), &out, 0, expected);
            }
        }
    }
    // $SET P64 alone: 8 bytes at 2.3 Update 2; at 9.0 refused without a platform rule and with windows, 8 bytes with unix.
    f.write("M.cbl", &lrc_set("P64"));
    for (platform, rules) in cases {
        let out = give("MF:VC-2.3-U2", rules);
        expect(&format!("MF:VC-2.3-U2 $SET P64 LENGTH OF RETURN-CODE {platform}"), &out, 0, "0008\n");
    }
    let out = give("MF:VC-9.0", "");
    expect_told("MF:VC-9.0 $SET P64 LENGTH OF RETURN-CODE no platform", &out, "it is not known how MF executes programs: there is no rule for run.return-code: P64 sets RTNCODE-SIZE\"8\", …");
    let out = give("MF:VC-9.0", " --rules unix.toml");
    expect("MF:VC-9.0 $SET P64 LENGTH OF RETURN-CODE unix", &out, 0, "0008\n");
    let out = give("MF:VC-9.0", " --rules windows.toml");
    expect_told("MF:VC-9.0 $SET P64 LENGTH OF RETURN-CODE windows", &out, "it is not known how windows executes programs: there is no rule for run.return-code: P64 sets RTNCODE-SIZE\"8\", … so the two pages disagree on Windows: give RTNCODE-SIZE after P64");
    // $SET P64 with RTNCODE-SIZE"4" or "8" after it, on the same $SET line or a later one: that size on any platform.
    for (set, expected) in [
        ("P64 RTNCODE-SIZE\"4\"", "0004\n"),
        ("P64 RTNCODE-SIZE\"8\"", "0008\n"),
        ("P64\n      $SET RTNCODE-SIZE\"4\"", "0004\n"),
        ("P64\n      $SET RTNCODE-SIZE\"8\"", "0008\n"),
    ] {
        f.write("M.cbl", &lrc_set(set));
        for dialect in ["MF:VC-2.3-U2", "MF:VC-9.0"] {
            for (platform, rules) in cases {
                let out = give(dialect, rules);
                expect(&format!("{dialect} $SET {set} LENGTH OF RETURN-CODE {platform}"), &out, 0, expected);
            }
        }
    }
    // $SET P64 then $SET NOP64: 4 bytes on any platform at both releases.
    f.write("M.cbl", &lrc_set("P64\n      $SET NOP64"));
    for dialect in ["MF:VC-2.3-U2", "MF:VC-9.0"] {
        for (platform, rules) in cases {
            let out = give(dialect, rules);
            expect(&format!("{dialect} $SET P64 $SET NOP64 LENGTH OF RETURN-CODE {platform}"), &out, 0, "0004\n");
        }
    }

    // The item after STOP RUN GIVING: the size of RETURN-CODE, which RTNCODE-SIZE gives.
    let giving = |kind: &str| {
        format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 RC {kind} VALUE 4.\n       PROCEDURE DIVISION.\n           DISPLAY \"done\"\n           STOP RUN GIVING RC.\n")
    };
    let giving_set = |set: &str, kind: &str| format!("      $SET {set}\n{}", giving(kind));
    let four_kind = "PIC S9(9) COMP-5";
    let eight_kind = "PIC S9(18) COMP-5";
    let two_kind = "PIC S9(4) COMP-5";
    let msg4 = "RC after GIVING has to have the 4 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)";
    let msg4_old = "RC after GIVING has to have the 4 bytes of the status of the run (HRLHLHPDFC06)";
    let msg8 = "RC after GIVING has to have the 8 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)";
    let msg2 = "RC after GIVING has to have the 2 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)";
    let msg_unix23 = "RC after GIVING has to have the 4 or 8 bytes of the status of the run (HRLHLHPDFC06)";

    // Plain RC: at 2.3 Update 2 a 4-byte RC runs on any platform and an 8-byte RC runs with unix; at 9.0 the size
    // is 8 with unix and 4 without a platform rule or with windows.
    f.write("M.cbl", &giving(four_kind));
    for (platform, rules) in cases {
        let out = give("MF:VC-2.3-U2", rules);
        expect(&format!("2.3 Update 2 4-byte RC {platform}"), &out, 4, "done\n");
        let out = give("MF:VC-9.0", rules);
        if platform == "unix" {
            expect_told("9.0 4-byte RC unix", &out, msg8);
        } else {
            expect(&format!("9.0 4-byte RC {platform}"), &out, 4, "done\n");
        }
    }
    f.write("M.cbl", &giving(eight_kind));
    let out = give("MF:VC-2.3-U2", "");
    expect_told("2.3 Update 2 8-byte RC none", &out, msg4_old);
    let out = give("MF:VC-2.3-U2", " --rules windows.toml");
    expect_told("2.3 Update 2 8-byte RC windows", &out, msg4_old);
    let out = give("MF:VC-2.3-U2", " --rules unix.toml");
    expect("2.3 Update 2 8-byte RC unix", &out, 4, "done\n");
    for (platform, rules) in cases {
        let out = give("MF:VC-9.0", rules);
        if platform == "unix" {
            expect("9.0 8-byte RC unix", &out, 4, "done\n");
        } else {
            expect_told(&format!("9.0 8-byte RC {platform}"), &out, msg4);
        }
    }
    // A 2-byte RC without RTNCODE-SIZE is refused at both releases.
    f.write("M.cbl", &giving(two_kind));
    let out = give("MF:VC-2.3-U2", "");
    expect_told("2.3 Update 2 2-byte RC none", &out, msg4_old);
    let out = give("MF:VC-2.3-U2", " --rules windows.toml");
    expect_told("2.3 Update 2 2-byte RC windows", &out, msg4_old);
    let out = give("MF:VC-2.3-U2", " --rules unix.toml");
    expect_told("2.3 Update 2 2-byte RC unix", &out, msg_unix23);
    for (platform, rules) in cases {
        let out = give("MF:VC-9.0", rules);
        let expected = if platform == "unix" { msg8 } else { msg4 };
        expect_told(&format!("9.0 2-byte RC {platform}"), &out, expected);
    }
    // $SET RTNCODE-SIZE and $SET NOP64 alone at 9.0.
    f.write("M.cbl", &giving_set("RTNCODE-SIZE\"2\"", four_kind));
    for (platform, rules) in cases {
        let out = give("MF:VC-9.0", rules);
        expect_told(&format!("9.0 RTNCODE-SIZE 2 with 4-byte RC {platform}"), &out, msg2);
    }
    f.write("M.cbl", &giving_set("RTNCODE-SIZE\"2\"", two_kind));
    for (platform, rules) in cases {
        let out = give("MF:VC-9.0", rules);
        expect(&format!("9.0 RTNCODE-SIZE 2 with 2-byte RC {platform}"), &out, 4, "done\n");
    }
    f.write("M.cbl", &giving_set("RTNCODE-SIZE\"4\"", four_kind));
    for (platform, rules) in cases {
        let out = give("MF:VC-9.0", rules);
        expect(&format!("9.0 RTNCODE-SIZE 4 with 4-byte RC {platform}"), &out, 4, "done\n");
    }
    f.write("M.cbl", &giving_set("RTNCODE-SIZE\"4\"", eight_kind));
    for (platform, rules) in cases {
        let out = give("MF:VC-9.0", rules);
        expect_told(&format!("9.0 RTNCODE-SIZE 4 with 8-byte RC {platform}"), &out, msg4);
    }
    f.write("M.cbl", &giving_set("RTNCODE-SIZE\"8\"", eight_kind));
    for (platform, rules) in cases {
        let out = give("MF:VC-9.0", rules);
        expect(&format!("9.0 RTNCODE-SIZE 8 with 8-byte RC {platform}"), &out, 4, "done\n");
    }
    f.write("M.cbl", &giving_set("NOP64", four_kind));
    for dialect in ["MF:VC-2.3-U2", "MF:VC-9.0"] {
        for (platform, rules) in cases {
            let out = give(dialect, rules);
            expect(&format!("{dialect} NOP64 with 4-byte RC {platform}"), &out, 4, "done\n");
        }
    }
    // $SET P64 alone with STOP RUN GIVING: at 2.3 Update 2 both RC sizes run; at 9.0 with unix a 4-byte RC is refused
    // with the 8-byte message, and with windows the pages disagree.
    f.write("M.cbl", &giving_set("P64", four_kind));
    for (platform, rules) in cases {
        let out = give("MF:VC-2.3-U2", rules);
        expect(&format!("2.3 Update 2 $SET P64 4-byte RC {platform}"), &out, 4, "done\n");
    }
    let out = give("MF:VC-9.0", " --rules unix.toml");
    expect_told("9.0 $SET P64 4-byte RC unix", &out, msg8);
    let out = give("MF:VC-9.0", " --rules windows.toml");
    expect_told("9.0 $SET P64 4-byte RC windows", &out, "it is not known how windows executes programs: there is no rule for run.return-code: P64 sets RTNCODE-SIZE\"8\", … so the two pages disagree on Windows: give RTNCODE-SIZE after P64");
    f.write("M.cbl", &giving_set("P64", eight_kind));
    for (platform, rules) in cases {
        let out = give("MF:VC-2.3-U2", rules);
        expect(&format!("2.3 Update 2 $SET P64 8-byte RC {platform}"), &out, 4, "done\n");
    }
    // $SET P64 with RTNCODE-SIZE"4" or "8" after it, one line or two, with a 4-byte or 8-byte RC:
    // at 9.0 that size on any platform; at 2.3 Update 2 both RC sizes run (P64 sets the area to 8 and status_sizes before 3.0 gives [4, area]).
    for (set, size) in [
        ("P64 RTNCODE-SIZE\"4\"", 4),
        ("P64\n      $SET RTNCODE-SIZE\"4\"", 4),
        ("P64 RTNCODE-SIZE\"8\"", 8),
        ("P64\n      $SET RTNCODE-SIZE\"8\"", 8),
    ] {
        for (kind, bytes, label) in [(four_kind, 4, "4-byte RC"), (eight_kind, 8, "8-byte RC")] {
            f.write("M.cbl", &giving_set(set, kind));
            for dialect in ["MF:VC-2.3-U2", "MF:VC-9.0"] {
                for (platform, rules) in cases {
                    let out = give(dialect, rules);
                    let what = format!("{dialect} $SET {set} {label} {platform}");
                    if dialect == "MF:VC-2.3-U2" || bytes == size {
                        expect(&what, &out, 4, "done\n");
                    } else if bytes == 8 {
                        expect_told(&what, &out, msg4);
                    } else {
                        expect_told(&what, &out, msg8);
                    }
                }
            }
        }
    }
    // $SET P64 then $SET NOP64: 4 bytes on any platform at both releases; an 8-byte RC is refused with the 4-byte
    // message (without the RTNCODE-SIZE clause at 2.3 Update 2).
    for kind in [four_kind, eight_kind] {
        f.write("M.cbl", &giving_set("P64\n      $SET NOP64", kind));
        for dialect in ["MF:VC-2.3-U2", "MF:VC-9.0"] {
            for (platform, rules) in cases {
                let out = give(dialect, rules);
                let label = format!("{dialect} $SET P64 $SET NOP64 {} {platform}", if kind == four_kind { "4-byte RC" } else { "8-byte RC" });
                if kind == four_kind {
                    expect(&label, &out, 4, "done\n");
                } else if dialect == "MF:VC-9.0" {
                    expect_told(&label, &out, msg4);
                } else {
                    expect_told(&label, &out, msg4_old);
                }
            }
        }
    }

    // OPEN EXTEND of a file which is not there: makes it, status 05, at both versions.
    let openx = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n           SELECT F ASSIGN TO \"newfile.dat\"\n             ORGANIZATION SEQUENTIAL\n             FILE STATUS S.\n       DATA DIVISION.\n       FILE SECTION.\n       FD F.\n       01 FR PIC X(4).\n       WORKING-STORAGE SECTION.\n       01 S PIC XX.\n       PROCEDURE DIVISION.\n           OPEN EXTEND F\n           DISPLAY \"extend \" S\n           CLOSE F\n           GOBACK.\n";
    f.write("M.cbl", openx);
    for dialect in ["MF:VC-2.3-U2", "MF:VC-9.0"] {
        f.remove("newfile.dat");
        let out = f.run(&format!("cobaltite run --dialect {dialect} M.cbl"));
        assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "extend 05\n"), "{dialect}: {}", shown(&out));
        assert!(f.exists("newfile.dat"), "{dialect}: no file");
    }
}

/// What the program does not show: OPTIMIZECURSORS, COBCH0649 for a record above 62 KB, and two programs with one typedef name.
#[test]
fn what_cobaltite_does_not_show() {
    let f = Folder::new("not-shown");
    let program = |set: &str| format!("      $SET {set}\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       PROCEDURE DIVISION.\n           DISPLAY \"ok\"\n           GOBACK.\n");
    f.write("M.cbl", &program("SQL(OPTIMIZECURSORS=YES)"));
    for dialect in ["MF:VC-2.3-U2", "MF:VC-9.0"] {
        let out = f.run(&format!("cobaltite run --dialect {dialect} M.cbl"));
        assert_eq!((out.status.code(), text(&out.stdout).as_str(), text(&out.stderr).as_str()), (Some(0), "ok\n", ""), "{dialect}: {}", shown(&out));
    }
    f.write("M.cbl", &program("SQL(OPTIMIZECURSORS=NO)"));
    for dialect in ["MF:VC-2.3-U2", "MF:VC-9.0"] {
        let out = f.run(&format!("cobaltite run --dialect {dialect} M.cbl"));
        assert!(told(&out, "not supported: the option SQL(OPTIMIZECURSORS=NO), with OPTIMIZECURSORS=NO, as its page (GUID-9800783A) tells only that it does what Visual COBOL did before 3.0"), "{dialect}: {}", shown(&out));
        assert_eq!(out.status.code(), Some(1), "{dialect}: {}", shown(&out));
    }

    let typedefs = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. TDA.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 NAMES TYPEDEF PIC X(4).\n       01 A USAGE NAMES.\n       PROCEDURE DIVISION.\n           MOVE \"a\" TO A\n           DISPLAY A\n           GOBACK.\n       END PROGRAM TDA.\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. TDB.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 NAMES TYPEDEF PIC 9(4).\n       01 B USAGE NAMES.\n       PROCEDURE DIVISION.\n           MOVE 12 TO B\n           DISPLAY B\n           GOBACK.\n       END PROGRAM TDB.\n";
    f.write("td.cbl", typedefs);
    for dialect in ["MF:VC-2.3-U2", "MF:VC-9.0"] {
        let out = f.run(&format!("cobaltite check --dialect {dialect} td.cbl"));
        assert_eq!((out.status.code(), text(&out.stdout).as_str(), text(&out.stderr).as_str()), (Some(0), "", ""), "{dialect}: {}", shown(&out));
    }

    // COBCH0649: the record above 62 KB of the page runs at both releases and nothing is told.
    let b = blocks(PAGES[0]);
    let (big, _) = example(&b, "BIG");
    f.write("BIG.cbl", &big);
    for dialect in ["MF:VC-2.3-U2", "MF:VC-9.0"] {
        let out = f.run(&format!("cobaltite run --dialect {dialect} BIG.cbl"));
        assert_eq!((out.status.code(), text(&out.stdout).as_str(), text(&out.stderr).as_str()), (Some(0), "ok 000064000\n", ""), "{dialect}: {}", shown(&out));
    }
}

/// The releases 8.0, 9.0 and 10.0 use the storage rules without --rules MF; 3.0 to 7.0 ask for them.
#[test]
fn releases_8_0_9_0_and_10_0() {
    let b = blocks(PAGES[0]);
    let f = Folder::new("releases");
    let (fast, _) = example(&b, "FAST");
    let (dep, _) = example(&b, "DEP");
    let (big, _) = example(&b, "BIG");
    f.write("FAST.cbl", &fast);
    f.write("DEP.cbl", &dep);
    f.write("BIG.cbl", &big);
    // 9.0: check has no warning about the storage rules; layout has offsets and lengths.
    let out = f.run("cobaltite check --dialect MF:VC-9.0 FAST.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str(), text(&out.stderr).as_str()), (Some(0), "", ""), "{}", shown(&out));
    let out = f.run("cobaltite layout --dialect MF:VC-9.0 BIG.cbl");
    assert!(out.status.success() && text(&out.stdout).contains("64000") && text(&out.stdout).contains("01 BIG"), "{}", shown(&out));
    // 8.0 and 10.0 run, compile, translate and lay out without --rules too.
    for dialect in ["MF:VC-8.0", "MF:VC-10.0"] {
        let out = f.run(&format!("cobaltite run --dialect {dialect} DEP.cbl"));
        assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "00000\n"), "{dialect}: {}", shown(&out));
        f.remove("OUTDEP.ll");
        let out = f.run(&format!("cobaltite compile --emit-llvm --dialect {dialect} -o OUTDEP DEP.cbl"));
        assert!(out.status.success(), "{dialect} compile: {}", shown(&out));
        assert!(f.exists("OUTDEP.ll"), "{dialect} compile: no OUTDEP.ll: {}", shown(&out));
        let _ = fs::remove_dir_all(f.0.join("outdep"));
        let out = f.run(&format!("cobaltite java --dialect {dialect} -o outdep DEP.cbl"));
        assert!(out.status.success(), "{dialect} java: {}", shown(&out));
        assert!(f.exists("outdep"), "{dialect} java: no outdep folder: {}", shown(&out));
        let out = f.run(&format!("cobaltite layout --dialect {dialect} BIG.cbl"));
        assert!(out.status.success() && text(&out.stdout).contains("64000") && text(&out.stdout).contains("01 BIG"), "{dialect} layout: {}", shown(&out));
    }
    // 3.0 to 7.0 ask for the rules.
    let out = f.run("cobaltite run --dialect MF:VC-7.0 FAST.cbl");
    assert!(told(&out, "The storage rules of Micro Focus Visual COBOL and Enterprise Developer 7.0 (MFLEVEL 21) are not known: …"), "{}", shown(&out));
    assert_eq!(out.status.code(), Some(2), "{}", shown(&out));
}

/// The links of the three pages resolve: every relative target is a file, every #anchor exists in its target
/// (a heading as GitHub makes its slug, or an explicit <a id="…">), and the zh and ja anchors of GMG-002 are used.
#[test]
fn the_links_of_the_page_resolve() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let pages: [(&str, Vec<&str>); 3] = [
        ("using/from-2-3-to-9-0.md", vec!["numbers.md#display-signs"]),
        (
            "zh/using/from-2-3-to-9-0.md",
            vec![
                "numbers.md#display-signs",
                "initialize-depending.md#怎么办",
                "directives.md#if-和-if-的条件",
                "directives.md#odoslide-与布尔数据项",
                "directives.md#指针和-return-code-的大小",
            ],
        ),
        (
            "ja/using/from-2-3-to-9-0.md",
            vec![
                "numbers.md#display-signs",
                "initialize-depending.md#対処",
                "directives.md#if-と-if-の条件",
                "directives.md#odoslide-とブール項目",
                "directives.md#ポインターと-return-code-の大きさ",
            ],
        ),
    ];
    for (page, anchors) in pages {
        let path = root.join(page);
        let base = path.parent().unwrap().to_path_buf();
        let text = fs::read_to_string(&path).unwrap();
        let mut targets = Vec::new();
        let mut rest = text.as_str();
        while let Some(at) = rest.find("](") {
            rest = &rest[at + 2..];
            let end = rest.find(')').unwrap_or_else(|| panic!("{page}: unclosed link"));
            let target = &rest[..end];
            rest = &rest[end + 1..];
            targets.push(target.to_string());
            if target.starts_with("http://") || target.starts_with("https://") || target.starts_with("mailto:") {
                continue;
            }
            let (file, anchor) = match target.split_once('#') {
                Some((f, a)) => (f, Some(a)),
                None => (target, None),
            };
            let target_path = if file.is_empty() { path.clone() } else { base.join(file) };
            let content = fs::read_to_string(&target_path)
                .unwrap_or_else(|why| panic!("{page}: link {target}: {}: {why}", target_path.display()));
            if let Some(anchor) = anchor {
                let mut found = false;
                let mut again = content.as_str();
                while let Some(at) = again.find("<a id=\"") {
                    again = &again[at + 7..];
                    let end = again.find('"').unwrap();
                    if &again[..end] == anchor {
                        found = true;
                        break;
                    }
                }
                let mut fenced = false;
                for line in content.lines() {
                    let trimmed = line.trim_start();
                    if trimmed.starts_with("```") {
                        fenced = !fenced;
                        continue;
                    }
                    if fenced {
                        continue;
                    }
                    if let Some(heading) = trimmed.strip_prefix('#') {
                        let title = heading.trim_start_matches('#').trim();
                        if slug(title) == anchor {
                            found = true;
                            break;
                        }
                    }
                }
                assert!(found, "{page}: anchor #{anchor} is not in {}", target_path.display());
            }
        }
        for wanted in anchors {
            assert!(targets.iter().any(|t| t == wanted), "{page}: no link to {wanted}");
        }
    }
}

/// The anchor which GitHub gives a heading: lowercase, spaces to hyphens, letters, digits, `-` and `_` only.
fn slug(heading: &str) -> String {
    let mut out = String::new();
    for ch in heading.chars().flat_map(char::to_lowercase) {
        if ch.is_alphanumeric() || ch == '-' || ch == '_' {
            out.push(ch);
        } else if ch == ' ' {
            out.push('-');
        }
    }
    out
}
