//! One program in the three ways, `cobaltite run`, compiled and Java, and what differs.
//!
//! The real commands ([`Kit::commands`]) load the grammars three times for each program, which is most of their time.
//! So a [`worker`] process loads them once and does in process what the commands do: it analyses and lowers the sources, forks
//! for `run`, writes the LLVM IR for clang, and translates to Java. The compiled program and the JVM are processes of their own, with
//! the exit status which a user sees. What differs there counts only when the real commands show it too.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::Duration;

use serde_json::{json, Value};

use super::{compiler, native, short_lines};

/// The files of Micro Focus programs are those of UNIX: without a platform, line sequential files are refused.
const UNIX: &str = "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n";
/// The rules which the own test of a case gives it, where they are others: their names, and what is in the file.
pub const NO_RULES: &str = "none";
pub const ADDRESS_4: &str = "address-4";
pub const FILES_OF_RM: &str = "files-rm";
pub const FILES_OF_HITACHI: &str = "files-hitachi";
const OF_CASES: [(&str, &str); 3] = [
    (ADDRESS_4, "format = 1\nname = 'unix-mf'\nextends = ['MF']\nplatform = 'unix'\n[storage]\naddress = 4\n"),
    (FILES_OF_RM, "format = 1\nname = 'files-rm'\nextends = ['RM']\nplatform = 'unix'\n[run.files]\nassigned-name = 'item-or-name'\nlength-of-record = 'micro-focus'\nrest-of-area = 'spaces'\nstatus = 'ibm'\nrecord-contains = 'fixed'\n"),
    (FILES_OF_HITACHI, include_str!("../hitachi-rules.toml")),
];

/// What ACCEPT gets, the same as in the tests of cobaltite-java.
const INPUT: &str = "Some line\n  12\n00042\n\nthe last line\r\nEND";

/// The longest that one process may take. A program which waits for ever is not compared.
const LIMIT: u32 = 20;

/// Programs which run together, in the order in which they are given.
#[derive(Clone, Debug)]
pub struct Case {
    /// `<file>::<test>#<hash>`.
    pub id: String,
    pub sources: Vec<String>,
    /// As `--dialect` has it.
    pub dialect: String,
    /// Whether only is asked which ways take it: nothing runs.
    pub is_only_read: bool,
    /// Whether only `run` runs it, for [`Outcome::result`].
    pub is_only_run: bool,
    /// The name of its rules, where they are not those which every program of its dialect gets.
    pub rules: Option<String>,
    /// Whether only the ids of coverage are compared with those of the graph ([`ids_of_coverage`]): nothing runs.
    pub is_only_ids: bool,
    /// Whether only `coverage jacoco` is compared with `run --coverage` ([`covered`]).
    pub is_only_covered: bool,
}

impl Case {
    /// In fixed format, unless a line has something in the columns of the sequence number.
    fn is_fixed(&self) -> bool {
        self.sources.iter().flat_map(|s| s.lines()).filter(|l| !l.trim().is_empty()).all(|l| l.len() > 6 && l.chars().take(6).all(|c| c == ' ' || c.is_ascii_digit()))
    }

    /// The sources as the ways get them. Micro Focus refuses a longer line of free format (HRLHLHINTR01U008), and many programs of the tests
    /// are one line: those are parted, only here, so the name and the hash of a program are those of its text in the test. Not parted are the
    /// programs of the tests about that length, which have the page in their names.
    pub fn written(&self) -> Vec<String> {
        // Before 3.0 of Micro Focus 250 characters, which only a dialect with a version asks for.
        let longest = if self.dialect.contains(':') { 250 } else { 256 };
        let is_long = |s: &String| s.lines().any(|l| l.trim_end().len() > longest);
        let is_kept = !self.dialect.starts_with("MF") || self.is_fixed() || self.id.contains("hrlhlhintr01u008");
        self.sources.iter().map(|s| if !is_kept && is_long(s) { short_lines::parted(s) } else { s.clone() }).collect()
    }

    fn has_copies(&self) -> bool {
        self.sources.iter().any(|s| s.to_ascii_uppercase().contains("COPY ") || s.to_ascii_uppercase().contains("REPLACE "))
    }

    /// Whether it cannot run without a description of the input: `tests/sql.rs` of cobaltite-java and the tests of the
    /// interpreter have those with one.
    pub fn needs_a_description(&self) -> bool {
        self.sources.iter().any(|s| {
            let words: Vec<String> = s.split_whitespace().map(str::to_ascii_uppercase).collect();
            words.windows(2).any(|w| w[0] == "EXEC" && ["SQL", "CICS", "DLI"].contains(&w[1].as_str()))
        })
    }

    fn names(&self) -> Vec<String> {
        (0..self.sources.len()).map(|i| format!("../m{i}.cbl")).collect()
    }
}

/// What became of a case.
#[derive(Clone, Debug, Default)]
pub struct Outcome {
    /// The way and what differs in it: `java out+files`. Empty if all is the same.
    pub differs: Vec<String>,
    /// Where only the messages differ: the way, and each line of `run` beside the one which the way has in its place.
    pub messages: Vec<[String; 3]>,
    /// The way and why it does not take the program which `run` takes.
    pub refused: Vec<(String, String)>,
    /// `run` and the ways which ended with an error and showed nothing, whether the command refused the program or it stopped at once.
    pub silent: Vec<String>,
    /// `run` does not take it either.
    pub not_run: bool,
    /// The output of `run` has [`super::generated::END`] as its last line.
    pub is_at_the_end: bool,
    /// Not compared, and why: only what a program is, known before anything runs. What happens to a program which runs is in `differs`.
    pub left_out: Option<String>,
    /// What all of them showed, if something differs.
    pub shown: String,
    /// Of a case which is only run: what `run` did, as [`super::results`] keeps it.
    pub result: Option<String>,
}

impl Outcome {
    fn to_json(&self) -> Value {
        json!({ "differs": self.differs, "messages": self.messages, "refused": self.refused, "silent": self.silent, "not_run": self.not_run, "is_at_the_end": self.is_at_the_end, "left_out": self.left_out, "shown": self.shown, "result": self.result })
    }

    pub fn of_json(v: &Value) -> Outcome {
        let texts = |v: &Value| v.as_array().unwrap().iter().map(|t| t.as_str().unwrap().to_string()).collect::<Vec<_>>();
        Outcome {
            differs: texts(&v["differs"]),
            messages: v["messages"].as_array().unwrap().iter().map(|m| texts(m).try_into().unwrap()).collect(),
            refused: v["refused"].as_array().unwrap().iter().map(texts).map(|t| (t[0].clone(), t[1].clone())).collect(),
            silent: texts(&v["silent"]),
            not_run: v["not_run"].as_bool().unwrap(),
            is_at_the_end: v["is_at_the_end"].as_bool().unwrap(),
            left_out: v["left_out"].as_str().map(String::from),
            shown: v["shown"].as_str().unwrap().to_string(),
            result: v["result"].as_str().map(String::from),
        }
    }
}

/// What a process did, which ended in time.
#[derive(Clone, Debug, PartialEq)]
struct Did {
    status: Option<i32>,
    out: Vec<u8>,
    errors: Vec<u8>,
    files: BTreeMap<String, Vec<u8>>,
}

impl Did {
    fn shown(&self) -> String {
        let names: Vec<&String> = self.files.keys().collect();
        format!("status {:?}, files {names:?}\n--- out\n{}\n--- errors\n{}", self.status, String::from_utf8_lossy(&self.out), String::from_utf8_lossy(&self.errors))
    }

    /// Whether a defect of the program which ran ended it, not the COBOL program: a signal, a panic, a stack without room.
    fn is_broken(&self) -> bool {
        self.status.is_none() || is_broken(&self.errors)
    }

    /// Whether it ended with an error before it showed anything.
    fn is_silent(&self) -> bool {
        !self.is_broken() && self.status != Some(0) && self.out.is_empty()
    }

    fn differs(&self, other: &Did) -> String {
        let parts = [("status", self.status != other.status), ("out", self.out != other.out), ("errors", self.errors != other.errors), ("files", self.files != other.files)];
        parts.iter().filter(|p| p.1).map(|p| p.0).collect::<Vec<_>>().join("+")
    }
}

/// The date of compilation in runs whose results are kept, as `SOURCE_DATE_EPOCH`: 2024-12-25.
pub const A_DAY: &str = "1735084800";
/// The results of a program which has no end, of one which is not the same twice, and of one which came to its end only once: that can be
/// the load of the machine.
pub const NO_END: &str = "no-end - - -";
pub const VARIES: &str = "varies - - -";
pub const LATE: &str = "late - - -";

/// A few digits which tell two texts apart; `-` for none.
fn digits(text: &[u8]) -> String {
    use sha2::Digest;
    if text.is_empty() {
        return "-".into();
    }
    sha2::Sha256::digest(text).iter().take(3).map(|b| format!("{b:02x}")).collect()
}

/// What was written in `folder`, one of a case, without the names of the folders, which are others in each run.
fn anywhere(bytes: &[u8], folder: &Path) -> Vec<u8> {
    let above = folder.parent().unwrap().display().to_string();
    let own = format!("{above}/{}", folder.file_name().unwrap().to_string_lossy());
    let text: String = bytes.iter().map(|b| *b as char).collect();
    text.replace(&own, ".").replace(&above, "..").chars().map(|c| c as u8).collect()
}

/// The result of a program which `run` in `folder` does not take.
fn refused_as(messages: &[String], folder: &Path) -> String {
    format!("refused - {} -", digits(&anywhere(messages.join("\n").as_bytes(), folder)))
}

impl Did {
    /// The status, and digits for the output, the messages with the warnings before them, and the files; the folder has no name in them.
    fn kept(&self, folder: &Path, warned: &[String]) -> String {
        if self.is_broken() {
            // The message has the number of the thread.
            return "panics - - -".into();
        }
        let plain = |bytes: &[u8]| anywhere(bytes, folder);
        let errors = [warned.iter().map(|w| format!("{w}\n")).collect::<String>().into_bytes(), self.errors.clone()].concat();
        // Each case has these two folders.
        let made = self.files.iter().filter(|(name, _)| !["cobol", "java"].contains(&name.as_str()));
        let files: Vec<u8> = made.flat_map(|(name, bytes)| [format!("{name}\n{}\n", plain(bytes).len()).into_bytes(), plain(bytes)].concat()).collect();
        format!("{} {} {} {}", self.status.unwrap(), digits(&plain(&self.out)), digits(&plain(&errors)), digits(&files))
    }
}

/// The messages of Rust and of the JVM for what no program should come to.
fn is_broken(errors: &[u8]) -> bool {
    let text = String::from_utf8_lossy(errors);
    let is_panic = |l: &str| l.starts_with("thread '") && l.contains(" panicked at ");
    text.lines().any(|l| is_panic(l) || l.contains("has overflowed its stack") || l.contains("StackOverflowError") || l.contains("A fatal error has been detected by the Java Runtime"))
}

fn files(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut all = BTreeMap::new();
    for e in fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            all.extend(files(&e.path()).into_iter().map(|(f, bytes)| (format!("{name}/{f}"), bytes)));
        }
        all.insert(name, fs::read(e.path()).unwrap_or_default());
    }
    all
}

/// Without the note on the rules which are only assumed, which `compile` and `java` tell when they translate, not when the program runs,
/// and with the names of the sources as they were given, and without the name of the folder, which each way has for itself.
fn told(errors: &[u8], folder: &Path) -> Vec<u8> {
    let text: String = errors.iter().map(|b| *b as char).collect();
    let above = format!("{}/", folder.parent().unwrap().display());
    let kept = text.lines().filter(|l| !l.starts_with("What the program does may depend on rules which are only assumed")).map(|l| format!("{l}\n")).collect::<String>();
    let own = format!("../{}/", folder.file_name().unwrap().to_string_lossy());
    kept.replace(&above, "../").replace(&own, "./").chars().map(|c| c as u8).collect()
}

/// The process ends when the thread which starts it does, however that ends: an interrupted test leaves nothing behind.
/// With a limit, neither it nor what it starts takes more seconds of a processor.
pub fn guarded(c: &mut Command, limit: Option<u32>) -> &mut Command {
    use std::os::unix::process::CommandExt;
    let parent = std::process::id();
    // SAFETY: only calls of the system, which allocate nothing.
    unsafe { c.pre_exec(move || guard(parent, limit)) }
}

/// [`guarded`] for this process, which `parent` has just made.
fn guard(parent: u32, limit: Option<u32>) -> std::io::Result<()> {
    // SAFETY: the limits are a plain value, which the call reads.
    unsafe {
        if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) != 0 {
            return Err(std::io::Error::last_os_error());
        }
        // The parent ended before the call.
        if libc::getppid() as u32 != parent {
            libc::_exit(1);
        }
        if let Some(limit) = limit {
            let limit = libc::rlimit { rlim_cur: limit.into(), rlim_max: limit.into() };
            if libc::setrlimit(libc::RLIMIT_CPU, &limit) != 0 {
                return Err(std::io::Error::last_os_error());
            }
        }
    }
    Ok(())
}

/// Runs a command in `folder`; none if it did not end in time.
fn output(c: &mut Command, folder: &Path, input: Option<&Path>) -> Option<Output> {
    use std::io::Read;
    use std::os::unix::process::CommandExt;
    let input = input.map_or_else(Stdio::null, |i| Stdio::from(fs::File::open(i).unwrap()));
    c.current_dir(folder).stdin(input).stdout(Stdio::piped()).stderr(Stdio::piped()).env("LC_ALL", "C.UTF-8").env_remove("ORACLE_HOME").process_group(0);
    guarded(c, Some(3 * LIMIT));
    let mut child = c.spawn().unwrap_or_else(|e| panic!("{c:?}: {e}"));
    let group = child.id() as i32;
    let mut errors = child.stderr.take().unwrap();
    let errors = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = errors.read_to_end(&mut bytes);
        bytes
    });
    let (ended, end) = std::sync::mpsc::channel::<()>();
    let watch = std::thread::spawn(move || {
        let late = end.recv_timeout(Duration::from_secs(LIMIT.into())) == Err(std::sync::mpsc::RecvTimeoutError::Timeout);
        if late {
            // SAFETY: a signal to the group of the process, which is not waited for yet, as its output is still open.
            unsafe { libc::kill(-group, libc::SIGKILL) };
        }
        late
    });
    let mut stdout = Vec::new();
    let _ = child.stdout.take().unwrap().read_to_end(&mut stdout);
    let stderr = errors.join().unwrap();
    let status = child.wait().unwrap();
    drop(ended);
    (!watch.join().unwrap()).then_some(Output { status, stdout, stderr })
}

fn did(o: Output, before: &[u8], folder: &Path) -> Did {
    let errors = [before, &o.stderr].concat();
    Did { status: o.status.code(), out: o.stdout, errors: told(&errors, folder), files: files(folder) }
}

/// What is made once: the runtime of Java and that of compiled programs, and the rules.
pub struct Kit {
    pub work: PathBuf,
    rules: PathBuf,
    /// The classes of the runtime.
    runtime: PathBuf,
    /// Their files, which `cobaltite java` writes next to those of the programs.
    of_runtime: BTreeSet<String>,
}

/// The classes of the runtime: those which a class needs that uses all of it.
fn runtime() -> Vec<(&'static str, &'static str)> {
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
    cobaltite_java::runtime(&[every])
}

impl Kit {
    fn at(work: &Path) -> Kit {
        let of_runtime = runtime().into_iter().map(|(name, _)| format!("{name}.java")).collect();
        Kit { work: work.to_path_buf(), rules: work.join("unix-mf.toml"), runtime: work.join("runtime"), of_runtime }
    }

    /// The rule file with which a case runs, beside its dialect.
    fn rules_of(&self, case: &Case) -> Option<PathBuf> {
        match case.rules.as_deref() {
            Some(NO_RULES) => None,
            Some(name) => Some(self.work.join(format!("{name}.toml"))),
            None => (case.dialect == "MF").then(|| self.rules.clone()),
        }
    }

    /// The options for clang are those of `native`, or none if programs cannot be compiled here.
    pub fn new(work: &Path) -> Kit {
        let _ = fs::remove_dir_all(work);
        let kit = Kit::at(work);
        fs::create_dir_all(&kit.runtime).unwrap();
        fs::write(&kit.rules, UNIX).unwrap();
        OF_CASES.iter().for_each(|(name, text)| fs::write(work.join(format!("{name}.toml")), text).unwrap());
        for (name, source) in runtime() {
            fs::write(kit.runtime.join(format!("{name}.java")), source).unwrap();
        }
        let compiler = format!("{}.java", compiler::CLASS);
        fs::write(kit.runtime.join(&compiler), compiler::SOURCE).unwrap();
        let mut javac = Command::new("javac");
        javac.args(["-J-XX:TieredStopAtLevel=1", "-J-XX:+UseSerialGC", "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", &compiler]).args(&kit.of_runtime);
        let made = javac.current_dir(&kit.runtime).output().expect("Java is needed for this test: javac and java have to be on the PATH");
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
        // Only the classes: a source there would be compiled again with each program.
        kit.of_runtime.iter().for_each(|n| fs::remove_file(kit.runtime.join(n)).unwrap());
        kit
    }

    /// The folder of a case, with its sources, and with a folder for each way in which it runs.
    fn folder(&self, name: &str, case: &Case) -> PathBuf {
        let here = self.work.join(name);
        let _ = fs::remove_dir_all(&here);
        for way in ["run", "again", "compiled", "java"] {
            // The tests of cobaltite-java have their files in these two.
            ["cobol", "java"].iter().for_each(|f| fs::create_dir_all(here.join(way).join(f)).unwrap());
        }
        fs::write(here.join("in"), INPUT).unwrap();
        for (name, source) in case.names().iter().zip(case.written()) {
            // `@` is the folder for files in the tests of cobaltite-java.
            fs::write(here.join("run").join(name), source.replace("@/", "./")).unwrap();
        }
        here
    }

    /// Compiles the classes in `<here>/classes` which are not those of the runtime, and runs that of the first program.
    fn java(&self, server: &mut compiler::Server, here: &Path, case: &Case, number: usize, before: &[u8]) -> Result<Option<Did>, String> {
        let classes = here.join("classes");
        let main = self.compiled(server, &classes, case, number)?;
        let path = std::env::join_paths([&classes, &self.runtime]).unwrap();
        let folder = here.join("java");
        let mut java = Command::new("java");
        java.arg("-Xss64m").args(compiler::JAVA_FLAGS).arg("-cp").arg(path).arg(main);
        Ok(output(&mut java, &folder, Some(&here.join("in"))).map(|o| did(o, before, &folder)))
    }

    /// Compiles the classes in this folder which are not those of the runtime, and gives their sources.
    fn javac(&self, server: &mut compiler::Server, classes: &Path, number: usize) -> Result<Vec<PathBuf>, String> {
        let sources: Vec<PathBuf> = fs::read_dir(classes).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "java") && !self.of_runtime.contains(&*p.file_name().unwrap().to_string_lossy())).collect();
        server.request(number, &self.runtime, classes, &sources)?;
        Ok(sources)
    }

    /// Compiles the classes in this folder which are not those of the runtime, and gives the name of that which starts the run.
    fn compiled(&self, server: &mut compiler::Server, classes: &Path, case: &Case, number: usize) -> Result<String, String> {
        let sources = self.javac(server, classes, number)?;
        let started: Vec<String> = sources.iter().filter(|s| fs::read_to_string(s).unwrap().contains("public static void main(")).map(|s| s.file_stem().unwrap().to_string_lossy().into_owned()).collect();
        let simple = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_uppercase();
        let upper = case.sources[0].to_uppercase();
        let (before_first, mut after) = upper.split_once("PROGRAM-ID").unwrap_or_default();
        // A call prototype, `PROGRAM-ID. "f" IS EXTERNAL.`, is no program and has no class (HRLHLHDPF602, PGA-112).
        let is_prototype = |entry: &str| entry.trim_start_matches(['.', ' ']).split(['.', '\n']).next().unwrap_or_default().split_whitespace().any(|w| w == "EXTERNAL");
        while let Some((_, next)) = is_prototype(after).then(|| after.split_once("PROGRAM-ID")).flatten() {
            after = next;
        }
        let after = after.trim_start_matches(['.', ' ', '\n', '\'', '"']);
        // A first program without PROGRAM-ID, which ends before the first one, has the name of its file (HRLHLHPDFX01).
        let id = if before_first.contains("END PROGRAM") {
            simple(case.names()[0].rsplit(['/', '\\']).next().unwrap().split('.').next().unwrap())
        } else {
            simple(after.split(['.', ' ', '\n', '\'', '"']).next().unwrap_or_default())
        };
        let main = if started.len() == 1 { started.first() } else { started.iter().find(|m| simple(m) == id) };
        main.cloned().ok_or_else(|| format!("no class of {id} to start: {started:?}"))
    }

    /// `cobaltite <name>` with the options of a case, without its sources.
    fn command(&self, case: &Case, name: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        c.args(name).args(["--format", if case.is_fixed() { "FIXED" } else { "FREE" }, "--dialect", &case.dialect]).args(case.has_copies().then_some("--preprocess"));
        if let Some(rules) = self.rules_of(case) {
            c.arg("--rules").arg(rules);
        }
        c
    }

    /// The case with the real commands.
    pub fn commands(&self, server: &mut compiler::Server, case: &Case, number: usize) -> Outcome {
        let here = self.folder(&format!("c{number}"), case);
        let command = |name: &str| self.command(case, &[name]);
        let input = here.join("in");
        let run = |folder: &str| output(command("run").args(case.names()), &here.join(folder), Some(&input)).map(|o| did(o, &[], &here.join(folder)));
        let Some(ran) = run("run") else { return no_end() };
        let mut again = || run("again");
        let mut result = Found::of(&ran, &mut again);
        let options = native::options().expect("the workers compile programs");
        let made = output(command("compile").args(options).args(["-o", "../program"]).args(case.names()), &here.join("compiled"), None);
        // Of the sources or of the settings, before anything runs: the same for both.
        let is_same = |made: &Output| !made.status.success() && ran.out.is_empty() && ran.status == made.status.code() && told(&made.stderr, &here.join("compiled")) == ran.errors;
        let not_run = !ran.is_broken() && made.as_ref().is_some_and(is_same);
        result.outcome.not_run = not_run;
        if !not_run && result.is_made("compiled", made.as_ref()) {
            let before = &made.as_ref().unwrap().stderr;
            let done = output(&mut Command::new(here.join("program")), &here.join("compiled"), Some(&input)).map(|o| did(o, before, &here.join("compiled")));
            result.compare("compiled", Ok(done));
        }
        let made = output(command("java").args(["-o", "../classes"]).args(case.names()), &here.join("java"), None);
        let is_refused = made.as_ref().is_some_and(|m| m.status.code() == Some(1) && !is_broken(&m.stderr));
        // The note that no class has a `main`: there is nothing to start. As a refusal, for `not_yet.tsv`; javac has the classes all the same.
        let no_main = made.as_ref().map(|m| String::from_utf8_lossy(&m.stderr).into_owned()).and_then(|e| e.lines().find(|l| l.contains(": note: ") && l.contains(NO_MAIN)).map(String::from));
        if let Some(note) = no_main.filter(|_| !not_run) {
            match self.javac(server, &here.join("classes"), number) {
                Ok(_) => {
                    result.outcome.refused.push(("java".to_string(), without_position(&note).to_string()));
                    result.outcome.silent.push("java".to_string());
                }
                Err(why) => result.tell("java", "not made", &why),
            }
        } else if !(not_run && is_refused) && result.is_made("java", made.as_ref()) {
            if not_run {
                result.accepts();
            } else {
                // The notes are for who reads the classes.
                let before: Vec<u8> = String::from_utf8_lossy(&made.unwrap().stderr).lines().filter(|l| !l.contains(": note: ")).map(|l| format!("{l}\n")).collect::<String>().into_bytes();
                let done = self.java(server, &here, case, number, &before);
                result.compare("java", done);
            }
        }
        let outcome = result.outcome;
        let _ = fs::remove_dir_all(&here);
        outcome
    }
}

/// What the real commands say, where they ran, is what counts. Only a worker sees where the output of a generated program ends.
pub fn settled(worker: Option<Outcome>, real: Option<Outcome>) -> Outcome {
    let worker = worker.unwrap_or_default();
    match real {
        Some(real) => Outcome { is_at_the_end: worker.is_at_the_end, ..real },
        None => worker,
    }
}

/// Whether the snippets of a source which these ways refuse have to run alone: something differs, the source did not come to its
/// end, or other ways refuse it than each of its snippets.
pub fn is_to_be_split(ways: &[&str], o: &Outcome) -> bool {
    let refused: BTreeSet<&str> = o.refused.iter().map(|r| r.0.as_str()).collect();
    !o.differs.is_empty() || !o.is_at_the_end || o.not_run || o.left_out.is_some() || refused != ways.iter().copied().collect()
}

/// `run` itself has no end: nothing to compare with.
fn no_end() -> Outcome {
    Outcome { differs: vec!["run no end".into()], shown: "=== run: no end\n".into(), ..Default::default() }
}

fn left_out(why: &str) -> Outcome {
    Outcome { left_out: Some(why.into()), ..Default::default() }
}

/// What was found of a case, against `run`.
struct Found<'a> {
    ran: &'a Did,
    outcome: Outcome,
    /// `run` once more.
    again: &'a mut dyn FnMut() -> Option<Did>,
    /// Whether it did the same then, once it was asked.
    is_the_same: Option<bool>,
}

impl<'a> Found<'a> {
    fn of(ran: &'a Did, again: &'a mut dyn FnMut() -> Option<Did>) -> Found<'a> {
        let mut found = Found { ran, outcome: Outcome::default(), again, is_the_same: None };
        if ran.is_broken() {
            // The message has the number of the thread, so a second run would never be the same.
            found.tell("run", "panics", "");
            found.is_the_same = Some(true);
        }
        found.outcome.silent.extend(ran.is_silent().then(|| "run".to_string()));
        found
    }

    fn compare(&mut self, way: &str, done: Result<Option<Did>, String>) {
        let (what, shown) = match &done {
            Err(why) => ("not made".to_string(), why.clone()),
            Ok(None) => ("no end".to_string(), String::new()),
            Ok(Some(done)) if done.is_broken() => ("panics".to_string(), done.shown()),
            Ok(Some(done)) => (self.ran.differs(done), done.shown()),
        };
        if matches!(&done, Ok(Some(done)) if done.is_silent()) {
            self.outcome.silent.push(way.to_string());
        }
        if what.is_empty() {
            return;
        }
        // What is wrong whatever `run` does.
        if !["not made", "no end", "panics"].contains(&&*what) && !self.is_the_same_twice() {
            return;
        }
        if let Ok(Some(done)) = done.as_ref().map(|d| d.as_ref().filter(|_| what == "errors")) {
            let (ours, theirs) = (String::from_utf8_lossy(&self.ran.errors), String::from_utf8_lossy(&done.errors));
            let count = ours.lines().count().max(theirs.lines().count());
            let line = |all: &str, i: usize| all.lines().nth(i).unwrap_or_default().to_string();
            self.outcome.messages.extend((0..count).map(|i| [way.to_string(), line(&ours, i), line(&theirs, i)]).filter(|m| m[1] != m[2]));
        }
        self.tell(way, &what, &shown);
    }

    /// Whether there is something to compare with; if not, that is told once.
    fn is_the_same_twice(&mut self) -> bool {
        if self.is_the_same.is_none() {
            let again = (self.again)();
            self.is_the_same = Some(again.as_ref() == Some(self.ran));
            if self.is_the_same == Some(false) {
                self.tell("run", "not the same twice", &again.map_or("no end".into(), |a| a.shown()));
            }
        }
        self.is_the_same == Some(true)
    }

    /// Whether a command made the program of a way; if not, what is wrong is told.
    fn is_made(&mut self, way: &str, made: Option<&Output>) -> bool {
        let Some(made) = made else {
            self.tell(way, "not made in time", "");
            return false;
        };
        let errors = String::from_utf8_lossy(&made.stderr);
        match made.status.code() {
            Some(0) => return true,
            _ if made.status.code().is_none() || is_broken(&made.stderr) => self.tell(way, "panics", &errors),
            Some(1) => self.refuses(way, &errors),
            _ => self.tell(way, "not made", &errors),
        }
        false
    }

    fn tell(&mut self, way: &str, what: &str, shown: &str) {
        if self.outcome.shown.is_empty() {
            self.outcome.shown = format!("=== run: {}\n", self.ran.shown());
        }
        self.outcome.differs.push(format!("{way} {what}"));
        self.outcome.shown.push_str(&format!("=== {way}: {shown}\n"));
    }

    /// Each message is a refusal, whatever its words: `not_yet.tsv` has those with a reason.
    fn refuses(&mut self, way: &str, errors: &str) {
        let is_error = |l: &&str| !l.trim().is_empty() && !l.starts_with("What the program does may depend on") && !l.starts_with("warning: ") && !l.contains(": warning: ") && !l.contains(": note: ");
        let refused: Vec<(String, String)> = errors.lines().filter(is_error).map(|l| (way.to_string(), without_position(l).to_string())).collect();
        if refused.is_empty() {
            return self.tell(way, "not made", errors);
        }
        self.outcome.refused.extend(refused);
        self.outcome.silent.push(way.to_string());
    }

    fn accepts(&mut self) {
        self.tell("java", "takes what run refuses", "");
    }
}

/// Words of the note of `cobaltite java` on a class which cannot start a run.
const NO_MAIN: &str = "no class has a main and none can start a run";

/// The `<file>:<line>:<column>` before a message, if there is one, and the message.
pub fn position(message: &str) -> (Option<&str>, &str) {
    let is_place = |place: &str| place.rsplitn(3, ':').take(2).all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    message.split_once(": ").filter(|(place, _)| is_place(place)).map_or((None, message), |(place, text)| (Some(place), text))
}

pub fn without_position(message: &str) -> &str {
    position(message).1
}

/// Reads `<number> <id>` from the standard input, the case being in `<number>.json`, and answers with a line `@@ <number> <outcome>`.
pub fn worker(work: &Path) {
    let kit = Kit::at(work);
    let mut server = compiler::Server::start(&kit.runtime, std::process::id() as usize, false);
    for line in std::io::stdin().lines() {
        let line = line.unwrap();
        let (number, id) = line.split_once(' ').unwrap();
        let case: Value = serde_json::from_str(&fs::read_to_string(work.join(format!("{number}.json"))).unwrap()).unwrap();
        let sources = case["sources"].as_array().unwrap().iter().map(|s| s.as_str().unwrap().to_string()).collect();
        let case = Case { id: id.to_string(), sources, dialect: case["dialect"].as_str().unwrap().to_string(), is_only_read: case["is_only_read"].as_bool().unwrap(), is_only_run: case["is_only_run"].as_bool().unwrap(), is_only_ids: case["is_only_ids"].as_bool().unwrap(), rules: case["rules"].as_str().map(String::from), is_only_covered: case["is_only_covered"].as_bool().unwrap() };
        let outcome = in_process(&kit, &mut server, &case, number.parse().unwrap());
        println!("@@ {number} {}", outcome.to_json());
        let _ = fs::remove_dir_all(work.join(format!("p{number}")));
    }
}

/// As [`worker`] reads it.
pub fn ask(work: &Path, number: usize, case: &Case) -> String {
    fs::write(work.join(format!("{number}.json")), json!({ "sources": case.sources, "dialect": case.dialect, "is_only_read": case.is_only_read, "is_only_run": case.is_only_run, "is_only_ids": case.is_only_ids, "rules": case.rules, "is_only_covered": case.is_only_covered }).to_string()).unwrap();
    format!("{number} {}\n", case.id)
}

/// The rules by the name which `--dialect` has: a version has those of its dialect, and only ISO 1985 has some of its own.
fn base_of(dialect: &str, syntax: &str) -> Option<cobaltite_semantics::Dialect> {
    use cobaltite_semantics::Dialect;
    if dialect == "ISO:1985" {
        return Some(Dialect::Iso1985);
    }
    let named = |name: &str| Dialect::ALL.into_iter().find(|d| d.name() == name);
    named(dialect).or_else(|| named(syntax))
}

/// The syntax and the rules which `--dialect` gives, with those of UNIX for Micro Focus; or why there are none.
fn settings(kit: &Kit, case: &Case) -> Result<(cobaltite_parser::Dialect, std::sync::Arc<cobaltite_rules::Rules>), String> {
    of_dialect(&case.dialect, kit.rules_of(case).map(|file| file.display().to_string()))
}

/// The rules which the commands take for this dialect.
pub fn rules_of_dialect(dialect: &str) -> Result<(cobaltite_parser::Dialect, std::sync::Arc<cobaltite_rules::Rules>), String> {
    of_dialect(dialect, None)
}

/// `file`: rules of the case's own.
fn of_dialect(dialect: &str, file: Option<String>) -> Result<(cobaltite_parser::Dialect, std::sync::Arc<cobaltite_rules::Rules>), String> {
    let syntax = cobaltite_parser::Dialect::from_name(dialect.strip_suffix("64").unwrap_or(dialect)).ok_or("a dialect which is not known")?;
    let base = base_of(dialect, syntax.name).ok_or("a dialect without rules")?;
    if base.name() != dialect && dialect != "ISO:1985" && !cobaltite_rules::storage_checked(&syntax.full_name()) {
        return Err("a version whose storage rules are not known".into());
    }
    let rules = match file {
        Some(file) => std::sync::Arc::new(cobaltite_rules::Rules::load(&[file], Path::new("")).unwrap()),
        None => cobaltite_rules::Rules::of(base),
    };
    let syntax = syntax.with_rules(&rules).map_err(|e| format!("a dialect whose rules do not load: {e}"))?;
    Ok((syntax, rules.with_syntax(&syntax.full_name())))
}

fn in_process(kit: &Kit, server: &mut compiler::Server, case: &Case, number: usize) -> Outcome {
    use cobaltite_parser::{CobolParser, CodeTarget, ParserConfig, SourceFormat};
    let (syntax, rules) = match settings(kit, case) {
        Ok(both) => both,
        Err(why) => return left_out(&why),
    };
    if case.needs_a_description() && !case.is_only_ids {
        return left_out("EXEC SQL, CICS or DL/I, which needs a description of the input");
    }
    let here = kit.folder(&format!("p{number}"), case);
    let names = case.names();
    std::env::set_current_dir(here.join("run")).unwrap();
    // Why the parser does not take a source.
    let refusals = std::cell::RefCell::new(Vec::new());
    let models = |target: CodeTarget| -> Option<Vec<cobaltite_semantics::Model>> {
        let config = ParserConfig {
            format: if case.is_fixed() { SourceFormat::FIXED } else { SourceFormat::FREE },
            preprocessing: case.has_copies(),
            copybook_paths: if case.has_copies() { cobaltite_copybooks::folders(None, Default::default()) } else { Vec::new() },
            executing: true,
            target,
            dialect: Some(syntax),
            ..Default::default()
        };
        let parser = CobolParser::new(config).unwrap();
        let (mut trees, mut models) = (Vec::new(), Vec::new());
        for name in &names {
            let refuse = |why: String| refusals.borrow_mut().push(format!("{name}:{why}"));
            let results = parser.parse_file(Path::new(name)).map_err(|e| refuse(e.to_string())).ok()?;
            results.errors.iter().for_each(|e| refuse(e.to_string()));
            let tree = results.tree.filter(|_| results.valid)?;
            cobaltite_semantics::inherited::inherit_data(&trees, &tree).map_err(refuse).ok()?;
            trees.push(tree.clone());
            let options = cobaltite_semantics::Options { rules: rules.clone(), byte_order_mark: Some(false), source_bytes: std::sync::Arc::new(results.source_bytes), encoding: Some("utf-8".into()), ..Default::default() };
            models.push(cobaltite_semantics::analyze(&tree, options));
        }
        Some(models)
    };
    // What the analysis and the lowering warn of comes from the same code for all ways; the real commands compare it.
    let forget = || drop(cobaltite_rules::unspecified::take_reached());
    let Some(of_run) = models(CodeTarget::Native) else {
        forget();
        if case.is_only_run {
            return only_run(refused_as(&refusals.take(), &here.join("run")));
        }
        return Outcome { not_run: true, ..Default::default() };
    };
    if case.is_only_ids {
        let outcome = ids_of_coverage(&of_run, &names);
        forget();
        return outcome;
    }
    if case.is_only_covered {
        let of_java = models(CodeTarget::Jvm).map(|models| {
            let models: Vec<&cobaltite_semantics::Model> = models.iter().collect();
            cobaltite_java::translate(&models, cobaltite_java::Options { utf8: true, files: names.clone(), ..Default::default() })
        });
        forget();
        return match of_java {
            Some(Ok(classes)) => covered(kit, server, case, number, &here, &classes),
            _ => left_out("a program which Java does not take"),
        };
    }
    let lowered: Result<Vec<_>, _> = of_run.iter().map(|m| cobaltite_ir::lower(m, cobaltite_ir::Options { utf8: true, coverage: false })).collect();
    if case.is_only_run {
        let warned = |noted: Vec<(cobaltite_rules::unspecified::Notice, u64)>| noted.into_iter().map(|(n, _)| n.text).collect::<Vec<_>>();
        let (lowered, faults) = match lowered {
            Ok(l) => {
                let faults = cobaltite_ir::check_classes(&l).of_run().map(|(source, e)| format!("{}:{e}", names[*source])).collect();
                (l, faults)
            }
            Err(errors) => (Vec::new(), errors.iter().map(|e| e.to_string()).collect::<Vec<_>>()),
        };
        let warned = warned(cobaltite_rules::unspecified::take_reached());
        if !faults.is_empty() {
            return only_run(refused_as(&faults, &here.join("run")));
        }
        let sources: Vec<String> = lowered.iter().zip(&names).flat_map(|(l, n)| l.iter().map(move |_| n.clone())).collect();
        let programs = cobaltite_ir::join(lowered);
        let run = |folder: &str| match forked(&programs, &sources, &here.join(folder), &here.join("in"), a_day) {
            Some(did) => did.kept(&here.join(folder), &warned),
            None => NO_END.to_string(),
        };
        return only_run(of_two(run("run"), || run("again")));
    }
    let lowered = lowered.ok().filter(|l| cobaltite_ir::check_classes(l).of_run().next().is_none());
    forget();
    let of_java = models(CodeTarget::Jvm).map(|models| {
        let models: Vec<&cobaltite_semantics::Model> = models.iter().collect();
        cobaltite_java::translate(&models, cobaltite_java::Options { utf8: true, files: names.clone(), ..Default::default() }).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>())
    });
    forget();
    let of_java = of_java.unwrap_or_else(|| Err(vec!["the parser does not take it".into()]));
    let Some(lowered) = lowered else {
        let differs = if of_java.is_ok() { vec!["java takes what run refuses".to_string()] } else { Vec::new() };
        return Outcome { not_run: true, differs, ..Default::default() };
    };
    let sources: Vec<String> = lowered.iter().zip(&names).flat_map(|(l, n)| l.iter().map(move |_| n.clone())).collect();
    let programs = cobaltite_ir::join(lowered);
    let compiled = cobaltite_llvm::compile(&programs, &sources, &[], &[]).map_err(|e| e.into_iter().map(|e| e.text).collect::<Vec<_>>());
    if case.is_only_read {
        let why = |way: &str, e: Option<Vec<String>>| e.into_iter().flatten().map(|e| (way.to_string(), e)).collect::<Vec<_>>();
        return Outcome { refused: [why("compiled", compiled.err()), why("java", of_java.err())].concat(), ..Default::default() };
    }
    let input = here.join("in");
    let run = |folder: &str| forked(&programs, &sources, &here.join(folder), &input, cobaltite_interp::now);
    let Some(ran) = run("run") else { return no_end() };
    let mut again = || run("again");
    let mut result = Found::of(&ran, &mut again);
    result.outcome.is_at_the_end = String::from_utf8_lossy(&ran.out).trim_end().ends_with(super::generated::END);
    match compiled {
        Err(errors) => result.outcome.refused.extend(errors.into_iter().map(|e| ("compiled".to_string(), e))),
        Ok(ir) => {
            let options = std::env::var("THREE_WAYS_NATIVE").unwrap();
            let (clang, library) = options.split_once('\n').unwrap();
            fs::write(here.join("program.ll"), ir).unwrap();
            let mut c = Command::new(clang);
            c.args(["-O0", "-Wno-override-module", "../program.ll"]).arg(format!("-Wl,-rpath,{}", Path::new(library).parent().unwrap().display())).args([library, "-o", "../program"]);
            c.args(cobaltite_cli::link::LIBRARIES.iter().map(|l| format!("-l{l}")));
            let done = match output(&mut c, &here.join("compiled"), None) {
                Some(made) if made.status.success() => Ok(output(&mut Command::new(here.join("program")), &here.join("compiled"), Some(&input)).map(|o| did(o, &[], &here.join("compiled")))),
                Some(made) => Err(String::from_utf8_lossy(&made.stderr).into_owned()),
                None => Ok(None),
            };
            result.compare("compiled", done);
        }
    }
    match of_java {
        Err(errors) => result.outcome.refused.extend(errors.into_iter().map(|e| ("java".to_string(), e))),
        Ok(classes) => {
            fs::create_dir_all(here.join("classes")).unwrap();
            for c in classes {
                fs::write(here.join("classes").join(format!("{}.java", c.name)), c.source).unwrap();
            }
            let done = kit.java(server, &here, case, number, &[]);
            result.compare("java", done);
        }
    }
    result.outcome
}

/// Writes the reports of JaCoCo for many programs in one JVM: `Main` of its command has no public constructor, so it is in its package.
const REPORTS: &str = "package org.jacoco.cli.internal;\n\npublic class Reports {\n    public static void main(String[] args) throws Exception {\n        var in = new java.io.BufferedReader(new java.io.InputStreamReader(System.in));\n        for (String line = in.readLine(); line != null; line = in.readLine()) {\n            String[] f = line.split(\"\\t\");\n            var said = new java.io.PrintWriter(new java.io.StringWriter());\n            System.out.println(\"@@ \" + new Main(\"report\", f[0], \"--classfiles\", f[1], \"--xml\", f[2]).execute(said, said));\n        }\n    }\n}\n";

struct Reports {
    child: std::process::Child,
    answers: std::io::BufReader<std::process::ChildStdout>,
}

impl Reports {
    fn start(work: &Path, lib: &Path) -> Reports {
        let folder = work.join(format!("reports-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("Reports.java"), REPORTS).unwrap();
        let cli = lib.join("jacococli.jar");
        let made = Command::new("javac").arg("-J-XX:-UsePerfData").arg("-cp").arg(&cli).arg("-d").arg(&folder).arg(folder.join("Reports.java")).output().unwrap();
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
        let path = std::env::join_paths([&folder, &cli]).unwrap();
        let mut java = Command::new("java");
        java.args(compiler::JAVA_FLAGS).arg("-cp").arg(path).arg("org.jacoco.cli.internal.Reports").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        let mut child = guarded(&mut java, None).spawn().unwrap();
        let answers = std::io::BufReader::new(child.stdout.take().unwrap());
        Reports { child, answers }
    }

    /// Whether it is written.
    fn write(&mut self, exec: &Path, classes: &Path, xml: &Path) -> bool {
        use std::io::{BufRead, Write};
        let asked = writeln!(self.child.stdin.as_mut().unwrap(), "{}\t{}\t{}", exec.display(), classes.display(), xml.display());
        let mut answer = String::new();
        while asked.is_ok() && self.answers.read_line(&mut answer).is_ok_and(|n| n > 0) {
            if let Some(code) = answer.trim().strip_prefix("@@ ") {
                return code == "0";
            }
            answer.clear();
        }
        false
    }
}

impl Drop for Reports {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

thread_local! {
    /// The reports of this worker.
    static OF_WORKER: std::cell::RefCell<Option<Reports>> = const { std::cell::RefCell::new(None) };
}

/// Where `jacocoagent.jar` and `jacococli.jar` are.
pub fn jacoco() -> Option<PathBuf> {
    let lib = std::env::var_os("JACOCO_LIB").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join("jacoco/lib")))?;
    ["jacocoagent.jar", "jacococli.jar"].iter().all(|jar| lib.join(jar).is_file()).then_some(lib)
}

/// What `coverage jacoco` tells of a program, each statement, edge, section and paragraph, against what `run --coverage` counts. The numbers are in
/// `result`: told 0, told 1, and those not known by their reasons.
fn covered(kit: &Kit, server: &mut compiler::Server, case: &Case, number: usize, here: &Path, classes: &[cobaltite_java::Class]) -> Outcome {
    let (folder, input) = (here.join("classes"), here.join("in"));
    fs::create_dir_all(&folder).unwrap();
    classes.iter().for_each(|c| fs::write(folder.join(format!("{}.java", c.name)), &c.source).unwrap());
    let main = match kit.compiled(server, &folder, case, number) {
        Ok(main) => main,
        Err(why) => return left_out(&format!("a program without a class to start or which javac does not take: {}", why.lines().next().unwrap_or_default())),
    };
    cobaltite_java::smap::inject_folder(&folder, classes).unwrap();
    let ran = output(kit.command(case, &["run", "--coverage=../run.json"]).args(case.names()), &here.join("run"), Some(&input));
    let (Some(ran), true) = (ran, here.join("run.json").exists()) else { return Outcome { not_run: true, ..Default::default() } };
    let lib = jacoco().expect("the test asks for it");
    let mut java = Command::new("java");
    let agent = format!("-javaagent:{}=destfile={}", lib.join("jacocoagent.jar").display(), here.join("j.exec").display());
    java.arg("-Xss64m").args(compiler::JAVA_FLAGS).arg("-XX:MaxJavaStackTraceDepth=1000000").arg(agent).arg(format!("-Dcobaltite.record={}", here.join("left.txt").display()));
    java.arg("-cp").arg(std::env::join_paths([&folder, &kit.runtime]).unwrap()).arg(main);
    let Some(done) = output(&mut java, &here.join("java"), Some(&input)) else { return left_out("a program without an end in Java") };
    if (done.status.code(), &done.stdout) != (ran.status.code(), &ran.stdout) {
        return left_out("a program which does not do the same twice, or not the same in Java");
    }
    let xml = here.join("j.xml");
    let is_written = OF_WORKER.with(|r| r.borrow_mut().get_or_insert_with(|| Reports::start(&kit.work, &lib)).write(&here.join("j.exec"), &folder, &xml));
    if !is_written {
        return Outcome { differs: vec!["no report of JaCoCo".into()], ..Default::default() };
    }
    let mut command = kit.command(case, &["coverage", "jacoco", "../j.xml", "../classes", "--record", "../left.txt", "-o", "../java.json"]);
    let Some(report) = output(command.args(case.names()), &here.join("run"), None).filter(|o| o.status.success()) else {
        return Outcome { differs: vec!["coverage jacoco fails".into()], ..Default::default() };
    };
    let read = |name: &str| -> Value { serde_json::from_str(&fs::read_to_string(here.join(name)).unwrap()).unwrap() };
    let (ours, theirs) = (read("run.json"), read("java.json"));
    let is_quiet = |doc: &Value| {
        doc["programs"].as_array().is_some_and(|ps| {
            ps.iter().all(|p| ["procedures", "statements", "branches"].iter().all(|k| p[*k].as_array().map_or(true, |all| all.iter().all(|e| e["count"] == 0))))
        })
    };
    if ran.status.code() != Some(0) && is_quiet(&ours) {
        return left_out("a program which run refuses before it starts");
    }
    if ran.status.code() != Some(0) && told(&ran.stderr, &here.join("run")) != told(&done.stderr, &here.join("java")) {
        return left_out("a program whose run and Java end with different messages");
    }
    let (mut differs, mut zeros, mut ones) = (Vec::new(), 0, 0);
    let key = |p: &Value, e: &Value| format!("{} {} {} {} {}", p["id"], e["id"], e["statement"], e["case"], e["position"]);
    for kind in ["procedures", "statements", "branches"] {
        // Entries with one key, as the edges of two conditions at one place, are compared as a multiset of 0 and 1: swapped counts differ.
        let mut counts: BTreeMap<String, [usize; 2]> = BTreeMap::new();
        for p in ours["programs"].as_array().unwrap() {
            p[kind].as_array().unwrap().iter().for_each(|e| {
                counts.entry(key(p, e)).or_default()[usize::from(e["count"] != 0)] += 1;
            });
        }
        for p in theirs["programs"].as_array().unwrap() {
            for e in p[kind].as_array().unwrap() {
                let is_executed = e["count"] != 0;
                if is_executed { ones += 1 } else { zeros += 1 }
                let at = &key(p, e);
                if counts.get_mut(at).and_then(|c| {
                    let n = &mut c[usize::from(is_executed)];
                    (*n > 0).then(|| *n -= 1)
                }).is_none() {
                    differs.push(format!("{at} is told {}", u8::from(is_executed)));
                }
            }
        }
    }
    let mut not_known: BTreeMap<String, usize> = BTreeMap::new();
    for line in String::from_utf8_lossy(&report.stderr).lines() {
        if let Some((counts, why)) = line.split_once(": not known: ").and_then(|(_, l)| l.split_once(". ")) {
            // Each program is started by its own class and has a record of its own: only one which fills the stack or the memory has none that is whole.
            if why.starts_with("Run ") && !why.contains("filled the stack") {
                differs.push(format!("not known: {why}"));
            }
            // A reason which names a run or a class is one for all.
            let why = if why.starts_with("Run ") { why.split(' ').skip(2).collect::<Vec<_>>().join(" ") } else { why.to_string() };
            *not_known.entry(why).or_default() += counts.split(", ").filter_map(|c| c.split(' ').next()?.parse::<usize>().ok()).sum::<usize>();
        }
    }
    Outcome { differs, result: Some(json!({ "zeros": zeros, "ones": ones, "not_known": not_known }).to_string()), ..Default::default() }
}

/// Whether each statement has in coverage the id which it has in the graph: what coverage says of an id has to be of the statement which the graph
/// has at that place. The number of statements is in `result`.
fn ids_of_coverage(models: &[cobaltite_semantics::Model], names: &[String]) -> Outcome {
    let (mut differs, mut count) = (Vec::new(), 0);
    for (model, name) in models.iter().zip(names) {
        let programs = match cobaltite_ir::lower(model, cobaltite_ir::Options { utf8: true, coverage: true }) {
            Ok(programs) => programs,
            Err(errors) => {
                // One which `run` does not take has no coverage. That a statement has no number is a defect.
                differs.extend(errors.iter().filter(|e| e.text.contains("without its number")).map(|e| e.to_string()));
                continue;
            }
        };
        let Some(first) = model.programs.first() else { continue };
        let file = Path::new(name);
        // Nothing here looks at COPIES, so those which are not in the tree are left out.
        let source = cobaltite_graph::Source { unit: "m.cbl", root: Path::new(".."), file, parse_sql: &|_| None, shared_names: &[], storage_unknown: None, is_broken: false, inclusions: &cobaltite_core::trees::Inclusions::default() };
        let graph = cobaltite_graph::build_with(&first.node.root(), model, &source, false);
        let of_graph: BTreeMap<String, (i64, i64)> = graph
            .lines()
            .map(|l| serde_json::from_str::<Value>(&l).unwrap())
            .filter(|v| v["type"] == "node" && v["labels"][0] == "Statement")
            .map(|v| (v["id"].as_str().unwrap().to_string(), (v["properties"]["line"].as_i64().unwrap(), v["properties"]["column"].as_i64().unwrap())))
            .collect();
        let all_ids = cobaltite_graph::program_ids_in(model, "m.cbl", &[]);
        let order = cobaltite_ir::activations::lowered_order(model);
        assert_eq!(order.len(), programs.len());
        for (p, &i) in programs.iter().zip(&order) {
            let ids = cobaltite_cli::ids::statement_ids(&all_ids[i], p);
            count += ids.len();
            for (id, s) in ids.iter().zip(&p.statements) {
                let (here, there) = ((i64::from(s.position.line), i64::from(s.position.column)), of_graph.get(id));
                if there != Some(&here) {
                    differs.push(format!("{id} is at {here:?}, in the graph at {there:?}"));
                }
            }
        }
    }
    Outcome { differs, not_run: count == 0, result: Some(count.to_string()), ..Default::default() }
}

/// The time in a run whose result is kept, which is to be the same on each day: that of [`A_DAY`].
fn a_day() -> cobaltite_runtime::functions::Now {
    cobaltite_runtime::functions::Now { year: 2024, month: 12, day: 25, hour: 13, minute: 14, second: 15, hundredths: 16, offset_minutes: 0 }
}

/// One which is not the same twice says nothing of a change.
fn of_two(first: String, again: impl FnOnce() -> String) -> String {
    if first == NO_END {
        return first;
    }
    match again() {
        second if second == first => first,
        second if second == NO_END => LATE.into(),
        _ => VARIES.into(),
    }
}

fn only_run(result: String) -> Outcome {
    Outcome { result: Some(result), ..Default::default() }
}

/// What `cobaltite run` does with the programs, in a process of its own: the working folder, the standard files, the environment and
/// what the interpreter keeps between statements are those of this run only.
fn forked(programs: &[cobaltite_ir::Program], sources: &[String], folder: &Path, input: &Path, now: fn() -> cobaltite_runtime::functions::Now) -> Option<Did> {
    use std::io::{BufReader, BufWriter, Write};
    use std::os::fd::AsRawFd;
    let above = folder.parent().unwrap();
    let (out, errors) = (above.join("out"), above.join("errors"));
    let parent = std::process::id();
    // SAFETY: only this thread of the worker does anything; the others wait for it or for a process.
    let child = unsafe { libc::fork() };
    assert!(child >= 0, "no process could be made");
    if child == 0 {
        let done = std::panic::catch_unwind(|| {
            let (input, mut out, mut errors) = (fs::File::open(input).unwrap(), fs::File::create(&out).unwrap(), fs::File::create(&errors).unwrap());
            guard(parent, Some(3 * LIMIT)).unwrap();
            // SAFETY: the three are open; what the program starts gets them too.
            unsafe {
                libc::setpgid(0, 0);
                libc::dup2(input.as_raw_fd(), 0);
                libc::dup2(out.as_raw_fd(), 1);
                libc::dup2(errors.as_raw_fd(), 2);
            }
            std::env::set_current_dir(folder).unwrap();
            let mut input = BufReader::new(input);
            let mut told = errors.try_clone().unwrap();
            let result = {
                let mut buffered = BufWriter::new(&mut out);
                let world = cobaltite_interp::World { input: &mut input, out: &mut buffered, errors: &mut errors, now: &now, switches: Vec::new(), arguments: Vec::new(), debugging: false, mcs: None, described: None, terminal: None };
                let result = cobaltite_interp::run_in(programs, world);
                let _ = buffered.flush();
                result
            };
            if let Err(e) = &result {
                let _ = match e {
                    cobaltite_interp::Failure::Program { program, position, .. } => writeln!(told, "{}:{e}", position.file.as_deref().map_or(sources[*program].clone(), cobaltite_core::sources::from_here)),
                    _ => writeln!(told, "{e}"),
                };
            }
            cobaltite_cli::unspecified::lines(&cobaltite_interp::reached()).iter().for_each(|l| drop(writeln!(told, "{l}")));
            result.map_or_else(|failure| failure.status() as u8, |code| code as u8)
        });
        // SAFETY: nothing of the worker is to be done at the end, such as what it has not written yet. 101 is that of a panic.
        unsafe { libc::_exit(done.map_or(101, i32::from)) }
    }
    let mut status = 0;
    let end = std::time::Instant::now() + Duration::from_secs(LIMIT.into());
    let mut pause = 50;
    loop {
        // SAFETY: the child is that of this function, and nobody else waits for it.
        match unsafe { libc::waitpid(child, &mut status, libc::WNOHANG) } {
            0 if std::time::Instant::now() > end => {
                // SAFETY: as above, with what it started.
                unsafe {
                    libc::kill(-child, libc::SIGKILL);
                    libc::waitpid(child, &mut status, 0);
                }
                return None;
            }
            0 => {
                std::thread::sleep(Duration::from_micros(pause));
                pause = (pause * 2).min(5000);
            }
            _ => break,
        }
    }
    let read = |f: &Path| fs::read(f).unwrap_or_default();
    Some(Did { status: libc::WIFEXITED(status).then(|| libc::WEXITSTATUS(status)), out: read(&out), errors: told(&read(&errors), folder), files: files(folder) })
}

/// Made-up results: each of them has to be told.
#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::process::ExitStatusExt;

    fn did(status: Option<i32>, out: &str, errors: &str) -> Did {
        Did { status, out: out.into(), errors: errors.into(), files: BTreeMap::new() }
    }

    fn panic(thread: u32) -> Did {
        did(Some(101), "", &format!("\nthread 'main' ({thread}) panicked at crates/a.rs:1:2:\nindex out of bounds\n"))
    }

    /// `run` twice, then a way.
    fn compared(first: &Did, second: Option<Did>, way: Result<Option<Did>, String>) -> Outcome {
        let mut again = || second.clone();
        let mut found = Found::of(first, &mut again);
        found.compare("java", way);
        found.outcome
    }

    fn made(status: i32, errors: &str) -> Option<Output> {
        Some(Output { status: std::process::ExitStatus::from_raw(status), stdout: Vec::new(), stderr: errors.into() })
    }

    #[test]
    fn a_panic_is_always_a_difference() {
        let good = did(Some(0), "A", "");
        // The number of the thread is another one in the second run.
        assert_eq!(compared(&panic(1), Some(panic(2)), Ok(Some(good.clone()))).differs, ["run panics", "java status+out+errors"]);
        assert_eq!(compared(&panic(1), Some(panic(2)), Ok(Some(panic(3)))).differs, ["run panics", "java panics"], "the same in both is one too");
        assert_eq!(compared(&did(None, "", "\nthread 'main' has overflowed its stack\n"), None, Ok(Some(good.clone()))).differs[0], "run panics");
        assert_eq!(compared(&good, Some(good.clone()), Ok(Some(did(None, "A", "")))).differs, ["java panics"], "a signal");
        assert_eq!(compared(&good, Some(did(Some(0), "B", "")), Ok(Some(panic(1)))).differs, ["java panics"], "whatever run does");
        assert_eq!(compared(&good, None, Ok(Some(did(Some(1), "", "Exception in thread \"main\" java.lang.StackOverflowError\n")))).differs, ["java panics"]);
        // The words in a message of the program are none.
        assert!(!did(Some(0), "", "p.cbl:1:2: it panicked at noon\n").is_broken());
    }

    /// What a user sees of a run is in its result, and nothing of where and when it ran.
    #[test]
    fn a_result_has_all_that_is_seen() {
        let folder = |n: u32| PathBuf::from(format!("/t/three-ways-{n}/p{n}/run"));
        let good = did(Some(0), "A", "");
        let kept = |d: &Did| d.kept(&folder(1), &[]);
        let of_good = kept(&good);
        assert!(of_good.starts_with("0 ") && of_good.ends_with(" - -"), "{of_good}");
        for (changed, part) in [(did(Some(1), "A", ""), 0), (did(Some(0), "B", ""), 1), (did(Some(0), "A", "p.cbl:1:2: no\n"), 2), (Did { files: [("F".to_string(), b"x".to_vec())].into(), ..good.clone() }, 3)] {
            let differ: Vec<usize> = of_good.split(' ').zip(kept(&changed).split(' ')).enumerate().filter(|(_, (a, b))| a != b).map(|(i, _)| i).collect();
            assert_eq!(differ, [part]);
        }
        assert_ne!(good.kept(&folder(1), &["warning: a point".into()]), of_good);
        let made = |name: &str, bytes: &[u8]| kept(&Did { files: [(name.to_string(), bytes.to_vec())].into(), ..good.clone() });
        assert_ne!(made("F", b""), of_good, "an empty file");
        assert_ne!(made("F", b"x"), made("G", b"x"));
        let at = |n: u32| did(Some(0), &format!("{}/F and {}", folder(n).display(), folder(n).parent().unwrap().display()), "").kept(&folder(n), &[]);
        assert_eq!(at(1), at(2));
        let written = |n: u32| Did { files: [("F".to_string(), folder(n).display().to_string().into_bytes())].into(), ..good.clone() }.kept(&folder(n), &[]);
        assert_eq!(written(1), written(12), "a longer name of the folder");
        assert_eq!(kept(&panic(1)), kept(&panic(2)));
        let refused = |n: u32, why: &str| refused_as(&[format!("{}/m0.cbl: line 1: {why}", folder(n).parent().unwrap().display())], &folder(n));
        assert_eq!(refused(1, "a"), refused(2, "a"));
        assert_ne!(refused(1, "a"), refused(1, "b"));
    }

    #[test]
    fn a_result_is_that_of_two_runs() {
        let of = |first: &str, second: &str| of_two(first.into(), || second.into());
        assert_eq!(of("0 aa - -", "0 aa - -"), "0 aa - -");
        assert_eq!(of("0 aa - -", "0 bb - -"), VARIES);
        assert_eq!(of("0 aa - -", NO_END), LATE);
        assert_eq!(of_two(NO_END.into(), || panic!("it would take the whole time again")), NO_END);
    }

    #[test]
    fn what_does_not_end_or_is_not_the_same_twice_is_a_difference() {
        let good = did(Some(0), "A", "");
        assert_eq!(compared(&good, Some(did(Some(0), "B", "")), Ok(Some(did(Some(0), "C", "")))).differs, ["run not the same twice"]);
        assert_eq!(compared(&good, None, Ok(Some(did(Some(0), "C", "")))).differs, ["run not the same twice"]);
        assert_eq!(compared(&good, Some(good.clone()), Ok(None)).differs, ["java no end"]);
        assert_eq!(no_end().differs, ["run no end"]);
        let mut again = || None;
        let mut found = Found::of(&good, &mut again);
        assert!(!found.is_made("compiled", None));
        assert_eq!(found.outcome.differs, ["compiled not made in time"]);
        assert!(found.outcome.left_out.is_none());
        assert!(compared(&good, None, Ok(Some(good.clone()))).differs.is_empty());
    }

    #[test]
    fn each_end_with_1_of_a_command_is_told() {
        let good = did(Some(0), "A", "");
        let of = |status: i32, errors: &str| {
            let mut again = || None;
            let mut found = Found::of(&good, &mut again);
            let is_made = found.is_made("java", made(status, errors).as_ref());
            (is_made, found.outcome.refused, found.outcome.differs)
        };
        let refused = |why: &str| (false, vec![("java".to_string(), why.to_string())], Vec::<String>::new());
        assert_eq!(of(1 << 8, "a.cbl:1:2: not supported in Java: X\n"), refused("not supported in Java: X"));
        assert_eq!(of(1 << 8, "What the program does may depend on rules which are only assumed: a\na.cbl:1:2: warning: b\na.cbl:1:2: N is not known\n"), refused("N is not known"));
        assert_eq!(of(1 << 8, "a.cbl:1:2: warning: b\n"), (false, vec![], vec!["java not made".to_string()]), "without a message");
        assert_eq!(of(3 << 8, "x"), (false, vec![], vec!["java not made".to_string()]));
        assert_eq!(of(6, ""), (false, vec![], vec!["java panics".to_string()]));
        assert_eq!(of(0, ""), (true, vec![], vec![]));
    }

    #[test]
    fn a_way_which_shows_nothing_before_its_error_is_silent() {
        let silent = |ran: &Did, java: Did| compared(ran, Some(ran.clone()), Ok(Some(java))).silent;
        let (stops, shows) = (did(Some(1), "", "no"), did(Some(3), "A", "no"));
        assert_eq!(silent(&stops, did(Some(3), "", "x")), ["run", "java"]);
        assert_eq!(silent(&stops, stops.clone()), ["run", "java"]);
        assert_eq!(silent(&stops, shows.clone()), ["run"]);
        assert_eq!(silent(&shows, stops.clone()), ["java"]);
        assert!(silent(&did(Some(0), "", ""), did(None, "", "")).is_empty(), "an end without an error, and a signal");
        let mut again = || None;
        let mut found = Found::of(&stops, &mut again);
        found.is_made("compiled", made(1 << 8, "a.cbl:1:2: no\n").as_ref());
        found.is_made("java", made(3 << 8, "x").as_ref());
        assert_eq!(found.outcome.silent, ["run", "compiled"]);
        assert_eq!(Outcome::of_json(&found.outcome.to_json()).silent, found.outcome.silent);
    }

    #[test]
    fn the_real_commands_decide() {
        let taken = Outcome { is_at_the_end: true, differs: vec!["run no end".into()], ..Default::default() };
        let real = Outcome { refused: vec![("java".into(), "no".into())], ..Default::default() };
        let settled_ = settled(Some(taken.clone()), Some(real.clone()));
        assert_eq!((settled_.refused, settled_.is_at_the_end, settled_.differs), (real.refused.clone(), true, vec![]), "a refusal which the worker does not have");
        assert_eq!(settled(None, Some(real.clone())).refused, real.refused, "after a worker which stopped");
        assert_eq!(settled(Some(taken), None).differs, ["run no end"]);
    }

    #[test]
    fn a_refused_source_is_split() {
        let of = |refused: &[&str]| Outcome { is_at_the_end: true, refused: refused.iter().map(|w| (w.to_string(), "no".into())).collect(), ..Default::default() };
        assert!(!is_to_be_split(&[], &of(&[])));
        assert!(!is_to_be_split(&["java"], &of(&["java", "java"])));
        assert!(is_to_be_split(&[], &of(&["java"])), "refused only together");
        assert!(is_to_be_split(&["java"], &of(&["java", "compiled"])));
        assert!(is_to_be_split(&[], &Outcome::default()), "not at its end");
        assert!(is_to_be_split(&[], &Outcome { differs: vec!["java out".into()], ..of(&[]) }));
    }

    /// No dialect which can run is left out for its name.
    #[test]
    fn each_dialect_which_runs_has_its_rules() {
        use cobaltite_semantics::Dialect;
        for (name, base) in [("ISO:1985", Dialect::Iso1985), ("MF", Dialect::MicroFocus), ("MF:VC-6.0", Dialect::MicroFocus), ("IBM", Dialect::Ibm), ("GC", Dialect::GnuCobol), ("RM", Dialect::Rm), ("FUJITSU64", Dialect::Fujitsu64)] {
            let syntax = cobaltite_parser::Dialect::from_name(name.strip_suffix("64").unwrap_or(name)).unwrap();
            assert_eq!(base_of(name, syntax.name).map(|d| d.name()), Some(base.name()), "{name}");
        }
        // No rules are there to run it.
        assert!(base_of("ISO:2002", "ISO").is_none());
    }

    /// A process of a test which is interrupted ends with it, and none has a processor for ever.
    #[test]
    fn no_process_stays_behind() {
        let mut child = std::thread::spawn(|| guarded(Command::new("sleep").arg("600"), None).spawn().unwrap()).join().unwrap();
        assert_eq!(child.wait().unwrap().signal(), Some(libc::SIGKILL), "the thread which started it is gone");
        let shown = guarded(Command::new("sh").args(["-c", "sh -c 'ulimit -t'"]), Some(60)).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&shown.stdout), "60\n", "what it starts has the limit too");
    }
}
