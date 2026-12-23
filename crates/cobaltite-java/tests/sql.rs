//! EXEC SQL in Java. The tests are those of the interpreter, crates/cobaltite-interp/tests/sql/cases.rs,
//! which this file includes with a `ran` of its own: it runs each program with the interpreter, which
//! the tests check against the pages of the manuals, and in Java, which has to do the same, byte for
//! byte: what it displays, why it ends, and for each statement what the description records (its text,
//! the dynamic statement, the values of the host variables and SQLCODE). So the rules of
//! `cobaltite_description::sql` and their Java in `CobolSql` stay the same, and a test of the
//! interpreter is a test of Java without being written twice.
//!
//! Needs a JDK (17 or later). The runtime is compiled once, and each program on its own.

use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

#[path = "common/compiler.rs"]
mod compiler;

/// The tests whose programs Java does not run yet, with why. Each has to be taken out when Java
/// does what it tests; a test which is not here and fails in Java fails.
const NOT_YET: &[(&str, &str)] = &[
    ("blocks_of_pl_sql_by_the_interpreter", "the interpreter of PL/SQL (#40) is not in the Java runtime"),
    ("host_tables_in_blocks_by_the_interpreter", "the interpreter of PL/SQL (#40) is not in the Java runtime"),
    ("cursors_and_dynamic_sql_by_the_interpreter", "the interpreter of PL/SQL (#40) is not in the Java runtime"),
    ("rowtype_by_the_interpreter_with_answers", "the interpreter of PL/SQL (#40) is not in the Java runtime"),
    ("session_functions_by_the_interpreter", "the interpreter of PL/SQL (#40) is not in the Java runtime"),
    (
        "sqlrowidget_in_the_default_context_of_pro_cobol",
        "CALL \"SQLROWIDGET\" for the default runtime context, 0 BY VALUE or OMITTED (G 10.2, 4-27): the translation refuses CALL with OMITTED, and `CobolSql.sqllib` is not told how an argument is passed",
    ),
    (
        "gen_sqlca_of_open_esql_guid_f3afccf2",
        "the SQLCA which GEN-SQLCA of OpenESQL adds (GUID-F3AFCCF2) is storage of the program without items, which the lowering gives as places of its own, while the translation declares fields only for items; it refuses the program (`gen_sqlca_is_refused_in_java_guid_f3afccf2`)",
    ),
    (
        "gen_sqlca_own_sqlcode_copied_after_each_statement_bkdbdbesqls015",
        "GEN-SQLCA of OpenESQL, with SQLCODE and SQLSTATE of the program's own (BKDBDBESQLS015): the translation refuses GEN-SQLCA (`gen_sqlca_is_refused_in_java_guid_f3afccf2`)",
    ),
    (
        "gen_sqlca_own_sqlcode_not_known_and_linkage_bkdbdbesqls015",
        "GEN-SQLCA of OpenESQL, with SQLCODE and SQLSTATE of the program's own (BKDBDBESQLS015): the translation refuses GEN-SQLCA (`gen_sqlca_is_refused_in_java_guid_f3afccf2`)",
    ),
    (
        "gen_sqlca_own_sqlcode_sqlstate_defined_by_sqlca_guid_f3afccf2",
        "GEN-SQLCA of OpenESQL, with one of SQLCODE and SQLSTATE of the program's own (GUID-F3AFCCF2): the translation refuses GEN-SQLCA (`gen_sqlca_is_refused_in_java_guid_f3afccf2`)",
    ),
    ("texts_for_the_interpreter_in_the_set_of_nls_lang_guid_372a5104", "the interpreter of PL/SQL (#40) is not in the Java runtime"),
    ("dynamic_text_with_its_codes_by_the_interpreter_guid_372a5104", "the interpreter of PL/SQL (#40) is not in the Java runtime"),
];

/// Where Java says the same as the interpreter in its own words, with why: the test, the text of
/// the interpreter and that of Java. Only for what each does without its own client of Oracle.
const OTHER_WORDS: &[(&str, &str, &str)] = &[(
    "a_database_for_pro_cobol",
    "this was built without Oracle (the cargo feature \"oracle\")",
    "the Oracle JDBC driver (oracle.jdbc.OracleDriver, as in ojdbc11) is not on the class path",
)];

/// Where the runtime is compiled, with the compiler of the tests.
fn runtime() -> &'static Path {
    static FOLDER: OnceLock<PathBuf> = OnceLock::new();
    FOLDER.get_or_init(|| {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sql-runtime-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let mut files = Vec::new();
        for (name, source) in [("Cobol", cobaltite_java::RUNTIME), ("CobolSql", cobaltite_java::SQL), ("CobolDescription", cobaltite_java::DESCRIPTION), ("CobolDatabase", cobaltite_java::DATABASE), ("HexFloat", cobaltite_java::FLOATS), ("Functions", cobaltite_java::FUNCTIONS), (compiler::CLASS, compiler::SOURCE)] {
            files.push(format!("{name}.java"));
            std::fs::write(folder.join(files.last().unwrap()), source).unwrap();
        }
        javac(&folder, &files, None);
        folder
    })
}

fn javac(folder: &Path, files: &[String], classpath: Option<&Path>) {
    let mut c = Command::new("javac");
    c.args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-encoding", "UTF-8", "-Xlint:all", "-Werror"]);
    if let Some(p) = classpath {
        c.arg("-cp").arg(p);
    }
    let made = c.args(files).current_dir(folder).output().expect("Java is needed for this test: javac and java have to be on the PATH");
    let errors = String::from_utf8_lossy(&made.stderr).into_owned() + &String::from_utf8_lossy(&made.stdout);
    assert!(made.status.success(), "in {}:\n{errors}", folder.display());
}

/// The compilers of the test threads (see [`compiler`]), each in a JVM which starts once.
fn servers() -> &'static [std::sync::Mutex<compiler::Server>] {
    static POOL: OnceLock<Vec<std::sync::Mutex<compiler::Server>>> = OnceLock::new();
    POOL.get_or_init(|| compiler::pool(runtime()))
}

/// Compiles the files of `folder` into `output`, against `classpath`, with one of [`servers`].
fn server_javac(folder: &Path, files: &[String], classpath: &Path, output: &Path) -> Result<(), String> {
    let files: Vec<PathBuf> = files.iter().map(|f| folder.join(f)).collect();
    compiler::compile(servers(), classpath, output, &files)
}

/// The classes of each program, compiled once for the same Java sources: a test runs one program
/// with several descriptions of its input, whose Java is the same.
fn compiled(folder: &Path, sources: &[String]) -> PathBuf {
    static CLASSES: OnceLock<std::sync::Mutex<std::collections::HashMap<String, PathBuf>>> = OnceLock::new();
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let key: String = sources.iter().map(|f| format!("{f}\n{}\n", std::fs::read_to_string(folder.join(f)).unwrap())).collect();
    let cache = CLASSES.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    if let Some(dir) = cache.lock().unwrap().get(&key) {
        return dir.clone();
    }
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("sql-classes-{}-{}", std::process::id(), NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    std::fs::create_dir_all(&dir).unwrap();
    if let Err(errors) = server_javac(folder, sources, runtime(), &dir) {
        panic!("in {}:\n{errors}", folder.display());
    }
    cache.lock().unwrap().insert(key, dir.clone());
    dir
}

/// The name of the test which runs, as the threads of the tests are named.
fn test_name() -> String {
    let thread = std::thread::current();
    let name = thread.name().unwrap_or_default();
    name.rsplit("::").next().unwrap_or(name).to_string()
}

/// What the description recorded of a statement, as the Java records it.
fn recorded(s: &cobaltite_interp::Statement) -> serde_json::Value {
    let values: Vec<serde_json::Value> = s.values.iter().map(|(n, v)| serde_json::json!([n, v])).collect();
    serde_json::json!([s.text, s.dynamic, s.executes, values, s.code, s.partial])
}

/// Runs the programs with the interpreter and in Java, and gives what the interpreter does, after
/// checking that Java does the same.
fn ran(models: &[cobaltite_semantics::Model], utf8: bool, description: Option<&str>) -> (String, Result<i32, String>, Option<cobaltite_interp::Described>) {
    let ours = interpreted(models, utf8, description);
    let name = test_name();
    if NOT_YET.iter().any(|(n, _)| *n == name) {
        return ours;
    }
    static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sql-{name}-{n}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let all: Vec<&cobaltite_semantics::Model> = models.iter().collect();
    let files = (0..models.len()).map(|i| format!("source{i}.cbl")).collect();
    let options = cobaltite_java::Options { utf8, files, ..Default::default() };
    let classes = cobaltite_java::translate(&all, options).unwrap_or_else(|e| panic!("{name}: Java refuses the program: {:?}", e.iter().map(|e| &e.text).collect::<Vec<_>>()));
    let names: Vec<String> = classes.iter().map(|c| format!("{}.java", c.name)).collect();
    for (c, file) in classes.iter().zip(&names) {
        std::fs::write(folder.join(file), &c.source).unwrap();
    }
    for (runtime_class, source) in cobaltite_java::runtime(&classes) {
        if !["Cobol", "CobolSql", "CobolDescription", "CobolDatabase", "HexFloat", "Functions"].contains(&runtime_class) {
            std::fs::write(folder.join(format!("{runtime_class}.java")), source).unwrap();
        }
    }
    let others: Vec<String> = cobaltite_java::runtime(&classes).iter().map(|(c, _)| format!("{c}.java")).filter(|f| folder.join(f).exists()).collect();
    let classes_dir = compiled(&folder, &[names.clone(), others].concat());
    let separator = if cfg!(windows) { ";" } else { ":" };
    let classpath = format!("{}{separator}{}", classes_dir.display(), runtime().display());
    let mut java = Command::new("java");
    java.args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC"]);
    java.arg("-cp").arg(&classpath);
    if let Some(text) = description {
        std::fs::write(folder.join("in.toml"), text).unwrap();
        java.arg(format!("-Dcobaltite.input={}", folder.join("in.toml").display()));
    }
    let record = folder.join("statements.txt");
    java.arg(format!("-Dcobaltite.sql.record={}", record.display()));
    let out = java.arg(&classes[0].name).current_dir(&folder).output().unwrap();
    let theirs_out = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    let errors = String::from_utf8_lossy(&out.stderr).replace("\r\n", "\n");
    let theirs: Result<i32, String> = match out.status.code() {
        Some(3) => {
            // As `Cobol.failed` tells it: where, then the text.
            let line = errors.lines().last().unwrap_or_default();
            let text = line.split_once(": ").filter(|(at, _)| at.starts_with("source")).map_or(line, |(_, text)| text);
            Err(text.to_string())
        }
        Some(code) => Ok(code),
        None => Err(format!("ended by a signal: {errors}")),
    };
    let mut different = Vec::new();
    if theirs_out != ours.0 {
        different.push(format!("it displays {:?}, but in Java {theirs_out:?}", ours.0));
    }
    // The same refusal, of a client which each has its own (see [`OTHER_WORDS`]).
    let expected = ours.1.clone().map_err(|e| OTHER_WORDS.iter().filter(|(n, _, _)| *n == name).fold(e, |e, (_, rust, java)| e.replace(rust, java)));
    if theirs != expected {
        different.push(format!("it ends with {:?}, but in Java {theirs:?} ({errors})", ours.1));
    }
    if let Some(d) = &ours.2 {
        let expected: Vec<serde_json::Value> = d.statements().iter().map(recorded).collect();
        let text = std::fs::read_to_string(&record).unwrap_or_default();
        let got: Vec<serde_json::Value> = text.lines().map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{l}: {e}"))).collect();
        if got != expected {
            different.push(format!("the statements are {expected:?}, but in Java {got:?}"));
        }
    }
    assert!(different.is_empty(), "{name}, in {}:\n{}", folder.display(), different.join("\n"));
    let _ = std::fs::remove_dir_all(&folder);
    ours
}

/// T0237: the translation refuses a program with GEN-SQLCA of OpenESQL (GUID-F3AFCCF2), which the interpreter
/// runs (`gen_sqlca_of_open_esql_guid_f3afccf2`, in [`NOT_YET`]): its SQLCA has no data items to declare as fields.
/// T0325: also with SQLCODE and SQLSTATE of the program's own, which get the values of the SQLCA's after each statement
/// in the interpreter (`gen_sqlca_own_sqlcode_copied_after_each_statement_bkdbdbesqls015`, BKDBDBESQLS015).
#[test]
fn gen_sqlca_is_refused_in_java_guid_f3afccf2() {
    for data in ["", "77 SQLSTATE PIC X(5). 01 SQLCODE PIC S9(9) COMP-5."] {
        let source = format!("$SET SQL(GEN-SQLCA)\n{}", source("SQL{DELETE FROM T}. DISPLAY SQLCODE.").replace(SQLCA, data));
        MICRO_FOCUS.with(|m| m.set(true));
        let model = model_with(&source, None);
        MICRO_FOCUS.with(|m| m.set(false));
        let options = cobaltite_java::Options { utf8: true, files: vec!["source0.cbl".into()], ..Default::default() };
        let errors = cobaltite_java::translate(&[&model], options).map(|_| ()).unwrap_err();
        let texts: Vec<&str> = errors.iter().map(|e| e.text.as_str()).collect();
        assert!(texts.iter().any(|t| t.contains("not supported in Java: GEN-SQLCA of OpenESQL")), "{data}: {texts:?}");
    }
}

/// Every test of [`NOT_YET`] is one of the interpreter.
#[test]
fn not_yet_are_tests() {
    let cases = include_str!("../../cobaltite-interp/tests/sql/cases.rs");
    for name in NOT_YET.iter().map(|(n, _)| n).chain(OTHER_WORDS.iter().map(|(n, _, _)| n)) {
        assert!(cases.contains(&format!("fn {name}()")), "{name} is not a test of cases.rs");
    }
}

/// T0133, T0223: a compiler of the tests which writes one line which is no answer fails only the
/// request which meets it. It is replaced at once, and the requests after it get their own
/// answers, so their classes are there when the answer is (out of step, each later request got the
/// `OK` of the one before it, before its own classes were written). What javac says about a source
/// which it does not compile comes back whole.
#[test]
fn a_stray_line_fails_one_request() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sql-stray-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // The class of the compiler is in runtime(); its standard error goes to `dir`.
    std::fs::copy(runtime().join(format!("{}.class", compiler::CLASS)), dir.join(format!("{}.class", compiler::CLASS))).unwrap();
    let mut server = compiler::Server::start(&dir, 0, true);
    let mut compile = |i: usize, text: &str| {
        let folder = dir.join(format!("P{i}"));
        std::fs::create_dir_all(&folder).unwrap();
        let source = folder.join(format!("P{i}.java"));
        std::fs::write(&source, text).unwrap();
        let result = server.request(i, &dir, &folder, &[source]);
        (result, folder.join(format!("P{i}.class")).exists())
    };
    let program = |i: usize| format!("public class P{i} {{\n    public static void main(String[] a) {{\n    }}\n}}\n");
    let (first, _) = compile(0, &program(0));
    let said = first.expect_err("the line out of step fails the request which meets it");
    assert!(said.contains("it answered \"a stray line\" to request 0"), "{said}");
    for i in 1..4 {
        let (result, is_there) = compile(i, &program(i));
        assert!(result.is_ok() && is_there, "P{i}, after the compiler was replaced: {result:?}, class written: {is_there}");
    }
    let (wrong, _) = compile(4, "public class P4 {\n");
    let said = wrong.expect_err("P4 does not compile");
    assert!(said.contains("P4.java") && !said.contains("the compiler of the tests failed"), "{said}");
    drop(compile);
    let _ = std::fs::remove_dir_all(&dir);
}

include!("../../cobaltite-interp/tests/sql/cases.rs");
