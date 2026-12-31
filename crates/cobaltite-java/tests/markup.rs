//! JSON GENERATE, JSON PARSE and XML GENERATE in Java. The tests are those of the interpreter,
//! crates/cobaltite-interp/tests/markup/cases.rs and unspecified.rs, which this file includes with a
//! `ran` of its own: it runs each program with the interpreter, which the tests check against the
//! manuals and cobc 3.2, and in Java, which has to do the same: what it displays, and why it ends.
//! So the rules of `cobaltite_description::markup` and their Java in `CobolMarkup` stay the same, and
//! a test of the interpreter is a test of Java without being written twice.
//!
//! The translation refuses a program with XML PARSE, and `ran` checks that it does.
//!
//! Needs a JDK (17 or later). The runtime is compiled once, and each program on its own.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

#[path = "common/compiler.rs"]
mod compiler;

/// The tests with programs which the translation refuses, and the text of the refusal. Any other
/// refusal fails, and so does a program of these tests which is translated and does something else.
const REFUSED: &[(&str, &str)] = &[
    ("after_variable_tables", "as its place or length depends on an OCCURS DEPENDING ON which is not at the end"),
    ("json_with_odoslide_hrlhlhpdf40f", "as its place or length depends on an OCCURS DEPENDING ON which is not at the end"),
    // `national_text_in_java` has these statements without what is refused here.
    ("national_items", "M, a number with USAGE NATIONAL"),
    ("national_items", "FUNCTION DISPLAY-OF"),
    ("national_json_parse", "FUNCTION DISPLAY-OF"),
    ("displayed_lengths", "DISPLAY LENGTH OF G"),
];

/// The classes of the runtime which the programs here need.
fn runtime_classes() -> [(&'static str, &'static str); 13] {
    [
        ("Cobol", cobaltite_java::RUNTIME),
        ("CobolFile", cobaltite_java::FILES),
        ("KeyedFile", cobaltite_java::KEYED_FILES),
        ("CobolByteFiles", cobaltite_java::byte_files()),
        ("CobolWholeFiles", cobaltite_java::WHOLE_FILES),
        ("CobolLibrary", cobaltite_java::library()),
        ("CobolSql", cobaltite_java::SQL),
        ("CobolMarkup", cobaltite_java::MARKUP),
        ("CobolDescription", cobaltite_java::DESCRIPTION),
        ("CobolDatabase", cobaltite_java::DATABASE),
        ("Unspecified", cobaltite_java::UNSPECIFIED),
        ("HexFloat", cobaltite_java::FLOATS),
        ("Functions", cobaltite_java::FUNCTIONS),
    ]
}

/// Where the runtime is compiled, with the compiler of the tests.
fn runtime() -> &'static Path {
    static FOLDER: OnceLock<PathBuf> = OnceLock::new();
    FOLDER.get_or_init(|| {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("markup-runtime-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let mut files = Vec::new();
        for (name, source) in runtime_classes().into_iter().chain([(compiler::CLASS, compiler::SOURCE)]) {
            files.push(format!("{name}.java"));
            std::fs::write(folder.join(files.last().unwrap()), source).unwrap();
        }
        let made = Command::new("javac")
            .args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-Xlint:all", "-Werror"])
            .args(&files)
            .current_dir(&folder)
            .output()
            .expect("Java is needed for this test: javac and java have to be on the PATH");
        let errors = String::from_utf8_lossy(&made.stderr).into_owned() + &String::from_utf8_lossy(&made.stdout);
        assert!(made.status.success(), "in {}:\n{errors}", folder.display());
        folder
    })
}

/// The compilers of the test threads (see [`compiler`]), each in a JVM which starts once.
fn servers() -> &'static [std::sync::Mutex<compiler::Server>] {
    static POOL: OnceLock<Vec<std::sync::Mutex<compiler::Server>>> = OnceLock::new();
    POOL.get_or_init(|| compiler::pool(runtime()))
}

/// The name of the test which runs, as the threads of the tests are named.
fn test_name() -> String {
    let thread = std::thread::current();
    let name = thread.name().unwrap_or_default();
    name.rsplit("::").next().unwrap_or(name).to_string()
}

fn translated(model: &cobaltite_semantics::Model) -> Result<Vec<cobaltite_java::Class>, Vec<String>> {
    let options = cobaltite_java::Options { utf8: true, files: vec!["source0.cbl".into()], ..Default::default() };
    cobaltite_java::translate(&[model], options).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

thread_local! {
    /// The exit status of the last run in Java which ended with an error.
    static IN_JAVA: std::cell::Cell<Option<i32>> = const { std::cell::Cell::new(None) };
}

/// Whether Java ended with an error: 3, or 255 and on Windows 32 for a run-time error of Micro Focus (design/exit-status.md). No other status is one.
fn is_error(code: Option<i32>) -> bool {
    let is_error = matches!(code, Some(3 | 255 | 32));
    IN_JAVA.set(code.filter(|_| is_error));
    is_error
}

/// Runs the classes of a program in Java: what it displays, and with what the run ends.
fn in_java(classes: &[cobaltite_java::Class], name: &str) -> (String, Result<i32, String>) {
    static RUN: AtomicUsize = AtomicUsize::new(0);
    let n = RUN.fetch_add(1, Ordering::Relaxed);
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("markup-{name}-{n}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    for (class, _) in cobaltite_java::runtime(classes) {
        assert!(runtime_classes().iter().any(|(r, _)| *r == class), "{name} needs {class}, which the runtime of this test does not have");
    }
    let mut files = Vec::new();
    for c in classes {
        files.push(folder.join(format!("{}.java", c.name)));
        std::fs::write(files.last().unwrap(), &c.source).unwrap();
    }
    if let Err(errors) = compiler::compile(servers(), runtime(), &folder, &files) {
        panic!("{name}, in {}:\n{errors}", folder.display());
    }
    let separator = if cfg!(windows) { ";" } else { ":" };
    let out = Command::new("java")
        .args(compiler::JAVA_FLAGS)
        .arg("-cp")
        .arg(format!("{}{separator}{}", folder.display(), runtime().display()))
        .arg(&classes[0].name)
        .current_dir(&folder)
        .output()
        .unwrap();
    let shown = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    let errors = String::from_utf8_lossy(&out.stderr).replace("\r\n", "\n");
    let end = match out.status.code() {
        code if is_error(code) => {
            // As `Cobol.failed` tells it: where, then the text.
            let line = errors.lines().rfind(|l| !l.starts_with("warning: ")).unwrap_or_default();
            Err(line.split_once(": ").filter(|(at, _)| at.starts_with("source")).map_or(line, |(_, text)| text).to_string())
        }
        Some(code) => Ok(code),
        None => Err(format!("ended by a signal: {errors}")),
    };
    let _ = std::fs::remove_dir_all(&folder);
    ERRORS.set(errors);
    (shown, end)
}

thread_local! {
    /// What the last run of [`ran`] wrote to the error output.
    static ERRORS: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    /// The status which `cobaltite run` gives the system for the error with which the last run of [`interpreted`] ended, if it ended so.
    static STATUS: std::cell::Cell<Option<i32>> = const { std::cell::Cell::new(None) };
}

/// The messages of JSON PARSE WITH DETAIL which the last run wrote.
fn details() -> String {
    ERRORS.with_borrow(|e| e.lines().filter(|l| l.starts_with("JSON PARSE on line ")).map(|l| format!("{l}\n")).collect())
}

fn interpreted(programs: &[cobaltite_ir::Program]) -> (String, Result<i32, String>) {
    use cobaltite_interp::{run_in, Failure, World};
    let (mut out, mut errors) = (Vec::new(), Vec::new());
    let world = World { input: &mut &b""[..], out: &mut out, errors: &mut errors, now: &cobaltite_interp::now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
    let ended = run_in(programs, world);
    STATUS.set(ended.as_ref().err().map(Failure::status));
    let end = ended.map_err(|e| match e {
        Failure::Program { text, .. } => text,
        other => panic!("{other}"),
    });
    ERRORS.set(String::from_utf8_lossy(&errors).into_owned());
    (String::from_utf8_lossy(&out).into_owned(), end)
}

/// Runs the programs of `model` with the interpreter and in Java, and gives what the interpreter
/// does, after checking that Java does the same.
fn ran(source: &str, model: &cobaltite_semantics::Model, programs: &[cobaltite_ir::Program]) -> (String, Result<i32, String>) {
    let ours = interpreted(programs);
    let told = details();
    let name = test_name();
    let classes = match translated(model) {
        Ok(classes) => classes,
        Err(errors) => {
            let is_expected = |e: &String| match source.contains("XML PARSE") {
                true => e == cobaltite_java::XML_PARSE,
                false => REFUSED.iter().any(|(n, text)| *n == name && e.contains(text)),
            };
            assert!(errors.iter().any(is_expected), "{name}: Java refuses the program: {errors:?}\n{source}");
            return ours;
        }
    };
    assert!(!source.contains("XML PARSE"), "{name}: XML PARSE is translated\n{source}");
    let theirs = in_java(&classes, &name);
    assert!(theirs == ours, "{name}: it gives {ours:?}, but in Java {theirs:?}\n{source}\n{}", classes[0].source);
    assert!(theirs.1.is_ok() || IN_JAVA.get() == STATUS.get(), "{name}: the status is {:?}, but in Java {:?}\n{source}", STATUS.get(), IN_JAVA.get());
    assert_eq!(details(), told, "{name}: the messages of Java and of the interpreter\n{source}");
    ours
}

include!("../../cobaltite-interp/tests/markup/cases.rs");

/// Behaviour no manual settles: Java refuses the same, with the same text.
mod unspecified {
    use super::ran;

    include!("../../cobaltite-interp/tests/markup/unspecified.rs");
}

/// What Micro Focus does otherwise than IBM.
mod micro_focus {
    use super::{details, ran};

    include!("../../cobaltite-interp/tests/markup/micro_focus.rs");
}

/// null in the JSON of Micro Focus and IBM.
mod json_null {
    use super::{details, ran};

    include!("../../cobaltite-interp/tests/markup/json_null.rs");
}

/// JSON PARSE of Micro Focus of the euro at UXJ029=unguaranteed (rO5PKRtYxXpyRfrc_2cbqw of Visual COBOL 11.0: the text is
/// UTF-8) with a source which is not in UTF-8: the run ends at the statement, as the Java runtime does not have that yet.
#[test]
fn characters_of_json_parse_need_a_source_in_utf_8_uxj029() {
    let data = "01 T.\n   05 A PIC X(3).\n01 D PIC X(40).";
    let source = program(data, "DISPLAY 'before'\nMOVE X\"7B2254223A7B2241223A22E282AC227D7D\" TO D\nJSON PARSE D INTO T\nDISPLAY 'after'.");
    for (encoding, end) in [
        ("windows-1252", Err("not supported: characters other than ASCII for A in JSON in windows-1252, the encoding of the source: Java has only UTF-8 here yet".to_string())),
        ("UTF-8", Ok(0)),
    ] {
        let results = CobolParser::new(ParserConfig { format: SourceFormat::FREE, ..Default::default() }).unwrap().parse_string(&source);
        assert!(results.valid, "{:?}", results.errors);
        let mut rules = (*cobaltite_semantics::Rules::of(Dialect::MicroFocus)).clone();
        rules.unspecified.take("UXJ029=unguaranteed").unwrap();
        let options = cobaltite_semantics::Options { rules: std::sync::Arc::new(rules), ..cobaltite_semantics::Options::of(Dialect::MicroFocus) };
        let model = cobaltite_semantics::analyze(&results.tree.unwrap(), options);
        let utf8 = encoding == "UTF-8";
        let encodings = vec![cobaltite_java::SourceEncoding { utf8, name: encoding.into() }];
        let options = cobaltite_java::Options { utf8, files: vec!["source0.cbl".into()], encodings, ..Default::default() };
        let classes = cobaltite_java::translate(&[&model], options).unwrap_or_else(|e| panic!("{:?}", e.iter().map(|e| &e.text).collect::<Vec<_>>()));
        let shown = if utf8 { "before\nafter\n" } else { "before\n" };
        assert_eq!(in_java(&classes, "euro"), (shown.to_string(), end), "{encoding}");
    }
}

/// Every test of [`REFUSED`] is one of the interpreter.
#[test]
fn refused_are_tests() {
    let cases = [include_str!("../../cobaltite-interp/tests/markup/cases.rs"), include_str!("../../cobaltite-interp/tests/markup/micro_focus.rs")];
    for (name, _) in REFUSED {
        assert!(cases.iter().any(|c| c.contains(&format!("fn {name}()"))), "{name} is not a test of cases.rs or micro_focus.rs");
    }
}

/// XML PARSE (Language Reference of Enterprise COBOL 6.4, SC27-8713-03) is refused before anything is
/// written, also in a program inside of another one.
#[test]
fn xml_parse_is_refused_in_java() {
    let data = "01 d PIC X(20) VALUE '<a>b</a>'.";
    let parses = "M. XML PARSE d PROCESSING PROCEDURE P GOBACK.\nP. DISPLAY XML-EVENT.";
    let inner = format!("{}END PROGRAM I.\n", program(data, parses).replace("PROGRAM-ID. T.", "PROGRAM-ID. I."));
    let outer = format!("{}{inner}END PROGRAM T.\n", program("01 X PIC X.", "CALL 'I' GOBACK."));
    for source in [program(data, parses), outer] {
        let errors = translated(&model_of(&source, Dialect::Ibm).unwrap()).map(|_| ()).unwrap_err();
        assert_eq!(errors, [cobaltite_java::XML_PARSE], "{source}");
    }
}

/// What the Java of a statement looks like: a constant with the names and places, a call with the
/// storage, and the special registers as fields.
#[test]
fn how_the_statements_look() {
    let data = "01 d PIC X(80).\n01 i PIC 9(5).\n01 G.\n 05 A PIC X(3) VALUE 'abc'.";
    let procedure = "JSON GENERATE d FROM G COUNT i ON EXCEPTION DISPLAY 'no' END-JSON JSON PARSE d INTO G XML GENERATE d FROM G NOT ON EXCEPTION DISPLAY 'ok' END-XML GOBACK.";
    let classes = translated(&model_of(&program(data, procedure), Dialect::Ibm).unwrap()).unwrap();
    let java = &classes[0].source;
    for part in [
        "/** JSON GENERATE D FROM G */",
        "/** JSON PARSE D INTO G */",
        "/** XML GENERATE D FROM G */",
        "private static final CobolMarkup.Generate JSON_1 =",
        "private static final CobolMarkup.Parse JSON_2 =",
        "private static final CobolMarkup.Generate XML_3 =",
        "private int jsonCode;",
        "private int jsonStatus;",
        "private int xmlCode;",
        "CobolMarkup.generateOf(",
        "CobolMarkup.parseOf(",
        "jsonCode = CobolMarkup.generate(",
        "jsonStatus = CobolMarkup.status();",
        "if (jsonCode != 0) {",
        "if (xmlCode == 0) {",
    ] {
        assert!(java.contains(part), "{part}\n{java}");
    }
    assert!(classes[0].uses_markup && classes[0].uses_sql);
    let names: Vec<&str> = cobaltite_java::runtime(&classes).iter().map(|r| r.0).collect();
    assert!(names.contains(&"CobolMarkup") && names.contains(&"CobolSql") && names.contains(&"CobolDescription"), "{names:?}");
}

/// `CobolMarkup` and the fields of the special registers are names which no program and no item takes.
#[test]
fn names_of_the_runtime_are_reserved() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. COBOL-MARKUP.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 d PIC X(80).\n01 i PIC 9(5).\n\
                  01 COBOL-MARKUP-DATA.\n 05 JSON--CODE PIC X(3) VALUE 'abc'.\nPROCEDURE DIVISION.\nJSON GENERATE d FROM COBOL-MARKUP-DATA COUNT i DISPLAY d(1:i) JSON-CODE JSON--CODE GOBACK.\n";
    let classes = translated(&model_of(source, Dialect::Ibm).unwrap()).unwrap();
    assert!(classes.iter().all(|c| c.name != "CobolMarkup"), "{:?}", classes.iter().map(|c| &c.name).collect::<Vec<_>>());
    assert_eq!(shown(source, Dialect::Ibm).unwrap(), "{\"COBOL-MARKUP-DATA\":{\"JSON--CODE\":\"abc\"}}000000000abc\n");
}

/// The special registers are the same in a program and those in it (Language Reference of Enterprise
/// COBOL 6.4: they are GLOBAL in the outermost program).
#[test]
fn registers_of_nested_programs() {
    let inner = "IDENTIFICATION DIVISION.\nPROGRAM-ID. I.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 s PIC X(3).\n01 A.\n 02 B PIC X VALUE 'x'.\n\
                 PROCEDURE DIVISION.\nDISPLAY JSON-CODE JSON GENERATE s FROM A XML GENERATE s FROM A GOBACK.\nEND PROGRAM I.\n";
    let outer = format!("{}{inner}END PROGRAM T.\n", program("01 X PIC X.", "MOVE 5 TO JSON-CODE CALL 'I' DISPLAY JSON-CODE ' ' XML-CODE GOBACK."));
    assert_eq!(shown(&outer, Dialect::Ibm).unwrap(), "000000005\n000000001 000000400\n");
}

/// For GnuCOBOL a DISPLAY has NOT ON EXCEPTION, whose statements are always executed
/// (`run.on-exception-after-display`). Java refuses it: without END-DISPLAY it takes the phrase of the
/// statement around it.
#[test]
fn not_on_exception_of_a_display_is_refused() {
    let data = "01 d PIC X(80).\n01 G.\n 05 A PIC X.";
    for procedure in ["DISPLAY 'a' NOT ON EXCEPTION DISPLAY 'b' END-DISPLAY.", "JSON GENERATE d FROM G ON EXCEPTION DISPLAY 'a' NOT ON EXCEPTION DISPLAY 'b' END-JSON."] {
        let errors = translated(&model_of(&program(data, procedure), Dialect::GnuCobol).unwrap()).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| e == "not supported in Java: NOT ON EXCEPTION of a DISPLAY"), "{procedure}: {errors:?}");
    }
}

/// The number of occurrences of a table, in an item which a loop counts with and in COMP, and a count
/// in COMP and COMP-3.
#[test]
fn counts_of_tables() {
    let data = "01 N PIC 99 COMP.\n01 T.\n 02 A PIC X VALUE 'A'.\n 02 E PIC 9 OCCURS 0 TO 3 DEPENDING ON N.\n01 d PIC X(99).\n01 i PIC S9(4) COMP.\n01 j PIC 9(5) COMP-3.";
    let loops = "PERFORM VARYING N FROM 0 BY 1 UNTIL N > 3 IF N > 0 MOVE N TO E(N) END-IF\n\
                 JSON GENERATE d FROM T COUNT i DISPLAY d(1:i) XML GENERATE d FROM T COUNT j DISPLAY d(1:j) END-PERFORM GOBACK.";
    ibm(
        data,
        loops,
        "{\"T\":{\"A\":\"A\",\"E\":[]}}\n<T><A>A</A></T>\n{\"T\":{\"A\":\"A\",\"E\":[1]}}\n<T><A>A</A><E>1</E></T>\n\
         {\"T\":{\"A\":\"A\",\"E\":[1,2]}}\n<T><A>A</A><E>1</E><E>2</E></T>\n{\"T\":{\"A\":\"A\",\"E\":[1,2,3]}}\n<T><A>A</A><E>1</E><E>2</E><E>3</E></T>",
    );
}

const VARIABLE: &str = "01 N PIC S9(4) COMP VALUE 9.\n01 R PIC X(100) VALUE SPACES.\n01 T REDEFINES R.\n 02 A PIC X.\n 02 E PIC X OCCURS 0 TO 3 DEPENDING ON N.\n\
                        01 G.\n 02 B PIC X VALUE 'b'.\n01 d PIC X(80) VALUE '{\"T\":{\"A\":\"x\",\"E\":[\"y\"]}}'.\n01 i PIC 9(4).";

/// More occurrences than OCCURS DEPENDING ON allows, or fewer than none, end the run where the length of the group is found
/// (OCCURS clause, Language Reference of Enterprise COBOL 6.4), before anything is stored: also where the storage goes on
/// after it, and where the table is not looked at.
#[test]
fn occurrences_beyond_the_maximum() {
    for n in ["9", "-1"] {
        for statement in ["JSON GENERATE d FROM T", "JSON GENERATE d FROM T SUPPRESS E", "XML GENERATE d FROM T", "JSON GENERATE T FROM G", "JSON PARSE d INTO T", "JSON PARSE T INTO G"] {
            let procedure = format!("MOVE {n} TO N DISPLAY 'a' {statement} DISPLAY 'b' GOBACK.");
            ibm(VARIABLE, &procedure, &format!("a\nthe number of occurrences in T is {n}, and has to be from 0 to 3"));
        }
    }
}

/// The number of occurrences in an item with a sign, as the usual `PIC S9(4) COMP`.
#[test]
fn occurrences_with_a_sign() {
    ibm(
        VARIABLE,
        "MOVE 1 TO N JSON PARSE d INTO T DISPLAY R(1:4) '|' JSON-CODE MOVE 2 TO N MOVE 'z' TO E(2) JSON GENERATE d FROM T COUNT i DISPLAY d(1:i) GOBACK.",
        "xy  |000000000\n{\"T\":{\"A\":\"x\",\"E\":[\"y\",\"z\"]}}",
    );
}

/// A part of a group whose length depends on an item is refused by the translation.
#[test]
fn part_of_a_group_of_variable_length_is_refused() {
    let source = program(VARIABLE, "JSON PARSE T(1:2) INTO G GOBACK.");
    let errors = translated(&model_of(&source, Dialect::Ibm).unwrap()).map(|_| ()).unwrap_err();
    assert_eq!(errors, ["not supported in Java: a part of T, whose length depends on an item, here"]);
}

/// The statement of a record with many items is more than a constant of Java can have (65535 bytes).
#[test]
fn records_with_many_items() {
    let items: String = (0..300).map(|i| format!(" 02 ITEM-{i} PIC 9(3) VALUE {i}.\n")).collect();
    let data = format!("01 G.\n{items}01 d PIC X(9000).\n01 i PIC 9(5).");
    let all: Vec<String> = (0..300).map(|i| format!("\"ITEM-{i}\":{i}")).collect();
    let json = format!("{{\"G\":{{{}}}}}", all.join(","));
    ibm(&data, "MOVE SPACES TO d JSON GENERATE d FROM G COUNT i DISPLAY d(1:i) INITIALIZE G JSON PARSE d INTO G DISPLAY JSON-CODE ITEM-299 GOBACK.", &format!("{json}\n000000000299"));
}

/// Every storage of numbers, written and read again: what the interpreter shows is what Java shows
/// (`ran`), in hexadecimal and binary floating point too.
#[test]
fn numbers_in_every_storage() {
    let data = "01 G.\n 02 A PIC S9(4)V99 COMP-3.\n 02 B PIC S9(9) COMP.\n 02 C PIC 9(4) COMP-5.\n 02 S PIC S9(3) SIGN LEADING SEPARATE.\n 02 F COMP-1.\n 02 H COMP-2.\n 02 L PIC SV9(3).\n 02 K PIC ZZ9.99.\n\
                01 d PIC X(300).\n01 i PIC 9(5).";
    let fill = "MOVE -12.5 TO A MOVE -70000 TO B MOVE 9 TO C MOVE -7 TO S MOVE 1.5 TO F MOVE -0.1 TO H MOVE 3.25 TO K MOVE -.125 TO L MOVE SPACES TO d";
    let procedure = format!("{fill} JSON GENERATE d FROM G COUNT i DISPLAY d(1:i) INITIALIZE G JSON PARSE d INTO G DISPLAY JSON-CODE JSON-STATUS XML GENERATE d FROM G COUNT i DISPLAY d(1:i) GOBACK.");
    let text = shown(&program(data, &procedure), Dialect::Ibm).unwrap();
    assert!(text.contains("\"A\":-12.5") && text.contains("\"B\":-70000") && text.contains("<B>-70000</B>"), "{text}");
}

/// National items and receivers of IBM (JSON GENERATE, JSON PARSE and XML GENERATE in the Language Reference of Enterprise
/// COBOL 6.4), and a group with GROUP-USAGE NATIONAL which gets SPACES in two bytes each. A national receiver is shown by
/// its bytes, and COUNT is in positions for it.
#[test]
fn national_text_in_java() {
    let data = "01 G.\n 05 T PIC N(4).\n 05 J PIC N(4) JUSTIFIED.\n 05 E PIC NN/N VALUE N'xy/z'.\n 05 P GROUP-USAGE NATIONAL.\n 10 Q PIC N(2).\n\
                01 w PIC N(60).\n01 wx REDEFINES w PIC X(120).\n01 d PIC X(200).\n01 c PIC 9(4).";
    let fill = "MOVE N'aé' TO T MOVE N'b' TO J MOVE SPACES TO P";
    let json = r#"{"G":{"T":"aé","J":"b","E":"xy/z","P":{"Q":" "}}}"#;
    ibm(data, &format!("{fill} JSON GENERATE d FROM G COUNT c DISPLAY c d(1:c)."), &format!("0050{json}"));
    ibm(data, &format!("{fill} XML GENERATE d FROM G COUNT c WITH ENCODING 1208 DISPLAY d(1:c)."), "<G><T>aé</T><J>b</J><E>xy/z</E><P><Q> </Q></P></G>");
    let wide: String = r#"{"G":{"E":"xy/z"}}"#.chars().map(|c| format!("\0{c}")).collect();
    ibm(data, &format!("{fill} JSON GENERATE w FROM G COUNT c WITH ENCODING 1200 SUPPRESS T J P DISPLAY c wx(1:36)."), &format!("0018{wide}"));
    ibm(
        data,
        &format!("{fill} MOVE '{{\"G\":{{\"T\":\"é€\",\"J\":\"zz\",\"E\":\"123\",\"P\":{{\"Q\":17}}}}}}' TO d JSON PARSE d INTO G DISPLAY JSON-CODE JSON-STATUS JSON GENERATE d FROM G COUNT c DISPLAY d(1:c)."),
        "000000000000000000\n{\"G\":{\"T\":\"é€\",\"J\":\"zz\",\"E\":\"12/3\",\"P\":{\"Q\":\"17\"}}}",
    );
}

/// A MOVE to a national-edited item is refused by the translation, which has no editing of characters of two bytes, and so is a
/// number with USAGE NATIONAL by itself; their groups are written and read.
#[test]
fn national_edited_items_and_numbers_are_refused_by_themselves() {
    let data = "01 G.\n 05 E PIC NN/N.\n 05 M PIC S9(3)V9 USAGE NATIONAL SIGN TRAILING SEPARATE VALUE -12.5.\n01 d PIC X(80).\n01 i PIC 9(4).";
    for (statement, expected) in [("MOVE N'xyz' TO E", "MOVE to the national-edited item E"), ("MOVE 1 TO M", "M, a number with USAGE NATIONAL")] {
        let errors = translated(&model_of(&program(data, &format!("{statement} JSON GENERATE d FROM G GOBACK.")), Dialect::Ibm).unwrap()).map(|_| ()).unwrap_err();
        assert!(errors.iter().any(|e| *e == format!("not supported in Java: {expected}")), "{statement}: {errors:?}");
    }
    ibm(
        data,
        "MOVE '{\"G\":{\"E\":\"abc\",\"M\":7.5}}' TO d JSON PARSE d INTO G DISPLAY JSON-CODE JSON GENERATE d FROM G COUNT i DISPLAY d(1:i) GOBACK.",
        "000000000\n{\"G\":{\"E\":\"ab/c\",\"M\":7.5}}",
    );
}

/// An item which overlaps another one of its statement (Language Reference of Enterprise COBOL 6.4)
/// ends the run with the same text, before anything is stored.
#[test]
fn overlapping_items() {
    let data = "01 R.\n 02 G.\n 03 A PIC X(3) VALUE 'abc'.\n 02 d PIC X(60).\n01 S REDEFINES R PIC X(63).\n01 i PIC 9(5).";
    for (procedure, expected) in [
        ("DISPLAY 'a' JSON GENERATE S FROM G DISPLAY 'b' GOBACK.", "S overlaps another item of the same statement"),
        ("DISPLAY 'a' XML GENERATE S FROM G DISPLAY 'b' GOBACK.", "S overlaps another item of the same statement"),
        ("DISPLAY 'a' JSON PARSE S INTO G DISPLAY 'b' GOBACK.", "S overlaps G"),
    ] {
        let text = shown(&program(data, procedure), Dialect::Ibm).unwrap();
        assert!(text.starts_with("a\n") && text.contains(expected) && !text.contains("\nb"), "{procedure}: {text}");
    }
    // Next to each other is no overlap.
    ibm(data, "JSON GENERATE d FROM G COUNT i DISPLAY d(1:i) GOBACK.", "{\"G\":{\"A\":\"abc\"}}");
}
