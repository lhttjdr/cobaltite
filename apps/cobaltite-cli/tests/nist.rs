//! Executes the programs of the COBOL 85 test suite (CCVS85, by NIST) with
//! `cobaltite run`. They test themselves, and write a report with how many of
//! their tests passed. That is compared with the tables in `tests/nist`, so
//! that nothing gets worse unnoticed. A table tells what happens now, not what
//! should: that is no program which is refused, and no failed tests but those in
//! `tests/nist/failures.tsv`, which tells for each why it has to fail by the rules of that
//! dialect. One which is not there is an error, and so is one which does not fail.
//!
//! By default only a few programs are executed, as debug builds are slow:
//!
//!     COBALTITE_GOLDEN=full cargo test --release -p cobaltite-cli --test nist -- --nocapture
//!
//! executes all of them. This is so with `COBALTITE_NIST_COMPILE` and `COBALTITE_NIST_JAVA`
//! below as well: without `COBALTITE_GOLDEN=full` they too only take the few programs.
//! `COBALTITE_NIST=NC,IC101A` executes those whose names
//! start like that. With `COBALTITE_NIST_UPDATE=1` the rows of what is executed
//! are written to the tables instead of compared.
//!
//! The reports, and why programs were refused, are left in
//! `target/tmp/nist/<dialect>`.
//!
//! The suite is not part of this repository, because its licence is not clear. It
//! is taken from the Java project, found via `KOOPA_JAVA` or as a `koopa` folder
//! next to one of this crate's ancestors.
//!
//! `tests/nist/dialects.tsv` tells which programs are only for some dialects, or for none, and
//! why. All others are for all dialects. IBM does not have some optional modules, by the appendix
//! "Industry specifications" of its Language Reference.
//!
//! Programs with that need terminals at which somebody types messages, as the
//! suite's documentation tells. What they get instead is in
//! `tests/nist/communication`, with the queues and destinations. The texts which
//! they send to terminals are left next to their reports.
//!
//! For IBM each program is compiled with `DYNAM`. With `NODYNAM`, its default, CALL with a
//! literal makes the program a part of the one which calls it, which CANCEL does not make
//! anew, and which CALL with an item does not find.
//!
//! SM207A copies ALTLB from the libraries LIB1 and LIB2 (`COPY ALTLB OF LIB1`, `IN LIB2`), which
//! the suite has as ALTLB.CPY and ALTL1.CPY; they are put in the folders `LIB1` and `LIB2` of the
//! sources. Each command gets the environment variables `LIB1` and `LIB2` with these folders,
//! as IBM takes a library-name in the z/OS UNIX shell as an environment variable which names its
//! folder, and an error if it is not set (p. 440 of the Programming Guide of Enterprise COBOL
//! 6.4); see [`libraries`]. The other dialects take the folder of that name under `-I`.
//!
//! OBNC1M needs an operator, who lets it go on after each message of STOP with a literal, and
//! ends it when a message asks for that. [`Operator`] does this.
//!
//! With `COBALTITE_NIST_COMPILE=1` each program is compiled with `cobaltite compile` instead, and
//! the native program is executed; see docs/translation/native.md. Its row has to be that of the table, or
//! else it was refused. Those which need `--input`, `--debugging` or the operator are refused, as
//! compiled programs do not have them yet. The work is in `target/tmp/nist-compiled/<dialect>`;
//! `messages.tsv` there tells what keeps how many programs from being compiled. A program
//! which is compiled is taken away when its row is that of the table, so that the suite does
//! not fill the disk; one which is not compiled for another reason than that it is refused
//! (with exit code 1), as a disk which is full or clang which failed, is an error of the test.
//!
//! With `COBALTITE_NIST_JAVA=1` each program is also translated with `cobaltite java`, compiled
//! with `javac` and executed with `java`, which have to be on the PATH; see docs/translation/java.md. Its
//! report has to be the same as that of `cobaltite run`, which is executed as always, next to it.
//! Those which need `--debugging` are not tried, as Java does not have it; those which need
//! `--input` get the description in COBALTITE_INPUT. The operator answers OBNC1M in Java too.
//! The work is in `target/tmp/nist-java/<dialect>`:
//! `java.tsv` there has what became of each program, and `messages.tsv` what keeps how many from
//! being translated.

mod flow;
mod native;

/// How many threads for the programs of a dialect: COBALTITE_TEST_JOBS if it is set, else as many
/// as the machine has, at most 32. The tests of this suite are the longest of the merge test, and
/// the other tests run at the same time: with more threads each goes on sooner, and the whole is
/// done sooner (`tests/parallel` has the same with 16).
fn jobs() -> usize {
    std::env::var("COBALTITE_TEST_JOBS")
        .ok()
        .and_then(|j| j.parse().ok())
        .filter(|j| *j > 0)
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()).min(32))
}

/// As `parallel::each` (tests/parallel), with [`jobs`] threads: what `work` gives for each case,
/// in the order of `cases`; a panic in a thread is a panic of the test.
fn each<C: Sync, S, R: Send>(cases: &[C], start: impl Fn() -> S + Sync, work: impl Fn(&mut S, &C) -> R + Sync) -> Vec<R> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;
    let next = AtomicUsize::new(0);
    let results: Vec<Mutex<Option<R>>> = cases.iter().map(|_| Mutex::new(None)).collect();
    let threads = jobs().min(cases.len()).max(1);
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                std::thread::Builder::new()
                    // As much stack as the thread of a test gets, or more: parsing goes deep.
                    .stack_size(64 << 20)
                    .spawn_scoped(scope, || {
                        let mut state = start();
                        loop {
                            let i = next.fetch_add(1, Ordering::Relaxed);
                            let Some(case) = cases.get(i) else { break };
                            *results[i].lock().unwrap() = Some(work(&mut state, case));
                        }
                    })
                    .unwrap()
            })
            .collect();
        for h in handles {
            if let Err(panic) = h.join() {
                std::panic::resume_unwind(panic);
            }
        }
    });
    results.into_iter().map(|r| r.into_inner().unwrap().expect("each case has a result")).collect()
}

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// What is executed by default: small programs of several modules.
const SAMPLE: &[&str] = &["IC101A", "IC103A", "IF105A", "IF124A", "NC110M", "NC113M", "NC136A", "SQ103A", "SQ104A"];

/// These use files which the program before them has made. All others start
/// without any.
const CONTINUE: &[&str] = &[
    "IX102A", "IX103A", "IX110A", "IX111A", "IX114A", "IX115A", "IX116A", "IX117A", "IX118A", "IX119A", "IX120A", "IX202A",
    "IX203A", "OBSQ4A", "OBSQ5A", "RL102A", "RL103A", "RL109A", "RL110A", "RL202A", "RL203A", "RL207A", "RL208A", "RL213A",
    "SM102A", "SM104A", "SM202A", "SM204A", "SQ203A", "ST102A", "ST103A", "ST105A", "ST107A", "ST110A", "ST111A", "ST113M",
    "ST114M", "ST116A", "ST117A", "ST120A", "ST121A", "ST123A", "ST124A", "ST126A",
];

/// How long a program may take, and how much it may write. One which goes wrong
/// can go on for ever.
const MOST_TIME: Duration = Duration::from_secs(if cfg!(debug_assertions) { 600 } else { 120 });
const MOST_BYTES: u64 = 64 << 20;

/// What programs with the communication facility get.
const COMMUNICATION: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/nist/communication");

/// Which programs are not for all dialects. The first column is how their names start, with ?
/// for any character. The second one has the dialects with commas, or - for none.
const DIALECTS: &str = include_str!("nist/dialects.tsv");

/// Why tests fail, each with its dialect, program and name.
const FAILURES: &str = include_str!("nist/failures.tsv");

/// With the program and the name of the test.
fn known_failures(dialect: &str) -> BTreeSet<(String, String)> {
    let known = |line: &str| {
        let columns: Vec<&str> = line.split('\t').collect();
        let &[of, program, test, why] = &columns[..] else { panic!("failures.tsv: {line}") };
        assert!(!why.is_empty(), "failures.tsv does not tell why: {line}");
        assert!(NAMES.contains(&of), "failures.tsv: {line}");
        (of == dialect).then(|| (program.to_string(), test.to_string()))
    };
    FAILURES.lines().skip(1).filter_map(known).collect()
}

/// As the files and folders have them. The standard is the dialect `ISO:1985`.
const NAMES: [&str; 3] = ["GC", "IBM", "ISO1985"];

struct Tag {
    program: &'static str,
    dialects: Vec<&'static str>,
}

impl Tag {
    fn is_for(&self, program: &str) -> bool {
        program.len() >= self.program.len() && self.program.bytes().zip(program.bytes()).all(|(a, b)| a == b'?' || a == b)
    }
}

fn tags() -> Vec<Tag> {
    let tag = |line: &'static str| {
        let columns: Vec<&str> = line.split('\t').collect();
        let &[program, dialects, why] = &columns[..] else { panic!("dialects.tsv: {line}") };
        assert!(!why.is_empty(), "dialects.tsv does not tell why: {line}");
        let dialects: Vec<&str> = dialects.split(',').filter(|d| *d != "-").collect();
        assert!(dialects.iter().all(|d| NAMES.contains(d)), "dialects.tsv: {line}");
        Tag { program, dialects }
    };
    DIALECTS.lines().skip(1).map(tag).collect()
}

/// All what it displays is for the operator.
const WITH_OPERATOR: &str = "OBNC1M";
/// They run, and use literals and special registers only, so that there is nothing to compare with the graph.
const WITHOUT_ITEMS: [&str; 7] = ["NC110M", "ST102A", "ST110A", "ST113M", "ST116A", "ST120A", "ST123A"];
const KILL: &str = "OPERATOR KILL";
/// How long the operator waits before that, so that a program which does not wait itself
/// goes on to the test which fails.
const BEFORE_KILL: Duration = Duration::from_secs(1);

/// Presses the enter key once for each message, but only after it is there.
#[derive(Default)]
struct Operator {
    answered: usize,
    asked_to_kill: Option<Instant>,
}

impl Operator {
    /// Looks at the messages so far. Gives whether the program is to be ended now.
    fn looks(&mut self, messages: &str, child: &mut Child) -> bool {
        let complete = messages.rfind('\n').map_or("", |end| &messages[..end]);
        for message in complete.lines().skip(self.answered) {
            if message.starts_with(KILL) {
                return self.asked_to_kill.get_or_insert_with(Instant::now).elapsed() > BEFORE_KILL;
            }
            // It can have ended meanwhile, which is seen elsewhere.
            let _ = child.stdin.as_mut().expect("it is piped").write_all(b"\n");
            self.answered += 1;
        }
        false
    }
}

const HEADER: &str = "program\toutcome\tpassed\tfailed\tdeleted\tinspect";

/// The text for a placeholder such as `XXXXX055`, by its number. What is not listed is the
/// name of a file.
fn replacement(number: &str, dialect: &str) -> String {
    let text = match number {
        // A queue with the names of three levels below it, of 12 characters each.
        "038" => "\"XXXXX030    P           P           P           \"",
        "039" => "\"XXXXX030    P           P           S           \"",
        "040" => "\"XXXXX030    P           S           P           \"",
        "041" => "\"XXXXX030    S           P           P           \"",
        "047" => "LIB1",
        "048" => "LIB2",
        "051" if dialect == "IBM" => "UPSI-0",
        "052" if dialect == "IBM" => "UPSI-1",
        "051" => "SWITCH-1",
        "052" => "SWITCH-2",
        "055" => "\"REPORT\"",
        "056" => "SYSOUT",
        "057" => "SYSIN",
        // The characters of COBOL in the order of ASCII, with $ for the quote.
        "063" => "\" $$()*+,-./0123456789;<=>ABCDEFGHIJKLMNOPQRSTUVWXYZ\"",
        "064" => "\"ZYXWVUTSRQPONMLKJIHGFEDCBA>=<;9876543210/.-,+*)($$ \"",
        "065" => "1000",
        "067" => "64000",
        "070" => "STANDARD-1",
        "073" => "C01",
        // For VALUE OF.
        "074" => "FILE-LABEL",
        "081" => "\"12345678\"",
        "082" | "083" => "COBALTITE",
        "084" => "OMITTED",
        "090" => "\"A\"",
        "091" => "\"D\"",
        _ => return format!("\"XXXXX{number}\""),
    };
    text.to_string()
}

/// A source as the suite's own program, EXEC85, extracts it. A letter in column 7
/// marks optional code: A is for compilers which have switches, and B for those
/// which do not. C is for clauses which have no effect, such as `VALUE OF`,
/// and is left out, as it is by default. D are debugging lines.
///
/// In the copy of the Java project the statements of an IF in SQ109M and SQ110M
/// are comments. The next IF then belongs to it, and the program does not end.
/// In IX207A and IX208A parts of records are comments. With those which are not in
/// a key these have the 240 characters of RECORD CONTAINS again; without them
/// the keys are not where the programs expect them, and cobc fails the same tests.
fn extracted(program: &str, text: &str, dialect: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for line in text.lines() {
        // The last columns are only an identification.
        let line = line.get(..72).unwrap_or(line);
        let line = match line.as_bytes().get(6) {
            Some(b'B' | b'C') => continue,
            Some(b'A') => format!("{} {}", &line[..6], &line[7..]),
            Some(b'*') if matches!(program, "SQ109M" | "SQ110M") && is_reel_statement(line) => {
                format!("{} {}", &line[..6], &line[7..])
            }
            Some(b'*') if matches!(program, "IX207A" | "IX208A") && is_part_of_record(line) => {
                format!("{} {}", &line[..6], &line[7..])
            }
            // Such a picture has no digit, and cobc refuses it. The other programs have PIC 9.
            _ if program == "IX110A" && line.contains(" STATUS-TEST-10 ") => line.replace(" PIC P ", " PIC 9 "),
            _ => line.to_string(),
        };
        // The letter before the number tells whether the file is needed later.
        let number = line.get(11..19).and_then(|t| t.strip_prefix("XXXX")?.get(1..));
        let number = number.filter(|n| n.bytes().all(|b| b.is_ascii_digit()));
        match number {
            Some(number) if line.as_bytes()[6] == b' ' => {
                let stop = if line[19..].starts_with('.') { "." } else { "" };
                let line = format!("{}{}{stop}", &line[..11], replacement(number, dialect));
                assert!(line.len() <= 72, "too long: {line}");
                result += &line;
            }
            _ => result += &line,
        }
        result.push('\n');
    }
    result
}

fn is_reel_statement(line: &str) -> bool {
    line.contains("ADD 1 TO REELUNIT-NUMBER") || line.contains("CLOSE SQ-FS")
}

/// Those of level 15 are in a key, and those of level 03 not in a file.
fn is_part_of_record(line: &str) -> bool {
    line[7..].trim_start().starts_with("10 FILLER  ")
}

/// The programs it may call. The name can also be in an item, so these are all its
/// literals, if it has a CALL. Most are not names of programs. Its own name is in its
/// report.
fn calls(program: &str, text: &str) -> BTreeSet<String> {
    let code: Vec<&str> = text.lines().filter(|l| l.as_bytes().get(6) == Some(&b' ')).map(|l| &l[7..]).collect();
    let code = code.join("\n");
    if !code.contains("CALL ") {
        return BTreeSet::new();
    }
    code.split('"').filter(|literal| *literal != program).map(String::from).collect()
}

struct Suite {
    /// The folder with the extracted sources.
    sources: PathBuf,
    /// The programs to execute, those which use the same files together.
    chains: Vec<Vec<String>>,
    /// All programs, with those which each calls, directly or not.
    called: BTreeMap<String, Vec<String>>,
    dialect: &'static str,
    /// The compilers of [`COMPILER`], started with the runtime in [`Suite::compile_runtime`].
    servers: OnceLock<Vec<Mutex<Server>>>,
}

fn suite_folder() -> PathBuf {
    let bases = match std::env::var("KOOPA_JAVA") {
        Ok(base) => vec![PathBuf::from(base)],
        Err(_) => Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|d| d.join("koopa")).collect(),
    };
    let mut folders = bases.into_iter().map(|b| b.join("testsuite/cobol85"));
    folders.find(|d| d.is_dir()).expect("cannot find the Java koopa project; set KOOPA_JAVA")
}

/// The libraries of `COPY ALTLB OF LIB1` and `IN LIB2` (SM207A), as environment variables which
/// name their folders, as IBM takes them in the z/OS UNIX shell ("If library-name is a
/// user-defined word, it is treated as an environment variable": the COPY statement under
/// "Compiling in the z/OS UNIX shell", p. 440 of the Programming Guide of Enterprise COBOL 6.4).
/// The other dialects take the folder of the name under the copybook paths.
fn libraries(sources: &Path) -> [(&'static str, PathBuf); 2] {
    ["LIB1", "LIB2"].map(|library| (library, sources.join(library)))
}

impl Suite {
    fn extract(work: &Path, dialect: &'static str) -> Suite {
        let sources = work.join("sources");
        for library in ["LIB1", "LIB2"] {
            fs::create_dir_all(sources.join(library)).unwrap();
        }
        let mut direct = BTreeMap::new();
        for entry in fs::read_dir(suite_folder()).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap().to_uppercase();
            let Some((program, extension)) = name.split_once('.') else { continue };
            if extension == "DAT" {
                // Without the lines which the suite marks its parts with.
                let text = fs::read_to_string(&path).unwrap();
                let lines = text.lines().filter(|l| !l.starts_with("      *"));
                fs::write(sources.join(&name), lines.map(|l| format!("{l}\n")).collect::<String>()).unwrap();
                continue;
            }
            if !matches!(extension, "CBL" | "CPY") {
                continue;
            }
            let mut text = extracted(program, &fs::read_to_string(&path).unwrap(), dialect);
            if dialect == "IBM" && extension == "CBL" {
                text.insert_str(0, "       CBL DYNAM\n");
            }
            // Two libraries have a text of the same name.
            let target = match name.as_str() {
                "ALTLB.CPY" => "LIB1/ALTLB.CPY",
                "ALTL1.CPY" => "LIB2/ALTLB.CPY",
                name => name,
            };
            fs::write(sources.join(target), &text).unwrap();
            if extension == "CBL" {
                direct.insert(program.to_string(), calls(program, &text));
            }
        }
        let mut called = BTreeMap::new();
        for program in direct.keys() {
            let mut all = vec![program.clone()];
            let mut i = 0;
            while i < all.len() {
                for name in &direct[&all[i]] {
                    if direct.contains_key(name) && !all.contains(name) {
                        all.push(name.clone());
                    }
                }
                i += 1;
            }
            called.insert(program.clone(), all.split_off(1));
        }
        let subprograms: BTreeSet<&String> = called.values().flatten().collect();
        let tags = tags();
        for t in &tags {
            assert!(called.keys().any(|p| t.is_for(p)), "dialects.tsv has {}, which is no program", t.program);
        }
        let mut chains: Vec<Vec<String>> = Vec::new();
        for program in called.keys().filter(|p| !subprograms.contains(p)) {
            if tags.iter().any(|t| t.is_for(program) && !t.dialects.contains(&dialect)) {
                continue;
            }
            match chains.last_mut() {
                Some(chain) if CONTINUE.contains(&program.as_str()) => chain.push(program.clone()),
                _ => chains.push(vec![program.clone()]),
            }
        }
        Suite { sources, chains, called, dialect, servers: OnceLock::new() }
    }

    /// The folder of the classes of the runtime, compiled once for the dialect: `cobaltite java`
    /// writes `Cobol.java` and others (622 KB) next to each program, and compiling it each time was
    /// most of the work of the test in Java.
    fn runtime_classes(&self) -> PathBuf {
        self.sources.parent().expect("the work folder").join("runtime")
    }

    /// Compiles the runtime, all of it, into [`Suite::runtime_classes`] once.
    fn compile_runtime(&self) {
        let dir = self.runtime_classes();
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        // One class with all the parts of the runtime: the program may need any of them.
        let all = cobaltite_java::Class {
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
        for (name, source) in cobaltite_java::runtime(&[all]) {
            let path = dir.join(format!("{name}.java"));
            fs::write(&path, source).unwrap();
            files.push(path);
        }
        let compiler = dir.join("NistCompiler.java");
        fs::write(&compiler, COMPILER).unwrap();
        files.push(compiler);
        let made = Command::new("javac")
            .args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d"])
            .arg(&dir)
            .args(&files)
            .output()
            .expect("javac has to be on the PATH");
        assert!(made.status.success(), "the runtime of Java did not compile: {}", String::from_utf8_lossy(&made.stderr));
        // The compilers of the programs start now, and compile each one of them without starting
        // another JVM.
        let _ = self.servers.set((0..8).map(|n| Mutex::new(Server::start(&dir, n, false))).collect());
    }

    /// Compiles the Java sources of a program into `classes` against the runtime, with one of the
    /// compilers of [`COMPILER`]; `Err` has what they said.
    ///
    /// Each answer carries the number of its request, so that an answer is never taken for that of
    /// another program. A compiler which answers anything else, or ends, is replaced at once with a
    /// new one: the program which met it gets `Err` with what went wrong and what the compiler
    /// wrote to its standard error, and the programs after it do not meet it. Before, one line too
    /// many on a compiler's standard output put it out of step for good: each later request to it
    /// got the `OK` of the one before, before its own classes were written, so `java` did not find
    /// the main class; with 8 compilers that is about one program in 8 (T0133: 1 "javac" and 49
    /// "Could not find or load main class" of 383 in GC). Nothing is tried again.
    fn compiler_javac(&self, sources: &[&PathBuf], runtime: &Path, classes: &Path) -> std::result::Result<(), String> {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        static REQUEST: AtomicUsize = AtomicUsize::new(0);
        let pool = self.servers.get().expect("the runtime was compiled first");
        let mut server = pool[NEXT.fetch_add(1, Ordering::Relaxed) % pool.len()].lock().unwrap();
        server.request(REQUEST.fetch_add(1, Ordering::Relaxed), sources, runtime, classes)
    }

    /// Executes it in the folder.
    fn execute(&self, program: &str, folder: &Path) -> Result {
        let file = |name: &str, extension: &str| folder.join(format!("{name}.{extension}"));
        let source = |name: &str| self.sources.join(format!("{name}.CBL"));
        let operator = (program == WITH_OPERATOR).then(Operator::default);
        let input = match operator {
            Some(_) => Stdio::piped(),
            None => File::open(self.sources.join(format!("{program}.DAT"))).map_or_else(|_| Stdio::null(), Stdio::from),
        };
        let described = folder.join(format!("{program}.toml"));
        if Path::new(COMMUNICATION).join(format!("{program}.toml")).exists() {
            // What is sent is written next to these.
            for entry in fs::read_dir(COMMUNICATION).unwrap().flatten() {
                fs::copy(entry.path(), folder.join(entry.file_name())).unwrap();
            }
        }
        let is_described = described.exists();
        let is_debugging = program.starts_with("DB") && program != "DB102A" && !is_described;
        if let Some(classes) = folder.ends_with(JAVA).then(|| file(program, "classes")) {
            let refused = |errors: String| Result { row: format!("{program}\trefused\t0\t0\t0\t0"), errors, failures: Vec::new() };
            // A description of the input is given in COBALTITE_INPUT, as to a compiled program (T0461).
            if is_debugging {
                return refused("not tried: it needs --debugging\n".to_string());
            }
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
                .arg("java")
                .envs(libraries(&self.sources))
                .args(["--switches", switches(self.dialect)])
                .args(["--dialect", if self.dialect == "ISO1985" { "ISO:1985" } else { self.dialect }, "--preprocess", "-I"])
                .arg(&self.sources)
                .arg(source(program))
                .args(self.called[program].iter().map(|p| source(p)))
                .arg("-o")
                .arg(&classes)
                .output()
                .unwrap();
            if !o.status.success() {
                return refused(String::from_utf8_lossy(&o.stderr).into_owned());
            }
            let all: Vec<PathBuf> = fs::read_dir(&classes).unwrap().flatten().map(|e| e.path()).collect();
            let main = all.iter().filter_map(|p| p.file_stem()?.to_str()).find(|s| s.eq_ignore_ascii_case(program));
            let main = main.unwrap_or_else(|| panic!("{program}: no class has its name in {}", classes.display())).to_string();
            // The runtime was compiled once for the dialect (`compile_runtime`): only the classes
            // of the programs are compiled here, against it.
            let runtime = self.runtime_classes();
            let sources: Vec<&PathBuf> = all.iter().filter(|p| !RUNTIME_NAMES.iter().any(|n| p.file_stem().is_some_and(|s| s == *n))).collect();
            if let Err(said) = self.compiler_javac(&sources, &runtime, &classes) {
                // A diagnostic of javac is shortened to its message; anything else, such as a
                // compiler which failed, is kept whole, so that the report says what happened.
                let errors = said.lines().map(|l| format!("{JAVAC}{}\n", l.split_once(": error: ").map_or(l, |(_, m)| m))).collect();
                return Result { row: format!("{program}\t{JAVAC}\t0\t0\t0\t0"), errors, failures: Vec::new() };
            }
            let classpath = std::env::join_paths([&runtime, &classes]).unwrap();
            let mut child = Command::new("java")
                .arg("-XX:-UsePerfData")
                .args(["-XX:ActiveProcessorCount=1", "-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-Xss64m", "-cp"])
                .arg(&classpath)
                .arg(main)
                .env_remove("COBALTITE_INPUT")
                .envs(is_described.then(|| ("COBALTITE_INPUT", described.as_os_str())))
                .current_dir(folder)
                .stdin(input)
                .stdout(File::create(file(program, "out")).unwrap())
                .stderr(File::create(file(program, "err")).unwrap())
                .spawn()
                .expect("java has to be on the PATH");
            return self.finish(program, folder, &mut child, operator);
        }
        if is_compiled() {
            let options = native::options().expect("compiles");
            let switches = switches(self.dialect);
            let executable = file(program, "bin");
            let o = Command::new(env!("CARGO_BIN_EXE_cobaltite"))
                .arg("compile")
                .envs(libraries(&self.sources))
                .args(options)
                .args(["--switches", switches])
                .args(["--dialect", if self.dialect == "ISO1985" { "ISO:1985" } else { self.dialect }, "--preprocess", "-I"])
                .arg(&self.sources)
                .arg(source(program))
                .args(self.called[program].iter().map(|p| source(p)))
                .arg("-o")
                .arg(&executable)
                .output()
                .unwrap();
            if !o.status.success() {
                let errors = String::from_utf8_lossy(&o.stderr).into_owned();
                // Only what is not supported is refused, with 1. Anything else, such as a disk which
                // is full or clang which failed, is an error of the test, not of the program.
                assert_eq!(o.status.code(), Some(1), "{program} was not compiled, though not as it is refused:\n{errors}");
                return Result { row: format!("{program}\trefused\t0\t0\t0\t0"), errors, failures: Vec::new() };
            }
            let mut child = Command::new(&executable)
                // As --debugging and --input of run.
                .envs(is_debugging.then_some(("COBALTITE_DEBUGGING", "1")))
                .envs(is_described.then(|| ("COBALTITE_INPUT", described.as_os_str())))
                .current_dir(folder)
                .stdin(input)
                .stdout(File::create(file(program, "out")).unwrap())
                .stderr(File::create(file(program, "err")).unwrap())
                .spawn()
                .unwrap();
            return self.finish(program, folder, &mut child, operator);
        }
        let mut command = Command::new(env!("CARGO_BIN_EXE_cobaltite"));
        match is_described {
            true => command.arg("run").arg("--input").arg(described),
            false => command.args(["run", "--switches", switches(self.dialect)]),
        };
        // Next to Java the suite runs as users run it, without the recorder.
        if !is_java() {
            command.env("COBALTITE_FLOW_TRACE", file(program, "flow"));
        }
        let mut child = command
            .envs(libraries(&self.sources))
            .args(["--dialect", if self.dialect == "ISO1985" { "ISO:1985" } else { self.dialect }, "--preprocess", "-I"])
            .arg(&self.sources)
            .arg(source(program))
            .args(self.called[program].iter().map(|p| source(p)))
            // DB102A is the one for when this is switched off. A description has it itself.
            .args(is_debugging.then_some("--debugging"))
            .current_dir(folder)
            .stdin(input)
            .stdout(File::create(file(program, "out")).unwrap())
            .stderr(File::create(file(program, "err")).unwrap())
            .spawn()
            .unwrap();
        self.finish(program, folder, &mut child, operator)
    }

    /// Waits for it to end, and reads its report.
    fn finish(&self, program: &str, folder: &Path, child: &mut Child, mut operator: Option<Operator>) -> Result {
        let file = |name: &str, extension: &str| folder.join(format!("{name}.{extension}"));
        let start = Instant::now();
        let mut was_killed = false;
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break Some(status);
            }
            // The record of the run is not what the program writes.
            let is_its_own = |e: &fs::DirEntry| e.path().extension().is_none_or(|x| x != "flow");
            let size: u64 = fs::read_dir(folder).unwrap().flatten().filter(is_its_own).filter_map(|e| Some(e.metadata().ok()?.len())).sum();
            if start.elapsed() > MOST_TIME || size > MOST_BYTES {
                child.kill().unwrap();
                child.wait().unwrap();
                break None;
            }
            if let Some(operator) = &mut operator {
                let messages = fs::read(file(program, "out")).unwrap();
                if operator.looks(&String::from_utf8_lossy(&messages), child) {
                    child.kill().unwrap();
                    was_killed = true;
                    break Some(child.wait().unwrap());
                }
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        let outcome = match status.map(|s| s.code()) {
            // As the program asked for it.
            _ if was_killed => "ended",
            Some(Some(0)) => "ended",
            // The exception which ended it was not caught; the program was not refused.
            Some(Some(1)) if folder.ends_with(JAVA) => "failed",
            Some(Some(1)) => "refused",
            Some(_) => "failed",
            None => "endless",
        };
        let report = folder.join("REPORT");
        let text = fs::read(&report).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
        if report.exists() {
            fs::rename(&report, file(program, "report")).unwrap();
        }
        let errors = String::from_utf8_lossy(&fs::read(file(program, "err")).unwrap()).into_owned();
        let [passed, failed, deleted, inspect] = if program.starts_with("CM") { counts_of_lines(&text) } else { counts(&text) };
        let failures = failures(&text);
        assert_eq!(failures.len(), failed, "{program}: its report does not name all failed tests");
        Result { row: format!("{program}\t{outcome}\t{passed}\t{failed}\t{deleted}\t{inspect}"), errors, failures }
    }
}

struct Result {
    row: String,
    /// What it was refused for.
    errors: String,
    /// The names of the tests which failed.
    failures: Vec<String>,
}

/// The names are in the column after the results.
fn failures(report: &str) -> Vec<String> {
    let failed = report.lines().filter_map(|l| l.split_once(" FAIL* "));
    failed.map(|(_, rest)| rest.split_whitespace().next().unwrap_or_default().to_string()).collect()
}

/// How many tests passed, failed, were left out, and have to be looked at.
fn counts(report: &str) -> [usize; 4] {
    let mut counts = [0; 4];
    for line in report.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let (n, i) = match words[..] {
            [n, "OF", _, "TESTS", "WERE", ..] => (n, 0),
            [n, "TEST(S)", "FAILED", ..] => (n, 1),
            [n, "TEST(S)", "DELETED", ..] => (n, 2),
            [n, "TEST(S)" | "TESTS", "REQUIRE", ..] => (n, 3),
            _ => continue,
        };
        // Or else "NO".
        counts[i] += n.parse().unwrap_or(0);
    }
    counts
}

/// The same for the CM programs, which only have a line for each test. It begins
/// with what is tested, in 20 columns.
fn counts_of_lines(report: &str) -> [usize; 4] {
    let of = |what: &str| report.lines().filter(|l| l.get(20..25).is_some_and(|r| r.trim_end() == what)).count();
    let deleted = report.lines().filter(|l| l.contains("****TEST DELETED****")).count();
    [of("PASS"), of("FAIL*"), deleted, of("INFO")]
}

/// The messages without where they are, and with N for numbers, so that they
/// can be counted.
fn summary(errors: &BTreeMap<String, String>) -> String {
    let mut programs: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
    for (program, text) in errors {
        for line in text.lines() {
            let message = line.split_once(": ").map_or(line, |(_, m)| m);
            let mut general = String::new();
            for c in message.chars() {
                match c {
                    '0'..='9' if general.ends_with('N') => {}
                    '0'..='9' => general.push('N'),
                    c => general.push(c),
                }
            }
            programs.entry(general).or_default().insert(program);
        }
    }
    let mut all: Vec<_> = programs.into_iter().collect();
    all.sort_by_key(|(_, p)| std::cmp::Reverse(p.len()));
    let line = |(message, p): (String, BTreeSet<&str>)| {
        let some: Vec<&str> = p.iter().take(5).copied().collect();
        format!("{}\t{message}\t{}\n", p.len(), some.join(" "))
    };
    all.into_iter().map(line).collect()
}

/// The sums for each module.
fn print_totals(dialect: &str, rows: &BTreeMap<String, String>) {
    let mut modules: BTreeMap<&str, [usize; 9]> = BTreeMap::new();
    for (program, row) in rows {
        let columns: Vec<&str> = row.split('\t').collect();
        let outcome = ["ended", "refused", "failed", "endless"].iter().position(|o| *o == columns[1]).unwrap();
        for module in [&program[..2], "all"] {
            let sums = modules.entry(module).or_default();
            sums[0] += 1;
            sums[1 + outcome] += 1;
            for (sum, n) in sums[5..].iter_mut().zip(&columns[2..]) {
                *sum += n.parse::<usize>().unwrap();
            }
        }
    }
    println!("{dialect:8}| programs  ended refused  failed endless | passed failed deleted inspect");
    for (module, s) in modules {
        println!(
            "{module:8}| {:8} {:6} {:7} {:7} {:7} | {:6} {:6} {:7} {:7}",
            s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7], s[8]
        );
    }
}

/// Whether the programs are compiled, rather than executed by `cobaltite run`.
fn is_compiled() -> bool {
    std::env::var("COBALTITE_NIST_COMPILE").is_ok_and(|v| v == "1")
}

/// Whether the programs are also translated to Java.
fn is_java() -> bool {
    std::env::var("COBALTITE_NIST_JAVA").is_ok_and(|v| v == "1")
}

/// The folder of a chain in which the programs in Java are executed.
const JAVA: &str = "java";
/// The outcome of a program which `javac` did not compile, and what its messages start with.
const JAVAC: &str = "javac: ";
/// The classes of the runtime of Java (`cobaltite_java::runtime`), which are compiled once.
const RUNTIME_NAMES: [&str; 12] =
    ["Cobol", "CobolFile", "KeyedFile", "CobolSort", "CobolSql", "CobolMarkup", "CobolDescription", "CobolDatabase", "Unspecified", "HexFloat", "Functions", "CobolUnit"];

/// The compiler of the programs, which stays in a JVM of its own: `javac` takes 0.3 s or more to
/// start, and a program compiles in 20 ms (`tests/sql.rs` has the same for its tests). It reads a
/// request on each line of its standard input: its number, the classpath, the folder of the
/// classes, and then the files, separated by tabs. It answers `OK <number>`, or `ERR <number>`,
/// the errors and `END <number>`.
///
/// Its standard output carries only these answers. The JVM writes its own warnings there too
/// (`tty` of HotSpot, such as "CodeCache is full"): `-XX:+DisplayVMOutputToStderr` sends them to
/// standard error, and `System.out` is standard error as well, so that nothing else which prints
/// can come between the answers. An exception of javac is an answer `ERR`, not the end of the JVM.
/// javac which fails without a diagnostic is an answer `ERR` which says so, never one without text.
///
/// With `-Dnist.stray=true` it writes one line which is no answer before its first answer: the
/// test `a_stray_line_fails_one_program` makes a compiler out of step with it.
const COMPILER: &str = r#"
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
import javax.tools.*;

public class NistCompiler {
    public static void main(String[] args) throws IOException {
        PrintWriter out = new PrintWriter(new OutputStreamWriter(new FileOutputStream(FileDescriptor.out), StandardCharsets.UTF_8), true);
        System.setOut(System.err);
        JavaCompiler compiler = ToolProvider.getSystemJavaCompiler();
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        boolean stray = Boolean.getBoolean("nist.stray");
        String line;
        while ((line = in.readLine()) != null) {
            String[] parts = line.split("\t");
            String id = parts[0];
            List<String> errors = new ArrayList<>();
            boolean ok;
            try {
                List<String> options = new ArrayList<>(Arrays.asList("-encoding", "UTF-8", "-nowarn", "-classpath", parts[1], "-d", parts[2]));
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

/// A compiler of [`COMPILER`], which runs, and the pipes to it. What it writes to its standard
/// error goes to a file, which is shown when it fails.
struct Server {
    child: Child,
    input: std::process::ChildStdin,
    output: std::io::BufReader<std::process::ChildStdout>,
    /// Which of the compilers it is, the folder of its classes, and the name of its file of
    /// standard error.
    number: usize,
    dir: PathBuf,
    stderr: PathBuf,
}

impl Server {
    /// Starts compiler `number` with the classes of the runtime in `dir`; `stray` only for the
    /// test of a compiler out of step (see [`COMPILER`]).
    fn start(dir: &Path, number: usize, stray: bool) -> Server {
        // A compiler which is replaced keeps the standard error of the one before it.
        let stderr = dir.join(format!("compiler-{number}.err"));
        let log = fs::OpenOptions::new().create(true).append(true).open(&stderr).unwrap();
        let mut child = Command::new("java")
            .arg("-XX:-UsePerfData")
            .args(["-XX:ActiveProcessorCount=1", "-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-XX:+DisplayVMOutputToStderr"])
            .args(stray.then_some("-Dnist.stray=true"))
            .arg("-cp")
            .arg(dir)
            .arg("NistCompiler")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(log)
            .spawn()
            .expect("java has to be on the PATH");
        let input = child.stdin.take().unwrap();
        let output = std::io::BufReader::new(child.stdout.take().unwrap());
        Server { child, input, output, number, dir: dir.to_path_buf(), stderr }
    }

    /// Compiles `sources` into `classes` with request `id`; `Err` has what javac said. A compiler
    /// which does not keep to [`COMPILER`] (it answers something else, out of step, or ends) is
    /// replaced at once with a new one, so that no later request meets it; this request gets `Err`
    /// with what went wrong and what the compiler wrote to its standard error. It is not tried
    /// again.
    fn request(&mut self, id: usize, sources: &[&PathBuf], runtime: &Path, classes: &Path) -> std::result::Result<(), String> {
        match self.compile(id, sources, runtime, classes) {
            Ok(answer) => answer,
            Err(broken) => {
                let said = self.said();
                let (dir, number) = (self.dir.clone(), self.number);
                *self = Server::start(&dir, number, false);
                Err(format!("the compiler of the programs failed: {broken}\n{said}"))
            }
        }
    }

    /// Sends request `id`. The outer `Err` is a compiler which did not keep to [`COMPILER`]; the
    /// inner one what javac said.
    fn compile(&mut self, id: usize, sources: &[&PathBuf], runtime: &Path, classes: &Path) -> std::result::Result<std::result::Result<(), String>, String> {
        use std::io::BufRead;
        let mut request = format!("{id}\t{}\t{}", runtime.display(), classes.display());
        for source in sources {
            request.push('\t');
            request.push_str(&source.display().to_string());
        }
        request.push('\n');
        self.input.write_all(request.as_bytes()).and_then(|()| self.input.flush()).map_err(|e| format!("request {id} not sent: {e}"))?;
        let mut line = || -> std::result::Result<String, String> {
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
        let text = fs::read(&self.stderr).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
        format!("{ended}its standard error ({}):\n{text}", self.stderr.display())
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What became of a program in Java, and why.
fn in_java(interpreted: &Result, folder: &Path, translated: &Result) -> (&'static str, String) {
    let outcome = translated.row.split('\t').nth(1).unwrap();
    if outcome == "refused" {
        return ("refused", translated.errors.clone());
    }
    if outcome == JAVAC {
        return ("javac", translated.errors.clone());
    }
    let program = interpreted.row.split('\t').next().unwrap();
    let report = |f: &Path| fs::read(f.join(format!("{program}.report"))).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    // NC214M shows the date and the time of day: its description stops them for both (T0461).
    let (ours, theirs) = (report(folder), report(&folder.join(JAVA)));
    if interpreted.row != translated.row {
        let errors = translated.errors.lines().next().unwrap_or_default();
        return ("different", format!("{} in Java, not {}: {errors}", translated.row, interpreted.row));
    }
    match ours.lines().zip(theirs.lines()).position(|(a, b)| a != b) {
        Some(n) => ("different", format!("line {}: {:?} in Java, not {:?}", n + 1, theirs.lines().nth(n).unwrap(), ours.lines().nth(n).unwrap())),
        None if ours.lines().count() != theirs.lines().count() => ("different", "the report has another number of lines".into()),
        None => ("same", String::new()),
    }
}

/// How many programs were translated, have the same report, were refused, and are different.
fn print_java(dialect: &str, java: &BTreeMap<String, (&str, String)>) {
    let count = |status: &str| java.values().filter(|(s, _)| *s == status).count();
    let refused = count("refused");
    println!(
        "{dialect} in Java: {} programs, {} translated, {} the same, {refused} refused, {} different, {} not compiled by javac",
        java.len(),
        java.len() - refused,
        count("same"),
        count("different"),
        count("javac")
    );
}

fn check(dialect: &'static str) {
    if is_compiled() {
        if let Err(why) = native::options() {
            panic!("COBALTITE_NIST_COMPILE is set, but programs cannot be compiled: {why}.");
        }
    }
    let kind = if is_compiled() { "nist-compiled" } else if is_java() { "nist-java" } else { "nist" };
    let work = Path::new(env!("CARGO_TARGET_TMPDIR")).join(kind).join(dialect);
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let suite = Suite::extract(&work, dialect);
    if is_java() {
        suite.compile_runtime();
    }

    let full = std::env::var("COBALTITE_GOLDEN").is_ok_and(|v| v == "full");
    let chosen = std::env::var("COBALTITE_NIST").ok();
    let is_chosen = |program: &String| match &chosen {
        Some(names) => names.split(',').any(|n| program.starts_with(n)),
        None => full || SAMPLE.contains(&program.as_str()),
    };
    // The earlier programs of a chain are needed too, for their files.
    let chains: Vec<&[String]> =
        suite.chains.iter().filter_map(|c| Some(&c[..=c.iter().rposition(is_chosen)?])).collect();
    assert!(!chains.is_empty(), "there are no such programs");

    let table = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/nist/{dialect}.tsv"));
    let text = fs::read_to_string(&table).unwrap_or_default();
    let mut expected: BTreeMap<String, String> =
        text.lines().skip(1).map(|l| (l.split('\t').next().unwrap().to_string(), l.to_string())).collect();

    // What the runs read and wrote against the graph of the programs, see `tests/flow`.
    let flows: Mutex<BTreeMap<String, flow::Outcome>> = Mutex::default();
    // The chains run on several threads ([`jobs`]): the programs run as processes. A chain is one
    // after another, as each needs the files of those before it.
    let outcomes: Vec<Vec<(String, String, String, Vec<String>, Option<(String, (&'static str, String))>)>> =
        each(&chains, || (), |_, chain| {
            let folder = work.join(&chain[0]);
            fs::create_dir(&folder).unwrap();
            if is_java() {
                fs::create_dir(folder.join(JAVA)).unwrap();
            }
            let (mut is_refused, mut is_refused_in_java) = (false, false);
            let mut out = Vec::new();
            for program in chain.iter() {
                // It needs the files of those before it.
                let before = |what: &str| Result { row: format!("{program}\trefused\t0\t0\t0\t0"), errors: format!("not {what}: the program before it was not\n"), failures: Vec::new() };
                let result = match is_refused {
                    true => before("compiled"),
                    false => suite.execute(program, &folder),
                };
                if !is_compiled() && !is_java() {
                    let recorded = folder.join(format!("{program}.flow"));
                    flows.lock().unwrap().insert(program.clone(), flow::compare(&recorded));
                    // It has some MB.
                    let _ = fs::remove_file(recorded);
                }
                is_refused = is_compiled() && result.row.split('\t').nth(1) == Some("refused");
                let java = is_java().then(|| {
                    let translated = match is_refused_in_java {
                        true => before("translated"),
                        false => suite.execute(program, &folder.join(JAVA)),
                    };
                    is_refused_in_java = matches!(translated.row.split('\t').nth(1), Some("refused" | JAVAC));
                    in_java(&result, &folder, &translated)
                });
                let Result { row, errors, failures } = result;
                // A compiled program has some MB: only one which does something else is kept, to
                // look at.
                if is_compiled() && expected.get(program) == Some(&row) {
                    let _ = fs::remove_file(folder.join(format!("{program}.bin")));
                }
                out.push((program.clone(), row, errors, failures, java.map(|j| (program.clone(), j))));
            }
            for folder in [folder.clone(), folder.join(JAVA)] {
                for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    if name.starts_with("XXXXX") && !name.ends_with(".txt") {
                        let _ = fs::remove_file(entry.path());
                    }
                }
            }
            out
        });
    let (mut rows, mut errors, mut failures, mut java): (BTreeMap<String, String>, BTreeMap<String, String>, BTreeSet<_>, BTreeMap<String, (&str, String)>) =
        Default::default();
    for (program, row, text, failed, in_java) in outcomes.into_iter().flatten() {
        rows.insert(program.clone(), row);
        errors.insert(program.clone(), text);
        failures.extend(failed.into_iter().map(|test| (program.clone(), test)));
        java.extend(in_java);
    }
    if is_java() {
        let lines: String = java.iter().map(|(program, (status, why))| format!("{program}\t{status}\t{}\n", why.lines().next().unwrap_or_default())).collect();
        fs::write(work.join("java.tsv"), format!("program\tin Java\twhy\n{lines}")).unwrap();
        let refused: BTreeMap<String, String> =
            java.iter().filter(|(_, (s, _))| matches!(*s, "refused" | "javac")).map(|(p, (_, why))| (p.clone(), why.clone())).collect();
        fs::write(work.join("messages.tsv"), summary(&refused)).unwrap();
        print_java(dialect, &java);
    } else {
        fs::write(work.join("messages.tsv"), summary(&errors)).unwrap();
    }
    print_totals(dialect, &rows);
    let (mut found, mut total, mut without_record) = (flow::Found::new(), flow::Counts::default(), Vec::new());
    for (name, compared) in flows.into_inner().unwrap() {
        match compared {
            Ok((findings, counts)) => {
                total.add(&counts);
                found.insert(name, findings);
            }
            // The operator ends it, or the table has that `run` refuses it.
            Err(_) if name == WITH_OPERATOR || rows[&name].split('\t').nth(1) != Some("ended") => println!("{dialect}: no data flow of {name}"),
            Err(flow::Unusable::Empty) if WITHOUT_ITEMS.contains(&name.as_str()) => {}
            Err(why) => without_record.push(format!("{name}: {why:?}")),
        }
    }
    if !is_compiled() && !is_java() {
        println!("{dialect}: data flow of {} programs: {total:?}", found.len());
    }
    let mut rows = rows;
    if is_compiled() {
        // Those which were compiled have to do what they do with run.
        rows.retain(|_, row| row.split('\t').nth(1) != Some("refused"));
        println!("{dialect}: {} programs compiled; messages.tsv in {} tells why the others were not", rows.len(), work.display());
        assert!(std::env::var("COBALTITE_NIST_UPDATE").is_err(), "the tables are those of run");
    }

    let mut known = known_failures(dialect);
    if let Some((program, test)) = known.iter().find(|(p, _)| !suite.chains.iter().flatten().any(|x| x == p)) {
        panic!("failures.tsv has {test} of {program}, which is not executed for {dialect}");
    }
    known.retain(|(program, _)| rows.contains_key(program));
    let new: Vec<_> = failures.difference(&known).collect();
    let gone: Vec<_> = known.difference(&failures).collect();
    assert!(new.is_empty(), "{dialect}: tests fail, and failures.tsv does not tell why: {new:?}\nSee {}.", work.display());
    assert!(gone.is_empty(), "{dialect}: these tests no longer fail, so take them out of failures.tsv: {gone:?}");

    if std::env::var("COBALTITE_NIST_UPDATE").is_ok_and(|v| v == "1") {
        expected.extend(rows);
        expected.retain(|program, _| suite.chains.iter().flatten().any(|p| p == program));
        let lines: String = expected.values().map(|r| format!("{r}\n")).collect();
        fs::write(&table, format!("{HEADER}\n{lines}")).unwrap();
        return;
    }
    let none = String::from("nothing");
    let differences: Vec<String> = rows
        .iter()
        .map(|(program, row)| (expected.get(program).unwrap_or(&none), row))
        .filter(|(expected, row)| expected != row)
        .map(|(expected, row)| format!("expected {expected}\n     got {row}"))
        .collect();
    assert!(
        differences.is_empty(),
        "{} of {} programs differ ({HEADER}):\n{}\nSee {}. If this is better than before, update the table with COBALTITE_NIST_UPDATE=1.",
        differences.len(),
        rows.len(),
        differences.join("\n"),
        work.display()
    );
    let wrong: Vec<String> = without_record.into_iter().chain(flow::differences(&found)).collect();
    assert!(wrong.is_empty(), "{dialect}: {} differences between the runs and the graph (tests/flow/known.tsv):\n{}", wrong.len(), wrong.join("\n"));
    // What javac (or the compiler which failed) said is shown whole, not only its first line.
    let wrong: Vec<String> = java
        .iter()
        .filter(|(_, (s, _))| matches!(*s, "different" | "javac"))
        .map(|(p, (s, why))| match *s {
            "javac" => format!("{p}\t{s}\n{}", why.lines().map(|l| format!("    {l}\n")).collect::<String>().trim_end()),
            _ => format!("{p}\t{s}\t{}", why.lines().next().unwrap_or_default()),
        })
        .collect();
    assert!(wrong.is_empty(), "{dialect}: {} programs do something else in Java:\n{}\nSee {}.", wrong.len(), wrong.join("\n"), work.display());
}

#[test]
fn by_the_rules_of_ibm() {
    check("IBM");
}

#[test]
fn by_the_rules_of_gnucobol() {
    check("GC");
}

/// What this has from the standard is told in the rule file `ISO1985.toml`.
#[test]
fn by_the_standard() {
    check("ISO1985");
}

/// The first switch of the suite has to be on, and the second one off.
fn switches(dialect: &str) -> &'static str {
    if dialect == "IBM" { "10" } else { "010" }
}

/// What the recovery of the ENVIRONMENT DIVISION and of FD and SD skips in the programs of the suite,
/// for each dialect ([`cobaltite_semantics::water`]): a clause the grammar does not know. The
/// semantics refuse it in every dialect, and the suite has none. Runs with `COBALTITE_GOLDEN=full` or
/// `COBALTITE_WATER=report`; it lists the runs and leaves them in `target/tmp/nist-water/water.tsv`.
/// Not with `COBALTITE_NIST_JAVA` or `COBALTITE_NIST_COMPILE`: it only parses, which the plain run
/// does, and those runs of the same binary go at the same time in one target directory, where they
/// would remove each other's `nist-water`.
#[test]
fn water_of_the_recovery() {
    if std::env::var("COBALTITE_WATER").is_err() && std::env::var("COBALTITE_GOLDEN").map_or(true, |v| v != "full") {
        return;
    }
    if is_java() || is_compiled() {
        return;
    }
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join("nist-water");
    let _ = fs::remove_dir_all(&base);
    let mut rows = Vec::new();
    for dialect in NAMES {
        let work = base.join(dialect);
        fs::create_dir_all(&work).unwrap();
        let suite = Suite::extract(&work, dialect);
        let name = if dialect == "ISO1985" { "ISO:1985" } else { dialect };
        let config = cobaltite_parser::ParserConfig {
            preprocessing: true,
            copybook_paths: vec![suite.sources.clone()],
            dialect: Some(cobaltite_parser::Dialect::from_name(name).unwrap()),
            executing: true,
            ..Default::default()
        };
        let tags = tags();
        let programs: Vec<&String> = suite.called.keys().filter(|p| !tags.iter().any(|t| t.is_for(p) && !t.dialects.contains(&dialect))).collect();
        // The programs are parsed on several threads, each with its own parser of the same
        // configuration; the rows are taken in the order of the programs, as before.
        let found = each(&programs, || cobaltite_parser::CobolParser::new(config.clone()).unwrap(), |parser, program| {
            let results = parser.parse_file(&suite.sources.join(format!("{program}.CBL"))).unwrap();
            let Some(tree) = &results.tree else { return Vec::new() };
            cobaltite_semantics::water::skipped(tree)
                .into_iter()
                .map(|s| {
                    let file = s.file.as_deref().and_then(|f| Path::new(f).file_name()?.to_str()).unwrap_or(program.as_str()).to_string();
                    format!("{dialect}\t{program}\t{file}:{}\t{}\t{}", s.line, s.rule, s.text)
                })
                .collect()
        });
        rows.extend(found.into_iter().flatten());
    }
    let programs: BTreeSet<(&str, &str)> = rows.iter().map(|r| { let mut c = r.split('\t'); (c.next().unwrap(), c.next().unwrap()) }).collect();
    for r in &rows {
        println!("{r}");
    }
    println!("{} runs of water in {} programs (by dialect)", rows.len(), programs.len());
    fs::write(base.join("water.tsv"), rows.iter().map(|r| format!("{r}\n")).collect::<String>()).unwrap();
    assert!(rows.is_empty(), "the recovery skips text in {} programs", programs.len());
}

/// T0133: a compiler of the programs which writes one line which is no answer fails only the
/// program which meets it. It is replaced at once, and the programs after it get their own answers,
/// so their classes are there when the answer is (before, each later program got the `OK` of the
/// one before it, and `java` did not find its main class). Java is needed, as for the rest of
/// `COBALTITE_NIST_JAVA`.
#[test]
fn a_stray_line_fails_one_program() {
    if !is_java() {
        eprintln!("skipped: COBALTITE_NIST_JAVA is not 1");
        return;
    }
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("nist-java-stray");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let compiler = dir.join("NistCompiler.java");
    fs::write(&compiler, COMPILER).unwrap();
    let made = Command::new("javac")
        .args(["-J-XX:-UsePerfData", "-encoding", "UTF-8", "-nowarn", "-d"])
        .arg(&dir)
        .arg(&compiler)
        .output()
        .expect("javac has to be on the PATH");
    assert!(made.status.success(), "the compiler did not compile: {}", String::from_utf8_lossy(&made.stderr));
    let mut server = Server::start(&dir, 0, true);
    let mut compile = |i: usize, text: &str| {
        let folder = dir.join(format!("P{i}"));
        fs::create_dir_all(&folder).unwrap();
        let source = folder.join(format!("P{i}.java"));
        fs::write(&source, text).unwrap();
        let result = server.request(i, &[&source], &dir, &folder);
        (result, folder.join(format!("P{i}.class")).exists())
    };
    let program = |i: usize| format!("public class P{i} {{ public static void main(String[] a) {{}} }}\n");
    let (first, _) = compile(0, &program(0));
    let said = first.expect_err("the line out of step fails the program which meets it");
    assert!(said.contains("it answered \"a stray line\" to request 0"), "{said}");
    for i in 1..4 {
        let (result, is_there) = compile(i, &program(i));
        assert!(result.is_ok() && is_there, "P{i}, after the compiler was replaced: {result:?}, class written: {is_there}");
    }
    // What javac says about a program which it does not compile comes back whole.
    let (wrong, _) = compile(4, "public class P4 {\n");
    let said = wrong.expect_err("P4 does not compile");
    assert!(said.contains("P4.java") && !said.contains("the compiler of the programs failed"), "{said}");
}
