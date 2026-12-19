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

/// The tests whose programs Java does not run yet, with why. Each has to be taken out when Java
/// does what it tests; a test which is not here and fails in Java fails.
const NOT_YET: &[(&str, &str)] = &[
    // BINARY with more than 4 digits (run.binary = "bytes"), which the SQLDA of Pro*COBOL has.
    ("descriptors", "BINARY items of more than 4 digits are refused in Java"),
    ("descriptors_with_arrays", "BINARY items of more than 4 digits are refused in Java"),
    ("describing", "BINARY items of more than 4 digits are refused in Java"),
    ("oracle_method_4", "BINARY items of more than 4 digits are refused in Java"),
    ("oracle_method_4_execute", "BINARY items of more than 4 digits are refused in Java"),
    ("oracle_method_4_fetch_for", "BINARY items of more than 4 digits are refused in Java"),
    ("oracle_sqlda_routines", "the routines of SQLLIB are not in the Java runtime yet"),
    ("sqllib_diagnostics_of_pro_cobol", "the routines of SQLLIB are not in the Java runtime yet"),
    ("literals_in_the_encoding_of_the_source", "characters other than ASCII in data are refused in Java"),
    ("host_text_in_the_character_set_of_the_client", "characters other than ASCII in data are refused in Java"),
    ("var_and_arraylen_of_pro_cobol", "characters other than ASCII in data are refused in Java"),
    ("warnings_of_pro_cobol", "national and DBCS characters are refused in Java"),
    ("ansi_types_of_bytes", "the descriptors of ANSI dynamic SQL are not in the Java runtime yet"),
    ("ansi_dynamic_sql", "the descriptors of ANSI dynamic SQL are not in the Java runtime yet"),
    ("ansi_arrays", "the descriptors of ANSI dynamic SQL are not in the Java runtime yet"),
    ("lobs_of_pro_cobol", "the statements of LOBs are not in the Java runtime yet"),
    ("dynamic_plsql_of_pro_cobol", "the statements of LOBs are not in the Java runtime yet"),
    ("request_boundaries_of_pro_cobol", "the statements of LOBs are not in the Java runtime yet"),
    ("handles_of_pro_cobol", "the statements of LOBs are not in the Java runtime yet"),
    ("a_database_for_pro_cobol", "[database] of the description comes with JDBC"),
    ("text_known_in_part", "bytes of a parameter which the description does not have are not tracked through MOVEs in Java"),
    ("blocks_of_pl_sql_by_the_interpreter", "the interpreter of PL/SQL (#40) is not in the Java runtime"),
    ("blocks_which_give_back_null", "NULL in `sets` of a block of PL/SQL, with its indicators, is not in the Java runtime yet"),
    ("scrolling_of_pro_cobol", "the scrollable cursor of Pro*COBOL without a database, its position and SQLERRD(3), is not in the Java runtime yet"),
    ("returning_of_pro_cobol", "RETURNING of more than one row into host variables which are not tables is not checked in the Java runtime yet"),
    ("defaults_of_pro_cobol", "CURRENT OF on a cursor of more than one table is not checked in the Java runtime yet"),
    ("subquery_as_the_table", "statements which only the database decides (for_the_database) are not in the Java runtime yet"),
];

/// Where the runtime is compiled.
fn runtime() -> &'static Path {
    static FOLDER: OnceLock<PathBuf> = OnceLock::new();
    FOLDER.get_or_init(|| {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sql-runtime-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let mut files = Vec::new();
        for (name, source) in [("Cobol", cobaltite_java::RUNTIME), ("CobolSql", cobaltite_java::SQL), ("CobolDescription", cobaltite_java::DESCRIPTION)] {
            files.push(format!("{name}.java"));
            std::fs::write(folder.join(files.last().unwrap()), source).unwrap();
        }
        javac(&folder, &files, None);
        folder
    })
}

fn javac(folder: &Path, files: &[String], classpath: Option<&Path>) {
    let mut c = Command::new("javac");
    c.args(["-encoding", "UTF-8", "-Xlint:all", "-Werror"]);
    if let Some(p) = classpath {
        c.arg("-cp").arg(p);
    }
    let made = c.args(files).current_dir(folder).output().expect("Java is needed for this test: javac and java have to be on the PATH");
    let errors = String::from_utf8_lossy(&made.stderr).into_owned() + &String::from_utf8_lossy(&made.stdout);
    assert!(made.status.success(), "in {}:\n{errors}", folder.display());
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
        if !["Cobol", "CobolSql", "CobolDescription"].contains(&runtime_class) {
            std::fs::write(folder.join(format!("{runtime_class}.java")), source).unwrap();
        }
    }
    let others: Vec<String> = cobaltite_java::runtime(&classes).iter().map(|(c, _)| format!("{c}.java")).filter(|f| folder.join(f).exists()).collect();
    javac(&folder, &[names.clone(), others].concat(), Some(runtime()));
    let separator = if cfg!(windows) { ";" } else { ":" };
    let classpath = format!("{}{separator}{}", folder.display(), runtime().display());
    let mut java = Command::new("java");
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
    if theirs != ours.1 {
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

/// Every test of [`NOT_YET`] is one of the interpreter.
#[test]
fn not_yet_are_tests() {
    let cases = include_str!("../../cobaltite-interp/tests/sql/cases.rs");
    for (name, _) in NOT_YET {
        assert!(cases.contains(&format!("fn {name}()")), "{name} is not a test of cases.rs");
    }
}

include!("../../cobaltite-interp/tests/sql/cases.rs");
