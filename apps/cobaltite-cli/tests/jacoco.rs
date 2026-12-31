//! `cobaltite coverage jacoco --record`: what the report of JaCoCo tells of a run in Java together with the record of the Java runtime
//! (design/coverage.md). The programs of all tests are compared with `run --coverage` in tests/three_ways.rs
//! (`coverage_of_java_is_that_of_run`); here are the kinds of run, of classes and of messages. They need `jacocoagent.jar` and `jacococli.jar` in
//! `JACOCO_LIB` or `~/jacoco/lib`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

fn jacoco() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
    let lib = std::env::var_os("JACOCO_LIB").map(PathBuf::from).or_else(|| home.map(|h| Path::new(&h).join("jacoco/lib")))?;
    (lib.join("jacocoagent.jar").is_file() && lib.join("jacococli.jar").is_file()).then_some(lib)
}

/// A folder with a program, its classes and what its runs leave.
struct Kit {
    folder: PathBuf,
    lib: PathBuf,
    /// The sources, as they are given to each command.
    sources: Vec<String>,
    dialect: &'static str,
}

impl Drop for Kit {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

impl Kit {
    /// None, with a word, where JaCoCo is not there. `files`: copybooks and other files.
    fn new(test: &str, sources: &[(&str, &str)], files: &[(&str, &str)]) -> Option<Kit> {
        Kit::of("IBM", test, sources, files)
    }

    fn of(dialect: &'static str, test: &str, sources: &[(&str, &str)], files: &[(&str, &str)]) -> Option<Kit> {
        let Some(lib) = jacoco() else {
            eprintln!("Skipped: jacocoagent.jar and jacococli.jar are not in JACOCO_LIB or ~/jacoco/lib.");
            return None;
        };
        let folder = std::env::temp_dir().join(format!("cobaltite-jacoco-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        sources.iter().chain(files).for_each(|(name, text)| std::fs::write(folder.join(name), text).unwrap());
        let kit = Kit { folder, lib, sources: sources.iter().map(|(name, _)| name.to_string()).collect(), dialect };
        kit.translate(true);
        Some(kit)
    }

    fn command(&self, name: &[&str], sources: &[String]) -> Output {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.current_dir(&self.folder).args(name).args(["--free-format", "--dialect", self.dialect, "--preprocess", "-I", "."]).args(sources);
        c.output().unwrap()
    }

    fn done(&self, name: &[&str]) -> Output {
        let out = self.command(name, &self.sources);
        assert!(out.status.success(), "{name:?}: {}", String::from_utf8_lossy(&out.stderr));
        out
    }

    fn translate(&self, with_classes: bool) {
        self.done(if with_classes { &["java", "--classes", "-o", "classes"] } else { &["java", "-o", "classes"] });
    }

    /// A run of a class with the agent, whose further options are `agent`, and these options of the JVM.
    fn java(&self, class: &str, agent: &str, options: &[&str]) -> Output {
        self.java_command(class, agent, options).output().unwrap()
    }

    fn java_command(&self, class: &str, agent: &str, options: &[&str]) -> Command {
        let mut java = Command::new("java");
        java.current_dir(&self.folder).arg("-XX:-UsePerfData").arg(format!("-javaagent:{}=destfile=j.exec{agent}", self.lib.join("jacocoagent.jar").display()));
        java.args(options).args(["-cp", "classes", class]);
        java
    }

    /// The report of what ran so far.
    fn report(&self) {
        let report = Command::new("java").arg("-XX:-UsePerfData").current_dir(&self.folder).arg("-jar").arg(self.lib.join("jacococli.jar")).args(["report", "j.exec", "--classfiles", "classes", "--xml", "j.xml"]).output().unwrap();
        assert!(report.status.success(), "{}", String::from_utf8_lossy(&report.stderr));
    }

    /// What `coverage jacoco` tells of these sources, and what it says of the rest. The file is made anew.
    fn told(&self, record: Option<&str>, sources: &[String]) -> (Value, String) {
        self.report();
        let _ = std::fs::remove_file(self.folder.join("java.json"));
        let mut args = vec!["coverage", "jacoco", "j.xml", "classes", "-o", "java.json"];
        args.extend(record.into_iter().flat_map(|r| ["--record", r]));
        let out = self.command(&args, sources);
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(0), "{said}");
        (self.json("java.json"), said)
    }

    fn json(&self, name: &str) -> Value {
        serde_json::from_str(&std::fs::read_to_string(self.folder.join(name)).unwrap()).unwrap()
    }

    /// One run in Java with a record, what is told of it, and what `run --coverage` counts.
    fn once(&self, class: &str) -> (Told, String, Told) {
        self.java(class, "", &[RECORD]);
        let (told, said) = self.told(Some("r.txt"), &self.sources);
        self.command(&["run", "--coverage=run.json"], &self.sources);
        let (told, counted) = (Told::of(&told), Told::of(&self.json("run.json")));
        told.agrees_with(&counted);
        (told, said, counted)
    }
}

const RECORD: &str = "-Dcobaltite.record=r.txt";

/// Each statement, edge, section and paragraph of which something is told: whether it was executed. A statement has its line and column after its id.
struct Told(BTreeMap<String, bool>);

impl Told {
    fn of(v: &Value) -> Told {
        let mut out = BTreeMap::new();
        for p in v["programs"].as_array().unwrap() {
            for kind in ["procedures", "statements", "branches"] {
                for e in p[kind].as_array().unwrap() {
                    let word = |k: &str| e[k].as_str().unwrap_or_default().to_string();
                    let at = format!("{}:{}", e["position"]["line"], e["position"]["column"]);
                    out.insert(format!("{}{} {} {at}", word("id"), word("statement"), word("case")), e["count"] != 0);
                }
            }
        }
        Told(out)
    }

    fn agrees_with(&self, counted: &Told) {
        for (what, is) in &self.0 {
            assert_eq!(counted.0.get(what), Some(is), "{what}");
        }
    }

    /// Of the first one whose text begins so; none if it is not known.
    fn get(&self, start: &str) -> Option<bool> {
        self.0.iter().find(|(k, _)| k.starts_with(start)).map(|(_, is)| *is)
    }

    /// Whether nothing is told as not executed.
    fn has_no_zero(&self) -> bool {
        self.0.values().all(|is| *is)
    }
}

fn program(name: &str, data: &str, procedure: &str) -> String {
    format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC 9(5) VALUE 0.\n01 T.\n 02 X PIC 9 OCCURS 3 VALUE 1.\n{data}PROCEDURE DIVISION.\n{procedure}END PROGRAM {name}.\n")
}

/// A program which ends in its second PERFORM, with a paragraph which is never executed.
fn ends(last: &str) -> String {
    program("ends", "", &format!("MAIN-P.\n    PERFORM SAVES.\n    PERFORM LEAVES.\n    DISPLAY 'never'.\nSAVES.\n    DISPLAY 'saved'.\nLEAVES.\n    DISPLAY 'bye'.\n    {last}.\nUNUSED.\n    DISPLAY 'unused'.\n"))
}

/// The state of the parts of [`ends`]: the PERFORM in which it ends, the DISPLAY behind it, and the paragraph which is never executed.
fn parts(t: &Told) -> [Option<bool>; 3] {
    [t.get("statement:ENDS//MAIN-P#2"), t.get("statement:ENDS//MAIN-P#3"), t.get("paragraph:ENDS//UNUSED")]
}

const WHOLE: [Option<bool>; 3] = [Some(true), None, Some(false)];
const NOT_KNOWN: [Option<bool>; 3] = [None, None, None];

/// COV-063: the example of the guide, in each language: its commands, and what they say with the record and without it.
#[test]
fn the_example_of_the_guide() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    for page in ["execution/coverage.md", "zh/execution/coverage.md", "ja/execution/coverage.md"] {
        let text = std::fs::read_to_string(docs.join(page)).unwrap().replace("\r\n", "\n");
        let part = text.split_once("PROGRAM-ID. ends.").unwrap_or_else(|| panic!("{page}")).1;
        let program = format!("IDENTIFICATION DIVISION.\nPROGRAM-ID. ends.{}", part.split_once("```").unwrap().0);
        let commands = part.split_once("```sh\n").unwrap().1.split_once("```").unwrap().0;
        let messages: Vec<&str> = part.split("```text\n").skip(1).map(|m| m.split_once("```").unwrap().0).collect();
        let Some(lib) = jacoco() else { return eprintln!("Skipped: JaCoCo is not there.") };
        let folder = std::env::temp_dir().join(format!("cobaltite-jacoco-guide-{}-{}", page.replace('/', "-"), std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("ends.cbl"), program).unwrap();
        for jar in ["jacocoagent.jar", "jacococli.jar"] {
            std::fs::copy(lib.join(jar), folder.join(jar)).unwrap();
        }
        let run = |line: &str| {
            let mut words = line.split(' ');
            let name = match words.next().unwrap() {
                "cobaltite" => env!("CARGO_BIN_EXE_cobaltite"),
                name => name,
            };
            let out = Command::new(name).args(words).current_dir(&folder).output().unwrap();
            assert!(out.status.success(), "{page}: {line}: {}", String::from_utf8_lossy(&out.stderr));
            String::from_utf8_lossy(&out.stderr).into_owned()
        };
        let lines: Vec<&str> = commands.lines().collect();
        let said: Vec<String> = lines.iter().map(|l| run(l)).collect();
        assert_eq!(said.last().unwrap(), messages[0], "{page}");
        let read = |name: &str| Told::of(&serde_json::from_str(&std::fs::read_to_string(folder.join(name)).unwrap()).unwrap());
        let told = |t: &Told| ["statement:ENDS//MAIN#1", "statement:ENDS//MAIN#2", "statement:ENDS//MAIN#3", "paragraph:ENDS//UNUSED", "statement:ENDS//UNUSED#1"].map(|s| t.get(s));
        assert_eq!(told(&read("ends.json")), [Some(true), Some(true), None, Some(false), Some(false)], "{page}");
        run("cobaltite run --free-format --coverage=run.json ends.cbl");
        assert_eq!(told(&read("run.json")), [Some(true), Some(true), Some(false), Some(false), Some(false)], "{page}");
        std::fs::remove_file(folder.join("ends.json")).unwrap();
        assert_eq!(run(&lines.last().unwrap().replace(" --record ends.record", "")), messages[1], "{page}");
        assert_eq!(told(&read("ends.json")), [Some(true), None, None, None, None], "{page}");
        std::fs::remove_dir_all(&folder).unwrap();
    }
}

/// COV-030, COV-031, COV-032, COV-108: what leaves a performed paragraph. The PERFORM and the CALL around it are executed, and so is what is behind
/// a CALL which came back. A called program whose source is not given leaves them too.
#[test]
fn what_leaves_a_paragraph() {
    for last in ["STOP RUN", "GOBACK", "MOVE X(K + 8) TO K"] {
        let Some(kit) = Kit::new("leaves", &[("ends.cbl", &ends(last))], &[]) else { return };
        let (told, said, _) = kit.once("Ends");
        assert_eq!(parts(&told), WHOLE, "{last}: {said}");
        assert_eq!(told.get("paragraph:ENDS//MAIN-P"), Some(true), "{last}");
        assert!(said.contains("An exception left their paragraph."), "{last}: {said}");
    }
    let caller = program("ends", "", "MAIN-P.\n    IF K = 0 PERFORM CALLS ELSE DISPLAY 'else' END-IF.\n    DISPLAY 'behind'.\n    GOBACK.\nCALLS.\n    CALL 'LEFT'.\n    DISPLAY 'back'.\nUNUSED.\n    DISPLAY 'unused'.\n");
    for (last, is_back) in [("EXIT PROGRAM", true), ("STOP RUN", false)] {
        let called = program("left", "", &format!("MAIN-P.\n    PERFORM LEAVES.\n    DISPLAY 'never'.\nLEAVES.\n    {last}.\nUNUSED.\n    DISPLAY 'unused'.\n"));
        let Some(kit) = Kit::new("called", &[("ends.cbl", &caller), ("left.cbl", &called)], &[]) else { return };
        let (told, _, _) = kit.once("Ends");
        assert_eq!(told.get("statement:ENDS//CALLS#1"), Some(true), "{last}");
        assert_eq!(told.get("statement:ENDS//CALLS#2"), is_back.then_some(true), "{last}");
        assert_eq!((told.get("statement:ENDS//MAIN-P#2"), told.get("statement:ENDS//MAIN-P#1 true")), (Some(true), Some(true)), "{last}");
        assert_eq!((told.get("statement:LEFT//MAIN-P#1"), told.get("paragraph:LEFT//UNUSED")), (Some(true), Some(false)), "{last}");
        let (told, _) = kit.told(Some("r.txt"), &kit.sources[..1]);
        assert_eq!(Told::of(&told).get("statement:ENDS//MAIN-P#2"), Some(true), "{last}: without the source of the called program");
    }
    // [MF] PERFORM-TYPE: the outer PERFORM comes back at the end of C, within the inner one.
    let osvs = "$SET PERFORM-TYPE\"OSVS\"\nIDENTIFICATION DIVISION.\nPROGRAM-ID. ends.\nPROCEDURE DIVISION.\nMAIN-P.\n    PERFORM A THRU C.\n    DISPLAY 'end'.\n    STOP RUN.\nA.\n    PERFORM B THRU D.\n    DISPLAY 'never'.\nB.\n    DISPLAY 'b'.\nC.\n    DISPLAY 'c'.\nD.\n    DISPLAY 'd'.\nEND PROGRAM ends.\n";
    let Some(kit) = Kit::of("MF", "osvs", &[("ends.cbl", osvs)], &[]) else { return };
    let (told, said, _) = kit.once("Ends");
    assert_eq!((told.get("statement:ENDS//A#1"), told.get("statement:ENDS//D#1")), (Some(true), Some(false)), "{said}");
}

/// COV-137: an exception which the statement takes itself, for its ON SIZE ERROR, leaves the lines before it too. JaCoCo covers other lines of the
/// COMPUTE, so what is told is right without the record; that the line is noted is seen in the record alone, for each constructor which it uses:
/// a power which has no result, a division by zero, and a size error of hexadecimal floating point.
#[test]
fn a_size_error_which_the_statement_takes() {
    let cases = [
        ("power", "MF", "", "IF K = 5 DISPLAY 'five' ELSE COMPUTE K = 0 ** 0 ON SIZE ERROR CONTINUE END-COMPUTE END-IF.", "Functions.fortyPower("),
        ("divide", "GC", "01 A PIC 9(3) VALUE 1.\n01 B PIC 9(3) VALUE 0.\n", "IF K = 5 DISPLAY 'five' ELSE COMPUTE K = A / B + FUNCTION RANDOM ON SIZE ERROR CONTINUE END-COMPUTE END-IF.", "Functions.divisor("),
        ("float", "IBM", "01 A USAGE COMP-1 VALUE 1.5E0.\n01 B USAGE COMP-1 VALUE 0.0E0.\n01 C USAGE COMP-1 VALUE 0.0E0.\n", "IF K = 5 DISPLAY 'five' ELSE COMPUTE C = A / B ON SIZE ERROR CONTINUE END-COMPUTE END-IF.", ".dividedBy("),
    ];
    for (what, dialect, data, statement, called) in cases {
        let text = program("ends", data, &format!("MAIN-P.\n    {statement}\n    GOBACK.\nUNUSED.\n    DISPLAY 'unused'.\n"));
        let Some(kit) = Kit::of(dialect, &format!("size-{what}"), &[("ends.cbl", &text)], &[]) else { return };
        let (told, said, _) = kit.once("Ends");
        assert_eq!((told.get("statement:ENDS//MAIN-P#3"), told.get("paragraph:ENDS//UNUSED")), (Some(true), Some(false)), "{what}: {said}");
        assert_ne!(told.get("statement:ENDS//MAIN-P#1"), Some(false), "{what}: {said}");
        let java = std::fs::read_to_string(kit.folder.join("classes/Ends.java")).unwrap();
        let line = java.lines().position(|l| l.contains(called)).unwrap_or_else(|| panic!("{what}: no {called} in {java}")) + 1;
        let record = std::fs::read_to_string(kit.folder.join("r.txt")).unwrap();
        assert!(record.lines().any(|l| l == format!("at Ends {line}")), "{what}: {line}: {record}");
    }
}

/// COV-138: a class with a static block, which is made before its `main`: that for pointers of 4 bytes, and that of a program which the
/// class library can call, which loads the runtime.
#[test]
fn a_class_with_a_static_block_starts_itself() {
    let pointers = "IDENTIFICATION DIVISION.\nPROGRAM-ID. ends.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 P USAGE POINTER.\n01 R PIC X(3) VALUE 'abc'.\nLINKAGE SECTION.\n01 L PIC X(3).\nPROCEDURE DIVISION.\nMAIN-P.\n    SET P TO ADDRESS OF R.\n    SET ADDRESS OF L TO P.\n    PERFORM LEAVES.\nLEAVES.\n    DISPLAY L.\n    STOP RUN.\nUNUSED.\n    DISPLAY 'unused'.\nEND PROGRAM ends.\n";
    let library = "$set ooctrl(+p)\nIDENTIFICATION DIVISION.\nPROGRAM-ID. ends.\nCLASS-CONTROL.\n    ORDEREDCOLLECTION IS CLASS \"ordrdcll\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC 9 VALUE 0.\n01 L USAGE OBJECT REFERENCE.\n01 N PIC S9(9) COMP-5 VALUE 3.\nPROCEDURE DIVISION.\nMAIN-P.\n    INVOKE ORDEREDCOLLECTION \"ofReferences\" USING N RETURNING L.\n    PERFORM LEAVES.\nLEAVES.\n    DISPLAY 'x'.\n    STOP RUN.\nUNUSED.\n    DISPLAY 'unused'.\nEND PROGRAM ends.\n";
    for (dialect, text, performs) in [("IBM", pointers, 3), ("MF", pointers, 3), ("MF", library, 2)] {
        let Some(kit) = Kit::of(dialect, "static", &[("ends.cbl", text)], &[]) else { return };
        let java = std::fs::read_to_string(kit.folder.join("classes/Ends.java")).unwrap();
        assert!(java.contains("    static {\n        Cobol."), "{dialect}: the program has no static block any more: {java}");
        let (told, said, _) = kit.once("Ends");
        assert!(!said.contains("Run "), "{dialect}: {said}");
        assert_eq!((told.get(&format!("statement:ENDS//MAIN-P#{performs}")), told.get("paragraph:ENDS//UNUSED")), (Some(true), Some(false)), "{dialect}: {said}");
    }
}

/// COV-037, COV-038, COV-039, COV-040, COV-134, COV-135: what tells that control came to the start of a section.
#[test]
fn sections_and_paragraphs() {
    let text = program("ends", "", "MAIN SECTION.\nM1.\n    ALTER SWITCHES TO PROCEED TO S5.\n    PERFORM P11.\n    PERFORM S2.\n    PERFORM S3 0 TIMES.\n    PERFORM P41.\n    GO TO SWITCHES.\nSWITCHES.\n    GO TO S4.\nS1 SECTION.\nP11.\n    DISPLAY 'p11'.\nP12.\n    DISPLAY 'p12'.\nS2 SECTION.\nP21.\n    DISPLAY 'p21'.\nS3 SECTION.\nP31.\n    DISPLAY 'p31'.\nS4 SECTION.\nP41.\n    DISPLAY 'p41'.\nS5 SECTION.\nP51.\n    DISPLAY 'p51'.\nEMPTY-S SECTION.\nLAST-S SECTION.\nP71.\n    DISPLAY 'p71'.\n");
    let Some(kit) = Kit::new("sections", &[("ends.cbl", &text)], &[]) else { return };
    let (told, said, counted) = kit.once("Ends");
    let of = |t: &Told| ["S1", "S2", "S3", "S4", "S5", "EMPTY-S"].map(|s| t.get(&format!("section:ENDS/{s} ")));
    assert_eq!(of(&counted), [Some(false), Some(true), Some(false), Some(false), Some(true), Some(true)]);
    assert_eq!(of(&told), [None, Some(true), Some(false), None, None, None], "{said}");
    assert_eq!((told.get("paragraph:ENDS/S1/P11"), told.get("paragraph:ENDS/S1/P12")), (Some(true), Some(false)));
    let entered = program("entered", "", "MAIN-P.\n    DISPLAY 'main'.\n    GOBACK.\nMIDDLE.\n    DISPLAY 'above'.\n    ENTRY 'INSIDE'.\n    DISPLAY 'inside'.\n    GOBACK.\n");
    let caller = program("ends", "", "MAIN-P.\n    CALL 'ENTERED'.\n    CALL 'INSIDE'.\n    GOBACK.\n");
    let Some(kit) = Kit::of("MF", "entry", &[("ends.cbl", &caller), ("entered.cbl", &entered)], &[]) else { return };
    let (told, _, counted) = kit.once("Ends");
    assert_eq!((counted.get("paragraph:ENTERED//MIDDLE"), told.get("paragraph:ENTERED//MIDDLE")), (Some(false), None));
    // A section whose paragraph has an ENTRY statement is not known too, although a statement before it ran.
    let entered_section = program("ends", "", "MAIN-P.\n    PERFORM S1.\n    GOBACK.\nS1 SECTION.\n    GO TO DONE.\nP1.\n    ENTRY 'INSIDE'.\n    DISPLAY 'inside'.\nDONE.\n    GOBACK.\n");
    let Some(kit) = Kit::of("MF", "entry-section", &[("ends.cbl", &entered_section)], &[]) else { return };
    let (told, said, counted) = kit.once("Ends");
    assert_eq!((counted.get("section:ENDS/S1"), told.get("section:ENDS/S1")), (Some(true), None), "{said}");
}

/// COV-141: a parameterized section performed with arguments, or used as a function, is a PERFORM of the section itself: the statement
/// enters it, and its start is counted.
#[test]
fn parameterized_sections_enter_their_section() {
    let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. ends.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC 9(5) VALUE 0.\n01 T PIC S9(9) COMP-5 VALUE 0.\nPROCEDURE DIVISION.\nMAIN-P.\n    PERFORM SEC(K).\n    COMPUTE T = SEC(K).\n    GOBACK.\nSEC SECTION(I AS BINARY-LONG) RETURNING R AS BINARY-LONG.\nPARA.\n    COMPUTE R = I + 1.\nEND PROGRAM ends.\n";
    let Some(kit) = Kit::of("MF", "parameterized", &[("ends.cbl", text)], &[]) else { return };
    let (told, said, counted) = kit.once("Ends");
    assert_eq!((counted.get("section:ENDS/SEC"), told.get("section:ENDS/SEC")), (Some(true), Some(true)), "{said}");
    assert_eq!((counted.get("paragraph:ENDS/SEC/PARA"), told.get("paragraph:ENDS/SEC/PARA")), (Some(true), Some(true)), "{said}");
    assert_eq!(told.get("statement:ENDS/SEC/PARA#1"), Some(true), "{said}");
    // Two distinct sections in one statement, each only as a function: both are entered, not only the last.
    let two = "IDENTIFICATION DIVISION.\nPROGRAM-ID. ends.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC 9(5) VALUE 0.\n01 T PIC S9(9) COMP-5 VALUE 0.\nPROCEDURE DIVISION.\nMAIN-P.\n    COMPUTE T = SEC1(K) + SEC2(K).\n    GOBACK.\nSEC1 SECTION(I AS BINARY-LONG) RETURNING R AS BINARY-LONG.\nP1.\n    COMPUTE R = I + 1.\nSEC2 SECTION(J AS BINARY-LONG) RETURNING R AS BINARY-LONG.\nP2.\n    COMPUTE R = J + 2.\nEND PROGRAM ends.\n";
    let Some(kit) = Kit::of("MF", "parameterized-two", &[("ends.cbl", two)], &[]) else { return };
    let (told, said, counted) = kit.once("Ends");
    for section in ["SEC1", "SEC2"] {
        assert_eq!((counted.get(&format!("section:ENDS/{section}")), told.get(&format!("section:ENDS/{section}"))), (Some(true), Some(true)), "{section}: {said}");
    }
    assert_eq!((told.get("paragraph:ENDS/SEC1/P1"), told.get("paragraph:ENDS/SEC2/P2")), (Some(true), Some(true)), "{said}");
}

/// COV-031, COV-032, COV-035, COV-036, COV-127 to COV-129: the edges of each kind of statement.
#[test]
fn edges_by_their_statement() {
    let text = "IDENTIFICATION DIVISION.\nPROGRAM-ID. ends.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT F ASSIGN TO 'none.txt' ORGANIZATION SEQUENTIAL FILE STATUS IS FS.\nDATA DIVISION.\nFILE SECTION.\nFD F.\n01 FR PIC X(3).\nWORKING-STORAGE SECTION.\n01 FS PIC XX.\n01 K PIC 9 VALUE 0.\n01 I PIC 9.\n01 J PIC 9.\nPROCEDURE DIVISION.\nMAIN-P.\n    PERFORM IFS.\n    PERFORM CASES.\n    PERFORM READS.\n    PERFORM LOOPS.\n    PERFORM TESTED-AFTER.\n    GOBACK.\n\
        IFS.\n    IF K = 1 DISPLAY 'no' END-IF.\n    IF K = 0 DISPLAY 'yes' END-IF.\n\
        CASES.\n    EVALUATE K WHEN 5 DISPLAY 'five' END-EVALUATE.\n\
        READS.\n    READ F AT END DISPLAY 'end' END-READ.\n\
        LOOPS.\n    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 2\n      AFTER J FROM 1 BY 1 UNTIL J > 0\n      DISPLAY 'body'\n    END-PERFORM.\n\
        TESTED-AFTER.\n    PERFORM WITH TEST AFTER UNTIL K = 0 DISPLAY 'once' END-PERFORM.\n\
        UNUSED.\n    IF K = 0 DISPLAY 'yes' END-IF.\nEND PROGRAM ends.\n";
    let Some(kit) = Kit::new("edges", &[("ends.cbl", text)], &[]) else { return };
    let (told, said, counted) = kit.once("Ends");
    let edge = |t: &Told, s: &str, case: &str| t.get(&format!("statement:ENDS//{s} {case} "));
    for (s, case, run, java) in [
        ("IFS#1", "true", false, Some(false)), ("IFS#1", "false", true, Some(true)), ("IFS#3", "true", true, Some(true)), ("IFS#3", "false", false, None),
        ("CASES#1", "when:1", false, Some(false)), ("CASES#1", "when:other", true, Some(true)),
        ("READS#1", "at-end", false, None), ("READS#1", "not-at-end", false, None),
        ("LOOPS#1", "loop", true, None), ("TESTED-AFTER#1", "loop", false, None),
        ("UNUSED#1", "true", false, Some(false)), ("UNUSED#1", "false", false, Some(false)),
    ] {
        assert_eq!((edge(&counted, s, case), edge(&told, s, case)), (Some(run), java), "{s} {case}: {said}");
    }
}

/// COV-100, COV-130: a line of a copybook does not name the copy.
#[test]
fn copybooks_which_are_copied_several_times() {
    let main = program("ends", "", "MAIN-P.\n    PERFORM SECOND-COPY.\n    CALL 'OTHER'.\n    GOBACK.\nFIRST-COPY.\n    COPY TWICE.\nSECOND-COPY.\n    COPY TWICE.\nBOTH.\n    COPY SHARED.\n");
    let other = program("other", "", "MAIN-P.\n    COPY SHARED.\n    GOBACK.\n");
    let books = [("TWICE.cpy", "DISPLAY 't'.\nIF K = 1 DISPLAY 'one' ELSE DISPLAY 'other' END-IF.\n"), ("SHARED.cpy", "DISPLAY 's'.\n")];
    let Some(kit) = Kit::new("copies", &[("ends.cbl", &main), ("other.cbl", &other)], &books) else { return };
    let (told, said, _) = kit.once("Ends");
    assert_eq!(["#1", "#2 ", "#3", "#4"].map(|n| told.get(&format!("statement:ENDS//FIRST-COPY{n}"))), [Some(true), Some(true), None, Some(true)], "{said}");
    assert_eq!(["FIRST-COPY", "SECOND-COPY", "BOTH"].map(|p| told.get(&format!("paragraph:ENDS//{p}"))), [None; 3], "{said}");
    assert_eq!((told.get("statement:ENDS//BOTH#1"), told.get("statement:OTHER//MAIN-P#1")), (None, None), "{said}");
    assert!(said.contains("They are in a copybook which is copied several times."), "{said}");
}

/// COV-142: a class whose name has a suffix for a name already taken: its missing `.java` is told as no text, not as no Java code.
#[test]
fn a_class_with_a_suffix_keeps_its_missing_text() {
    let a = program("ends", "", "MAIN-P.\n    DISPLAY 'a'.\n    GOBACK.\n");
    let b = program("ends", "", "MAIN-P.\n    DISPLAY 'b'.\n    CONTINUE.\n    GOBACK.\n");
    let Some(kit) = Kit::new("suffix", &[("a.cbl", &a), ("b.cbl", &b)], &[]) else { return };
    kit.java("Ends", "", &[RECORD]);
    std::fs::remove_file(kit.folder.join("classes/Ends2.java")).unwrap();
    let (_, said) = kit.told(Some("r.txt"), &kit.sources);
    assert!(said.contains("Ends2.java, as cobaltite java --classes writes it, is not beside Ends2.class."), "{said}");
    // The first ENDS has its GOBACK without Java code; ENDS2 has none such left, its CONTINUE is told as without text too.
    let no_code: Vec<&str> = said.lines().filter(|l| l.contains("They have no Java code.")).collect();
    assert_eq!(no_code.len(), 1, "{said}");
}

/// COV-101, COV-105, COV-106, COV-107, COV-124, COV-125: the runs of a report against those of the record.
#[test]
fn several_runs_in_one_report() {
    let reads = ends("ACCEPT T. IF X(1) = 1 STOP RUN END-IF. MOVE X(K + 7) TO K");
    let Some(kit) = Kit::new("runs", &[("ends.cbl", &reads)], &[]) else { return };
    let input = |text: &str, agent: &str, options: &[&str]| {
        std::fs::write(kit.folder.join("in"), text).unwrap();
        let input = std::fs::File::open(kit.folder.join("in")).unwrap();
        kit.java_command("Ends", agent, options).stdin(input).output().unwrap()
    };
    let told = |record: Option<&str>| {
        let (told, said) = kit.told(record, &kit.sources);
        (parts(&Told::of(&told)), said)
    };
    input("1\n", "", &[RECORD]);
    input("2\n", "", &[RECORD]);
    let (both, said) = told(Some("r.txt"));
    assert_eq!(both, WHOLE, "{said}");
    // The record has a run which the report does not have.
    std::fs::remove_file(kit.folder.join("j.exec")).unwrap();
    input("2\n", "", &[RECORD]);
    assert_eq!(told(Some("r.txt")).0, WHOLE);
    let (without, said) = told(None);
    assert_eq!(without, NOT_KNOWN);
    assert!(said.contains("Run it with -Dcobaltite.record=<file> beside the agent of JaCoCo, and give --record <file>."), "{said}");
    // One of two has no record.
    input("1\n", "", &[]);
    let (one, said) = told(Some("r.txt"));
    assert_eq!(one, NOT_KNOWN);
    assert!(said.contains(" of the report has no record: run it with -Dcobaltite.record=<file>, translated again if its classes are of an older cobaltite, and make jacoco.exec and the record anew."), "{said}");
    // As it says.
    std::fs::remove_file(kit.folder.join("j.exec")).unwrap();
    std::fs::remove_file(kit.folder.join("r.txt")).unwrap();
    input("1\n", "", &[RECORD]);
    assert_eq!(told(Some("r.txt")).0, WHOLE);
    // One id for both; and that of an earlier run which is not in the report.
    for is_joined in [true, false] {
        std::fs::remove_file(kit.folder.join("j.exec")).unwrap();
        std::fs::remove_file(kit.folder.join("r.txt")).unwrap();
        input("1\n", ",sessionid=nightly", &[RECORD]);
        if !is_joined {
            std::fs::remove_file(kit.folder.join("j.exec")).unwrap();
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
        input("2\n", ",sessionid=nightly", if is_joined { &[RECORD] } else { &[] });
        let (same, said) = told(Some("r.txt"));
        assert_eq!(same, NOT_KNOWN, "{said}");
        assert!(said.contains(if is_joined { "Run nightly of the report has the id of another run: give each its own sessionid, or none." } else { "Run nightly of the report has no record, as that with its id is of another time: make jacoco.exec and the record anew." }), "{said}");
    }
    // As the message says.
    std::fs::remove_file(kit.folder.join("j.exec")).unwrap();
    input("1\n", ",sessionid=one", &[RECORD]);
    input("2\n", ",sessionid=two", &[RECORD]);
    assert_eq!(told(Some("r.txt")).0, WHOLE);
}

/// COV-041, COV-102, COV-108, COV-121, COV-122, COV-123, COV-126, COV-136: classes which a run did not measure, or of which it ran another text.
#[test]
fn classes_which_a_run_did_not_measure() {
    let main = program("ends", "", "MAIN-P.\n    CALL 'OTHER'.\n    CALL 'INSIDE'.\n    GOBACK.\nUNUSED.\n    DISPLAY 'unused'.\nIDENTIFICATION DIVISION.\nPROGRAM-ID. inside.\nPROCEDURE DIVISION.\nMAIN-P.\n    DISPLAY 'in'.\n    GOBACK.\nUNUSED.\n    DISPLAY 'unused'.\nEND PROGRAM inside.\n");
    let other = program("other", "", "MAIN-P.\n    DISPLAY 'o'.\n    PERFORM LEAVES.\nLEAVES.\n    GOBACK.\nUNUSED.\n    DISPLAY 'unused'.\n");
    let never = program("never", "", "MAIN-P.\n    DISPLAY 'n'.\n");
    let Some(kit) = Kit::new("classes", &[("ends.cbl", &main), ("other.cbl", &other), ("never.cbl", &never)], &[]) else { return };
    let run = |agent: &str| kit.java("Ends", agent, &[RECORD]);
    let anew = || ["j.exec", "r.txt"].iter().for_each(|f| drop(std::fs::remove_file(kit.folder.join(f))));
    let unused = || {
        let (told, said) = kit.told(Some("r.txt"), &kit.sources);
        let t = Told::of(&told);
        (["paragraph:ENDS//UNUSED", "paragraph:ENDS/INSIDE//UNUSED", "paragraph:OTHER//UNUSED", "paragraph:NEVER//MAIN-P"].map(|p| t.get(p)), said)
    };
    let no = Some(false);
    run("");
    assert_eq!(unused().0, [no; 4]);
    anew();
    run(",excludes=Other");
    let (told, said) = unused();
    assert_eq!(told, [no, no, None, no], "{said}");
    assert!(said.contains("did not measure Other, which the options of the agent leave out."), "{said}");
    // The record has the PERFORM and the GOBACK all the same.
    let t = Told::of(&kit.told(Some("r.txt"), &kit.sources).0);
    assert_eq!(["MAIN-P#1", "MAIN-P#2", "LEAVES#1"].map(|s| t.get(&format!("statement:OTHER//{s}"))), [None, Some(true), Some(true)]);
    // A second run measures it: what the first one executed is not known all the same.
    run("");
    assert_eq!(unused().0, [no, no, None, no]);
    anew();
    run(",excludes=Ends$*");
    assert_eq!(unused().0, [no, None, no, no]);
    // Another text of one program, translated and run again, with the files of the first run.
    anew();
    run("");
    std::fs::write(kit.folder.join("other.cbl"), other.replace("DISPLAY 'o'", "ADD 1 TO K.\n    DISPLAY K")).unwrap();
    kit.translate(true);
    let (told, said) = unused();
    assert_eq!(told, [no, no, None, no], "{said}");
    assert!(said.contains("ran another text of Other."), "{said}");
    run("");
    assert_eq!(unused().0, [no, no, None, no]);
    // As the guide says: the record made again.
    anew();
    run("");
    assert_eq!(unused().0, [no; 4]);
    // The text of the class is another one than that which was compiled, or is not there.
    std::fs::write(kit.folder.join("other.cbl"), &other).unwrap();
    kit.translate(false);
    let (told, said) = unused();
    assert_eq!(told[2], None, "{said}");
    std::fs::remove_file(kit.folder.join("classes/Other.java")).unwrap();
    let (told, said) = unused();
    assert_eq!(told[2], None);
    assert!(said.contains("Other.java, as cobaltite java --classes writes it, is not beside Other.class."), "{said}");
    // COV-140: a class which the report does not have, and one which the folder does not have.
    let of = |name: &str| {
        let (_, said) = kit.told(Some("r.txt"), &kit.sources);
        said.lines().filter(|l| l.starts_with(name)).map(str::to_string).collect::<Vec<_>>()
    };
    std::fs::rename(kit.folder.join("classes/Never.class"), kit.folder.join("Never.class")).unwrap();
    let said = of("NEVER: ");
    assert!(said.len() == 1 && said[0].ends_with("Their class is not in <classes>, or they have no Java code."), "{said:?}");
    std::fs::create_dir(kit.folder.join("less")).unwrap();
    std::fs::rename(kit.folder.join("Never.class"), kit.folder.join("classes/Never.class")).unwrap();
    for e in std::fs::read_dir(kit.folder.join("classes")).unwrap().map(|e| e.unwrap()).filter(|e| !e.file_name().to_string_lossy().starts_with("Never")) {
        std::fs::copy(e.path(), kit.folder.join("less").join(e.file_name())).unwrap();
    }
    let report = Command::new("java").arg("-XX:-UsePerfData").current_dir(&kit.folder).arg("-jar").arg(kit.lib.join("jacococli.jar")).args(["report", "j.exec", "--classfiles", "less", "--xml", "less.xml"]).output().unwrap();
    assert!(report.status.success());
    let out = kit.command(&["coverage", "jacoco", "less.xml", "classes", "-o", "less.json", "--record", "r.txt"], &kit.sources);
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(said.lines().any(|l| l.starts_with("NEVER: ") && l.ends_with("Never is not in the report of JaCoCo: make it with --classfiles <classes>.")), "{said}");
}

/// COV-043, COV-110, COV-111, COV-112, COV-115, COV-116, COV-119: each record which is not whole, its message, and what the message says to do.
#[test]
fn records_which_are_not_whole() {
    let Some(kit) = Kit::new("not-whole", &[("ends.cbl", &ends("STOP RUN"))], &[]) else { return };
    let anew = |kit: &Kit| ["j.exec", "r.txt"].iter().for_each(|f| drop(std::fs::remove_file(kit.folder.join(f))));
    let told = |kit: &Kit, name: &str| {
        let (told, said) = kit.told(Some("r.txt"), &kit.sources);
        assert!(name.is_empty() == !said.contains("Run "), "{name}: {said}");
        assert!(said.contains(name), "{name}: {said}");
        Told::of(&told)
    };
    // Its own main; then its own class.
    std::fs::write(kit.folder.join("classes/Mine.java"), "public class Mine { public static void main(String[] a) { try { new Ends().run(); } catch (RuntimeException e) { } } }\n").unwrap();
    assert!(Command::new("javac").args(["-J-XX:-UsePerfData", "-cp", "classes", "-d", "classes", "classes/Mine.java"]).current_dir(&kit.folder).status().unwrap().success());
    kit.java("Mine", "", &[RECORD]);
    assert_eq!(parts(&told(&kit, "was started by another main than that of a translated program: start it by its own class.")), NOT_KNOWN);
    // In a thread, as test frameworks do.
    anew(&kit);
    std::fs::write(kit.folder.join("classes/Threaded.java"), "public class Threaded { public static void main(String[] a) throws Exception { Thread t = new Thread(() -> Ends.main(a)); t.start(); t.join(); } }\n").unwrap();
    assert!(Command::new("javac").args(["-J-XX:-UsePerfData", "-cp", "classes", "-d", "classes", "classes/Threaded.java"]).current_dir(&kit.folder).status().unwrap().success());
    kit.java("Threaded", "", &[RECORD]);
    assert_eq!(parts(&told(&kit, "was started by another main than that of a translated program: start it by its own class.")), NOT_KNOWN);
    // By a class which extends that of the program: the JVM makes that one first, whose static block loads the runtime. Its `main` takes the error.
    let library = "$set ooctrl(+p)\nIDENTIFICATION DIVISION.\nPROGRAM-ID. ends.\nCLASS-CONTROL.\n    ORDEREDCOLLECTION IS CLASS \"ordrdcll\".\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 K PIC 9 VALUE 1.\n01 L USAGE OBJECT REFERENCE.\n01 N PIC S9(9) COMP-5 VALUE 3.\n01 T.\n  05 X PIC 9 OCCURS 3.\nPROCEDURE DIVISION.\nMAIN-P.\n    INVOKE ORDEREDCOLLECTION \"ofReferences\" USING N RETURNING L.\n    PERFORM LEAVES.\nLEAVES.\n    MOVE X(K + 8) TO K.\nUNUSED.\n    DISPLAY 'unused'.\nEND PROGRAM ends.\n";
    let Some(extended) = Kit::of("MF", "extended", &[("ends.cbl", library)], &[]) else { return };
    std::fs::write(extended.folder.join("classes/Mine.java"), "public class Mine extends Ends { public static void main(String[] a) { try { new Ends().run(); } catch (RuntimeException e) { } } }\n").unwrap();
    assert!(Command::new("javac").args(["-J-XX:-UsePerfData", "-cp", "classes", "-d", "classes", "classes/Mine.java"]).current_dir(&extended.folder).status().unwrap().success());
    extended.java("Mine", "", &[RECORD]);
    let t = told(&extended, "was started by another main than that of a translated program: start it by its own class.");
    assert_ne!(t.get("statement:ENDS//MAIN-P#2"), Some(false));
    assert_eq!(t.get("paragraph:ENDS//UNUSED"), None);
    anew(&extended);
    extended.java("Ends", "", &[RECORD]);
    let t = told(&extended, "");
    assert_eq!((t.get("statement:ENDS//MAIN-P#2"), t.get("paragraph:ENDS//UNUSED")), (Some(true), Some(false)));
    anew(&kit);
    kit.java("Ends", "", &[RECORD]);
    assert_eq!(parts(&told(&kit, "")), WHOLE);
    // Not written once at the end; then without jmx=true.
    anew(&kit);
    let dumped = "was not written by JaCoCo once at its end: run it with -javaagent and output=file, without jmx=true, and not with classes which were instrumented before.";
    kit.java("Ends", ",jmx=true", &[RECORD]);
    assert_eq!(parts(&told(&kit, dumped)), NOT_KNOWN);
    // Classes instrumented before the run, whose agent is a library.
    anew(&kit);
    let cli = kit.lib.join("jacococli.jar");
    assert!(Command::new("java").arg("-XX:-UsePerfData").current_dir(&kit.folder).arg("-jar").arg(&cli).args(["instrument", "classes", "--dest", "instrumented"]).output().unwrap().status.success());
    let path = std::env::join_paths([PathBuf::from("instrumented"), kit.lib.join("jacocoagent.jar")]).unwrap();
    Command::new("java").arg("-XX:-UsePerfData").current_dir(&kit.folder).args(["-Djacoco-agent.destfile=j.exec", RECORD, "-cp"]).arg(path).arg("Ends").output().unwrap();
    assert_eq!(parts(&told(&kit, dumped)), NOT_KNOWN);
    anew(&kit);
    kit.java("Ends", ",output=file", &[RECORD]);
    assert_eq!(parts(&told(&kit, "")), WHOLE);
    // An error without a trace; then with one.
    let Some(kit) = Kit::new("no-trace", &[("ends.cbl", &ends("MOVE X(K + 8) TO K"))], &[]) else { return };
    kit.java("Ends", "", &[RECORD, "-XX:-StackTraceInThrowable"]);
    assert_eq!(parts(&told(&kit, "has an error without a trace: add -XX:-OmitStackTraceInFastThrow, and leave out -XX:-StackTraceInThrowable.")), NOT_KNOWN);
    anew(&kit);
    kit.java("Ends", "", &[RECORD, "-XX:-OmitStackTraceInFastThrow"]);
    assert_eq!(parts(&told(&kit, "")), WHOLE);
    // Deep calls: an error with its trace cut, then with the option; STOP RUN, which is not cut; and a full stack.
    let deep = |last: &str| program("deep", "", &format!("MAIN-P.\n    ADD 1 TO K.\n    IF {last}.\n    PERFORM CALLS.\n    DISPLAY 'never'.\nCALLS.\n    CALL 'DEEP'.\nUNUSED.\n    DISPLAY 'unused'.\n")).replace("PROGRAM-ID. deep.", "PROGRAM-ID. deep RECURSIVE.");
    let caller = program("ends", "", "MAIN-P.\n    CALL 'DEEP'.\n    DISPLAY 'never'.\n");
    let unused = |t: &Told| (t.get("statement:DEEP//MAIN-P#4"), t.get("paragraph:DEEP//UNUSED"));
    for (last, options, message, expected) in [
        ("K > 3000 MOVE X(K) TO K", &[][..], "has a stack longer than its trace: add -XX:MaxJavaStackTraceDepth=1000000.", (None, None)),
        ("K > 3000 MOVE X(K) TO K", &["-XX:MaxJavaStackTraceDepth=1000000"][..], "", (Some(true), Some(false))),
        ("K > 3000 STOP RUN", &[][..], "", (Some(true), Some(false))),
        ("K = 99999 MOVE 1 TO K", &[][..], "filled the stack or the memory of the JVM, and Java does not tell where: count it with cobaltite run --coverage.", (None, None)),
    ] {
        let Some(kit) = Kit::new("deep", &[("ends.cbl", &caller), ("deep.cbl", &deep(last))], &[]) else { return };
        kit.java("Ends", "", &[&[RECORD], options].concat());
        assert_eq!(unused(&told(&kit, message)), expected, "{last} {options:?}");
    }
    // COV-139: the memory is full, more than 32 calls deep, of which the error has no more.
    let storage = "IDENTIFICATION DIVISION.\nPROGRAM-ID. deep RECURSIVE.\nDATA DIVISION.\nLOCAL-STORAGE SECTION.\n01 BIG PIC X(1000000).\nPROCEDURE DIVISION.\nMAIN-P.\n    MOVE ALL 'x' TO BIG.\n    CALL 'DEEP'.\nEND PROGRAM deep.\n";
    let caller = program("ends", "", "MAIN-P.\n    PERFORM CALLS.\n    DISPLAY 'never'.\nCALLS.\n    CALL 'DEEP'.\n");
    let Some(kit) = Kit::new("memory", &[("ends.cbl", &caller), ("deep.cbl", storage)], &[]) else { return };
    kit.java("Ends", "", &[RECORD, "-Xmx200m"]);
    let t = told(&kit, "filled the stack or the memory of the JVM, and Java does not tell where: count it with cobaltite run --coverage.");
    assert_ne!(t.get("statement:ENDS//MAIN-P#1"), Some(false));
}

/// COV-115: the counts dumped over a socket while the program runs.
#[cfg(unix)]
#[test]
fn counts_dumped_while_the_program_runs() {
    let Some(kit) = Kit::new("socket", &[("ends.cbl", &ends("ACCEPT T. STOP RUN"))], &[]) else { return };
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut child = kit.java_command("Ends", &format!(",output=tcpserver,address=127.0.0.1,port={port}"), &[RECORD]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
    let mut out = std::io::BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    while !line.contains("bye") {
        assert!(std::io::BufRead::read_line(&mut out, &mut line).unwrap() > 0, "{line}");
    }
    let dump = Command::new("java").arg("-XX:-UsePerfData").current_dir(&kit.folder).arg("-jar").arg(kit.lib.join("jacococli.jar")).args(["dump", "--address", "127.0.0.1", "--port", &port.to_string(), "--destfile", "j.exec"]).output().unwrap();
    assert!(dump.status.success(), "{}", String::from_utf8_lossy(&dump.stderr));
    std::io::Write::write_all(&mut child.stdin.take().unwrap(), b"1\n").unwrap();
    child.wait().unwrap();
    let (told, said) = kit.told(Some("r.txt"), &kit.sources);
    assert_eq!(parts(&Told::of(&told)), NOT_KNOWN, "{said}");
    assert!(said.contains("was not written by JaCoCo once at its end"), "{said}");
}

/// COV-103, COV-104: a run which is ended from outside. After SIGTERM it has a record which says so; after SIGKILL neither JaCoCo nor the runtime
/// wrote anything, and the report has the other run alone.
#[cfg(unix)]
#[test]
fn runs_which_are_ended_from_outside() {
    let waits = ends("ACCEPT T. IF X(1) = 1 STOP RUN END-IF. PERFORM UNTIL K = 5 CONTINUE END-PERFORM");
    let Some(kit) = Kit::new("ended", &[("ends.cbl", &waits)], &[]) else { return };
    let input = |text: &str| {
        std::fs::write(kit.folder.join("in"), text).unwrap();
        std::fs::File::open(kit.folder.join("in")).unwrap()
    };
    let stopped = |signal: &str| {
        let mut child = kit.java_command("Ends", "", &[RECORD]).stdin(input("2\n")).stdout(std::process::Stdio::piped()).spawn().unwrap();
        let mut out = std::io::BufReader::new(child.stdout.take().unwrap());
        let mut line = String::new();
        while !line.contains("bye") {
            assert!(std::io::BufRead::read_line(&mut out, &mut line).unwrap() > 0, "{line}");
        }
        assert!(Command::new("kill").args([signal, &child.id().to_string()]).status().unwrap().success());
        child.wait().unwrap();
    };
    stopped("-TERM");
    let (told, said) = kit.told(Some("r.txt"), &kit.sources);
    assert_eq!(parts(&Told::of(&told)), NOT_KNOWN);
    assert!(said.contains("was still running when it was ended: let it come to its end."), "{said}");
    ["j.exec", "r.txt"].iter().for_each(|f| std::fs::remove_file(kit.folder.join(f)).unwrap());
    stopped("-KILL");
    assert!(!kit.folder.join("r.txt").exists());
    kit.java_command("Ends", "", &[RECORD]).stdin(input("1\n")).output().unwrap();
    let (told, said) = kit.told(Some("r.txt"), &kit.sources);
    assert_eq!(parts(&Told::of(&told)), WHOLE, "{said}");
}

/// COV-033, COV-042, COV-045, COV-109, COV-131, COV-133: the paragraph which an exception leaves. Of its lines only that which is recorded is told,
/// but for those which JaCoCo covered.
#[test]
fn the_paragraph_which_was_left() {
    let data = "01 A PIC 9 VALUE 0.\n";
    let first = "MAIN SECTION.\nM1.\n    PERFORM FAILS.\n    DISPLAY 'never'.\n";
    let last = "UNUSED.\n    MOVE 2 TO A.\n    GO TO M1.\n";
    for (fails, lines) in [
        // A MOVE and an IF which Java does not have, before the statement which fails.
        ("    MOVE 1 TO A.\n    IF A = 1 CONTINUE END-IF.\n    MOVE X(K + 8) TO K.\n    DISPLAY 'never'.\n", &[(1, true, None), (2, true, None), (4, true, Some(true)), (5, false, None)][..]),
        ("    MOVE 1 TO A.\n    IF A = 1 MOVE 2 TO A END-IF.\n    MOVE X(K + 8) TO K.\n", &[(1, true, None), (2, true, None), (4, true, Some(true))][..]),
        // The condition of the second WHEN fails: Java has it behind the statements of the first one.
        ("    EVALUATE TRUE WHEN A = 1 MOVE 1 TO A WHEN X(K + 8) = 2 MOVE 2 TO A END-EVALUATE.\n", &[(2, false, None), (3, false, None)][..]),
        ("    PERFORM WITH TEST AFTER UNTIL A = 1 MOVE 1 TO A END-PERFORM.\n    IF A = 0 DISPLAY 'no' ELSE PERFORM STOPS END-IF.\n", &[(3, true, None), (5, true, Some(true))][..]),
    ] {
        let text = program("ends", data, &format!("{first}FAILS.\n{fails}STOPS.\n    STOP RUN.\n{last}"));
        let Some(kit) = Kit::new("left", &[("ends.cbl", &text)], &[]) else { return };
        let (told, said, counted) = kit.once("Ends");
        assert_eq!((told.get("paragraph:ENDS/MAIN/M1"), told.get("section:ENDS/MAIN ")), (Some(true), None), "{fails}: {said}");
        assert_eq!((told.get("paragraph:ENDS/MAIN/UNUSED"), told.get("statement:ENDS/MAIN/UNUSED#2")), (Some(false), Some(false)), "{fails}: {said}");
        for &(n, run, java) in lines {
            // A line may be covered before the one which fails.
            let at = format!("statement:ENDS/MAIN/FAILS#{n} ");
            assert_eq!(counted.get(&at), Some(run), "{fails}: {n}");
            assert!(told.get(&at) == java || java.is_none() && told.get(&at) == Some(true) && run, "{fails}: {n}: {:?}", told.get(&at));
        }
        assert!(told.0.iter().filter(|(k, _)| k.contains("/FAILS#")).all(|(_, is)| *is), "{fails}: {said}");
    }
}

/// A file of --record which is none, and none at all.
#[test]
fn a_record_which_is_none() {
    let Some(kit) = Kit::new("record", &[("ends.cbl", &ends("STOP RUN"))], &[("mine.txt", "mine\n")]) else { return };
    kit.java("Ends", "", &[]);
    kit.report();
    let refused = |args: &[&str], message: &str| {
        let out = kit.command(&[&["coverage", "jacoco", "j.xml", "classes", "-o", "java.json"], args].concat(), &kit.sources);
        assert_eq!(out.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&out.stderr).contains(message), "{}", String::from_utf8_lossy(&out.stderr));
        assert!(!kit.folder.join("java.json").exists());
    };
    refused(&["--record", "mine.txt"], "mine.txt: not a record of cobaltite, which a run with -Dcobaltite.record=<file> writes");
    refused(&["--record=none.txt"], "none.txt: ");
}

/// COV-062, COV-064: a run in which nothing is left tells all which has Java code.
#[test]
fn a_run_which_comes_to_its_end() {
    let text = program("ends", "", "MAIN-P.\n    PERFORM SAVES.\n    GOBACK.\nSAVES.\n    IF K = 1 DISPLAY 'one' ELSE DISPLAY 'other' END-IF.\nUNUSED.\n    IF K = 0 CONTINUE ELSE DISPLAY 'else' END-IF.\n    PERFORM MAIN-P.\n");
    let Some(kit) = Kit::new("whole", &[("ends.cbl", &text)], &[]) else { return };
    let (told, said, counted) = kit.once("Ends");
    let missing: Vec<&String> = counted.0.keys().filter(|k| !told.0.contains_key(*k)).collect();
    assert!(missing.iter().all(|k| k.contains("MAIN-P#2") || k.contains("UNUSED#2")), "{missing:?} {said}");
    assert!(said.lines().all(|l| l.ends_with("They have no Java code.")), "{said}");
    assert!(!told.has_no_zero());
}
