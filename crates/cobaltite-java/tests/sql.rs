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
    ("blocks_of_pl_sql_by_the_interpreter", "the interpreter of PL/SQL (#40) is not in the Java runtime"),
    ("host_tables_in_blocks_by_the_interpreter", "the interpreter of PL/SQL (#40) is not in the Java runtime"),
    ("cursors_and_dynamic_sql_by_the_interpreter", "the interpreter of PL/SQL (#40) is not in the Java runtime"),
    ("rowtype_by_the_interpreter_with_answers", "the interpreter of PL/SQL (#40) is not in the Java runtime"),
    ("session_functions_by_the_interpreter", "the interpreter of PL/SQL (#40) is not in the Java runtime"),
    ("open_esql_through_odbc_without_a_driver_bcj1764777205979", "OpenESQL through ODBC is not in the Java runtime yet (T0063 split, part 2: JDBC)"),
    ("connect_through_odbc_bcj1764777205979", "OpenESQL through ODBC is not in the Java runtime yet (T0063 split, part 2: JDBC)"),
    ("sqlcode_of_the_driver_through_odbc_fne1742952527671", "OpenESQL through ODBC is not in the Java runtime yet (T0063 split, part 2: JDBC)"),
    ("select_into_and_cursors_through_odbc_hrdbrhsqlo0b", "OpenESQL through ODBC is not in the Java runtime yet (T0063 split, part 2: JDBC)"),
];

/// Where Java says the same as the interpreter in its own words, with why: the test, the text of
/// the interpreter and that of Java. Only for what each does without its own client of Oracle.
const OTHER_WORDS: &[(&str, &str, &str)] = &[(
    "a_database_for_pro_cobol",
    "this was built without Oracle (the cargo feature \"oracle\")",
    "the Oracle JDBC driver (oracle.jdbc.OracleDriver, as in ojdbc11) is not on the class path",
)];

/// The compiler of the tests, which stays in a JVM of its own: `javac` takes 0.3 s or more to
/// start, and a program compiles in 20 ms. It reads a request on each line of its standard input:
/// the classpath, the folder of the classes, and then the files, separated by tabs. It answers
/// `OK`, or `ERR`, the errors and `END`.
const COMPILER: &str = r#"
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
import javax.tools.*;

public class SqlCompiler {
    public static void main(String[] args) throws IOException {
        JavaCompiler compiler = ToolProvider.getSystemJavaCompiler();
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        PrintWriter out = new PrintWriter(new OutputStreamWriter(System.out, StandardCharsets.UTF_8), true);
        String line;
        while ((line = in.readLine()) != null) {
            String[] parts = line.split("\t");
            List<String> options = new ArrayList<>(Arrays.asList("-encoding", "UTF-8", "-Xlint:all", "-Werror", "-classpath", parts[0], "-d", parts[1]));
            List<File> files = new ArrayList<>();
            for (int i = 2; i < parts.length; i++) {
                files.add(new File(parts[i]));
            }
            DiagnosticCollector<JavaFileObject> diagnostics = new DiagnosticCollector<>();
            boolean ok;
            try (StandardJavaFileManager manager = compiler.getStandardFileManager(diagnostics, null, StandardCharsets.UTF_8)) {
                ok = compiler.getTask(null, manager, diagnostics, options, null, manager.getJavaFileObjectsFromFiles(files)).call();
            }
            if (ok) {
                out.println("OK");
            } else {
                out.println("ERR");
                for (Diagnostic<? extends JavaFileObject> d : diagnostics.getDiagnostics()) {
                    if (d.getKind() != Diagnostic.Kind.NOTE) {
                        out.println(d.toString().replace('\n', ' '));
                    }
                }
                out.println("END");
            }
        }
    }
}
"#;

/// Where the runtime is compiled, with the compiler of the tests.
fn runtime() -> &'static Path {
    static FOLDER: OnceLock<PathBuf> = OnceLock::new();
    FOLDER.get_or_init(|| {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sql-runtime-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let mut files = Vec::new();
        for (name, source) in [("Cobol", cobaltite_java::RUNTIME), ("CobolSql", cobaltite_java::SQL), ("CobolDescription", cobaltite_java::DESCRIPTION), ("CobolDatabase", cobaltite_java::DATABASE), ("HexFloat", cobaltite_java::FLOATS), ("Functions", cobaltite_java::FUNCTIONS), ("SqlCompiler", COMPILER)] {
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

/// A compiler of [`COMPILER`], which runs, and the pipes to it.
struct Server {
    child: std::process::Child,
    input: std::process::ChildStdin,
    output: std::io::BufReader<std::process::ChildStdout>,
}

/// The compilers of the test threads: as many as threads of the tests, at most 8, each in a JVM
/// which starts once.
fn servers() -> &'static Vec<std::sync::Mutex<Server>> {
    static POOL: OnceLock<Vec<std::sync::Mutex<Server>>> = OnceLock::new();
    POOL.get_or_init(|| {
        let n = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8);
        (0..n)
            .map(|_| {
                let mut child = Command::new("java")
                    .args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-cp"])
                    .arg(runtime())
                    .arg("SqlCompiler")
                    .stdin(std::process::Stdio::piped())
                    .stdout(std::process::Stdio::piped())
                    .spawn()
                    .expect("Java is needed for this test: javac and java have to be on the PATH");
                let input = child.stdin.take().unwrap();
                let output = std::io::BufReader::new(child.stdout.take().unwrap());
                std::sync::Mutex::new(Server { child, input, output })
            })
            .collect()
    })
}

/// Compiles the files of `folder` into `output`, against `classpath`, with one of [`servers`].
fn server_javac(folder: &Path, files: &[String], classpath: &Path, output: &Path) -> Result<(), String> {
    use std::io::{BufRead, Write};
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let pool = servers();
    let mut server = pool[NEXT.fetch_add(1, Ordering::Relaxed) % pool.len()].lock().unwrap();
    let mut request = format!("{}\t{}", classpath.display(), output.display());
    for f in files {
        request.push('\t');
        request.push_str(&folder.join(f).display().to_string());
    }
    request.push('\n');
    server.input.write_all(request.as_bytes()).and_then(|()| server.input.flush()).map_err(|e| format!("the compiler: {e}"))?;
    let mut answer = String::new();
    server.output.read_line(&mut answer).map_err(|e| format!("the compiler: {e}"))?;
    let _ = &server.child;
    match answer.trim_end() {
        "OK" => Ok(()),
        "ERR" => {
            let mut errors = String::new();
            loop {
                let mut line = String::new();
                server.output.read_line(&mut line).map_err(|e| format!("the compiler: {e}"))?;
                if line.trim_end() == "END" {
                    break;
                }
                errors.push_str(&line);
            }
            Err(errors)
        }
        other => Err(format!("the compiler said {other:?}")),
    }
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

/// Every test of [`NOT_YET`] is one of the interpreter.
#[test]
fn not_yet_are_tests() {
    let cases = include_str!("../../cobaltite-interp/tests/sql/cases.rs");
    for name in NOT_YET.iter().map(|(n, _)| n).chain(OTHER_WORDS.iter().map(|(n, _, _)| n)) {
        assert!(cases.contains(&format!("fn {name}()")), "{name} is not a test of cases.rs");
    }
}

include!("../../cobaltite-interp/tests/sql/cases.rs");
