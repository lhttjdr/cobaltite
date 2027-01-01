//! A point which is decided while a program runs takes the policy of the source file of its statement
//! (docs/unspecified-behaviour.md, "Configuration"), not that of the first program: A.cbl, with which each run here starts,
//! and `sub/**` have other levels, in both orders, in `run`, compiled and in Java. The cases are those of
//! design/cases/policy-at-run-time.tsv.

use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

#[path = "limit/mod.rs"]
mod limit;
#[path = "native/mod.rs"]
mod native;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, &str)]) -> Folder {
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("policy-of-file-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let f = Folder(root);
        files.iter().for_each(|(path, text)| f.write(path, text));
        f
    }

    fn write(&self, path: &str, text: &str) {
        let file = self.0.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }

    /// The project: `code` has the level `first` for A.cbl and `below` for `sub/**`. The one which is given for the copybooks
    /// counts nowhere.
    fn levels(&self, dialect: &str, code: &str, first: &str, below: &str) {
        let toml = format!(
            "[project]\nsources = [\".\"]\n[copybooks]\npaths = [\"copy\"]\n[source]\nformat = \"free\"\ndialect = \"{dialect}\"\n[unspecified]\nrules = {{ {code} = \"{first}\" }}\n\
             [[override]]\nfiles = \"sub/**\"\nunspecified = {{ rules = {{ {code} = \"{below}\" }} }}\n\
             [[override]]\nfiles = \"copy/**\"\nunspecified = {{ rules = {{ {code} = \"{first}\" }} }}\n"
        );
        self.write("cobaltite.toml", &toml);
    }

    fn cobaltite(&self, arguments: &[&str]) -> Output {
        self.output(Command::new(env!("CARGO_BIN_EXE_cobaltite")).args(arguments))
    }

    /// In a folder of its own, for the files which it writes.
    fn output(&self, command: &mut Command) -> Output {
        let command = command.env_remove("ORACLE_HOME").env_remove("COBDIR").current_dir(&self.0).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let out = limit::output_of(command.spawn().unwrap());
        let _ = std::fs::remove_file(self.0.join("path.dat"));
        out
    }
}

impl Folder {
    /// What the program `class` does in Java, translated with the other ones.
    #[track_caller]
    fn java(&self, sources: &[&str], class: &str) -> Output {
        let java = self.0.join("java");
        let _ = std::fs::remove_dir_all(&java);
        let o = self.cobaltite(&[&["java", "--project", ".", "-o", "java"], sources].concat());
        assert!(o.status.success(), "{}", shown(&o));
        let classes: Vec<PathBuf> = std::fs::read_dir(&java).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "java")).collect();
        let made = Command::new("javac").args(["-J-XX:TieredStopAtLevel=1", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d", "java"]).args(classes).current_dir(&self.0).output().expect("javac has to be on the PATH");
        assert!(made.status.success(), "{}", shown(&made));
        self.output(Command::new("java").args(["-XX:-UsePerfData", "-cp", "java", class]))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

fn shown(o: &Output) -> String {
    format!("{:?}\n{}\n{}", o.status.code(), text(&o.stdout), text(&o.stderr))
}

/// The options which `compile` needs here, or why nothing is compiled.
fn compile_options() -> Result<Vec<&'static str>, &'static str> {
    match native::options() {
        Ok(all) => Ok(all.iter().map(String::as_str).collect()),
        Err(why) => Err(why),
    }
}

/// What a compiled program does with a point whose level accepts it.
#[derive(Clone, Copy, PartialEq)]
enum Compiled {
    /// What `run` does.
    Same,
    /// It says that compiled programs do not follow it yet: when it is compiled, or where it is executed.
    NotYet,
    /// No program with it is compiled, for this reason.
    Never(&'static str),
}

/// The point `code` is reached in a file of `sub`. `level` accepts it there, or, where no level does, is told in the refusal.
/// With the levels swapped the refusal is that of `refuse`.
#[track_caller]
fn decided_below(name: &str, dialect: &str, code: &str, level: &str, is_accepted: bool, compiled: Compiled, files: &[(&str, &str)]) {
    let f = Folder::new(name, files);
    let sources: Vec<&str> = files.iter().map(|(path, _)| *path).filter(|p| p.ends_with(".cbl")).collect();
    let refusal = format!("({code} unspecified.");
    for (first, below) in [("refuse", level), (level, "refuse")] {
        f.levels(dialect, code, first, below);
        let at = format!("{name}, {first} and {below} below");
        let ran = f.cobaltite(&[&["run", "--project", "."], &sources[..]].concat());
        let errors = text(&ran.stderr);
        let accepts = is_accepted && below == level;
        assert_eq!((ran.status.success(), errors.contains(&refusal)), (accepts, !accepts), "{at}: {}", shown(&ran));
        assert_eq!(errors.contains("was asked"), !is_accepted && below == level, "{at}: {}", shown(&ran));
        assert_eq!(errors.contains(&format!("warning: {code} ")), accepts, "{at}: {}", shown(&ran));

        let Ok(options) = compile_options().map_err(|why| eprintln!("Skipped: {why}.")) else { continue };
        let program = f.0.join("program");
        let o = f.cobaltite(&[&["compile", "--project", "."], &sources[..], &options[..], &["-o", program.to_str().unwrap()]].concat());
        let yet = |o: &Output| assert!(!o.status.success() && text(&o.stderr).contains("compiled programs do not follow yet"), "{at}: {}", shown(o));
        if accepts && compiled == Compiled::NotYet && !o.status.success() {
            yet(&o);
            continue;
        }
        if let Compiled::Never(why) = compiled {
            assert!(!o.status.success() && text(&o.stderr).contains(why), "{at}: {}", shown(&o));
            continue;
        }
        // A CALL by a literal is refused before anything is written.
        if !o.status.success() {
            assert!(!accepts && text(&o.stderr).contains(&refusal) && ran.stdout.is_empty(), "{at}: {}", shown(&o));
            continue;
        }
        let executed = f.output(&mut Command::new(&program));
        if accepts && compiled == Compiled::NotYet {
            yet(&executed);
            continue;
        }
        assert_eq!((executed.status.success(), text(&executed.stdout)), (ran.status.success(), text(&ran.stdout)), "{at}: {}\n{}", shown(&ran), shown(&executed));
        if !accepts {
            // The text of the point, as `run` has it.
            let of = |o: &Output| text(&o.stderr).lines().find(|l| l.contains(&refusal)).map(|l| l[l.find("not supported").or(l.find(" is ")).unwrap_or(0)..].to_string());
            assert_eq!(of(&executed), of(&ran), "{at}");
        }
    }
}

/// The same in Java: the translated programs show what `run` shows, and end with the same refusal or tell the same warning.
#[track_caller]
fn decided_below_in_java(name: &str, dialect: &str, code: &str, level: &str, is_accepted: bool, files: &[(&str, &str)]) {
    let f = Folder::new(&format!("{name}-java"), files);
    let sources: Vec<&str> = files.iter().map(|(path, _)| *path).filter(|p| p.ends_with(".cbl")).collect();
    for (first, below) in [("refuse", level), (level, "refuse")] {
        f.levels(dialect, code, first, below);
        let at = format!("{name} in Java, {first} and {below} below");
        let ran = f.cobaltite(&[&["run", "--project", "."], &sources[..]].concat());
        let o = f.java(&sources, "M");
        let (accepts, errors) = (is_accepted && below == level, text(&o.stderr));
        assert_eq!((o.status.success(), text(&o.stdout)), (accepts, text(&ran.stdout)), "{at}: {}\n{}", shown(&ran), shown(&o));
        assert_eq!((errors.contains(&format!("({code} unspecified.")), errors.contains(&format!("warning: {code} "))), (!accepts, accepts), "{at}: {}", shown(&o));
        assert_eq!(errors.contains("was asked"), !is_accepted && below == level, "{at}: {}", shown(&o));
    }
}

const S: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X PIC X.\n01 Y PIC X.\nPROCEDURE DIVISION USING X Y.\n    DISPLAY 'S'\n    GOBACK.\n";

/// UCA001, an omitted parameter passed on: the CALL in a called program, in a program which it contains, in a copybook, which
/// takes the policy of the program that copies it, and in a declarative (Programmer's Guide of OpenCOBOL 1.1, p. 6-6).
#[test]
fn omitted_parameter_passed_on_uca001() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 B PIC X VALUE 'B'.\nPROCEDURE DIVISION.\n    DISPLAY 'START'\n    CALL 'P' USING OMITTED B\n    DISPLAY 'BACK'\n    STOP RUN.\n";
    let linkage = "LINKAGE SECTION.\n01 X PIC X.\n01 Y PIC X.\n";
    let sub = |call: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\n{linkage}PROCEDURE DIVISION USING X Y.\n    DISPLAY 'P'\n    {call}\n    GOBACK.\n");
    let call = "CALL 'S' USING X Y";
    let nested = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\n{linkage}PROCEDURE DIVISION USING X Y.\n    CALL 'N' USING OMITTED Y\n    GOBACK.\n\
         IDENTIFICATION DIVISION.\nPROGRAM-ID. N.\nDATA DIVISION.\n{linkage}PROCEDURE DIVISION USING X Y.\n    DISPLAY 'N'\n    {call}\n    GOBACK.\nEND PROGRAM N.\nEND PROGRAM P.\n"
    );
    let declarative = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"none.dat\" FILE STATUS ST.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X.\n\
         WORKING-STORAGE SECTION.\n01 ST PIC XX.\n{linkage}PROCEDURE DIVISION USING X Y.\nDECLARATIVES.\nE SECTION.\n    USE AFTER ERROR PROCEDURE ON F.\nE1.\n    DISPLAY 'D'\n    {call}.\nEND DECLARATIVES.\nM SECTION.\nM1.\n    OPEN INPUT F\n    GOBACK.\n"
    );
    for (name, below) in [("called", sub(call)), ("nested", nested), ("copied", sub("COPY CALLS.")), ("declarative", declarative)] {
        decided_below(&format!("uca001-{name}"), "gc", "UCA001", "measured", true, Compiled::NotYet, &[("A.cbl", main), ("sub/B.cbl", &below), ("sub/S.cbl", S), ("copy/CALLS.cpy", &format!("    {call}\n"))]);
    }
}

/// The same after a program of `sub` came back: the CALL in A.cbl has the policy of A.cbl again.
#[test]
fn the_caller_again_after_a_call_uca001() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 B PIC X VALUE 'B'.\nPROCEDURE DIVISION.\n    CALL 'Q' USING OMITTED B\n    STOP RUN.\nEND PROGRAM M.\n\
        IDENTIFICATION DIVISION.\nPROGRAM-ID. Q.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X PIC X.\n01 Y PIC X.\nPROCEDURE DIVISION USING X Y.\n    CALL 'S' USING Y Y\n    CALL 'S' USING X Y\n    GOBACK.\nEND PROGRAM Q.\n";
    let f = Folder::new("back", &[("A.cbl", main), ("sub/S.cbl", S)]);
    for (first, below) in [("refuse", "measured"), ("measured", "refuse")] {
        f.levels("gc", "UCA001", first, below);
        let ran = f.cobaltite(&["run", "--project", ".", "A.cbl", "sub/S.cbl"]);
        let is_right = if first == "measured" { ran.status.success() && text(&ran.stdout) == "S\nS\n" } else { !ran.status.success() && text(&ran.stdout) == "S\n" && text(&ran.stderr).contains("(UCA001 ") };
        assert!(is_right, "{first} {below}: {}", shown(&ran));
    }
}

/// UCA002: IS OMITTED of a parameter which was given a null address, asked in `sub`.
#[test]
fn null_address_is_omitted_uca002() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    DISPLAY 'START'\n    CALL 'P' USING BY REFERENCE NULL\n    STOP RUN.\n";
    let below = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nLINKAGE SECTION.\n01 X PIC X.\nPROCEDURE DIVISION USING X.\n    IF X IS OMITTED DISPLAY 'O' ELSE DISPLAY 'P' END-IF\n    GOBACK.\n";
    decided_below("uca002", "gc", "UCA002", "measured", true, Compiled::Never("the omitted-argument condition"), &[("A.cbl", main), ("sub/B.cbl", below)]);
}

/// UCA018 and UCA021 with the call convention 1024 (HHMXCHMIXL19, iik1742952253329): the CALL is in `sub`, by a literal, which
/// is refused before the run, and by a name in an item. The program with only one RETURNING is in the root.
#[test]
fn convention_1024_uca018_uca021_hhmxchmixl19() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    DISPLAY 'START'\n    CALL 'P'\n    STOP RUN.\n";
    let called = "$SET DEFAULTCALLS\"1024\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. S.\nPROCEDURE DIVISION.\n    DISPLAY 'S'\n    GOBACK.\n";
    let below = |call: &str| format!("$SET DEFAULTCALLS\"1024\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC 9(5) VALUE 1.\n01 NAM PIC X(8) VALUE 'S'.\n01 ROUTINE PIC X(8) VALUE 'MQCONN'.\nPROCEDURE DIVISION.\n    DISPLAY 'P'\n    {call}\n    GOBACK.\n");
    let main = format!("$SET DEFAULTCALLS\"1024\"\n{main}");
    for (name, call) in [("literal", "CALL 'S' RETURNING R"), ("name", "CALL NAM RETURNING R")] {
        decided_below(&format!("uca018-{name}"), "mf", "UCA018", "unguaranteed", true, Compiled::NotYet, &[("A.cbl", &main), ("sub/B.cbl", &below(call)), ("S.cbl", called)]);
    }
    for (name, call) in [("literal", "CALL 'MQCONN' USING R"), ("name", "CALL ROUTINE USING R")] {
        decided_below(&format!("uca021-{name}"), "mf", "UCA021", "unguaranteed", false, Compiled::Same, &[("A.cbl", &main), ("sub/B.cbl", &below(call))]);
    }
}

/// UCA040: an item after RETURNING of CALL X"AF" (HRCLRHCALL6W), in `sub`, in `run` and compiled.
#[test]
fn returning_from_a_routine_uca040_hrclrhcall6w() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    DISPLAY 'START'\n    CALL 'P'\n    STOP RUN.\n";
    let below = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 F PIC 99 COMP-X VALUE 1.\n01 G.\n  05 G1 PIC X(4).\n01 R PIC 9(4) VALUE 7.\nPROCEDURE DIVISION.\n    IF R = 8 CALL X\"AF\" USING F G RETURNING R END-IF\n    DISPLAY R\n    GOBACK.\n";
    let f = Folder::new("uca040", &[("A.cbl", main), ("sub/B.cbl", below)]);
    for (first, accepted) in [("refuse", "unguaranteed"), ("unguaranteed", "refuse")] {
        f.levels("mf", "UCA040", first, accepted);
        let accepts = accepted == "unguaranteed";
        let mut ways = vec![vec!["run", "--project", ".", "A.cbl", "sub/B.cbl"]];
        match compile_options() {
            Ok(options) => ways.push([&["compile", "--project", ".", "A.cbl", "sub/B.cbl", "-o", "program"][..], &options[..]].concat()),
            Err(why) => eprintln!("Skipped: {why}."),
        }
        for way in ways {
            let o = f.cobaltite(&way);
            assert_eq!((o.status.success(), text(&o.stderr).contains("(UCA040 unspecified.calls.")), (accepts, !accepts), "{first} {way:?}: {}", shown(&o));
        }
    }
}

/// UCA040 in Java, which has no X"AF": a routine of the SQLLIB of Pro*COBOL (Pro*COBOL Programmer's Guide 10.2, A-2). The
/// translated CALL of `sub` tells the warning, or ends the run with the refusal.
#[test]
fn returning_from_a_routine_in_java_uca040_a_2() {
    let items = "01 LEN PIC S9(9) COMP VALUE 1.\n01 PREC PIC S9(9) COMP.\n01 SCAL PIC S9(9) COMP.\n01 R PIC 9(4) VALUE 7.\n";
    let program = |name: &str, call: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{items}PROCEDURE DIVISION.\n    {call}\n    GOBACK.\n").lines().map(|l| format!("       {l}\n")).collect::<String>();
    let f = Folder::new("uca040-java", &[("A.cbl", &program("M", "CALL 'P'")), ("sub/B.cbl", &program("P", "CALL 'SQLPRC' USING LEN PREC SCAL RETURNING R"))]);
    for (first, below) in [("refuse", "unguaranteed"), ("unguaranteed", "refuse")] {
        f.levels("mf\"\nsql = \"oracle", "UCA040", first, below);
        // Pro*COBOL reads the format FREE only with FORMAT=VARIABLE.
        let toml = std::fs::read_to_string(f.0.join("cobaltite.toml")).unwrap();
        f.write("cobaltite.toml", &toml.replace("format = \"free\"", "format = \"fixed\""));
        let _ = std::fs::remove_dir_all(f.0.join("java"));
        let o = f.cobaltite(&["java", "--project", ".", "-o", "java", "A.cbl", "sub/B.cbl"]);
        assert!(o.status.success(), "{first}: {}", shown(&o));
        let (mut left, mut lines) = (vec![f.0.join("java")], Vec::new());
        while let Some(path) = left.pop() {
            match std::fs::read_dir(&path) {
                Ok(entries) => left.extend(entries.map(|e| e.unwrap().path())),
                // Not the tables of the runtime, which have each point.
                Err(_) => lines.extend(std::fs::read_to_string(&path).unwrap().lines().filter(|l| l.contains("RETURNING of CALL") || l.contains("Cobol.noted(")).map(str::to_string)),
            }
        }
        let has = |what: &str| lines.iter().any(|l| l.contains(what) && l.contains("UCA040"));
        assert_eq!((has("Cobol.noted("), has("throw ")), (below == "unguaranteed", below == "refuse"), "{first} {below}: {lines:?}");
    }
}

/// The items and procedure of a program for a run with UDI016, and what they show before the point.
const UNPACKED: &str = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G.\n  05 U PIC 9(4) COMP VALUE 0305.\nPROCEDURE DIVISION.\n    MOVE X'0003001F' TO G\n    DISPLAY 'P'\n    ADD 1 TO U\n    DISPLAY 'NOT HERE'\n    GOBACK.\n";

/// UDI016, in arithmetic of `sub` (zms1742952256573); no level accepts it, so its text tells which policy was asked.
#[test]
fn bytes_of_comp_unpacked_udi016_zms1742952256573() {
    let main = "$SET COMP\"UNPACKED\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    DISPLAY 'START'\n    CALL 'P'\n    STOP RUN.\n";
    decided_below("udi016", "mf", "UDI016", "unguaranteed", false, Compiled::Same, &[("A.cbl", main), ("sub/B.cbl", &format!("$SET COMP\"UNPACKED\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. P.\n{UNPACKED}"))]);
}

/// The first program after one of `sub` came back, in `run` and compiled: UDI016 in A.cbl has the policy of A.cbl again.
#[test]
fn the_caller_again_after_a_call_udi016_zms1742952256573() {
    let main = format!("$SET COMP\"UNPACKED\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. M.\n{}", UNPACKED.replace("DISPLAY 'P'", "CALL 'P'"));
    let below = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    DISPLAY 'P'\n    GOBACK.\n";
    let f = Folder::new("back-udi016", &[("A.cbl", &main), ("sub/B.cbl", below)]);
    for (first, other) in [("refuse", "unguaranteed"), ("unguaranteed", "refuse")] {
        f.levels("mf", "UDI016", first, other);
        let mut all = vec![f.cobaltite(&["run", "--project", ".", "A.cbl", "sub/B.cbl"])];
        match compile_options() {
            Ok(options) => {
                let o = f.cobaltite(&[&["compile", "--project", ".", "A.cbl", "sub/B.cbl", "-o", "program"][..], &options[..]].concat());
                assert!(o.status.success(), "{first}: {}", shown(&o));
                all.push(f.output(&mut Command::new(f.0.join("program"))));
            }
            Err(why) => eprintln!("Skipped: {why}."),
        }
        for o in all {
            let errors = text(&o.stderr);
            assert!(!o.status.success() && text(&o.stdout) == "P\n" && errors.contains("(UDI016 "), "{first}: {}", shown(&o));
            assert_eq!(errors.contains("unguaranteed was asked"), first == "unguaranteed", "{first}: {}", shown(&o));
        }
    }
}

/// The item of a program for a run with UAR013: 65535, more than its picture has digits.
const BEYOND_PICTURE: &str = "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 N PIC 9(4) COMP-5.\n01 X PIC X(5).\nPROCEDURE DIVISION.\n    MOVE 65535 TO N\n";

/// UAR013, digits of a binary item beyond its picture: a MOVE to characters and a comparison with them in `sub`, in `run`,
/// compiled and in Java (HRLHLHPDFA02, HRLHLHPDF60C).
#[test]
fn digits_beyond_the_picture_uar013_hrlhlhpdfa02_hrlhlhpdf60c() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    DISPLAY 'START'\n    CALL 'P'\n    STOP RUN.\n";
    for (name, statement) in [("move", "MOVE N TO X\n    DISPLAY X"), ("compare", "IF N = '5535' DISPLAY 'EQUAL' ELSE DISPLAY 'OTHER' END-IF")] {
        let below = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\n{BEYOND_PICTURE}    DISPLAY 'P'\n    {statement}\n    GOBACK.\n");
        let files = [("A.cbl", main), ("sub/B.cbl", &*below)];
        decided_below(&format!("uar013-{name}"), "mf", "UAR013", "unguaranteed", true, Compiled::Same, &files);
        decided_below_in_java(&format!("uar013-{name}"), "mf", "UAR013", "unguaranteed", true, &files);
    }
}

/// The same MOVE in A.cbl after a program of `sub` came back: the policy of A.cbl again, and the last digits where it accepts.
#[test]
fn the_caller_again_after_a_call_uar013_hrlhlhpdfa02() {
    let main = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\n{BEYOND_PICTURE}    CALL 'P'\n    MOVE N TO X\n    DISPLAY X\n    STOP RUN.\n");
    let below = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    DISPLAY 'P'\n    GOBACK.\n";
    let f = Folder::new("back-uar013", &[("A.cbl", &main), ("sub/B.cbl", below)]);
    let sources = ["A.cbl", "sub/B.cbl"];
    for (first, other) in [("refuse", "unguaranteed"), ("unguaranteed", "refuse")] {
        f.levels("mf", "UAR013", first, other);
        let mut all = vec![f.cobaltite(&[&["run", "--project", "."], &sources[..]].concat()), f.java(&sources, "M")];
        match compile_options() {
            Ok(options) => {
                let o = f.cobaltite(&[&["compile", "--project", ".", "-o", "program"], &sources[..], &options[..]].concat());
                assert!(o.status.success(), "{first}: {}", shown(&o));
                all.push(f.output(&mut Command::new(f.0.join("program"))));
            }
            Err(why) => eprintln!("Skipped: {why}."),
        }
        let accepts = first == "unguaranteed";
        for o in all {
            let errors = text(&o.stderr);
            // The item of five characters has a space after the four digits.
            assert_eq!((o.status.success(), text(&o.stdout).as_str()), (accepts, if accepts { "P\n5535 \n" } else { "P\n" }), "{first}: {}", shown(&o));
            assert_eq!((errors.contains("(UAR013 unspecified."), errors.contains("warning: UAR013 ")), (!accepts, accepts), "{first}: {}", shown(&o));
        }
    }
}

/// UDI084, a place which the order of NATIVE"EBCDIC" leaves open: a comparison and a range in `sub`, in `run`, compiled and in
/// Java (HRLHLHACHA01).
#[test]
fn places_of_native_ebcdic_udi084_hrlhlhacha01() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    DISPLAY 'START'\n    CALL 'P'\n    STOP RUN.\n";
    for (name, statement) in [
        ("relation", "IF X < 'A' DISPLAY 'LESS' ELSE DISPLAY 'NOT LESS' END-IF"),
        ("range", "EVALUATE X WHEN 'A' THRU '9' DISPLAY 'WITHIN' WHEN OTHER DISPLAY 'OUTSIDE' END-EVALUATE"),
    ] {
        let below = format!(
            "$SET NATIVE\"EBCDIC\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC X VALUE '['.\nPROCEDURE DIVISION.\n    DISPLAY 'P'\n    {statement}\n    GOBACK.\n"
        );
        let files = [("A.cbl", main), ("sub/B.cbl", &*below)];
        decided_below(&format!("udi084-{name}"), "mf", "UDI084", "unguaranteed", true, Compiled::Same, &files);
        decided_below_in_java(&format!("udi084-{name}"), "mf", "UDI084", "unguaranteed", true, &files);
    }
}

/// UAR020 and UAR027 (IBM), the half byte of COMP-3 which no digit uses, and UAR022, zero with a minus sign to an edited item: in `sub`, and in A.cbl
/// after `sub` came back, in `run`, compiled and in Java (HRLHLHCLANU942, HRLHLHDPF60RU033, HRLHLHPDF40G, HRLHLHDPF60RS005; Enterprise
/// COBOL 6.5 Programming Guide, PDF pp. 451 and 464).
#[test]
fn numbers_uar020_uar022_hrlhlhclanu942_hrlhlhdpf60rs005() {
    let half = ("01 G.\n    05 N PIC 9(4) COMP-3.\n01 E PIC 9(5).\n", "MOVE X'12345F' TO G", "MOVE N TO E\n    DISPLAY E", "02345");
    let zero = ("01 N PIC S9(3).\n01 E PIC ---9.\n", "MOVE -0.04 TO N", "MOVE N TO E\n    DISPLAY E", "   0");
    for (code, dialect, (items, before, statement, shown_there)) in [("UAR020", "mf", half), ("UAR022", "mf", zero), ("UAR027", "ibm", half)] {
        let program = |name: &str, call: &str, end: &str| {
            format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{items}PROCEDURE DIVISION.\n    {before}\n{call}    {statement}\n    {end}.\n")
        };
        let start = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    DISPLAY 'START'\n    CALL 'P'\n    STOP RUN.\n";
        let below = program("P", "    DISPLAY 'P'\n", "GOBACK");
        let files = [("A.cbl", start), ("sub/B.cbl", &*below)];
        decided_below(&code.to_lowercase(), dialect, code, "unguaranteed", true, Compiled::Same, &files);
        decided_below_in_java(&code.to_lowercase(), dialect, code, "unguaranteed", true, &files);

        let main = program("M", "    CALL 'P'\n", "STOP RUN");
        let called = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    DISPLAY 'P'\n    GOBACK.\n";
        let f = Folder::new(&format!("back-{}", code.to_lowercase()), &[("A.cbl", &main), ("sub/B.cbl", called)]);
        let sources = ["A.cbl", "sub/B.cbl"];
        for (first, other) in [("refuse", "unguaranteed"), ("unguaranteed", "refuse")] {
            f.levels(dialect, code, first, other);
            let mut all = vec![f.cobaltite(&[&["run", "--project", "."], &sources[..]].concat()), f.java(&sources, "M")];
            match compile_options() {
                Ok(options) => {
                    let o = f.cobaltite(&[&["compile", "--project", ".", "-o", "program"], &sources[..], &options[..]].concat());
                    assert!(o.status.success(), "{first}: {}", shown(&o));
                    all.push(f.output(&mut Command::new(f.0.join("program"))));
                }
                Err(why) => eprintln!("Skipped: {why}."),
            }
            let accepts = first == "unguaranteed";
            for o in all {
                let errors = text(&o.stderr);
                let expected = if accepts { format!("P\n{shown_there}\n") } else { "P\n".into() };
                assert_eq!((o.status.success(), text(&o.stdout)), (accepts, expected), "{code} {first}: {}", shown(&o));
                assert_eq!((errors.contains(&format!("({code} unspecified.")), errors.contains(&format!("warning: {code} "))), (!accepts, accepts), "{code} {first}: {}", shown(&o));
            }
        }
    }
}

/// UAR027 for RM/COBOL decides only what becomes of the half byte when the number is read: NUMERIC is true in each file, whatever level it
/// has (RM/COBOL 12 Language Reference, Class Condition). Each program is the first of a run, as no CALL of RM/COBOL is executed (URR042).
/// With the signs of SIGN"ASCII" in digits, as Java has no others; the items have none.
#[test]
fn numeric_of_rm_with_another_level_uar027() {
    let program = |name: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 G.\n    05 N PIC 9(4) COMP-3.\n01 E PIC 9(5).\nPROCEDURE DIVISION.\n    MOVE X'12345F' TO G\n    \
             IF N IS NUMERIC DISPLAY '{name} NUMERIC' ELSE DISPLAY '{name} NOT' END-IF\n    MOVE N TO E\n    DISPLAY E\n    STOP RUN.\n"
        )
    };
    let f = Folder::new("rm-uar027", &[("A.cbl", &program("M")), ("sub/B.cbl", &program("P"))]);
    for (first, below) in [("refuse", "unguaranteed"), ("unguaranteed", "refuse")] {
        f.levels("rm", "UAR027", first, below);
        let toml = std::fs::read_to_string(f.0.join("cobaltite.toml")).unwrap().replace("dialect = \"rm\"\n", "dialect = \"rm\"\nrules = [\"rm_ascii_signs.toml\"]\n");
        assert!(toml.contains("rm_ascii_signs"));
        f.write("cobaltite.toml", &toml);
        f.write("rm_ascii_signs.toml", include_str!("rm_ascii_signs.toml"));
        for (name, level, sources) in [("M", first, ["A.cbl", "sub/B.cbl"]), ("P", below, ["sub/B.cbl", "A.cbl"])] {
            let mut all = vec![f.cobaltite(&[&["run", "--project", "."], &sources[..]].concat()), f.java(&sources, name)];
            match compile_options() {
                Ok(options) => {
                    let o = f.cobaltite(&[&["compile", "--project", ".", "-o", "program"], &sources[..], &options[..]].concat());
                    assert!(o.status.success(), "{name} {level}: {}", shown(&o));
                    all.push(f.output(&mut Command::new(f.0.join("program"))));
                }
                Err(why) => eprintln!("Skipped: {why}."),
            }
            let accepts = level == "unguaranteed";
            let expected = format!("{name} NUMERIC\n{}", if accepts { "02345\n" } else { "" });
            for o in all {
                let errors = text(&o.stderr);
                assert_eq!((o.status.success(), text(&o.stdout)), (accepts, expected.clone()), "{name} {level}: {}", shown(&o));
                assert_eq!((errors.contains("(UAR027 unspecified."), errors.contains("warning: UAR027 ")), (!accepts, accepts), "{name} {level}: {}", shown(&o));
            }
        }
    }
}

/// UFI055 at OPEN in a folder which is not there, and UFI009 at REWRITE of a line by a shorter one, in a program of `sub`: of a file of its
/// own, and of an EXTERNAL one which A.cbl has too (HRERRHRERR0B, HRLHLPDF613U907, HRLHLHPDFB05).
#[test]
fn folder_and_shorter_line_ufi055_ufi009_hrerrhrerr0b_hrlhlhpdfb05() {
    let open = "OPEN INPUT F\n    DISPLAY ST";
    let rewrite = "OPEN I-O F\n    READ F\n    MOVE 'ab' TO R\n    REWRITE R\n    DISPLAY ST\n    CLOSE F";
    for (code, path, statements) in [("UFI055", "none/F.DAT", open), ("UFI009", "L.DAT", rewrite)] {
        for external in ["", " IS EXTERNAL"] {
            let program = |name: &str, procedure: &str| {
                format!(
                    "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"{path}\" LINE SEQUENTIAL FILE STATUS ST.\n\
                     DATA DIVISION.\nFILE SECTION.\nFD F{external}.\n01 R PIC X(4).\nWORKING-STORAGE SECTION.\n01 ST PIC XX.\nPROCEDURE DIVISION.\n    {procedure}\n"
                )
            };
            let main = program("M", "DISPLAY 'START'\n    CALL 'P'\n    STOP RUN.");
            let below = program("P", &format!("DISPLAY 'P'\n    {statements}\n    GOBACK."));
            // Accepted, the line keeps its length, so that each run has a longer one there.
            let files = [("A.cbl", &*main), ("sub/B.cbl", &*below), ("L.DAT", "abcd\nefgh\n"), UNIX];
            let dialect = "mf\"\nrules = [\"unix.toml\"]\nencoding = \"UTF-8";
            let name = format!("{}{}", code.to_lowercase(), if external.is_empty() { "" } else { "-external" });
            decided_below(&name, dialect, code, "unguaranteed", true, Compiled::Same, &files);
            decided_below_in_java(&name, dialect, code, "unguaranteed", true, &files);
        }
    }
}

/// UCA021: "invoke" of an entryCallback in `sub` (clentr08) calls a program with RETURNING and the convention 1024
/// (HHMXCHMIXL19), whose file is in the root.
#[test]
fn entry_callback_with_1024_uca021_clentr08() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    DISPLAY 'START'\n    CALL 'P'\n    STOP RUN.\n";
    let below = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nOBJECT SECTION.\nCLASS-CONTROL.\n    entryCallback IS CLASS \"entrycll\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 E OBJECT REFERENCE.\n01 G OBJECT REFERENCE.\nPROCEDURE DIVISION.\n    INVOKE entryCallback \"new\" USING \"show\" RETURNING E\n    DISPLAY 'P'\n    INVOKE E \"invoke\" USING G\n    GOBACK.\n";
    let show = "$SET DEFAULTCALLS\"1024\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. show.\nDATA DIVISION.\nLINKAGE SECTION.\n01 L OBJECT REFERENCE.\nPROCEDURE DIVISION RETURNING L.\n    DISPLAY 'show'\n    GOBACK.\n";
    decided_below("uca021-callback", "mf", "UCA021", "unguaranteed", false, Compiled::Same, &[("A.cbl", main), ("sub/B.cbl", below), ("SHOW.cbl", show)]);
}

/// UNIX as the platform, whatever machine runs the test.
const UNIX: (&str, &str) = ("unix.toml", "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n");

/// The points of pipes (BKFHFHNAMES013, BKFHFHNAMES015) of an EXTERNAL file which A.cbl opened: UFI020 at CLOSE, UFI021 at WRITE of
/// the end marker and UFI022 at REWRITE, each in the program of `sub`, in `run`, compiled and in Java.
#[cfg(unix)]
#[test]
fn pipes_of_an_external_file_ufi020_ufi021_ufi022_bkfhfhnames013_bkfhfhnames015() {
    let program = |name: &str, command: &str, procedure: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"{command}\" LINE SEQUENTIAL FILE STATUS ST.\n\
             DATA DIVISION.\nFILE SECTION.\nFD F IS EXTERNAL.\n01 R PIC X(5).\nWORKING-STORAGE SECTION.\n01 ST PIC XX.\nPROCEDURE DIVISION.\n    {procedure}\n    GOBACK.\n"
        )
    };
    let cases = [
        ("UFI020", true, ">cat; exit 3", "OPEN OUTPUT F WRITE R FROM 'PIPED' CALL 'P'", "CLOSE F DISPLAY 'CLOSED ' ST"),
        ("UFI021", true, "| sort", "OPEN I-O F WRITE R FROM 'Zeb' WRITE R FROM 'Abc' CALL 'P' READ F DISPLAY R CLOSE F", "WRITE R FROM X'1A' DISPLAY 'ENDED ' ST"),
        ("UFI022", false, "| cat", "OPEN I-O F WRITE R FROM 'Abc' READ F DISPLAY R CALL 'P'", "REWRITE R DISPLAY 'NOT HERE'"),
    ];
    for (code, is_accepted, command, first, below) in cases {
        let (first, below) = (program("M", command, first), program("P", command, below));
        let files = [("A.cbl", first.as_str()), ("sub/B.cbl", below.as_str()), UNIX];
        let (name, dialect) = (format!("{}-external", code.to_lowercase()), "mf\"\nrules = [\"unix.toml\"]\nencoding = \"UTF-8");
        decided_below(&name, dialect, code, "unguaranteed", is_accepted, Compiled::Same, &files);
        decided_below_in_java(&name, dialect, code, "unguaranteed", is_accepted, &files);
    }
}

/// UFI015: the name of a file in ISO-2022-JP with the byte X'2F' in a kanji (BKFHFHNAMEU002), mapped at OPEN in `sub`; 渥 is ESC $ B 0/
/// ESC ( B (WHATWG Encoding Standard 12.2.1).
#[cfg(unix)]
#[test]
fn file_name_with_the_separator_in_a_kanji_ufi015_bkfhfhnameu002() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    DISPLAY 'START'\n    CALL 'P'\n    STOP RUN.\n";
    let below = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"\u{1b}$B0/\u{1b}(B.dat\" LINE SEQUENTIAL FILE STATUS ST.\n\
        DATA DIVISION.\nFILE SECTION.\nFD F.\n01 R PIC X(5).\nWORKING-STORAGE SECTION.\n01 ST PIC XX.\nPROCEDURE DIVISION.\n    DISPLAY 'P'\n    OPEN OUTPUT F\n    DISPLAY 'NOT HERE'\n    GOBACK.\n";
    let dialect = "mf\"\nrules = [\"unix.toml\"]\nencoding = \"ISO-2022-JP";
    decided_below("ufi015", dialect, "UFI015", "unguaranteed", false, Compiled::Same, &[("A.cbl", main), ("sub/B.cbl", below), UNIX]);
}

/// The points of the class library (the NilObject: UOO060), in a program and in a method of `sub`.
#[test]
fn class_library_in_a_program_and_a_method_uoo060() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    DISPLAY 'START'\n    CALL 'P'\n    STOP RUN.\n";
    let statement = "INVOKE NIL \"isClass\" RETURNING N";
    let items = "01 NIL OBJECT REFERENCE.\n01 N PIC 9(4) COMP-5.\n";
    let program = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Base IS CLASS \"base\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{items}PROCEDURE DIVISION.\n    {statement}\n    GOBACK.\n");
    decided_below("uoo060-program", "mf", "UOO060", "unguaranteed", false, Compiled::Same, &[("A.cbl", main), ("sub/B.cbl", &program)]);
    let caller = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Animal IS CLASS \"animal\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X OBJECT REFERENCE.\nPROCEDURE DIVISION.\n    INVOKE Animal \"new\" RETURNING X\n    DISPLAY 'START'\n    INVOKE X \"ask\"\n    STOP RUN.\n";
    let class = format!("CLASS-ID. Animal INHERITS FROM Base.\nOBJECT SECTION.\nCLASS-CONTROL.\n    Animal IS CLASS \"animal\"\n    Base IS CLASS \"base\".\nOBJECT.\nMETHOD-ID. \"ask\".\nLOCAL-STORAGE SECTION.\n{items}PROCEDURE DIVISION.\n    {statement}\n    EXIT METHOD.\nEND METHOD \"ask\".\nEND OBJECT.\nEND CLASS Animal.\n");
    decided_below("uoo060-method", "mf", "UOO060", "unguaranteed", false, Compiled::Same, &[("A.cbl", caller), ("sub/ANIMAL.cbl", &class)]);
}

/// The points of files (HRLHLHPDFB03, HRLHLHPDFB07): UFI033 at OPEN, UFI037 and UFI038 at READ, of files of the program in
/// `sub`; and UFI033 and UFI038 of EXTERNAL files, which A.cbl opened, in the program of `sub`. In Java too.
#[test]
fn files_ufi033_ufi037_ufi038_hrlhlhpdfb03() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    DISPLAY 'START'\n    CALL 'P'\n    STOP RUN.\n";
    let program = |name: &str, organization: &str, clauses: [&str; 2], external: &str, procedure: &str| {
        let key = |file: &str| if organization == "INDEXED" { format!("RECORD KEY {file}K") } else { format!("RELATIVE KEY {file}N") };
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \"path.dat\" ORGANIZATION {organization} ACCESS DYNAMIC {} {} FILE STATUS ST.\n    \
             SELECT G ASSIGN TO \"path.dat\" ORGANIZATION {organization} ACCESS DYNAMIC {} {} FILE STATUS ST.\nDATA DIVISION.\nFILE SECTION.\nFD F{external}.\n01 FR.\n  05 FK PIC XX.\n  05 FT PIC X(3).\nFD G{external}.\n01 GR.\n  05 GK PIC XX.\n  05 GT PIC X(3).\n\
             WORKING-STORAGE SECTION.\n01 ST PIC XX.\n01 FN PIC 9(4).\n01 GN PIC 9(4).\nPROCEDURE DIVISION.\n    {procedure}\n    GOBACK.\n",
            key("F"), clauses[0], key("G"), clauses[1]
        )
    };
    let made = "OPEN OUTPUT F MOVE 1 TO FN MOVE '01one' TO FR WRITE FR MOVE 2 TO FN MOVE '02two' TO FR WRITE FR CLOSE F";
    let locks = ["LOCK MODE IS AUTOMATIC", "LOCK MODE IS MANUAL"];
    let before_first = "READ G PREVIOUS DISPLAY ST READ G NEXT DISPLAY ST";
    let cases = [
        ("UFI033", "INDEXED", ["SHARING WITH READ ONLY", "SHARING WITH ALL OTHER"], format!("{made} OPEN I-O F DISPLAY ST OPEN INPUT G DISPLAY ST")),
        ("UFI037", "RELATIVE", locks, format!("{made} OPEN I-O F OPEN I-O G MOVE 1 TO FN READ F MOVE 77 TO GN READ G NEXT DISPLAY GN")),
        ("UFI038", "INDEXED", locks, format!("{made} OPEN I-O F OPEN I-O G {before_first}")),
    ];
    for (code, organization, clauses, procedure) in cases {
        let below = program("P", organization, clauses, "", &procedure);
        let files = [("A.cbl", main), ("sub/B.cbl", below.as_str())];
        decided_below(&code.to_lowercase(), "mf", code, "unguaranteed", true, Compiled::Same, &files);
        decided_below_in_java(&code.to_lowercase(), "mf", code, "unguaranteed", true, &files);
    }
    let external = [
        ("UFI033", ["SHARING WITH READ ONLY", "SHARING WITH ALL OTHER"], "OPEN I-O F", "OPEN INPUT G DISPLAY ST"),
        ("UFI038", locks, "OPEN I-O F OPEN I-O G", before_first),
    ];
    for (code, clauses, opened, procedure) in external {
        let first = program("M", "INDEXED", clauses, " IS EXTERNAL", &format!("{made} {opened} DISPLAY 'START' CALL 'P' CLOSE F G"));
        let below = program("P", "INDEXED", clauses, " IS EXTERNAL", procedure);
        let (name, files) = (format!("{}-external", code.to_lowercase()), [("A.cbl", first.as_str()), ("sub/B.cbl", below.as_str())]);
        decided_below(&name, "mf", code, "unguaranteed", true, Compiled::Same, &files);
        decided_below_in_java(&name, "mf", code, "unguaranteed", true, &files);
    }
}

/// UFI045, an indexed file whose records were described with other sizes (HRLHLHGLOS01, HRLHLHPDFA07), and UFI046, one opened as a line sequential
/// file (HRLHLPDF613U907), at the OPEN in a called program: of its own files, and of EXTERNAL ones which the first program has too, one object in Java.
#[test]
fn sizes_and_organization_of_an_indexed_file_ufi045_ufi046_hrlhlhglos01_hrlhlpdf613u907() {
    let program = |name: &str, external: &str, procedure: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    \
             SELECT F ASSIGN TO \"path.dat\" ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY FK FILE STATUS ST.\n    \
             SELECT G ASSIGN TO \"path.dat\" ORGANIZATION INDEXED ACCESS DYNAMIC RECORD KEY GK FILE STATUS ST.\n    \
             SELECT L ASSIGN TO \"path.dat\" ORGANIZATION LINE SEQUENTIAL FILE STATUS ST.\nDATA DIVISION.\nFILE SECTION.\n\
             FD F{external} RECORD VARYING FROM 5 TO 8.\n01 FR.\n  05 FK PIC XX.\n  05 FT PIC X(6).\n\
             FD G{external} RECORD VARYING FROM 5 TO 9.\n01 GR.\n  05 GK PIC XX.\n  05 GT PIC X(7).\nFD L{external}.\n01 LR PIC X(80).\n\
             WORKING-STORAGE SECTION.\n01 ST PIC XX.\nPROCEDURE DIVISION.\n    {procedure}\n    GOBACK.\n"
        )
    };
    let made = "OPEN OUTPUT F MOVE '01onetwo' TO FR WRITE FR CLOSE F DISPLAY 'START'";
    for (code, file) in [("UFI045", "G"), ("UFI046", "L")] {
        for external in ["", " IS EXTERNAL"] {
            let first = program("M", external, &format!("{made} CALL 'P'"));
            let below = program("P", external, &format!("OPEN INPUT {file} DISPLAY ST"));
            let (name, files) = (format!("{}{}", code.to_lowercase(), if external.is_empty() { "" } else { "-external" }), [("A.cbl", first.as_str()), ("sub/B.cbl", below.as_str())]);
            decided_below(&name, "mf", code, "unguaranteed", true, Compiled::Same, &files);
            decided_below_in_java(&name, "mf", code, "unguaranteed", true, &files);
        }
    }
}

/// EXTERNAL records in a program of GnuCOBOL, P, and one of Micro Focus, Q, for which alone the letters of the literal count
/// (HRLHLHCLANU005), called in both orders: `run`, the compiled program and Java do the same where both rules have one answer (DAT-771,
/// 773), and refuse before anything runs where they have two (DAT-772).
#[test]
fn external_records_of_two_dialects_hrlhlhclanu005() {
    let program = |name: &str, other: &str, entry: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 {entry}.\n    05 R PIC X.\nPROCEDURE DIVISION.\n    \
             IF R = '{other}' DISPLAY '{name} SEES {other}' ELSE DISPLAY '{name} ALONE' END-IF\n    MOVE '{name}' TO R\n    GOBACK.\n"
        )
    };
    let settings = "[project]\nsources = [\".\"]\n[source]\nformat = \"free\"\ndialect = \"gc\"\n[[override]]\nfiles = \"sub/**\"\ndialect = \"mf\"\n";
    let refusal = "which are one by the rules of one of these programs and two by those of the other, as only one of them tells capital and small letters apart";
    let (rec, capitals, name, other) = ("G EXTERNAL AS \"rec\"", "G EXTERNAL AS \"REC\"", "REC EXTERNAL", "G EXTERNAL AS \"abc\"");
    let sources = ["A.cbl", "P.cbl", "sub/Q.cbl"];
    // Whether the two have one record; `None` where the rules do not agree.
    let cases = [(rec, rec, Some(true)), (capitals, capitals, Some(true)), (name, name, Some(true)), (capitals, rec, None), (rec, capitals, None), (name, rec, None), (other, rec, Some(false))];
    for (n, (of_gc, of_mf, is_one)) in cases.into_iter().enumerate() {
        for [first, second] in [["P", "Q"], ["Q", "P"]] {
            let main = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    DISPLAY 'START'\n    CALL '{first}'\n    CALL '{second}'\n    GOBACK.\n");
            let files = [("A.cbl", main.as_str()), ("P.cbl", &program("P", "Q", of_gc)), ("sub/Q.cbl", &program("Q", "P", of_mf)), ("cobaltite.toml", settings)];
            let f = Folder::new(&format!("external-letters-{n}-{first}"), &files);
            let ran = f.cobaltite(&[&["run", "--project", "."], &sources[..]].concat());
            let made = compile_options().map(|options| f.cobaltite(&[&["compile", "--project", ".", "-o", "program"], &sources[..], &options[..]].concat()));
            if let Err(why) = &made {
                eprintln!("Skipped: {why}.");
            }
            let Some(is_one) = is_one else {
                let java = f.cobaltite(&[&["java", "--project", ".", "-o", "java"], &sources[..]].concat());
                for o in [Some(ran), made.ok(), Some(java)].into_iter().flatten() {
                    assert!(!o.status.success() && o.stdout.is_empty() && text(&o.stderr).contains(refusal), "{of_gc}, {of_mf}, {first}: {}", shown(&o));
                }
                continue;
            };
            let expected = format!("START\n{first} ALONE\n{second} {}\n", if is_one { format!("SEES {first}") } else { "ALONE".into() });
            let compiled = made.ok().map(|made| {
                assert!(made.status.success(), "{of_gc}, {of_mf}: {}", shown(&made));
                f.output(&mut Command::new(f.0.join("program")))
            });
            for o in [Some(ran), compiled, Some(f.java(&sources, "M"))].into_iter().flatten() {
                assert_eq!((o.status.code(), text(&o.stdout)), (Some(0), expected.clone()), "{of_gc}, {of_mf}, {first}: {}", shown(&o));
            }
        }
    }
}

/// An EXTERNAL file which programs of Micro Focus and of GnuCOBOL share is one object, made with the rules of the first of them,
/// and it asks by those: each program decides all that it can ask, by the policy of its own file. A.cbl and what is beside it are
/// of GnuCOBOL, `sub/**` of Micro Focus. UFI030 at REWRITE in a program of Micro Focus of a file made by GnuCOBOL; UFI020 at CLOSE
/// (BKFHFHNAMES015) in one of GnuCOBOL of a file made by Micro Focus.
#[cfg(unix)]
#[test]
fn external_file_of_two_dialects_ufi020_ufi030_bkfhfhnames015() {
    let relative = "ORGANIZATION RELATIVE ACCESS SEQUENTIAL";
    let program = |name: &str, clauses: &str, path: &str, files: &str, procedure: &str| {
        let select: String = files.chars().map(|f| format!("    SELECT {f} ASSIGN TO \"{path}\" {clauses} FILE STATUS ST.\n")).collect();
        let fd: String = files.chars().map(|f| format!("FD {f} IS EXTERNAL.\n01 {f}R PIC X(5).\n")).collect();
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{select}DATA DIVISION.\nFILE SECTION.\n{fd}\
             WORKING-STORAGE SECTION.\n01 ST PIC XX.\nPROCEDURE DIVISION.\n    {procedure}\n    GOBACK.\n"
        )
    };
    let project = |first: &str, rules: &str, below: &str| format!("[project]\nsources = [\".\"]\n[source]\nformat = \"free\"\n{first}[[override]]\nfiles = \"sub/**\"\n{rules}{below}");
    let (writes, reads) = ("OPEN OUTPUT F WRITE FR FROM 'ABCDE' CLOSE F DISPLAY 'A ' ST", "OPEN INPUT F DISPLAY 'B ' ST READ F DISPLAY FR ' ' ST CLOSE F");
    let both = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    CALL 'Q'\n    CALL 'P'\n    GOBACK.\n";
    // Compiled programs refuse the mix: in GnuCOBOL the name of an EXTERNAL file has case, in Micro Focus not.
    let all_ways = |f: &Folder, sources: &[&str]| {
        match compile_options() {
            Ok(options) => {
                let o = f.cobaltite(&[&["compile", "--project", ".", "-o", "program"], sources, &options[..]].concat());
                assert_eq!((o.status.code(), text(&o.stdout).as_str()), (Some(1), ""), "{}", shown(&o));
                assert!(text(&o.stderr).contains("EXTERNAL files in programs with different rules for the case of their names"), "{}", shown(&o));
            }
            Err(why) => eprintln!("Skipped: {why}."),
        }
        [("run", f.cobaltite(&[&["run", "--project", "."], sources].concat())), ("java", f.java(sources, "M"))]
    };

    // No point is reached: the one which counts for the locks of the open file is asked for all the same (UFI025).
    let read = "A 00\nB 00\nABCDE 00\n";
    let main_with = |more: &str| program("M", relative, "path.dat", "F", &format!("{writes} {more}"));
    let made_by_mf = Folder::new("two-dialects-mf", &[("A.cbl", both), ("sub/Q.cbl", &program("Q", relative, "path.dat", "F", writes)), ("P.cbl", &program("P", relative, "path.dat", "F", reads))]);
    let made_by_gc = Folder::new("two-dialects-gc", &[("A.cbl", &main_with("CALL 'P'")), ("sub/P.cbl", &program("P", relative, "path.dat", "F", reads))]);
    for (f, sources) in [(&made_by_mf, &["A.cbl", "sub/Q.cbl", "P.cbl"][..]), (&made_by_gc, &["A.cbl", "sub/P.cbl"])] {
        f.write("cobaltite.toml", &project("dialect = \"gc\"\n", "dialect = \"mf\"\n", ""));
        for (way, o) in all_ways(f, sources) {
            assert_eq!((o.status.code(), text(&o.stdout).as_str()), (Some(0), read), "{way}: {}", shown(&o));
        }
    }
    // The program of Micro Focus calls the one of GnuCOBOL: `run` and Java stop at this CALL, as that one has no system area (HRLHLHPDF804).
    made_by_gc.write("cobaltite.toml", &project("dialect = \"mf\"\n", "dialect = \"gc\"\n", ""));
    for (way, o) in all_ways(&made_by_gc, &["A.cbl", "sub/P.cbl"]) {
        assert_eq!((o.status.code(), text(&o.stdout).as_str()), (Some(3), "A 00\n"), "{way}: {}", shown(&o));
        assert!(text(&o.stderr).contains("the size of the system area of P is not known"), "{way}: {}", shown(&o));
    }

    let deletes = "OPEN I-O F OPEN I-O G READ F READ G DELETE G DISPLAY 'D ' ST REWRITE FR FROM 'QQQQQ' DISPLAY 'R ' ST CLOSE F G";
    let (lines, command) = ("LINE SEQUENTIAL", ">cat; exit 3");
    let cases = [
        (
            "UFI030",
            "measured",
            true,
            vec![("A.cbl", program("M", relative, "path.dat", "FG", "OPEN OUTPUT F WRITE FR FROM 'ABCDE' CLOSE F CALL 'P'")), ("sub/P.cbl", program("P", relative, "path.dat", "FG", deletes))],
            ["D 00\n", "D 00\nR 00\n"],
        ),
        (
            "UFI020",
            "unguaranteed",
            false,
            vec![("A.cbl", both.to_string()), ("sub/Q.cbl", program("Q", lines, command, "F", "OPEN OUTPUT F WRITE FR FROM 'PIPED'")), ("P.cbl", program("P", lines, command, "F", "CLOSE F DISPLAY 'CLOSED ' ST"))],
            ["PIPED\n", "PIPED\nCLOSED 00\n"],
        ),
    ];
    for (code, level, is_below, files, [stops, goes_on]) in cases {
        let texts: Vec<(&str, &str)> = files.iter().map(|(path, text)| (*path, text.as_str())).chain([UNIX]).collect();
        let sources: Vec<&str> = files.iter().map(|(path, _)| *path).collect();
        let f = Folder::new(&format!("two-dialects-{}", code.to_lowercase()), &texts);
        for (first, below) in [("refuse", level), (level, "refuse")] {
            let levels = |level: &str| format!("rules = {{ {code} = \"{level}\" }}");
            f.write("cobaltite.toml", &project(&format!("dialect = \"gc\"\n[unspecified]\n{}\n", levels(first)), "dialect = \"mf\"\nrules = [\"unix.toml\"]\n", &format!("unspecified = {{ {} }}\n", levels(below))));
            let accepts = if is_below { below == level } else { first == level };
            for (way, o) in all_ways(&f, &sources) {
                let (at, errors) = (format!("{code}, {first} and {below} below, {way}: {}", shown(&o)), text(&o.stderr));
                assert_eq!((o.status.code(), text(&o.stdout).as_str()), if accepts { (Some(0), goes_on) } else { (Some(3), stops) }, "{at}");
                assert_eq!((errors.contains(&format!("({code} unspecified.")), errors.contains(&format!("warning: {code} "))), (!accepts, accepts), "{at}");
            }
        }
    }
}

/// The section of the user guide on a point accepted for some files only (docs/using/input/README.md, the same examples in the
/// three languages; UFI038, HRLHLHPDFB03): with its first level the run stops with the message it quotes, with the second one too
/// it goes on, in `run`, compiled and in Java.
#[test]
fn examples_of_the_guide_on_a_point_for_some_files_ufi038_hrlhlhpdfb03() {
    let pages = [include_str!("../../../docs/using/input/README.md"), include_str!("../../../docs/zh/using/input/README.md"), include_str!("../../../docs/ja/using/input/README.md")].map(|page| {
        let page = page.replace('\r', "");
        let part = page.split_once("<a id=\"a-point-accepted-for-some-files-only\"></a>\n## ").expect("the section").1;
        let part = part.split("\n## ").next().unwrap();
        let blocks: Vec<String> = part.split("```").skip(1).step_by(2).map(|b| b.split_once('\n').unwrap().1.to_string()).collect();
        let message = part.split('`').find(|t| t.contains(": not supported: ")).expect("the message").to_string();
        (blocks, message)
    });
    assert_eq!((&pages[0], &pages[0]), (&pages[1], &pages[2]));
    let (blocks, message) = &pages[0];
    // The guide has the path as Linux and macOS write it.
    let message = &message.replace("lib/EDGES.cbl", &["lib", "EDGES.cbl"].join(std::path::MAIN_SEPARATOR_STR));
    let [statements, first, second] = &blocks[..] else { panic!("{blocks:?}") };
    let program = |name: &str, procedure: &str| {
        format!(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT CUSTOMERS ASSIGN TO \"path.dat\" ORGANIZATION INDEXED\n        ACCESS DYNAMIC RECORD KEY CUSTOMER-ID.\n\
             DATA DIVISION.\nFILE SECTION.\nFD CUSTOMERS IS EXTERNAL.\n01 CUSTOMER.\n  05 CUSTOMER-ID PIC X(3).\nPROCEDURE DIVISION.\n{procedure}    GOBACK.\n"
        )
    };
    let main = program("MAIN", "    OPEN OUTPUT CUSTOMERS\n    MOVE 'C01' TO CUSTOMER\n    WRITE CUSTOMER\n    CLOSE CUSTOMERS\n    OPEN INPUT CUSTOMERS\n    CALL 'EDGES'\n    CLOSE CUSTOMERS\n");
    // The statements begin in line 14; the file ends with what READ NEXT read.
    let below = program("EDGES", &format!("{statements}    DISPLAY CUSTOMER-ID\n"));
    let f = Folder::new("guide", &[("batch/MAIN.cbl", &main), ("lib/EDGES.cbl", &below)]);
    let project = "[project]\nsources = [\".\"]\n[source]\nformat = \"free\"\ndialect = \"mf\"\n";
    let sources = ["batch/MAIN.cbl", "lib/EDGES.cbl"];
    for (levels, goes_on) in [(first.clone(), false), (format!("{first}{second}"), true)] {
        f.write("cobaltite.toml", &format!("{project}{levels}"));
        let mut all = vec![f.cobaltite(&[&["run", "--project", "."], &sources[..]].concat())];
        match compile_options() {
            Ok(options) => {
                let o = f.cobaltite(&[&["compile", "--project", ".", "-o", "program"], &sources[..], &options[..]].concat());
                assert!(o.status.success(), "{}", shown(&o));
                all.push(f.output(&mut Command::new(f.0.join("program"))));
            }
            Err(why) => eprintln!("Skipped: {why}."),
        }
        // Java has the text of the message without the place.
        let java = f.java(&sources, "Main");
        let expected = if goes_on { (Some(0), "NONE BEFORE\nC01\n") } else { (Some(3), "NONE BEFORE\n") };
        assert_eq!((java.status.code(), text(&java.stdout).as_str()), expected, "{}", shown(&java));
        let in_java = format!("{} (UFI038 ", &message[message.find("not supported").unwrap()..]);
        assert_eq!((text(&java.stderr).contains(&in_java), text(&java.stderr).contains("warning: UFI038 ")), (!goes_on, goes_on), "{}", shown(&java));
        for o in all {
            let expected = if goes_on { (Some(0), "NONE BEFORE\nC01\n") } else { (Some(3), "NONE BEFORE\n") };
            assert_eq!((o.status.code(), text(&o.stdout).as_str()), expected, "{}", shown(&o));
            assert_eq!((text(&o.stderr).contains(&format!("{message} (UFI038 ")), text(&o.stderr).contains("warning: UFI038 ")), (!goes_on, goes_on), "{}", shown(&o));
        }
    }
}

/// The run-time configuration file has no statement: its points take the policy of the first program (URR047, HRRTRHRTCF1T),
/// in `run` and compiled, and nothing is executed.
#[test]
fn run_time_configuration_takes_the_policy_of_the_first_program_urr047_hrrtrhrtcf1t() {
    let main = "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nPROCEDURE DIVISION.\n    DISPLAY 'START'\n    CALL 'P'\n    STOP RUN.\n";
    let below = "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nPROCEDURE DIVISION.\n    DISPLAY 'P'\n    GOBACK.\n";
    let f = Folder::new("configuration", &[("A.cbl", main), ("sub/B.cbl", below), ("cobconfig", "set error_on_duplicate_entry_point=TRUE\n")]);
    for (first, other) in [("refuse", "unguaranteed"), ("unguaranteed", "refuse")] {
        f.levels("mf", "URR047", first, other);
        let mut ways = vec![Command::new(env!("CARGO_BIN_EXE_cobaltite"))];
        ways[0].args(["run", "--project", ".", "A.cbl", "sub/B.cbl"]);
        match compile_options() {
            Ok(options) => {
                let o = f.cobaltite(&[&["compile", "--project", ".", "A.cbl", "sub/B.cbl", "-o", "program"][..], &options[..]].concat());
                assert!(o.status.success(), "{first}: {}", shown(&o));
                ways.push(Command::new(f.0.join("program")));
            }
            Err(why) => eprintln!("Skipped: {why}."),
        }
        for mut way in ways {
            let o = f.output(way.env("COBCONFIG", f.0.join("cobconfig")));
            let errors = text(&o.stderr);
            assert!(!o.status.success() && o.stdout.is_empty() && errors.contains("(URR047 "), "{first} {way:?}: {}", shown(&o));
            assert_eq!(errors.contains("unguaranteed was asked"), first == "unguaranteed", "{first} {way:?}: {}", shown(&o));
        }
    }
}

/// Two files on pipes which write what they get to f.txt and g.txt.
#[cfg(unix)]
fn with_pipes(name: &str, [f, g]: [&str; 2], declaratives: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO \">cat >f.txt; {f}\" LINE SEQUENTIAL.\n    \
         SELECT G ASSIGN TO \">cat >g.txt; {g}\" LINE SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 FR PIC X(5).\nFD G.\n01 GR PIC X(5).\nWORKING-STORAGE SECTION.\n01 NAM PIC X(8) VALUE 'NOWHERE'.\n\
         PROCEDURE DIVISION.\n{declaratives}    {procedure}\n"
    )
}

/// `run`, compiled and Java, each in the folder without what an earlier one wrote.
#[cfg(unix)]
fn all_ways(f: &Folder, sources: &[&str], class: &str, mut each: impl FnMut(&str, Output)) {
    let clean = || ["f.txt", "g.txt", "report.txt"].iter().for_each(|n| drop(std::fs::remove_file(f.0.join(n))));
    clean();
    each("run", f.cobaltite(&[&["run", "--project", "."], sources].concat()));
    match compile_options() {
        Ok(options) => {
            let o = f.cobaltite(&[&["compile", "--project", ".", "-o", "program"], sources, &options[..]].concat());
            assert!(o.status.success(), "{}", shown(&o));
            clean();
            each("compiled", f.output(&mut Command::new(f.0.join("program"))));
        }
        Err(why) => eprintln!("Skipped: {why}."),
    }
    clean();
    each("java", f.java(sources, class));
}

/// UFI020 of a pipe which no CLOSE ended: STOP RUN (HRLHLHPDFC06) and CANCEL (HRLHLHPDF805) execute an implicit CLOSE for it and no
/// USE procedure. The end of the run is refused as CLOSE is, in the main program and in a called one; after an error the run ends
/// with the error, and the refusal is told before it.
#[cfg(unix)]
#[test]
fn a_pipe_left_open_ufi020_hrlhlhpdfc06_hrlhlhpdf805() {
    let write = "OPEN OUTPUT F WRITE FR FROM 'PIPED'";
    let both = format!("{write} OPEN OUTPUT G WRITE GR FROM 'OTHER'");
    let declared = "DECLARATIVES.\nE SECTION.\n    USE AFTER ERROR PROCEDURE ON F.\nE1.\n    DISPLAY 'NOT HERE'.\nEND DECLARATIVES.\nM SECTION.\nM1.\n";
    let fails = ["exit 3", "exit 4"];
    let main = |procedure: &str| with_pipes("M", fails, "", procedure);
    let below = |procedure: &str| with_pipes("P", fails, "", procedure);
    let none = || below("GOBACK.");
    let calls = |after: &str| main(&format!("CALL 'P' DISPLAY 'BACK' {after}"));
    // The programs; what they show where the exit code is refused and where it is accepted, with the exit code there; the refusals;
    // and whether the run ends with another error.
    let cases: Vec<(&str, String, String, &str, &str, i32, &[u32], bool)> = vec![
        ("stop-run", main(&format!("{write} STOP RUN.")), none(), "", "", 0, &[3], false),
        ("stop-run-code", main(&format!("{write} MOVE 5 TO RETURN-CODE STOP RUN.")), none(), "", "", 5, &[3], false),
        ("goback", main(&format!("{write} GOBACK.")), none(), "", "", 0, &[3], false),
        ("declarative", with_pipes("M", fails, declared, &format!("{write} STOP RUN.")), none(), "", "", 0, &[3], false),
        ("called-stop-run", calls("STOP RUN."), below(&format!("{write} STOP RUN.")), "", "", 0, &[3], false),
        ("called-goback", calls("GOBACK."), below(&format!("{write} GOBACK.")), "BACK\n", "BACK\n", 0, &[3], false),
        ("cancel", calls("CANCEL 'P' DISPLAY 'CANCELED' GOBACK."), below(&format!("{write} GOBACK.")), "BACK\n", "BACK\nCANCELED\n", 0, &[3], false),
        ("two", main(&format!("{both} STOP RUN.")), none(), "", "", 0, &[3, 4], false),
        ("two-canceled", calls("CANCEL 'P' DISPLAY 'CANCELED' GOBACK."), below(&format!("{both} GOBACK.")), "BACK\n", "BACK\nCANCELED\n", 0, &[3, 4], false),
        ("error", main(&format!("{write} CALL NAM STOP RUN.")), none(), "", "", 3, &[3], true),
        ("called-error", calls("STOP RUN."), below(&format!("{write} CALL NAM GOBACK.")), "", "", 3, &[3], true),
        ("no-failure", with_pipes("M", ["exit 0", "exit 0"], "", &format!("{both} STOP RUN.")), none(), "", "", 0, &[], false),
    ];
    for (name, first, second, stops, goes_on, code, exits, is_error) in cases {
        let f = Folder::new(&format!("left-{name}"), &[("A.cbl", &first), ("sub/B.cbl", &second), UNIX]);
        for level in ["refuse", "measured", "unguaranteed"] {
            f.levels("mf\"\nrules = [\"unix.toml\"]\nencoding = \"UTF-8", "UFI020", level, level);
            all_ways(&f, &["A.cbl", "sub/B.cbl"], "M", |way, o| {
                let (at, errors) = (format!("{name}, {level}, {way}: {}", shown(&o)), text(&o.stderr));
                let accepts = level == "unguaranteed" || exits.is_empty();
                assert_eq!((o.status.code(), text(&o.stdout).as_str()), match (accepts, is_error) {
                    // The error is a run-time error, and the exit code of the pipe is not (emrunt 4.2.6).
                    (_, true) => (Some(255), ""),
                    (true, _) => (Some(code), goes_on),
                    _ => (Some(3), stops),
                }, "{at}");
                assert_eq!(std::fs::read_to_string(f.0.join("f.txt")).unwrap(), "PIPED\n", "{at}");
                let refusals: Vec<&str> = errors.lines().filter(|l| l.contains("(UFI020 unspecified.files.pipe-exit-status")).collect();
                assert_eq!(refusals.len(), if accepts { 0 } else { exits.len() }, "{at}");
                for exit in exits.iter().filter(|_| !accepts) {
                    let (file, to) = if *exit == 3 { ("F", "f") } else { ("G", "g") };
                    let told = format!("not supported: closing the file {file}, whose command cat >{to}.txt; exit {exit}, which has done its work and does it again when the program is run again, ended with the exit code {exit} (UFI020 ");
                    assert_eq!(refusals.iter().filter(|l| l.starts_with(&told)).count(), 1, "{at}");
                }
                assert_eq!(errors.contains("warning: UFI020 "), accepts && !exits.is_empty(), "{at}");
                // The error is what the run ends with: after the refusal.
                let last = errors.lines().rfind(|l| !l.is_empty()).unwrap_or_default();
                assert_eq!(errors.contains("NOWHERE"), is_error, "{at}");
                if is_error && !accepts {
                    assert!(errors.find("(UFI020 ") < errors.find("NOWHERE") && !last.contains("(UFI020 "), "{at}");
                }
            });
        }
    }
}

/// A pipe left open (UFI020, HRLHLHPDFC06) and the text of a DISPLAY WITH NO ADVANCING for the file of OUTDD which no other one ended (UDI079,
/// HRCDRHCDIR4Z): both are told, the text first, at STOP RUN and before an error, which comes last.
#[cfg(unix)]
#[test]
fn a_pipe_left_open_and_lost_text_ufi020_udi079_hrlhlhpdfc06_hrcdrhcdir4z() {
    let lost = "not supported: the end of the run after a DISPLAY WITH NO ADVANCING to the file list of OUTDD (HRCDRHCDIR4Z), whose text \"two\" is not written (UDI079 ";
    let refusal = |file: &str, to: &str, exit: u32| format!("not supported: closing the file {file}, whose command cat >{to}.txt; exit {exit}, which has done its work");
    let one = "OPEN OUTPUT F WRITE FR FROM 'PIPED'";
    let two = format!("{one} OPEN OUTPUT G WRITE GR FROM 'OTHER'");
    let shown = "DISPLAY 'one' DISPLAY 'two' WITH NO ADVANCING";
    let cases = [
        ("stop-run", format!("{one} {shown} STOP RUN."), vec![refusal("F", "f", 3)], false),
        ("two", format!("{two} {shown} STOP RUN."), vec![refusal("F", "f", 3), refusal("G", "g", 4)], false),
        ("error", format!("{one} {shown} CALL NAM STOP RUN."), vec![refusal("F", "f", 3)], true),
    ];
    for (name, procedure, refusals, is_error) in cases {
        let source = format!("$SET OUTDD\"list\"\n{}", with_pipes("M", ["exit 3", "exit 4"], "", &procedure));
        let f = Folder::new(&format!("left-lost-{name}"), &[("A.cbl", &source), UNIX]);
        f.levels("mf\"\nrules = [\"unix.toml\"]\nencoding = \"UTF-8", "UFI020", "refuse", "refuse");
        all_ways(&f, &["A.cbl"], "M", |way, o| {
            let (at, errors) = (format!("{name}, {way}: {}", self::shown(&o)), text(&o.stderr));
            assert_eq!((o.status.code(), text(&o.stdout).as_str()), (Some(if is_error { 255 } else { 3 }), ""), "{at}");
            assert_eq!(std::fs::read_to_string(f.0.join("list")).unwrap(), "one\n", "{at}");
            // The next way writes behind what is there.
            std::fs::remove_file(f.0.join("list")).unwrap();
            let lines: Vec<&str> = errors.lines().filter(|l| ["(UDI079 ", "(UFI020 ", "NOWHERE"].iter().any(|t| l.contains(t))).collect();
            assert_eq!(lines.len(), 1 + refusals.len() + usize::from(is_error), "{at}");
            assert!(lines[0].contains(lost), "{at}");
            for refusal in &refusals {
                assert_eq!(lines[1..].iter().filter(|l| l.starts_with(refusal.as_str())).count(), 1, "{at}");
            }
            assert_eq!(lines[lines.len() - 1].contains("NOWHERE"), is_error, "{at}");
        });
    }
}

/// The policy of a pipe left open is that of the program whose OPEN started the command: of the program of `sub`, for a file of its
/// own and for an EXTERNAL one to which A.cbl wrote after it (HRLHLHPDFC06).
#[cfg(unix)]
#[test]
fn the_policy_of_a_pipe_left_open_ufi020_hrlhlhpdfc06() {
    let program = |name: &str, external: &str, procedure: &str| with_pipes(name, ["exit 3", "exit 0"], "", &format!("{procedure} GOBACK.")).replace("FD F.", &format!("FD F{external}."));
    let own = (program("M", "", "CALL 'P'"), program("P", "", "OPEN OUTPUT F WRITE FR FROM 'PIPED'"));
    let external = (program("M", " IS EXTERNAL", "CALL 'P' WRITE FR FROM 'PIPED'"), program("P", " IS EXTERNAL", "OPEN OUTPUT F"));
    for (name, (first, below)) in [("ufi020-left-own", own), ("ufi020-left-external", external)] {
        let files = [("A.cbl", first.as_str()), ("sub/B.cbl", below.as_str()), UNIX];
        let dialect = "mf\"\nrules = [\"unix.toml\"]\nencoding = \"UTF-8";
        decided_below(name, dialect, "UFI020", "unguaranteed", true, Compiled::Same, &files);
        decided_below_in_java(name, dialect, "UFI020", "unguaranteed", true, &files);
    }
}

/// The example of the user guide on a pipe left open (docs/using/input/README.md, the same in the three languages; HRLHLHPDFC06): the
/// run stops with the message it quotes, and goes on with what it advises.
#[cfg(unix)]
#[test]
fn example_of_the_guide_on_a_pipe_left_open_ufi020_hrlhlhpdfc06() {
    let pages = [include_str!("../../../docs/using/input/README.md"), include_str!("../../../docs/zh/using/input/README.md"), include_str!("../../../docs/ja/using/input/README.md")].map(|page| {
        let page = page.replace('\r', "");
        let part = page.split_once("<a id=\"a-pipe-left-open-whose-command-fails\"></a>\n## ").expect("the section").1;
        let part = part.split("\n## ").next().unwrap().to_string();
        let block = part.split("```").nth(1).unwrap().split_once('\n').unwrap().1.to_string();
        let quoted = |what: &str| part.split('`').find(|t| t.starts_with(what)).expect(what).to_string();
        (block, quoted("\">"), quoted("not supported: "), quoted("--unspecified "))
    });
    assert_eq!((&pages[0], &pages[0]), (&pages[1], &pages[2]));
    let (statements, name, message, advice) = &pages[0];
    let source = format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. M.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT REPORT-FILE ASSIGN TO {name} LINE SEQUENTIAL.\nDATA DIVISION.\nFILE SECTION.\nFD REPORT-FILE.\n01 REPORT-LINE PIC X(5).\nPROCEDURE DIVISION.\n    MOVE 5 TO RETURN-CODE\n{statements}"
    );
    let f = Folder::new("guide-left", &[("A.cbl", &source), UNIX]);
    let (code, level) = advice.strip_prefix("--unspecified ").unwrap().split_once('=').unwrap();
    for (level, accepts) in [("refuse", false), (level, true)] {
        f.levels("mf\"\nrules = [\"unix.toml\"]\nencoding = \"UTF-8", code, level, level);
        all_ways(&f, &["A.cbl"], "M", |way, o| {
            let (at, errors) = (format!("{level}, {way}: {}", shown(&o)), text(&o.stderr));
            assert_eq!((o.status.code(), std::fs::read_to_string(f.0.join("report.txt")).unwrap().as_str()), (Some(if accepts { 5 } else { 3 }), "TOTAL\n"), "{at}");
            assert_eq!((errors.contains(&format!("{message} ({code} ")), errors.contains(&format!("warning: {code} "))), (!accepts, accepts), "{at}");
        });
    }
}

/// A project of one program of Micro Focus with this policy.
fn with_policy(name: &str, source: &str, policy: &str) -> Folder {
    let toml = format!("[project]\nsources = [\".\"]\n[source]\nformat = \"free\"\ndialect = \"mf\"\n[unspecified]\n{policy}\n");
    Folder::new(name, &[("M.cbl", source), ("cobaltite.toml", &toml)])
}

/// What `check --for run,compile` tells of the points `codes`: the severity, the line and whether a way refuses the program, by code.
fn told_by_check(f: &Folder, codes: &[&str]) -> Vec<(String, String, u64, bool)> {
    let o = f.cobaltite(&["check", "--project", ".", "--json", "--for", "run,compile", "M.cbl"]);
    let all: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", shown(&o)));
    let of = |code: &&str| all["diagnostics"].as_array().unwrap().iter().filter(|d| d["text"].as_str().unwrap().contains(*code)).map(|d| (code.to_string(), d["severity"].as_str().unwrap().to_string(), d["position"]["line"].as_u64().unwrap_or(0), !d["refused_by"].is_null())).collect::<Vec<_>>();
    codes.iter().flat_map(of).collect()
}

/// CALLS-1397 and PRT-051: REDEFINES in LINKAGE behind another record (UDT074, HRLHLHPDF40K), whose object gets another address (HRLHLHPDFC03):
/// refused by default with the name of the record between, and accepted by the default of the project with one warning in each way. UCA078 is
/// not asked, as one of the two is a parameter.
#[test]
fn redefines_past_a_record_with_an_address_udt074_hrlhlhpdf40k() {
    let source = "identification division.\nprogram-id. M.\ndata division.\nworking-storage section.\n01 x1 pic x value \"q\".\n01 x2 pic x(4) value \"1234\".\nprocedure division.\ncall \"S\" using x1 x2 display x2 goback.\nend program M.\nidentification division.\nprogram-id. S.\ndata division.\nworking-storage section.\n01 w pic 9(4) value 5678.\nlinkage section.\n01 a pic x(4).\n01 m1 pic x.\n01 b redefines a pic 9(4).\nprocedure division using m1 a.\ndisplay b set address of a to address of w display b goback.\nend program S.\n";
    let f = with_policy("past-a-record", source, "default = \"refuse\"");
    let refused = f.cobaltite(&["run", "--project", ".", "M.cbl"]);
    assert!(!refused.status.success() && refused.stdout.is_empty() && text(&refused.stderr).contains("the record M1 of the LINKAGE SECTION is between the two"), "{}", shown(&refused));
    let points = told_by_check(&f, &["UDT074", "UCA078"]);
    assert!(points.len() == 1 && points[0].0 == "UDT074" && points[0].3, "{points:?}");
    let f = with_policy("past-a-record-accepted", source, "default = \"unguaranteed\"");
    let points = told_by_check(&f, &["UDT074", "UCA078"]);
    assert!(points.len() == 1 && points[0].0 == "UDT074" && points[0].1 == "warning" && !points[0].3, "{points:?}");
    let warned = |o: &Output| ["UDT074", "UCA078"].map(|code| text(&o.stderr).matches(&format!("warning: {code} ")).count());
    let shows = "1234\n5678\n1234\n";
    let ran = f.cobaltite(&["run", "--project", ".", "M.cbl"]);
    assert_eq!((ran.status.code(), text(&ran.stdout).as_str(), warned(&ran)), (Some(0), shows, [1, 0]), "{}", shown(&ran));
    match compile_options() {
        Ok(options) => {
            let made = f.cobaltite(&[&["compile", "--project", ".", "-o", "program", "M.cbl"], &options[..]].concat());
            assert!(made.status.success() && warned(&made) == [1, 0], "{}", shown(&made));
            let ran = f.output(&mut Command::new(f.0.join("program")));
            assert_eq!((ran.status.code(), text(&ran.stdout).as_str(), warned(&ran)), (Some(0), shows, [0, 0]), "{}", shown(&ran));
        }
        Err(why) => eprintln!("Skipped: {why}."),
    }
    let made = f.cobaltite(&["java", "--project", ".", "-o", "told", "M.cbl"]);
    assert!(made.status.success() && warned(&made) == [1, 0], "{}", shown(&made));
    let java = f.java(&["M.cbl"], "M");
    assert_eq!((java.status.code(), text(&java.stdout).as_str()), (Some(0), shows), "{}", shown(&java));
}

/// PRT-052: CASE with `unguaranteed` as the default of a project and UCA082 at `refuse`: the constant "sub" names PROGRAM-ID sub, which runs and
/// shows 1234, 5678, 1234; UDT074 is the one warning, and no UCA082 is asked at either level nor at the CALL. Java translates and runs the same.
#[test]
fn letters_of_a_name_in_a_constant_beside_another_point_uca082_udt074() {
    let source = r#"$set case
identification division.
program-id. M.
data division.
working-storage section.
78 pn value "sub".
01 x1 pic x value "q".
01 x2 pic x(4) value "1234".
procedure division.
call pn using x1 x2 on exception display "none" end-call
display x2
stop run.
end program M.
identification division.
program-id. sub.
data division.
working-storage section.
01 w pic 9(4) value 5678.
linkage section.
01 a pic x(4).
01 m1 pic x.
01 b redefines a pic 9(4).
procedure division using m1 a.
display b
set address of a to address of w
display b
exit program.
end program sub.
"#;
    let shows = "1234\n5678\n1234\n";
    let warned = |o: &Output| ["UDT074", "UCA082"].map(|code| text(&o.stderr).matches(&format!("warning: {code} ")).count());
    for policy in ["default = \"unguaranteed\"\nrules = { UCA082 = \"refuse\" }", "default = \"unguaranteed\""] {
        let f = with_policy(&format!("letters-{}", if policy.contains("rules") { "refused" } else { "accepted" }), source, policy);
        let ran = f.cobaltite(&["run", "--project", ".", "M.cbl"]);
        assert_eq!((ran.status.code(), text(&ran.stdout).as_str(), warned(&ran)), (Some(0), shows, [1, 0]), "{policy}: {}", shown(&ran));
        let o = f.cobaltite(&["check", "--project", ".", "--json", "--for", "run,compile", "M.cbl"]);
        let all: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}", shown(&o)));
        let of = |has: &dyn Fn(&serde_json::Value) -> bool| all["diagnostics"].as_array().unwrap().iter().filter(|d| has(d)).map(|d| d["severity"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        assert_eq!(of(&|d| d["text"].as_str().unwrap().contains("UDT074")), ["warning"], "{policy}: {all}");
        assert!(of(&|d| d["id"] == "run.program.letters").is_empty(), "{policy}: {all}");
        match compile_options() {
            Ok(options) => {
                let made = f.cobaltite(&[&["compile", "--project", ".", "-o", "program", "M.cbl"], &options[..]].concat());
                assert!(made.status.success(), "{policy}: {}", shown(&made));
                let ran = f.output(&mut Command::new(f.0.join("program")));
                assert_eq!((ran.status.code(), text(&ran.stdout).as_str()), (Some(0), shows), "{policy}: {}", shown(&ran));
                assert_eq!([0, 1].map(|i| warned(&made)[i] + warned(&ran)[i]), [1, 0], "{policy}: {}\n{}", shown(&made), shown(&ran));
            }
            Err(why) => eprintln!("Skipped: {why}."),
        }
        let java = f.java(&["M.cbl"], "M");
        assert_eq!((java.status.code(), text(&java.stdout).as_str()), (Some(0), shows), "{policy}: {}", shown(&java));
    }
}

/// PRT-053: a policy can name each new point at `refuse` and `unguaranteed` (docs/unspecified-behaviour.md, "Configuration").
#[test]
fn points_which_a_project_can_name() {
    let source = "identification division.\nprogram-id. M.\nprocedure division.\ndisplay \"ran\"\nstop run.\n";
    for code in ["UCA082", "USQ140", "USQ141", "USC051", "USC052"] {
        for level in ["refuse", "unguaranteed"] {
            let ran = with_policy(&format!("names-{code}-{level}"), source, &format!("rules = {{ {code} = \"{level}\" }}")).cobaltite(&["run", "--project", ".", "M.cbl"]);
            assert_eq!((ran.status.code(), text(&ran.stdout).as_str()), (Some(0), "ran\n"), "{code} {level}: {}", shown(&ran));
        }
    }
}

/// JNU-127: a program at 3.0 and one at 4.0 in one project (GUID-EA039140 of Visual COBOL 3.0 and 4.0): each writes what its own release writes where SUPPRESS
/// leaves nothing, and their EXTERNAL records AS "rec" and AS "REC" are two by both (HRLHLHCLANU005).
#[test]
fn json_of_two_releases_and_external_records_guid_ea039140_hrlhlhclanu005() {
    let program = |name: &str, record: &str, first: &str, last: &str| format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 R PIC X(3) EXTERNAL AS \"{record}\".\n01 G.\n   05 A PIC X(3) VALUE SPACES.\n01 T PIC X(60).\n01 N PIC 99.\nPROCEDURE DIVISION.\n{first}JSON GENERATE T FROM G COUNT IN N SUPPRESS A WHEN SPACES\nDISPLAY T(1:N) \" \" N\n{last}GOBACK.\n");
    let settings = "[project]\nsources = [\".\"]\n[source]\nformat = \"free\"\ndialect = \"mf\"\nsyntax = \"MF:VC-3.0\"\nrules = [\"MF\"]\n[[override]]\nfiles = \"sub/**\"\nsyntax = \"MF:VC-4.0\"\n";
    let main = program("M", "rec", "MOVE \"abc\" TO R\nCALL \"S\"\n", "DISPLAY R\n");
    let called = program("S", "REC", "MOVE \"xyz\" TO R\n", "");
    let f = Folder::new("two-releases", &[("M.cbl", &main), ("sub/S.cbl", &called), ("cobaltite.toml", settings)]);
    let sources = ["M.cbl", "sub/S.cbl"];
    let mut all = vec![f.cobaltite(&[&["run", "--project", "."], &sources[..]].concat())];
    match compile_options() {
        Ok(options) => {
            let made = f.cobaltite(&[&["compile", "--project", ".", "-o", "program"], &sources[..], &options[..]].concat());
            assert!(made.status.success(), "{}", shown(&made));
            all.push(f.output(&mut Command::new(f.0.join("program"))));
        }
        Err(why) => eprintln!("Skipped: {why}."),
    }
    all.push(f.java(&sources, "M"));
    for o in &all {
        assert_eq!((o.status.code(), text(&o.stdout).as_str()), (Some(0), "{\"G\":{}} 08\n{\"G\":null} 10\nabc\n"), "{}", shown(o));
    }
}

/// `USQ030` is retired: a page settles the cut of a name of Method 4 (Pro*C/C++ Programmer's Guide 19, 15.3.8; Pro*COBOL Programmer's
/// Guide 10.2, 11-9). A project file or `--unspecified` which still sets it or its old long name stops before the run.
#[test]
fn retired_usq030_setting_is_refused() {
    let source = "identification division.\nprogram-id. M.\nprocedure division.\ndisplay \"ran\"\nstop run.\n";
    for code in ["USQ030", "unspecified.sql.describe-name-too-long"] {
        let why = format!("{code} is no longer a point, so remove this setting: a page settles it:");
        let f = with_policy("retired-usq030", source, &format!("rules = {{ \"{code}\" = \"unguaranteed\" }}"));
        let ran = f.cobaltite(&["run", "--project", ".", "M.cbl"]);
        assert!(!ran.status.success() && ran.stdout.is_empty() && text(&ran.stderr).contains(&why), "{}", shown(&ran));
        let f = with_policy("retired-usq030-flag", source, "");
        let o = f.cobaltite(&["run", "--project", ".", "--unspecified", &format!("{code}=unguaranteed"), "M.cbl"]);
        assert!(!o.status.success() && o.stdout.is_empty() && text(&o.stderr).contains(&why), "{}", shown(&o));
    }
}

/// USQ085 is settled by the pages (SELECT INTO, ahi1742952516498 of Visual COBOL 11.0/12.0; HRDBRHESQL0T; Host Arrays,
/// lld1742952467952): SELECT INTO host tables of OpenESQL with more rows than the elements it is for, so a setting which still
/// names it or its old long name is refused when the policy is read, in a project file and on the command line.
#[test]
fn retired_usq085_setting_is_refused() {
    let source = "identification division.\nprogram-id. M.\nprocedure division.\ndisplay \"ran\"\nstop run.\n";
    for code in ["USQ085", "unspecified.sql.openesql-select-into-tables-more-rows"] {
        let why = format!("{code} is no longer a point, so remove this setting: a page settles it:");
        let f = with_policy("retired-usq085", source, &format!("rules = {{ \"{code}\" = \"unguaranteed\" }}"));
        let ran = f.cobaltite(&["run", "--project", ".", "M.cbl"]);
        assert!(!ran.status.success() && ran.stdout.is_empty() && text(&ran.stderr).contains(&why), "{}", shown(&ran));
        let f = with_policy("retired-usq085-flag", source, "");
        let o = f.cobaltite(&["run", "--project", ".", "--unspecified", &format!("{code}=unguaranteed"), "M.cbl"]);
        assert!(!o.status.success() && o.stdout.is_empty() && text(&o.stderr).contains(&why), "{}", shown(&o));
    }
}
