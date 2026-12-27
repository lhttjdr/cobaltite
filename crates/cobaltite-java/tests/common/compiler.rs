//! The compiler of the JDK in a JVM which stays, for the tests in Java (`common` and `sql.rs`):
//! `javac` takes 0.3 s or more to start, and a program of the tests compiles in 20 ms.
//!
//! [`SOURCE`] reads a request on each line of its standard input: its number, the classpath, the
//! folder of the classes, and then the files, separated by tabs. It answers `OK <number>`, or
//! `ERR <number>`, the messages and `END <number>`.
//!
//! - Its standard output carries only these answers. HotSpot writes its own warnings there too
//!   (its `tty`, such as "CodeCache is full"): `-XX:+DisplayVMOutputToStderr` sends them to
//!   standard error, and `System.out` is standard error as well.
//! - An exception of javac is an answer `ERR`, not the end of the JVM, and javac which fails
//!   without a diagnostic is an answer `ERR` which says so: an `ERR` is never without text.
//! - The number of each answer is checked: an answer is never taken for that of another request.
//!   A compiler which answers anything else, or ends, is replaced at once, and only the request
//!   which met it fails, with what the compiler wrote to standard error. Nothing is tried again.
//!
//! The NIST driver (`apps/cobaltite-cli/tests/nist.rs`) has the same, since one stray line put
//! one of its compilers out of step for good: each later request got the `OK` of the one before
//! (T0133).

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::Mutex;

/// The options for the JVM of `java` in the tests (see `JAVAC_FLAGS` of `common`).
#[cfg(not(windows))]
pub const JAVA_FLAGS: &[&str] = &["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:-UsePerfData"];
/// On Windows a JVM writes messages in the encoding of the system, which LC_ALL does not change, and which may not have
/// Japanese characters; the tests read UTF-8. The names with `sun.` are those before Java 19.
#[cfg(windows)]
pub const JAVA_FLAGS: &[&str] = &[
    "-XX:TieredStopAtLevel=1",
    "-XX:+UseSerialGC",
    "-XX:-UsePerfData",
    "-Dfile.encoding=UTF-8",
    "-Dstdout.encoding=UTF-8",
    "-Dstderr.encoding=UTF-8",
    "-Dsun.stdout.encoding=UTF-8",
    "-Dsun.stderr.encoding=UTF-8",
];

/// The name of the class of [`SOURCE`], and of its file.
pub const CLASS: &str = "TestCompiler";

/// The compiler. With `-Dtest.compiler.stray=true` it writes one line which is no answer before
/// its first answer, for the test of a compiler out of step (`a_stray_line_fails_one_request` of
/// `sql.rs`).
pub const SOURCE: &str = r#"
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
import javax.tools.*;

public class TestCompiler {
    public static void main(String[] args) throws IOException {
        PrintWriter out = new PrintWriter(new OutputStreamWriter(new FileOutputStream(FileDescriptor.out), StandardCharsets.UTF_8), true);
        System.setOut(System.err);
        JavaCompiler compiler = ToolProvider.getSystemJavaCompiler();
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        boolean stray = Boolean.getBoolean("test.compiler.stray");
        String line;
        while ((line = in.readLine()) != null) {
            String[] parts = line.split("\t");
            String id = parts[0];
            List<String> errors = new ArrayList<>();
            boolean ok;
            try {
                List<String> options = new ArrayList<>(Arrays.asList("-encoding", "UTF-8", "-Xlint:all", "-Werror", "-classpath", parts[1], "-d", parts[2]));
                List<File> files = new ArrayList<>();
                for (int i = 3; i < parts.length; i++) {
                    files.add(new File(parts[i]));
                }
                DiagnosticCollector<JavaFileObject> diagnostics = new DiagnosticCollector<>();
                try (StandardJavaFileManager manager = compiler.getStandardFileManager(diagnostics, null, StandardCharsets.UTF_8)) {
                    ok = compiler.getTask(null, manager, diagnostics, options, null, manager.getJavaFileObjectsFromFiles(files)).call();
                }
                for (Diagnostic<? extends JavaFileObject> d : diagnostics.getDiagnostics()) {
                    if (d.getKind() != Diagnostic.Kind.NOTE) {
                        errors.add(d.toString());
                    }
                }
            } catch (Throwable t) {
                t.printStackTrace();
                ok = false;
                errors.add("javac threw " + t);
                for (Throwable c = t.getCause(); c != null; c = c.getCause()) {
                    errors.add("caused by " + c);
                }
            }
            if (!ok && errors.isEmpty()) {
                errors.add("javac failed without a diagnostic");
            }
            if (stray) {
                out.println("a stray line");
                stray = false;
            }
            if (ok) {
                out.println("OK " + id);
            } else {
                out.println("ERR " + id);
                for (String e : errors) {
                    out.println(e.replace('\r', ' ').replace('\n', ' '));
                }
                out.println("END " + id);
            }
        }
    }
}
"#;

/// A compiler of [`SOURCE`] which runs, and the pipes to it. What it writes to its standard error
/// goes to a file, which is shown when it fails.
pub struct Server {
    child: Child,
    input: ChildStdin,
    output: std::io::BufReader<ChildStdout>,
    /// Which of the compilers it is, the folder of its class, and its file of standard error.
    number: usize,
    dir: PathBuf,
    stderr: PathBuf,
}

impl Server {
    /// Starts compiler `number`, whose class is in `dir`; `stray` only for the test of a compiler
    /// out of step (see [`SOURCE`]).
    pub fn start(dir: &Path, number: usize, stray: bool) -> Server {
        // A compiler which is replaced keeps the standard error of the one before it.
        let stderr = dir.join(format!("compiler-{number}.err"));
        let log = std::fs::OpenOptions::new().create(true).append(true).open(&stderr).unwrap();
        let mut child = Command::new("java")
            .args(JAVA_FLAGS)
            .arg("-XX:+DisplayVMOutputToStderr")
            .args(stray.then_some("-Dtest.compiler.stray=true"))
            .arg("-cp")
            .arg(dir)
            .arg(CLASS)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(log)
            .spawn()
            .expect("Java is needed for this test: javac and java have to be on the PATH");
        let input = child.stdin.take().unwrap();
        let output = std::io::BufReader::new(child.stdout.take().unwrap());
        Server { child, input, output, number, dir: dir.to_path_buf(), stderr }
    }

    /// Compiles `files` into `classes` against `classpath` with request `id`; `Err` has what javac
    /// said. A compiler which does not keep to [`SOURCE`] is replaced at once with a new one, so
    /// that no later request meets it; this request gets `Err` with what went wrong and what the
    /// compiler wrote to its standard error. It is not tried again.
    pub fn request(&mut self, id: usize, classpath: &Path, classes: &Path, files: &[PathBuf]) -> Result<(), String> {
        match self.compile(id, classpath, classes, files) {
            Ok(answer) => answer,
            Err(broken) => {
                let said = self.said();
                let (dir, number) = (self.dir.clone(), self.number);
                *self = Server::start(&dir, number, false);
                Err(format!("the compiler of the tests failed: {broken}\n{said}"))
            }
        }
    }

    /// Sends request `id`. The outer `Err` is a compiler which did not keep to [`SOURCE`]; the
    /// inner one what javac said.
    fn compile(&mut self, id: usize, classpath: &Path, classes: &Path, files: &[PathBuf]) -> Result<Result<(), String>, String> {
        let mut request = format!("{id}\t{}\t{}", classpath.display(), classes.display());
        for file in files {
            request.push('\t');
            request.push_str(&file.display().to_string());
        }
        request.push('\n');
        self.input.write_all(request.as_bytes()).and_then(|()| self.input.flush()).map_err(|e| format!("request {id} not sent: {e}"))?;
        let mut line = || -> Result<String, String> {
            let mut line = String::new();
            match self.output.read_line(&mut line) {
                Ok(0) => Err(format!("it ended before it answered request {id}")),
                Ok(_) => Ok(line.trim_end().to_string()),
                Err(e) => Err(format!("its answer to request {id} was not read: {e}")),
            }
        };
        let answer = line()?;
        if answer == format!("OK {id}") {
            return Ok(Ok(()));
        }
        if answer != format!("ERR {id}") {
            return Err(format!("it answered {answer:?} to request {id}"));
        }
        let mut errors = String::new();
        loop {
            let said = line()?;
            if said == format!("END {id}") {
                if errors.is_empty() {
                    return Err(format!("it answered ERR without any message to request {id}"));
                }
                return Ok(Err(errors));
            }
            errors.push_str(&said);
            errors.push('\n');
        }
    }

    /// What it wrote to its standard error, and how it ended if it did.
    fn said(&mut self) -> String {
        let ended = match self.child.try_wait() {
            Ok(Some(status)) => format!("compiler {} ended: {status}\n", self.number),
            _ => format!("compiler {} still runs\n", self.number),
        };
        let text = std::fs::read(&self.stderr).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
        format!("{ended}its standard error ({}):\n{text}", self.stderr.display())
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The compilers of the test threads, as many as threads of the tests and at most 8, whose class
/// is in `dir`.
pub fn pool(dir: &Path) -> Vec<Mutex<Server>> {
    let n = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8);
    (0..n).map(|number| Mutex::new(Server::start(dir, number, false))).collect()
}

/// Compiles `files` into `classes` against `classpath` with one of the compilers of `pool`, in
/// turn; `Err` has what javac said, or what went wrong with the compiler.
pub fn compile(pool: &[Mutex<Server>], classpath: &Path, classes: &Path, files: &[PathBuf]) -> Result<(), String> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    static REQUEST: AtomicUsize = AtomicUsize::new(0);
    let mut server = pool[NEXT.fetch_add(1, Ordering::Relaxed) % pool.len()].lock().unwrap();
    server.request(REQUEST.fetch_add(1, Ordering::Relaxed), classpath, classes, files)
}
