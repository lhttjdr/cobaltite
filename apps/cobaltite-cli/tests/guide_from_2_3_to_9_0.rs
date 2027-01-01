//! The user guide on a program of Micro Focus 2.3 Update 2 at 9.0 (docs/using/from-2-3-to-9-0.md; the same examples in the three
//! languages): each program and command is run at MF:VC-2.3-U2 and at MF:VC-9.0 as it is there, with its output, its message and
//! its exit status, and the remedies and rows of the page are tried. The pages cited: GUID-4ADDAE29 (FASTINIT), HRLHLHPDF90B
//! (INITIALIZE), GUID-D16C5A95 (DISPSIGN), HRLHLHPDF80D (the sign before 4.0), HRCDRHCDIR1D and HRLHLHPDF209 (ASSIGN),
//! HRLHLHPDF40F (the occurrences above the count), HRCDRHCDIR6Q (SSRANGE), HRLHLHCOMP0N (__unix, __windows), HRLHLHPDF40Q
//! (COMP-5 to characters), HRCDRHCDIR4N (a boolean item with ODOSLIDE), HRCDRHCDIR5S (P64 and RETURN-CODE), HRLHLHPDFC06 (the
//! status of the run), HRCDRHCDIRB3, HRCDRHCDIR53 and HRCDRHCDIR5H (names of dialects and values), GUID-9800783A (OPTIMIZECURSORS),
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
            f.remove("DATFIL");
            f.remove("newfile.dat");
            let out = f.run(command);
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
    let (signs, _) = example(&b, "SIGNS");
    let (showme, _) = example(&b, "SHOWME");
    let (assign, _) = example(&b, "ASGN");
    let (parts, _) = example(&b, "PARTS");
    let (place, _) = example(&b, "PLACE");

    // NOFASTINIT gives the result of 2.3 Update 2.
    f.write("FAST.cbl", &format!("      $SET NOFASTINIT\n{fast}"));
    let out = f.run("cobaltite run --dialect MF:VC-9.0 FAST.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "[a c e ]\n"), "{}", shown(&out));

    // DISPSIGN"SEP" shows -012; SIGN TRAILING SEPARATE shows 012-.
    f.write("SIGNS.cbl", &signs.replace("$SET DIALECT\"ENTCOBOL\"", "$SET DIALECT\"ENTCOBOL\" DISPSIGN\"SEP\""));
    let out = f.run("cobaltite run --dialect MF:VC-9.0 SIGNS.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "-012\n"), "{}", shown(&out));
    f.write("SIGNS.cbl", &signs.replace("01 Z PIC S9(3) VALUE -12.", "01 Z PIC S9(3) SIGN TRAILING SEPARATE VALUE -12."));
    let out = f.run("cobaltite run --dialect MF:VC-9.0 SIGNS.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "012-\n"), "{}", shown(&out));

    // With --strict, run stops at the reserved name.
    f.write("NAMES.cbl", &showme);
    let out = f.run("cobaltite run --strict --dialect MF:VC-9.0 NAMES.cbl");
    assert!(told(&out, "NAMES.cbl: warning: 5:11: JSON is a reserved word of Micro Focus Visual COBOL and Enterprise Developer 9.0 (MFLEVEL 22)."), "{}", shown(&out));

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
    f.write("PLACE.cbl", &place);
    let out = f.run("cobaltite run --dialect MF:VC-9.0 PLACE.cbl");
    assert!(told(&out, "not supported: >>IF __unix DEFINED, as Micro Focus defines __windows or __unix by the platform which compiles …"), "{}", shown(&out));
    let out = f.run("cobaltite run --dialect MF:VC-9.0 --define __windows PLACE.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "windows\n"), "{}", shown(&out));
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
            assert!(!at_23.status.success(), "{directive}: {}", shown(&at_23));
        }
        let at_90 = f.run("cobaltite run --dialect MF:VC-9.0 D.cbl");
        assert!(told(&at_90, &format!("not supported: the option {directive}, which is no directive of level 22: …")), "{directive}: {}", shown(&at_90));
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
            }
        }
    }
}

/// The rows of the tables which are not examples: the changes of result, refusal and status.
#[test]
fn the_rows_of_the_tables() {
    let f = Folder::new("rows");
    let fixed = |data: &str, procedure: &str| format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{data}\n       PROCEDURE DIVISION.\n{procedure}\n           GOBACK.\n");

    // PIC X(8) COMP-5 moved to characters: 18 digits at 2.3 Update 2, refused at 9.0.
    let comp5 = fixed("       01 A PIC X(8) COMP-5 VALUE 12.\n       01 B PIC X(20).", "           MOVE A TO B\n           DISPLAY \"[\" B \"]\"");
    f.write("M.cbl", &comp5);
    let out = f.run("cobaltite run --dialect MF:VC-2.3-U2 M.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "[000000000000000012  ]\n"), "{}", shown(&out));
    let out = f.run("cobaltite run --dialect MF:VC-9.0 M.cbl");
    assert!(told(&out, "not supported: A, PIC X(8) COMP-X or COMP-5, moved to characters, … (UAR021 …)"), "{}", shown(&out));

    // RECORD DELIMITER IS LINE-SEQUENTIAL: does nothing at 2.3 Update 2, refused at 9.0.
    let delim = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n           SELECT F ASSIGN TO \"delim.dat\"\n             RECORD DELIMITER IS LINE-SEQUENTIAL.\n       DATA DIVISION.\n       FILE SECTION.\n       FD F.\n       01 R PIC X(4).\n       PROCEDURE DIVISION.\n           OPEN OUTPUT F\n           MOVE \"ab\" TO R\n           WRITE R\n           CLOSE F\n           DISPLAY \"done\"\n           GOBACK.\n";
    f.write("M.cbl", delim);
    f.remove("delim.dat");
    let out = f.run("cobaltite run --dialect MF:VC-2.3-U2 M.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "done\n"), "{}", shown(&out));
    f.remove("delim.dat");
    let out = f.run("cobaltite run --dialect MF:VC-9.0 M.cbl");
    assert!(told(&out, "not supported: RECORD DELIMITER IS LINE-SEQUENTIAL of F, … (UFI053 …)"), "{}", shown(&out));

    // A boolean item before a variable-length table with ODOSLIDE: allowed at 2.3 Update 2, refused at 9.0.
    let flags = "      $SET ODOSLIDE\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 N PIC 9 VALUE 2.\n       01 ORDER-REC.\n          05 IS-PAID PIC 1.\n          05 ITEM-CODE OCCURS 1 TO 3 DEPENDING ON N PIC X.\n       PROCEDURE DIVISION.\n           DISPLAY \"done\"\n           STOP RUN.\n";
    f.write("M.cbl", flags);
    let out = f.run("cobaltite run --dialect MF:VC-2.3-U2 M.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "done\n"), "{}", shown(&out));
    let out = f.run("cobaltite run --dialect MF:VC-9.0 M.cbl");
    assert!(told(&out, "not supported: ITEM-CODE, a variable-length table after the boolean data item IS-PAID in the same record, which ODOSLIDE does not allow (HRCDRHCDIR4N from 5.0 on)"), "{}", shown(&out));

    // P64 and RETURN-CODE: 8 bytes at 2.3 Update 2; at 9.0 the platform has to be given.
    f.write("unix.toml", "format = 1\nname = \"unix\"\nextends = [\"MF\"]\nplatform = \"unix\"\n");
    let p64 = "      $SET P64\n       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 N PIC 9(4).\n       PROCEDURE DIVISION.\n           COMPUTE N = LENGTH OF RETURN-CODE\n           DISPLAY N\n           GOBACK.\n";
    f.write("M.cbl", p64);
    let out = f.run("cobaltite run --dialect MF:VC-2.3-U2 M.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "0008\n"), "{}", shown(&out));
    let out = f.run("cobaltite run --dialect MF:VC-9.0 M.cbl");
    assert!(told(&out, "it is not known how MF executes programs: there is no rule for run.return-code: P64 sets RTNCODE-SIZE\"8\", …"), "{}", shown(&out));
    let out = f.run("cobaltite run --dialect MF:VC-9.0 --rules unix.toml M.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "0008\n"), "{}", shown(&out));

    // The item after STOP RUN GIVING: 4 bytes at 2.3 Update 2; at 9.0 the size of RETURN-CODE, which is 8 with
    // platform unix (P64 is the default there, also without $SET P64) and 4 with platform windows, where $SET P64 is refused.
    // Without a platform rule at 9.0 Cobaltite takes the size from RTNCODE-SIZE (its default 4 bytes), but does not yet
    // apply the platform default of P64 (8 on UNIX, 4 on Windows) or refuse when the platform is not known.
    f.write("windows.toml", "format = 1\nname = \"windows\"\nextends = [\"MF\"]\nplatform = \"windows\"\n");
    let giving = |kind: &str| {
        format!("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. M.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 RC {kind} VALUE 4.\n       PROCEDURE DIVISION.\n           DISPLAY \"done\"\n           STOP RUN GIVING RC.\n")
    };
    let four = giving("PIC S9(9) COMP-5");
    let eight = giving("PIC S9(18) COMP-5");
    f.write("M.cbl", &four);
    for dialect in ["MF:VC-2.3-U2", "MF:VC-9.0"] {
        let out = f.run(&format!("cobaltite run --dialect {dialect} --rules windows.toml M.cbl"));
        assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(4), "done\n"), "{dialect} windows: {}", shown(&out));
    }
    let out = f.run("cobaltite run --dialect MF:VC-2.3-U2 --rules unix.toml M.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(4), "done\n"), "2.3 Update 2 unix: {}", shown(&out));
    let out = f.run("cobaltite run --dialect MF:VC-9.0 --rules unix.toml M.cbl");
    assert!(told(&out, "RC after GIVING has to have the 8 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)"), "{}", shown(&out));
    f.write("M.cbl", &eight);
    let out = f.run("cobaltite run --dialect MF:VC-9.0 --rules unix.toml M.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(4), "done\n"), "9.0 unix 8 bytes: {}", shown(&out));
    f.write("M.cbl", &format!("      $SET P64\n{four}"));
    let out = f.run("cobaltite run --dialect MF:VC-9.0 --rules windows.toml M.cbl");
    assert!(told(&out, "it is not known how windows executes programs: there is no rule for run.return-code: P64 sets RTNCODE-SIZE\"8\", … disagree on Windows: give RTNCODE-SIZE after P64"), "{}", shown(&out));
    // Without a platform rule at 9.0: a 4-byte item runs (its value is the exit status); an 8-byte item is refused
    // with the 4-byte message (what the page says holds today).
    f.write("M.cbl", &four);
    let out = f.run("cobaltite run --dialect MF:VC-9.0 M.cbl");
    assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(4), "done\n"), "9.0 without platform 4 bytes: {}", shown(&out));
    f.write("M.cbl", &eight);
    let out = f.run("cobaltite run --dialect MF:VC-9.0 M.cbl");
    assert!(told(&out, "RC after GIVING has to have the 4 bytes of the status of the run, which RTNCODE-SIZE gives (HRLHLHPDFC06)"), "9.0 without platform 8 bytes: {}", shown(&out));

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
    let out = f.run("cobaltite run --dialect MF:VC-9.0 M.cbl");
    assert!(told(&out, "not supported: the option SQL(OPTIMIZECURSORS=NO), with OPTIMIZECURSORS=NO, as its page (GUID-9800783A) tells only that it does what Visual COBOL did before 3.0"), "{}", shown(&out));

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
    // 8.0 and 10.0 run without --rules too.
    for dialect in ["MF:VC-8.0", "MF:VC-10.0"] {
        let out = f.run(&format!("cobaltite run --dialect {dialect} DEP.cbl"));
        assert_eq!((out.status.code(), text(&out.stdout).as_str()), (Some(0), "00000\n"), "{dialect}: {}", shown(&out));
    }
    // 3.0 to 7.0 ask for the rules.
    let out = f.run("cobaltite run --dialect MF:VC-7.0 FAST.cbl");
    assert!(told(&out, "The storage rules of Micro Focus Visual COBOL and Enterprise Developer 7.0 (MFLEVEL 21) are not known: …"), "{}", shown(&out));
}
