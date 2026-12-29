//! Executes programs with the interpreter and in Java, to compare what they
//! display. Needs a JDK (17 or later).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

mod compiler;

use cobaltite_java::Class;
use cobaltite_parser::{CobolParser, ParserConfig, SourceFormat};
use cobaltite_runtime::functions::Now;
use cobaltite_semantics::Dialect;

/// Calls the `main` of each class, with a line before its output, and after it the code which the system gets, if it is not 0,
/// as [`with_code`] writes it.
const RUNNER: &str = r#"
import java.io.*;

public class Runner {
    public static void main(String[] names) throws Exception {
        // Before Cobol is loaded, which takes the time when the program started from it.
        System.setProperty("cobaltite.clock", "2024-02-29T06:34:05.060Z,-03:30");
        // A run-time error ends only the program which has it.
        Cobol.exits = false;
        PrintStream out = new PrintStream(new FileOutputStream(FileDescriptor.out), false, "ISO-8859-1");
        for (String name : names) {
            ByteArrayOutputStream bytes = new ByteArrayOutputStream();
            System.setOut(new PrintStream(bytes, true, "ISO-8859-1"));
            String failure = "";
            System.setIn(new ByteArrayInputStream("@INPUT".getBytes("ISO-8859-1")));
            Cobol.ended = 0;
            Cobol.Addresses.startAgain();
            Cobol.Environment.startAgain();
            Cobol.Objects.encoding = new String[0];
            Cobol.clock = java.time.Clock.fixed(
                    java.time.Instant.parse("2024-02-29T06:34:05.060Z"), java.time.ZoneOffset.ofHoursMinutes(-3, -30));
            try {
                Class.forName(name).getMethod("main", String[].class).invoke(null, (Object) new String[0]);
                failure = Cobol.ended == 0 ? "" : "ENDED WITH " + Cobol.ended;
            } catch (java.lang.reflect.InvocationTargetException e) {
                failure = "FAILED";
                System.err.println(name + ": " + e.getCause());
            }
            out.print("=== " + name + "\n" + bytes.toString("ISO-8859-1").replace("\r\n", "\n") + failure);
            out.print("\n=== end\n");
        }
        out.flush();
    }
}
"#;

/// Options for the JVM of `javac` and `java` in the tests, as `-J...` for `javac`: on a machine of
/// many cores the just-in-time compiler of a JVM otherwise takes them all for a while, and each
/// program of the tests runs for a moment. With them the same work took 3.6 s of CPU instead of
/// 17.6 s (`objects` of cobaltite-java, EC2, 2026-12-21). The classes `javac` writes are the same.
pub const JAVAC_FLAGS: &[&str] = &["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData"];
pub use compiler::JAVA_FLAGS;

/// What ACCEPT gets: the same for each program.
const INPUT: &str = "Some line\n  12\n00042\n\nthe last line\r\nEND";

/// The time of the [`RUNNER`].
fn now() -> Now {
    Now { year: 2024, month: 2, day: 29, hour: 3, minute: 4, second: 5, hundredths: 6, offset_minutes: -210 }
}

#[allow(dead_code, reason = "Not all tests need it.")]
pub fn source(name: &str, data: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{data}\n\
         PROCEDURE DIVISION.\n{procedure}\n"
    )
}

/// The FILE-CONTROL entries, the FILE SECTION, other data, and the statements.
#[allow(dead_code, reason = "Not all tests need it.")]
pub fn with_files(name: &str, select: &str, files: &str, data: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. {name}.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n{select}\n\
         DATA DIVISION.\nFILE SECTION.\n{files}\nWORKING-STORAGE SECTION.\n{data}\nPROCEDURE DIVISION.\n{procedure}\n"
    )
}

pub fn model(source: &str) -> cobaltite_semantics::Model {
    model_by(source, Dialect::default())
}

pub fn model_by(source: &str, dialect: Dialect) -> cobaltite_semantics::Model {
    model_with(source, cobaltite_semantics::Options::of(dialect))
}

pub fn model_with(source: &str, options: cobaltite_semantics::Options) -> cobaltite_semantics::Model {
    let (tree, source_bytes) = parsed(source);
    cobaltite_semantics::analyze(&tree, cobaltite_semantics::Options { source_bytes, ..options })
}

/// Sources taken as the bytes of files, see [`with_source_files`].
struct SourceFiles {
    folder: PathBuf,
    format: SourceFormat,
    /// How many were read.
    read: usize,
}

thread_local! {
    static SOURCE_FILES: std::cell::RefCell<Option<SourceFiles>> = const { std::cell::RefCell::new(None) };
}

/// What `f` gives, with each source of the programs which it checks taken as the bytes of a file,
/// a byte for each character: U+0000 to U+00FF, and U+0100 to U+01FF for the same bytes, as for
/// X'40' which is not the `@` that [`check_groups`] gives the folder for. The file is read in
/// `encoding` and `format` as `cobaltite run --encoding` and `cobaltite java --encoding` read a
/// file, with `copybooks` in its folder. The reader records the codes of the characters which the
/// encoding has more than one code for (`cobaltite_parser::ParseResults::source_bytes`), and the
/// literals keep them, in Java and in the interpreter alike (T0273).
#[allow(dead_code, reason = "Not all tests need it.")]
pub fn with_source_files<T>(what: &str, encoding: &str, format: SourceFormat, copybooks: &[(&str, &[u8])], f: impl FnOnce() -> T) -> T {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{what}-sources-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    copybooks.iter().for_each(|(name, bytes)| std::fs::write(folder.join(name), bytes).unwrap());
    SOURCE_FILES.with(|s| *s.borrow_mut() = Some(SourceFiles { folder: folder.clone(), format, read: 0 }));
    let made = with_encoding(encoding, || std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)));
    SOURCE_FILES.with(|s| *s.borrow_mut() = None);
    let made = made.unwrap_or_else(|e| std::panic::resume_unwind(e));
    let _ = std::fs::remove_dir_all(&folder);
    made
}

/// The tree of a source, and the codes which its reader recorded: none for text, see [`with_source_files`].
fn parsed(source: &str) -> (std::rc::Rc<cobaltite_core::trees::Tree>, std::sync::Arc<cobaltite_core::sources::SourceBytes>) {
    let from_file = SOURCE_FILES.with(|s| {
        let mut s = s.borrow_mut();
        let s = s.as_mut()?;
        s.read += 1;
        let file = s.folder.join(format!("source{}.cbl", s.read));
        let bytes: Vec<u8> = source.chars().map(|c| u8::try_from(u32::from(c) & !0x100).expect("a source of bytes has characters up to U+01FF")).collect();
        std::fs::write(&file, bytes).unwrap();
        let config = ParserConfig { format: s.format, executing: true, preprocessing: true, copybook_paths: vec![s.folder.clone()], ..Default::default() };
        let results = CobolParser::new(config).unwrap().parse_file(&file).unwrap();
        assert!(results.valid, "{:?}\n{source}", results.errors);
        Some((results.tree.unwrap(), std::sync::Arc::new(results.source_bytes)))
    });
    match from_file {
        Some(parsed) => parsed,
        None => (parsed_text(source), std::sync::Arc::default()),
    }
}

fn parsed_text(source: &str) -> std::rc::Rc<cobaltite_core::trees::Tree> {
    thread_local! {
        static PARSER: CobolParser =
            CobolParser::new(ParserConfig { format: SourceFormat::FREE, executing: true, ..Default::default() }).unwrap();
    }
    let results = PARSER.with(|p| p.parse_string(source));
    assert!(results.valid, "{:?}\n{source}", results.errors);
    results.tree.unwrap()
}

thread_local! {
    /// Rules which the programs of this thread are compiled and interpreted with, in place of those
    /// of the dialect, see [`with_rules`].
    static RULES: std::cell::RefCell<Option<std::sync::Arc<cobaltite_semantics::Rules>>> = const { std::cell::RefCell::new(None) };
}

/// What `f` gives, with these rules for the programs which it checks, in Java and in the
/// interpreter alike.
#[allow(dead_code, reason = "Not all tests need it.")]
pub fn with_rules<T>(rules: cobaltite_semantics::Rules, f: impl FnOnce() -> T) -> T {
    RULES.with(|r| *r.borrow_mut() = Some(rules.into()));
    let made = f();
    RULES.with(|r| *r.borrow_mut() = None);
    made
}

thread_local! {
    /// Environment variables of any bytes for the Java programs of this thread, see [`with_env`].
    static MORE_ENV: std::cell::RefCell<Vec<(String, std::ffi::OsString)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// What `f` gives, with this environment variable for the Java programs which it runs: its value
/// can be bytes which are no characters.
#[allow(dead_code, reason = "Not all tests need it.")]
pub fn with_env<T>(name: &str, value: std::ffi::OsString, f: impl FnOnce() -> T) -> T {
    MORE_ENV.with(|e| e.borrow_mut().push((name.to_string(), value)));
    let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    MORE_ENV.with(|e| e.borrow_mut().clear());
    made.unwrap_or_else(|e| std::panic::resume_unwind(e))
}

/// What `f` gives, with the sources of the programs which it checks read in `encoding`, as `cobaltite
/// run --encoding` and `cobaltite java --encoding` read them: the literals have the bytes of their
/// characters in it, in Java and in the interpreter alike.
#[allow(dead_code, reason = "Not all tests need it.")]
pub fn with_encoding<T>(encoding: &str, f: impl FnOnce() -> T) -> T {
    cobaltite_core::util::set_thread_source_encoding(Some(encoding)).unwrap();
    let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    cobaltite_core::util::set_thread_source_encoding(None).unwrap();
    made.unwrap_or_else(|e| std::panic::resume_unwind(e))
}

/// Whether the sources are read in UTF-8: without [`with_encoding`].
fn is_utf8() -> bool {
    cobaltite_core::util::thread_source_encoding().is_none()
}

/// What the first program of each group displays in Java, and what it says of why it failed, if it
/// does: for what the interpreter of this branch does not do yet, and for what is pinned.
#[allow(dead_code, reason = "Not all tests need it.")]
pub fn java_shown(what: &str, groups: &[Vec<String>], dialect: Dialect) -> Vec<String> {
    // Names of files go to the file system in UTF-8 (sun.jnu.encoding), whatever the machine has.
    let ran = run_in_java(what, groups, &[], dialect, INPUT, &[("LC_ALL", "C.UTF-8")]);
    assert!(ran.ended, "{}", ran.failures);
    let shown = ran
        .classes
        .iter()
        .map(|c| {
            let start = format!("=== {}\n", c.name);
            let out = ran.out.split_once(&start).unwrap().1.split_once("\n=== end\n").unwrap().0;
            // The bytes of the characters which Java wrote, and the message after the name of the class.
            let failed = ran.failures.lines().find_map(|l| l.strip_prefix(&format!("{}: ", c.name))).unwrap_or_default();
            out.to_string() + failed
        })
        .collect();
    let _ = std::fs::remove_dir_all(&ran.folder);
    shown
}

/// What the class `name` of this source writes, which uses the runtime, run with `input`: for tests
/// of what the runtime does alone.
#[allow(dead_code, reason = "Not all tests need it.")]
pub fn java_main(what: &str, name: &str, source: &str, input: &[u8]) -> Vec<u8> {
    use std::io::Write;
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{what}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let file = format!("{name}.java");
    std::fs::write(folder.join(&file), source).unwrap();
    let runtime = runtime_classes();
    compile_in_jvm(&folder, &[file], runtime).unwrap_or_else(|e| panic!("in {}:\n{e}", folder.display()));
    let classpath = std::env::join_paths([folder.as_os_str(), runtime.as_os_str()]).unwrap();
    let mut child = Command::new("java")
        .args(JAVA_FLAGS)
        .arg("-cp")
        .arg(&classpath)
        .arg(name)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("Java is needed for this test: javac and java have to be on the PATH");
    let mut stdin = child.stdin.take().unwrap();
    let input = input.to_vec();
    let writer = std::thread::spawn(move || stdin.write_all(&input).unwrap());
    let ran = child.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(ran.status.success(), "{}", String::from_utf8_lossy(&ran.stderr));
    let _ = std::fs::remove_dir_all(&folder);
    ran.stdout
}

/// The models of sources compiled one after the other, into whose classes which inherit or
/// extend WITH DATA the data of the other class is copied, from a source before them.
pub fn models_together(sources: &[String], dialect: Dialect) -> Result<Vec<cobaltite_semantics::Model>, Vec<String>> {
    let mut trees = Vec::new();
    let mut models = Vec::new();
    let options = || match RULES.with(|r| r.borrow().clone()) {
        Some(rules) => cobaltite_semantics::Options { rules, ..cobaltite_semantics::Options::of(dialect) },
        None => cobaltite_semantics::Options::of(dialect),
    };
    for source in sources {
        let (tree, source_bytes) = parsed(source);
        cobaltite_semantics::inherited::inherit_data(&trees, &tree).map_err(|e| vec![e])?;
        trees.push(tree.clone());
        models.push(cobaltite_semantics::analyze(&tree, cobaltite_semantics::Options { source_bytes, ..options() }));
    }
    Ok(models)
}

pub fn options() -> cobaltite_java::Options {
    cobaltite_java::Options { utf8: is_utf8(), ..Default::default() }
}

#[allow(dead_code, reason = "Not all tests need it.")]
pub fn translated(source: &str) -> Result<Class, Vec<String>> {
    let classes = cobaltite_java::translate(&[&model(source)], options());
    classes.map(|mut c| c.remove(0)).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

pub fn translated_together(sources: &[String], dialect: Dialect) -> Result<Vec<Class>, Vec<String>> {
    let models = models_together(sources, dialect)?;
    let all: Vec<_> = models.iter().collect();
    // As a run-time error tells them.
    let files = (0..sources.len()).map(source_name).collect();
    cobaltite_java::translate(&all, cobaltite_java::Options { files, ..options() }).map_err(|e| e.into_iter().map(|e| e.text).collect())
}

/// The name of source `i` of those which are translated together, as a run-time error tells it.
pub fn source_name(i: usize) -> String {
    format!("source{i}.cbl")
}

/// What the interpreter says when the program fails, as `cobaltite run` tells it, with the sources
/// named as [`source_name`] names them.
#[allow(dead_code, reason = "Not all tests need it.")]
pub fn interpreted_failure(sources: &[String], dialect: Dialect) -> String {
    let models = models_together(sources, dialect).unwrap();
    let lowered: Vec<Vec<cobaltite_ir::Program>> = models.iter().map(|m| cobaltite_ir::lower_debugging(m, cobaltite_ir::Options { utf8: is_utf8(), coverage: false }, false).unwrap()).collect();
    let source_of: Vec<usize> = lowered.iter().enumerate().flat_map(|(i, l)| l.iter().map(move |_| i)).collect();
    let programs = cobaltite_ir::join(lowered);
    let world = cobaltite_interp::World { input: &mut INPUT.as_bytes(), out: &mut Vec::new(), errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
    match cobaltite_interp::run_in(&programs, world) {
        Err(f @ cobaltite_interp::Failure::Program { program, .. }) => format!("{}:{f}", source_name(source_of[program])),
        other => panic!("no failure of a program: {other:?}"),
    }
}

/// What the interpreter displays, and "FAILED" if the program does, for values which a test pins.
#[allow(dead_code, reason = "Not all tests need it.")]
pub fn interpreted_by(sources: &[String], dialect: Dialect) -> String {
    interpreted(sources, dialect, INPUT)
}

/// What the interpreter displays, and "FAILED" if the program does.
fn interpreted(sources: &[String], dialect: Dialect, input: &str) -> String {
    let models = models_together(sources, dialect).unwrap();
    let programs = cobaltite_ir::join(models.iter().map(|m| cobaltite_ir::lower_debugging(m, cobaltite_ir::Options { utf8: is_utf8(), coverage: false }, false).unwrap()).collect());
    interpreted_programs(&programs, input)
}

/// What the interpreter displays of these programs, run from the first, and "FAILED" if it fails.
fn interpreted_programs(programs: &[cobaltite_ir::Program], input: &str) -> String {
    let (text, code) = interpreted_to_the_end(programs, input);
    with_code(text, code)
}

/// What a program displayed, and after it how it ended: "FAILED", or the code which the system gets if it is not 0, so that
/// every comparison of what is displayed compares that too. The [`RUNNER`] writes the same.
pub fn with_code(text: String, code: Option<i32>) -> String {
    match code {
        None => text + "FAILED",
        Some(0) => text,
        Some(code) => format!("{text}ENDED WITH {code}"),
    }
}

/// What the interpreter displays of these programs, run from the first, and the code which the system gets; none if it fails.
fn interpreted_to_the_end(programs: &[cobaltite_ir::Program], input: &str) -> (String, Option<i32>) {
    let mut out = Vec::new();
    let world = cobaltite_interp::World { input: &mut input.as_bytes(), out: &mut out, errors: &mut Vec::new(), now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
    let code = cobaltite_interp::run_in(programs, world).ok();
    (out.into_iter().map(char::from).collect(), code)
}

/// Checks that a program displays the same in Java as with the interpreter and gives the system the same code, which is `expected`.
/// Java runs its own `main`, as `System.exit` there ends the JVM, and with it the [`RUNNER`] before it writes anything.
/// So the two do not have the same surroundings: the interpreter gets [`INPUT`] and the fixed time of [`now`], Java an empty standard
/// input and the real clock. Only for programs which use neither ACCEPT nor the time.
#[allow(dead_code, reason = "Not all tests need it.")]
pub fn check_exit_code(what: &str, source: &str, dialect: Dialect, expected: i32) {
    let sources = [source.to_string()];
    let models = models_together(&sources, dialect).unwrap();
    let programs = cobaltite_ir::join(models.iter().map(|m| cobaltite_ir::lower_debugging(m, cobaltite_ir::Options { utf8: is_utf8(), coverage: false }, false).unwrap()).collect());
    let ours = interpreted_to_the_end(&programs, INPUT);
    assert_eq!(ours.1, Some(expected), "{}", ours.0);
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{what}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    // The first one runs, and calls the others.
    let classes = translated_together(&sources, dialect).unwrap_or_else(|e| panic!("{e:?}\n{source}"));
    let class = &classes[0];
    let files: Vec<String> = classes.iter().map(|c| format!("{}.java", c.name)).collect();
    files.iter().zip(&classes).for_each(|(f, c)| std::fs::write(folder.join(f), &c.source).unwrap());
    let runtime = runtime_classes();
    compile_in_jvm(&folder, &files, runtime).unwrap_or_else(|e| panic!("in {}:\n{e}", folder.display()));
    let classpath = std::env::join_paths([folder.as_os_str(), runtime.as_os_str()]).unwrap();
    let mut java = Command::new("java");
    java.args(["-Xss64m"]).args(JAVA_FLAGS).arg("-cp").arg(&classpath).arg(&class.name).current_dir(&folder);
    let ran = output_in_time(&mut java).expect("Java is needed for this test: javac and java have to be on the PATH");
    let shown: String = ran.stdout.iter().map(|b| *b as char).collect::<String>().replace("\r\n", "\n");
    assert_eq!((shown, ran.status.code()), ours, "in {}:\n{}", folder.display(), String::from_utf8_lossy(&ran.stderr));
    let _ = std::fs::remove_dir_all(&folder);
}

/// [`interpreted_programs`] with what ACCEPT gets in the other tests: for programs lowered otherwise than
/// [`check_groups`] lowers them (sources with different dialects or encodings, `tests/mixed_sources.rs`).
#[allow(dead_code, reason = "Not all tests need it.")]
pub fn interpreted_lowered(programs: &[cobaltite_ir::Program]) -> String {
    interpreted_programs(programs, INPUT)
}

/// What the first of these classes displays in Java, run as [`check_groups`] runs it, and "FAILED" if it fails,
/// as [`interpreted_lowered`] gives it: for classes translated otherwise than [`check_groups`] translates them.
#[allow(dead_code, reason = "Not all tests need it.")]
pub fn java_displayed(what: &str, classes: &[Class]) -> String {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{what}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut files = vec!["Runner.java".to_string()];
    let typed = INPUT.replace('\r', "\\r").replace('\n', "\\n");
    std::fs::write(folder.join(&files[0]), RUNNER.replace("@INPUT", &typed)).unwrap();
    for c in classes {
        files.push(format!("{}.java", c.name));
        std::fs::write(folder.join(files.last().unwrap()), &c.source).unwrap();
    }
    let runtime = runtime_classes();
    compile_in_jvm(&folder, &files, runtime).unwrap_or_else(|e| panic!("in {}:\n{e}", folder.display()));
    let classpath = std::env::join_paths([folder.as_os_str(), runtime.as_os_str()]).unwrap();
    let no_java = "Java is needed for this test: javac and java have to be on the PATH";
    let ran = Command::new("java").args(["-Xss64m"]).args(JAVA_FLAGS).args(["-cp"]).arg(&classpath).arg("Runner").arg(&classes[0].name).current_dir(&folder).output().expect(no_java);
    let failures = String::from_utf8_lossy(&ran.stderr).into_owned();
    assert!(ran.status.success(), "in {}:\n{failures}", folder.display());
    let out: String = ran.stdout.iter().map(|b| *b as char).collect();
    let start = format!("=== {}\n", classes[0].name);
    let shown = out.split_once(&start).and_then(|(_, o)| o.split_once("\n=== end\n")).map(|(o, _)| o.to_string());
    let shown = shown.unwrap_or_else(|| panic!("in {}: {out:?}\n{failures}", folder.display()));
    // It is only of use after a failure.
    let _ = std::fs::remove_dir_all(&folder);
    shown
}

/// What the program displays if it is compiled with the `cobc` of COBALTITE_COBC.
fn with_cobc(folder: &Path, name: &str) -> Option<String> {
    let cobc = std::env::var("COBALTITE_COBC").ok()?;
    let program = folder.join(format!("{name}.exe"));
    let made = Command::new(cobc)
        .args(["-x", "-free", "-w", "-o"])
        .arg(&program)
        .arg(format!("{name}.cbl"))
        .current_dir(folder)
        .output()
        .expect("COBALTITE_COBC is not a compiler");
    assert!(made.status.success(), "{name}: {}", String::from_utf8_lossy(&made.stderr));
    let ran = Command::new(program).output().unwrap();
    Some(String::from_utf8_lossy(&ran.stdout).replace("\r\n", "\n"))
}

/// Checks that all do the same in Java. The programs have different names.
#[allow(dead_code, reason = "Not all tests need it.")]
pub fn check_all(what: &str, sources: &[String]) {
    check_groups(what, &sources.iter().map(|s| vec![s.clone()]).collect::<Vec<_>>(), &[]);
}

/// The same for programs which call each other. The first of each group is
/// the one to start with. `@` stands for the folder for their files, where
/// the given ones are. What they write has to be the same as well.
pub fn check_groups(what: &str, groups: &[Vec<String>], files_there: &[(&str, &[u8])]) {
    check_groups_by(what, groups, files_there, Dialect::default());
}

/// The same by the rules of a compiler.
pub fn check_groups_by(what: &str, groups: &[Vec<String>], files_there: &[(&str, &[u8])], dialect: Dialect) {
    check_groups_with(what, groups, files_there, dialect, INPUT);
}

/// The same with something else for ACCEPT.
#[allow(dead_code, reason = "Not all tests need it.")]
pub fn check_groups_with(what: &str, groups: &[Vec<String>], files_there: &[(&str, &[u8])], dialect: Dialect, input: &str) {
    let Ran { folder, data, classes, out, failures, ended } = run_in_java(what, groups, files_there, dialect, input, &[]);
    assert!(ended, "{failures}");
    let with_folder = |s: &String, n: usize| s.replace('@', &data[n].display().to_string().replace('\\', "/"));
    let mut different = Vec::new();
    for (c, g) in classes.iter().zip(groups) {
        let start = format!("=== {}\n", c.name);
        let theirs = out.split_once(&start).unwrap().1.split_once("\n=== end\n").unwrap().0;
        let ours = interpreted(&g.iter().map(|s| with_folder(s, 0)).collect::<Vec<_>>(), dialect, input);
        // Here the interpreter does as Enterprise COBOL, and Java as GnuCOBOL.
        if ours != theirs && c.notes.iter().any(|n| n.text == cobaltite_java::AGAIN) {
            match with_cobc(&folder, &c.name) {
                Some(out) if out == theirs => continue,
                Some(_) => {}
                None => {
                    eprintln!("not compared, as COBALTITE_COBC is not set: {}", c.name);
                    continue;
                }
            }
        }
        if ours != theirs {
            let at = ours.lines().zip(theirs.lines()).position(|(a, b)| a != b);
            let line = |t: &str| at.map_or(t.to_string(), |n| t.lines().nth(n).unwrap_or_default().to_string());
            different.push(format!("{}: {:?}, but in Java {:?}", c.name, line(&ours), line(theirs)));
        }
    }
    let bytes = |n: usize, name: &std::ffi::OsStr| std::fs::read(data[n].join(name)).ok();
    for n in [0, 1] {
        for f in std::fs::read_dir(&data[n]).unwrap().map(|f| f.unwrap().file_name()) {
            let (a, b) = (bytes(0, &f), bytes(1, &f));
            if a != b && (n == 0 || a.is_none()) {
                let show = |x: Option<Vec<u8>>| x.map(|x| String::from_utf8_lossy(&x).into_owned());
                different.push(format!("file {f:?}: {:?}, but in Java {:?}", show(a), show(b)));
            }
        }
    }
    assert!(different.is_empty(), "in {}:\n{}\n{failures}", folder.display(), different.join("\n"));
    // It is only of use after a failure.
    let _ = std::fs::remove_dir_all(&folder);
}

/// Programs which call each other, translated in the order given and started in Java with the
/// class `start`, which the program of source `first` gets: they do what the interpreter does when
/// the run starts with that source. Gives back what the interpreter displayed.
#[allow(dead_code, reason = "Not all tests need it.")]
pub fn check_group_started_by(what: &str, group: &[String], start: &str, first: usize) -> String {
    let Ran { folder, data, out, failures, ended, .. } = run_in_java_from(what, &[group.to_vec()], &[], Dialect::default(), INPUT, &[], Some(start));
    assert!(ended, "{failures}");
    let theirs = out.split_once(&format!("=== {start}\n")).unwrap().1.split_once("\n=== end\n").unwrap().0;
    let mut order: Vec<String> = group.iter().map(|s| s.replace('@', &data[0].display().to_string().replace('\\', "/"))).collect();
    let started = order.remove(first);
    order.insert(0, started);
    let ours = interpreted(&order, Dialect::default(), INPUT);
    assert_eq!(ours, theirs, "in {}:\n{failures}", folder.display());
    // It is only of use after a failure.
    let _ = std::fs::remove_dir_all(&folder);
    ours
}

/// The programs of the groups as Java ran them.
struct Ran {
    folder: PathBuf,
    /// Where the files of the interpreter and of Java are.
    data: [PathBuf; 2],
    classes: Vec<Class>,
    /// What each displayed, between its name and the end.
    out: String,
    failures: String,
    /// Whether java ended with 0.
    ended: bool,
}

/// The classes of the Java runtime (Cobol, CobolSql, ...), compiled once for the test binary:
/// javac on the 30000 lines of it took about 15 s of CPU each time, for every program tested.
pub fn runtime_classes() -> &'static Path {
    static CLASSES: OnceLock<PathBuf> = OnceLock::new();
    CLASSES.get_or_init(|| {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("java-runtime-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        // Every class of the runtime: a class which uses all of it.
        let every = cobaltite_java::Class {
            name: String::new(),
            source: String::new(),
            table: String::new(),
            notes: Vec::new(),
            uses_files: true,
            uses_keys: true,
            uses_sort: true,
            uses_floats: true,
            uses_functions: true,
            uses_unit_test: true,
            uses_sql: true,
            uses_markup: true,
            uses_library: true,
        };
        let mut files = Vec::new();
        for (name, source) in cobaltite_java::runtime(&[every]) {
            files.push(format!("{name}.java"));
            std::fs::write(folder.join(files.last().unwrap()), source).unwrap();
        }
        files.push(format!("{}.java", compiler::CLASS));
        std::fs::write(folder.join(files.last().unwrap()), compiler::SOURCE).unwrap();
        let no_java = "Java is needed for this test: javac and java have to be on the PATH";
        let made = Command::new("javac").args(JAVAC_FLAGS)
            .args(["-encoding", "UTF-8", "-Xlint:all", "-Werror"])
            .args(&files)
            .current_dir(&folder)
            .output()
            .expect(no_java);
        let errors = String::from_utf8_lossy(&made.stderr).into_owned() + &String::from_utf8_lossy(&made.stdout);
        assert!(made.status.success(), "the Java runtime in {}:\n{errors}", folder.display());
        folder
    })
}

/// Runs a class of Java code beside the runtime and `classes`: what it prints, for each of `runs` with options of Java and arguments. The current folder is a new one.
#[allow(dead_code, reason = "Not all tests need it.")]
pub fn probed(what: &str, name: &str, source: &str, classes: &[Class], runs: &[(&[&str], &[&str])]) -> Vec<String> {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{what}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut files = vec![format!("{name}.java")];
    std::fs::write(folder.join(&files[0]), source).unwrap();
    for c in classes {
        files.push(format!("{}.java", c.name));
        std::fs::write(folder.join(files.last().unwrap()), &c.source).unwrap();
    }
    let path = std::env::join_paths([runtime_classes(), folder.as_path()]).unwrap();
    let made = Command::new("javac").args(JAVAC_FLAGS).args(["-encoding", "UTF-8", "-cp"]).arg(&path).args(&files).current_dir(&folder).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let run = |(options, arguments): &(&[&str], &[&str])| {
        let ran = Command::new("java").args(JAVA_FLAGS).args(*options).arg("-cp").arg(&path).arg(name).args(*arguments).current_dir(&folder).env_remove("COBALTITE_INPUT").output().unwrap();
        assert!(ran.status.success(), "{}", String::from_utf8_lossy(&ran.stderr));
        String::from_utf8(ran.stdout).unwrap().replace("\r\n", "\n")
    };
    let shown = runs.iter().map(run).collect();
    std::fs::remove_dir_all(&folder).unwrap();
    shown
}

/// The compilers of the test threads (see [`compiler`]), each in a JVM which starts once. Each
/// `javac` process of a test took 0.3 s or more just to start; the programs are small.
fn servers() -> &'static [std::sync::Mutex<compiler::Server>] {
    static POOL: OnceLock<Vec<std::sync::Mutex<compiler::Server>>> = OnceLock::new();
    POOL.get_or_init(|| compiler::pool(runtime_classes()))
}

/// Compiles the files of `folder` into it, against `runtime`, with one of [`servers`].
fn compile_in_jvm(folder: &Path, files: &[String], runtime: &Path) -> Result<(), String> {
    let files: Vec<PathBuf> = files.iter().map(|f| folder.join(f)).collect();
    compiler::compile(servers(), runtime, folder, &files)
}

/// Translates the groups, compiles them with the runtime and runs the first program of each.
fn run_in_java(what: &str, groups: &[Vec<String>], files_there: &[(&str, &[u8])], dialect: Dialect, input: &str, env: &[(&str, &str)]) -> Ran {
    run_in_java_from(what, groups, files_there, dialect, input, env, None)
}

/// The same, started with the class `start` of each group instead of its first.
fn run_in_java_from(what: &str, groups: &[Vec<String>], files_there: &[(&str, &[u8])], dialect: Dialect, input: &str, env: &[(&str, &str)], start: Option<&str>) -> Ran {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{what}-{}", std::process::id()));
    let data = ["cobol", "java"].map(|n| folder.join(n));
    for d in &data {
        std::fs::create_dir_all(d).unwrap();
        // A name with a folder, as `a/f.txt`, has its folder made.
        files_there.iter().for_each(|(name, bytes)| {
            std::fs::create_dir_all(d.join(name).parent().unwrap()).unwrap();
            std::fs::write(d.join(name), bytes).unwrap()
        });
    }
    let with_folder = |s: &String, n: usize| s.replace('@', &data[n].display().to_string().replace('\\', "/"));
    let mut classes: Vec<Class> = Vec::new();
    let mut others: Vec<Class> = Vec::new();
    for g in groups {
        let all: Vec<String> = g.iter().map(|s| with_folder(s, 1)).collect();
        let mut made = translated_together(&all, dialect).unwrap_or_else(|e| panic!("{e:?}\n{}", g.join("\n")));
        let first = start.map_or(0, |s| made.iter().position(|c| c.name == s).unwrap_or_else(|| panic!("no class {s}")));
        if !made.is_empty() {
            classes.push(made.remove(first));
        }
        others.extend(made);
    }
    let sources: Vec<String> = groups.iter().map(|g| with_folder(&g[0], 0)).collect();
    let mut files = vec!["Runner.java".to_string()];
    // The classes of the runtime are compiled once, in `runtime_classes`.
    let runtime = runtime_classes();
    let mut all: Vec<Class> = classes.into_iter().chain(others).collect();
    let others = all.split_off(groups.len());
    let classes = all;
    for c in &others {
        files.push(format!("{}.java", c.name));
        std::fs::write(folder.join(files.last().unwrap()), &c.source).unwrap();
    }
    let typed = input.replace('\r', "\\r").replace('\n', "\\n");
    std::fs::write(folder.join(&files[0]), RUNNER.replace("@INPUT", &typed)).unwrap();
    for (c, s) in classes.iter().zip(&sources) {
        std::fs::write(folder.join(format!("{}.cbl", c.name)), s).unwrap();
        files.push(format!("{}.java", c.name));
        std::fs::write(folder.join(files.last().unwrap()), &c.source).unwrap();
    }
    if let Err(errors) = compile_in_jvm(&folder, &files, runtime) {
        panic!("in {}:\n{errors}", folder.display());
    }
    let no_java = "Java is needed for this test: javac and java have to be on the PATH";
    let names = classes.iter().map(|c| &c.name);
    let classpath = std::env::join_paths([folder.as_os_str(), runtime.as_os_str()]).unwrap();
    let mut java = Command::new("java");
    java.args(["-Xss64m"]).args(JAVA_FLAGS).args(["-cp"]).arg(&classpath).arg("Runner").args(names).envs(env.iter().copied()).envs(MORE_ENV.with(|e| e.borrow().clone())).current_dir(&folder);
    let ran = output_in_time(&mut java).expect(no_java);
    let failures = String::from_utf8_lossy(&ran.stderr).into_owned();
    let ended = ran.status.success();
    let out: String = ran.stdout.iter().map(|b| *b as char).collect();
    Ran { folder, data, classes, out, failures, ended }
}

/// The longest that a run may take, so that a program which waits for ever fails its test. Long, as a busy machine is slow.
const LIMIT: std::time::Duration = std::time::Duration::from_secs(600);

/// What the process writes, which is stopped when LIMIT is over.
fn output_in_time(command: &mut Command) -> std::io::Result<std::process::Output> {
    use std::process::Stdio;
    let mut child = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    fn all(mut from: impl std::io::Read + Send + 'static) -> std::thread::JoinHandle<Vec<u8>> {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            let _ = from.read_to_end(&mut bytes);
            bytes
        })
    }
    let (out, errors) = (all(child.stdout.take().unwrap()), all(child.stderr.take().unwrap()));
    let start = std::time::Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if start.elapsed() > LIMIT {
            child.kill()?;
            child.wait()?;
            panic!("the run took longer than {LIMIT:?}: {command:?}");
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    Ok(std::process::Output { status, stdout: out.join().unwrap(), stderr: errors.join().unwrap() })
}

/// What the first of these programs displays in Java, with "FAILED" after it if it fails, and what is written to standard error.
#[allow(dead_code, reason = "Not all tests need it.")]
pub fn java_ran(what: &str, sources: &[String], dialect: Dialect) -> (String, String) {
    let ran = run_in_java(what, &[sources.to_vec()], &[], dialect, INPUT, &[]);
    assert!(ran.ended, "{}", ran.failures);
    let _ = std::fs::remove_dir_all(&ran.folder);
    let shown = ran.out.split_once(&format!("=== {}\n", ran.classes[0].name)).unwrap().1.split_once("\n=== end\n").unwrap().0;
    (shown.to_string(), ran.failures)
}

/// What the programs of the groups say in Java of why they failed, each on a line after its name:
/// for what Java does not do which the interpreter does.
#[allow(dead_code, reason = "Not all tests need it.")]
pub fn java_failures(what: &str, groups: &[Vec<String>], dialect: Dialect) -> String {
    let ran = run_in_java(what, groups, &[], dialect, INPUT, &[]);
    assert!(ran.ended, "{}", ran.failures);
    let _ = std::fs::remove_dir_all(&ran.folder);
    ran.failures
}

/// Runs the programs of the groups in Java with the environment variables `env` besides those of the test: whether
/// all ended with the code 0, and what java wrote to standard error.
#[allow(dead_code, reason = "Not all tests need it.")]
pub fn java_run_with(what: &str, groups: &[Vec<String>], dialect: Dialect, env: &[(&str, &str)]) -> (bool, String) {
    let ran = run_in_java(what, groups, &[], dialect, INPUT, env);
    let _ = std::fs::remove_dir_all(&ran.folder);
    (ran.ended && !ran.out.contains("ENDED WITH "), ran.failures)
}
